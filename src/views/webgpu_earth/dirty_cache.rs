//! dirty_cache.rs — `v1.0.3` Update `4/10`: Per-Element Dirty-Region WebGPU Mesh Cache & Telemetry.
//!
//! Avoids re-tessellating untouched floors/bays of large 15–30 story towers during continuous
//! Fluid BIM dragging, elastic node edits, curved beam adjustments, or section upgrades.
//! Shares the exact same `BimSingleElementBuilder` tessellation routines as the full builder
//! so incremental rebuilds produce bit-for-bit identical vertices and indices.

use std::collections::{BTreeMap, BTreeSet};

use crate::core::bim::{BimColumn, BimElementKind, BimFooting, BimRun, BimSlab, BimWall};
use crate::core::bim_topology::TopologyElementRef;
use crate::views::universal_canvas::{BimCategoryVisibility, EarthBimLens};

use super::mesh_builders::{ActiveBimGpuInput, BimSingleElementBuilder};
use super::GpuMeshPayload;

/// Classification of the most recent BIM mesh rebuild pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum DirtyMeshRebuildMode {
    #[default]
    Full,
    Incremental,
    CacheHit,
}

impl DirtyMeshRebuildMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Full => "FULL",
            Self::Incremental => "INCREMENTAL",
            Self::CacheHit => "CACHE-HIT",
        }
    }
}

/// Live telemetry describing dirty-region cache efficiency & rebuild latency.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DirtyMeshTelemetry {
    pub last_mode: DirtyMeshRebuildMode,
    pub last_rebuilt_elements: usize,
    pub last_cached_elements: usize,
    pub last_total_elements: usize,
    pub last_vertex_count: usize,
    pub last_triangle_count: usize,
    pub last_rebuild_us: Option<u64>,
    pub total_incremental_rebuilds: u64,
    pub total_full_rebuilds: u64,
    pub total_cache_hits: u64,
}

impl DirtyMeshTelemetry {
    /// Returns fraction `[0.0, 1.0]` of active elements served directly from cache on the last pass.
    pub fn hit_ratio(&self) -> f64 {
        if self.last_total_elements == 0 {
            return 1.0;
        }
        self.last_cached_elements as f64 / self.last_total_elements as f64
    }

    /// Formats a compact single-line telemetry badge for `/perf-cache` and diagnostics.
    pub fn format_badge(&self) -> String {
        let lat = self
            .last_rebuild_us
            .map(|us| {
                if us >= 1_000 {
                    format!("{:.2} ms", us as f64 / 1_000.0)
                } else {
                    format!("{us} µs")
                }
            })
            .unwrap_or_else(|| "wasm".to_string());
        format!(
            "Mesh[{}] · rebuilt {}/{} ({:.1}% hit) · {} tris · {} · inc={} full={} hit={}",
            self.last_mode.label(),
            self.last_rebuilt_elements,
            self.last_total_elements,
            self.hit_ratio() * 100.0,
            self.last_triangle_count,
            lat,
            self.total_incremental_rebuilds,
            self.total_full_rebuilds,
            self.total_cache_hits,
        )
    }
}

#[derive(Clone, Debug)]
struct CachedElementSlice {
    element_hash: u64,
    payload: GpuMeshPayload,
}

/// Per-element incremental GPU mesh cache guaranteeing exact parity with full rebuilds.
#[derive(Clone, Debug, Default)]
pub struct BimDirtyMeshCache {
    global_context_hash: u64,
    initialized: bool,
    entries: BTreeMap<(BimElementKind, usize), CachedElementSlice>,
    ghost_entry: Option<(u64, GpuMeshPayload)>,
    pending_explicit_dirty: BTreeSet<TopologyElementRef>,
    last_merged_revision: u64,
    pub telemetry: DirtyMeshTelemetry,
}

#[inline]
fn fnv_mix(acc: &mut u64, val: u64) {
    *acc ^= val;
    *acc = acc.wrapping_mul(0x0000_0100_0000_01b3);
}

#[inline]
fn fnv_str(acc: &mut u64, s: &str) {
    fnv_mix(acc, s.len() as u64);
    for b in s.bytes() {
        fnv_mix(acc, b as u64);
    }
}

impl BimDirtyMeshCache {
    /// Queues specific elements modified by Fluid BIM drag/authoring so the next rebuild
    /// re-tessellates them explicitly even if external hints arrive before hash checks.
    pub fn queue_dirty_elements(&mut self, elements: impl IntoIterator<Item = TopologyElementRef>) {
        self.pending_explicit_dirty.extend(elements);
    }

    /// Invalidates all cached element slices so the next pass executes a clean full rebuild.
    pub fn invalidate_all(&mut self) {
        self.initialized = false;
        self.entries.clear();
        self.ghost_entry = None;
        self.pending_explicit_dirty.clear();
        self.last_merged_revision = 0;
    }

    /// Computes a deterministic hash of all global scene/rendering parameters shared across elements.
    pub fn compute_global_context_hash(
        input: &ActiveBimGpuInput<'_>,
        vis: &BimCategoryVisibility,
        concrete_xray_mode: bool,
    ) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        fnv_mix(&mut h, vis.bitmask());
        fnv_mix(&mut h, u64::from(concrete_xray_mode));
        fnv_mix(&mut h, input.lens as u64 + 1);
        fnv_mix(&mut h, input.erection_day_limit as u64);
        fnv_mix(&mut h, input.deform_scale.to_bits());
        fnv_mix(&mut h, input.modal_phase_sin.to_bits() as u64);
        fnv_mix(&mut h, input.active_modal_mode as u64);
        fnv_mix(&mut h, input.heading_deg.to_bits());
        fnv_mix(&mut h, input.subsurface_pile_depth_m.to_bits() as u64);
        fnv_mix(&mut h, input.cascade_step_progress.to_bits() as u64);
        fnv_mix(&mut h, u64::from(input.diff_overlay_active));
        if let Some((k, id)) = input.n1_removed_bim {
            fnv_mix(&mut h, (k as u64 + 1) * 1_000_003 ^ id as u64);
        }
        fnv_mix(&mut h, input.cascade_failed_bim.len() as u64);
        for &(k, id) in input.cascade_failed_bim {
            fnv_mix(&mut h, (k as u64 + 7) * 2_000_003 ^ id as u64);
        }
        fnv_mix(&mut h, input.diff_added_bim.len() as u64);
        for &(k, id) in input.diff_added_bim {
            fnv_mix(&mut h, (k as u64 + 13) * 1_000_033 ^ id as u64);
        }
        fnv_mix(&mut h, input.diff_modified_bim.len() as u64);
        for &(k, id) in input.diff_modified_bim {
            fnv_mix(&mut h, (k as u64 + 17) * 1_000_037 ^ id as u64);
        }
        // Levels affect every element's world Z elevation and stairwell spans.
        fnv_mix(&mut h, input.project.levels.len() as u64);
        for lvl in &input.project.levels {
            fnv_mix(&mut h, lvl.id as u64);
            fnv_mix(&mut h, lvl.elevation_mm.to_bits());
        }
        // Structural member results affect non-Clean lens coloring.
        if input.lens != EarthBimLens::Clean && input.lens != EarthBimLens::Erection4D {
            fnv_mix(&mut h, input.members.len() as u64);
            for m in input.members {
                fnv_mix(&mut h, m.utilization.to_bits());
                fnv_mix(&mut h, m.dcr_interaction.to_bits());
                fnv_mix(&mut h, m.eigengate.to_bits());
                fnv_mix(&mut h, m.moment_my_knm.to_bits());
                fnv_mix(&mut h, m.moment_mz_knm.to_bits());
            }
            fnv_mix(&mut h, input.replay_story_elevs_m.len() as u64);
            for v in input.replay_story_elevs_m {
                fnv_mix(&mut h, v.to_bits());
            }
            for d in input.replay_story_disp_xyz_m {
                fnv_mix(&mut h, d[0].to_bits());
                fnv_mix(&mut h, d[1].to_bits());
                fnv_mix(&mut h, d[2].to_bits());
            }
            for s in &input.replay_ground_shake_xyz_m {
                fnv_mix(&mut h, s.to_bits());
            }
            for &(k, id, st) in input.replay_hinge_states {
                fnv_mix(&mut h, (k as u64 + 1) ^ ((id as u64) << 8) ^ ((st as u64) << 40));
            }
            for &(elev, ret) in input.shm_story_retention {
                fnv_mix(&mut h, elev.to_bits());
                fnv_mix(&mut h, ret.to_bits());
            }
        }
        h
    }

    pub fn hash_footing(f: &BimFooting, order_idx: usize, erection_4d: bool) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        fnv_mix(&mut h, f.id as u64);
        fnv_mix(&mut h, f.level_id as u64);
        fnv_mix(&mut h, f.pos.0.to_bits());
        fnv_mix(&mut h, f.pos.1.to_bits());
        fnv_mix(&mut h, f.width_mm.to_bits());
        fnv_mix(&mut h, f.length_mm.to_bits());
        fnv_mix(&mut h, f.thickness_mm.to_bits());
        if erection_4d {
            fnv_mix(&mut h, order_idx as u64);
        }
        h
    }

    pub fn hash_column(c: &BimColumn, order_idx: usize, erection_4d: bool) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        fnv_mix(&mut h, c.id as u64);
        fnv_mix(&mut h, c.base_level_id as u64);
        fnv_mix(&mut h, c.top_level_id as u64);
        fnv_mix(&mut h, c.pos.0.to_bits());
        fnv_mix(&mut h, c.pos.1.to_bits());
        fnv_mix(&mut h, c.width_mm.to_bits());
        fnv_mix(&mut h, c.depth_mm.to_bits());
        fnv_mix(&mut h, c.rotation_deg.to_bits());
        fnv_mix(&mut h, u64::from(c.is_round));
        fnv_mix(&mut h, u64::from(c.is_wf_profile));
        fnv_str(&mut h, &c.profile_name);
        if erection_4d {
            fnv_mix(&mut h, order_idx as u64);
        }
        h
    }

    pub fn hash_run(r: &BimRun, order_idx: usize, erection_4d: bool) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        fnv_mix(&mut h, r.id as u64);
        fnv_mix(&mut h, r.category as u64);
        fnv_mix(&mut h, r.level_id as u64);
        fnv_mix(&mut h, r.start.0.to_bits());
        fnv_mix(&mut h, r.start.1.to_bits());
        fnv_mix(&mut h, r.end.0.to_bits());
        fnv_mix(&mut h, r.end.1.to_bits());
        fnv_mix(&mut h, r.start_offset_mm.to_bits());
        fnv_mix(&mut h, r.end_offset_mm.to_bits());
        fnv_mix(&mut h, r.width_mm.to_bits());
        fnv_mix(&mut h, r.depth_mm.to_bits());
        fnv_mix(&mut h, u64::from(r.is_round));
        fnv_mix(&mut h, u64::from(r.is_wf_profile));
        fnv_str(&mut h, &r.profile_name);
        fnv_mix(&mut h, u64::from(r.alignment.is_some()));
        if let Some(ref curve) = r.alignment {
            for pt in curve.adaptive_tessellate(12.0, 16) {
                fnv_mix(&mut h, pt.0.to_bits());
                fnv_mix(&mut h, pt.1.to_bits());
            }
        }
        if erection_4d {
            fnv_mix(&mut h, order_idx as u64);
        }
        h
    }

    pub fn hash_wall(w: &BimWall, order_idx: usize, erection_4d: bool) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        fnv_mix(&mut h, w.id as u64);
        fnv_str(&mut h, &w.name);
        fnv_mix(&mut h, w.base_level_id as u64);
        fnv_mix(&mut h, w.top_level_id.unwrap_or(usize::MAX) as u64);
        fnv_mix(&mut h, w.unconnected_height_mm.to_bits());
        fnv_mix(&mut h, w.start.0.to_bits());
        fnv_mix(&mut h, w.start.1.to_bits());
        fnv_mix(&mut h, w.end.0.to_bits());
        fnv_mix(&mut h, w.end.1.to_bits());
        fnv_mix(&mut h, w.thickness_mm.to_bits());
        fnv_mix(&mut h, u64::from(w.is_structural));
        fnv_mix(&mut h, w.openings.len() as u64);
        for op in &w.openings {
            fnv_mix(&mut h, op.kind as u64);
            fnv_mix(&mut h, op.offset_along_mm.to_bits());
            fnv_mix(&mut h, op.width_mm.to_bits());
            fnv_mix(&mut h, op.height_mm.to_bits());
            fnv_mix(&mut h, op.sill_height_mm.to_bits());
        }
        fnv_mix(&mut h, u64::from(w.alignment.is_some()));
        if let Some(ref curve) = w.alignment {
            for pt in curve.adaptive_tessellate(12.0, 16) {
                fnv_mix(&mut h, pt.0.to_bits());
                fnv_mix(&mut h, pt.1.to_bits());
            }
        }
        if erection_4d {
            fnv_mix(&mut h, order_idx as u64);
        }
        h
    }

    pub fn hash_slab(s: &BimSlab, order_idx: usize, erection_4d: bool) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        fnv_mix(&mut h, s.id as u64);
        fnv_mix(&mut h, s.level_id as u64);
        fnv_mix(&mut h, s.thickness_mm.to_bits());
        fnv_mix(&mut h, u64::from(s.is_roof));
        fnv_mix(&mut h, s.roof_slope_deg.to_bits());
        fnv_mix(&mut h, s.boundary.len() as u64);
        for pt in &s.boundary {
            fnv_mix(&mut h, pt.0.to_bits());
            fnv_mix(&mut h, pt.1.to_bits());
        }
        fnv_mix(&mut h, s.openings.len() as u64);
        for hole in &s.openings {
            fnv_mix(&mut h, hole.len() as u64);
            for pt in hole {
                fnv_mix(&mut h, pt.0.to_bits());
                fnv_mix(&mut h, pt.1.to_bits());
            }
        }
        fnv_mix(&mut h, s.boundary_curves.len() as u64);
        if erection_4d {
            fnv_mix(&mut h, order_idx as u64);
        }
        h
    }

    fn hash_deleted_ghosts(input: &ActiveBimGpuInput<'_>) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        fnv_mix(&mut h, u64::from(input.diff_overlay_active));
        if input.diff_overlay_active {
            fnv_mix(&mut h, input.diff_deleted_ghosts.len() as u64);
            for (bmin, bmax, _) in input.diff_deleted_ghosts {
                for v in bmin.iter().chain(bmax.iter()) {
                    fnv_mix(&mut h, v.to_bits());
                }
            }
        }
        h
    }

    /// Incrementally rebuilds only dirty/changed elements and merges cached slices into a single
    /// unified `GpuMeshPayload` with exact vertex/index parity against full rebuilds.
    pub fn rebuild(
        &mut self,
        input: &ActiveBimGpuInput<'_>,
        vis: &BimCategoryVisibility,
        concrete_xray_mode: bool,
        revision: u64,
    ) -> GpuMeshPayload {
        #[cfg(not(target_arch = "wasm32"))]
        let t0 = std::time::Instant::now();

        let proj = input.project;
        if proj.is_empty() {
            self.invalidate_all();
            self.telemetry.last_mode = DirtyMeshRebuildMode::Full;
            self.telemetry.last_rebuilt_elements = 0;
            self.telemetry.last_cached_elements = 0;
            self.telemetry.last_total_elements = 0;
            self.telemetry.last_vertex_count = 0;
            self.telemetry.last_triangle_count = 0;
            #[cfg(not(target_arch = "wasm32"))]
            {
                self.telemetry.last_rebuild_us = Some(t0.elapsed().as_micros() as u64);
            }
            return GpuMeshPayload::default();
        }

        let ctx_hash = Self::compute_global_context_hash(input, vis, concrete_xray_mode);
        let force_full = !self.initialized || ctx_hash != self.global_context_hash;
        if force_full {
            self.entries.clear();
            self.ghost_entry = None;
            self.global_context_hash = ctx_hash;
            self.initialized = true;
        }

        let explicit_dirty = std::mem::take(&mut self.pending_explicit_dirty);
        let erection_4d = input.lens == EarthBimLens::Erection4D;
        let builder = BimSingleElementBuilder::new(input);

        let mut ordered_keys: Vec<(BimElementKind, usize)> = Vec::with_capacity(
            proj.footings.len()
                + proj.columns.len()
                + proj.runs.len()
                + proj.walls.len()
                + proj.slabs.len(),
        );
        let mut rebuilt = 0usize;
        let mut cached = 0usize;

        let mut process_elem =
            |kind: BimElementKind,
             id: usize,
             elem_hash: u64,
             emit: &dyn Fn(&mut Vec<super::GpuEarthVertex>, &mut Vec<u32>)| {
                let key = (kind, id);
                ordered_keys.push(key);
                let forced = force_full
                    || explicit_dirty.contains(&TopologyElementRef { kind, id });
                let is_hit = !forced
                    && self
                        .entries
                        .get(&key)
                        .is_some_and(|e| e.element_hash == elem_hash);
                if is_hit {
                    cached += 1;
                    return;
                }
                let mut payload = GpuMeshPayload::default();
                emit(&mut payload.vertices, &mut payload.indices);
                if concrete_xray_mode {
                    for v in &mut payload.vertices {
                        if v.meta[0] < 33.5 {
                            v.color[3] = v.color[3].min(0.24);
                        }
                    }
                }
                self.entries.insert(
                    key,
                    CachedElementSlice {
                        element_hash: elem_hash,
                        payload,
                    },
                );
                rebuilt += 1;
            };

        if vis.show_footings {
            for (idx, f) in proj.footings.iter().enumerate() {
                let h = Self::hash_footing(f, idx, erection_4d);
                process_elem(BimElementKind::Footing, f.id, h, &|v, i| {
                    builder.emit_footing(idx, f, v, i);
                });
            }
        }
        if vis.show_columns {
            for (idx, c) in proj.columns.iter().enumerate() {
                let h = Self::hash_column(c, idx, erection_4d);
                process_elem(BimElementKind::Column, c.id, h, &|v, i| {
                    builder.emit_column(idx, c, v, i);
                });
            }
        }
        if vis.show_beams {
            for (idx, r) in proj.runs.iter().enumerate() {
                let h = Self::hash_run(r, idx, erection_4d);
                process_elem(BimElementKind::Run, r.id, h, &|v, i| {
                    builder.emit_run(idx, r, v, i);
                });
            }
        }
        if vis.show_walls {
            for (idx, w) in proj.walls.iter().enumerate() {
                let h = Self::hash_wall(w, idx, erection_4d);
                process_elem(BimElementKind::Wall, w.id, h, &|v, i| {
                    builder.emit_wall(idx, w, v, i);
                });
            }
        }
        if vis.show_slabs {
            for (idx, s) in proj.slabs.iter().enumerate() {
                let h = Self::hash_slab(s, idx, erection_4d);
                process_elem(BimElementKind::Slab, s.id, h, &|v, i| {
                    builder.emit_slab(idx, s, v, i);
                });
            }
        }

        // Prune removed elements so deleted walls/beams never linger in cache.
        if self.entries.len() > ordered_keys.len() {
            let live_set: BTreeSet<(BimElementKind, usize)> =
                ordered_keys.iter().copied().collect();
            self.entries.retain(|k, _| live_set.contains(k));
        }

        // Cache deleted diff ghost volumes separately.
        let ghost_hash = Self::hash_deleted_ghosts(input);
        let ghost_hit = !force_full
            && self
                .ghost_entry
                .as_ref()
                .is_some_and(|(gh, _)| *gh == ghost_hash);
        if !ghost_hit {
            let mut g_payload = GpuMeshPayload::default();
            builder.emit_deleted_ghosts(&mut g_payload.vertices, &mut g_payload.indices);
            if concrete_xray_mode {
                for v in &mut g_payload.vertices {
                    if v.meta[0] < 33.5 {
                        v.color[3] = v.color[3].min(0.24);
                    }
                }
            }
            self.ghost_entry = Some((ghost_hash, g_payload));
        }

        // Pre-compute exact merged sizes to eliminate reallocation thrash.
        let mut total_verts = self
            .ghost_entry
            .as_ref()
            .map_or(0, |(_, p)| p.vertices.len());
        let mut total_idxs = self
            .ghost_entry
            .as_ref()
            .map_or(0, |(_, p)| p.indices.len());
        for key in &ordered_keys {
            if let Some(entry) = self.entries.get(key) {
                total_verts += entry.payload.vertices.len();
                total_idxs += entry.payload.indices.len();
            }
        }

        let mut merged = GpuMeshPayload {
            vertices: Vec::with_capacity(total_verts),
            indices: Vec::with_capacity(total_idxs),
        };
        for key in &ordered_keys {
            if let Some(entry) = self.entries.get(key) {
                append_payload_with_offset(&mut merged, &entry.payload);
            }
        }
        if let Some((_, ref g_payload)) = self.ghost_entry {
            append_payload_with_offset(&mut merged, g_payload);
        }

        let mode = if force_full {
            self.telemetry.total_full_rebuilds += 1;
            DirtyMeshRebuildMode::Full
        } else if rebuilt == 0 && ghost_hit {
            self.telemetry.total_cache_hits += 1;
            DirtyMeshRebuildMode::CacheHit
        } else {
            self.telemetry.total_incremental_rebuilds += 1;
            DirtyMeshRebuildMode::Incremental
        };
        self.telemetry.last_mode = mode;
        self.telemetry.last_rebuilt_elements = rebuilt;
        self.telemetry.last_cached_elements = cached;
        self.telemetry.last_total_elements = ordered_keys.len();
        self.telemetry.last_vertex_count = merged.vertices.len();
        self.telemetry.last_triangle_count = merged.indices.len() / 3;
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.telemetry.last_rebuild_us = Some(t0.elapsed().as_micros() as u64);
        }
        self.last_merged_revision = revision;
        merged
    }
}

#[inline]
fn append_payload_with_offset(dst: &mut GpuMeshPayload, src: &GpuMeshPayload) {
    if src.vertices.is_empty() || src.indices.is_empty() {
        return;
    }
    let base = dst.vertices.len() as u32;
    dst.vertices.extend_from_slice(&src.vertices);
    dst.indices.extend(src.indices.iter().map(|&idx| idx + base));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::bim::BimProject;
    use crate::core::geom::P2;
    use crate::core::{AutoFrameSpec, StructuralSystemKind};
    use crate::views::webgpu_earth::mesh_builders::build_rtc_active_bim_fem_mesh_with_visibility;

    fn make_input<'a>(
        project: &'a BimProject,
        lens: EarthBimLens,
    ) -> ActiveBimGpuInput<'a> {
        ActiveBimGpuInput {
            project,
            members: &[],
            lens,
            erection_day_limit: 999,
            deform_scale: 1.0,
            modal_phase_sin: 0.0,
            active_modal_mode: 0,
            heading_deg: 0.0,
            n1_removed_bim: None,
            cascade_failed_bim: &[],
            cascade_step_progress: 0.0,
            subsurface_pile_depth_m: 12.0,
            replay_story_elevs_m: &[],
            replay_story_disp_xyz_m: &[],
            replay_ground_shake_xyz_m: [0.0; 3],
            replay_hinge_states: &[],
            diff_overlay_active: false,
            diff_added_bim: &[],
            diff_modified_bim: &[],
            diff_deleted_ghosts: &[],
            shm_story_retention: &[],
        }
    }

    #[test]
    fn dirty_cache_matches_full_rebuild_bit_for_bit_after_single_element_edits() {
        let mut proj = BimProject::sample_bimcraft_building();
        let vis = BimCategoryVisibility::default();
        let mut cache = BimDirtyMeshCache::default();

        // 1. Initial full pass
        let m_full_0 = build_rtc_active_bim_fem_mesh_with_visibility(
            &make_input(&proj, EarthBimLens::Clean),
            &vis,
        );
        let m_cache_0 = cache.rebuild(&make_input(&proj, EarthBimLens::Clean), &vis, false, 1);
        assert_eq!(cache.telemetry.last_mode, DirtyMeshRebuildMode::Full);
        assert_eq!(m_cache_0.vertices.len(), m_full_0.vertices.len());
        assert_eq!(m_cache_0.indices, m_full_0.indices);
        assert_eq!(m_cache_0.vertices, m_full_0.vertices);

        // 2. No-op pass is a pure cache hit
        let m_hit = cache.rebuild(&make_input(&proj, EarthBimLens::Clean), &vis, false, 1);
        assert_eq!(cache.telemetry.last_mode, DirtyMeshRebuildMode::CacheHit);
        assert_eq!(cache.telemetry.last_rebuilt_elements, 0);
        assert_eq!(m_hit.vertices, m_full_0.vertices);

        // 3. Edit 1 column + 1 beam + remove 1 wall -> incremental rebuild touches only 2 elements
        if let Some(c) = proj.columns.first_mut() {
            c.width_mm += 100.0;
        }
        if let Some(r) = proj.runs.first_mut() {
            r.depth_mm += 75.0;
        }
        if proj.walls.len() > 1 {
            proj.walls.pop();
        }
        let m_inc = cache.rebuild(&make_input(&proj, EarthBimLens::Clean), &vis, false, 2);
        let m_ref = build_rtc_active_bim_fem_mesh_with_visibility(
            &make_input(&proj, EarthBimLens::Clean),
            &vis,
        );
        assert_eq!(cache.telemetry.last_mode, DirtyMeshRebuildMode::Incremental);
        assert_eq!(cache.telemetry.last_rebuilt_elements, 2);
        assert!(cache.telemetry.hit_ratio() > 0.85);
        assert_eq!(m_inc.indices, m_ref.indices);
        assert_eq!(m_inc.vertices, m_ref.vertices);

        // 4. Context switch (X-Ray / Lens) invalidates cleanly into a Full pass
        let m_xray = cache.rebuild(&make_input(&proj, EarthBimLens::DcrHeatmap), &vis, true, 3);
        assert_eq!(cache.telemetry.last_mode, DirtyMeshRebuildMode::Full);
        assert!(!m_xray.vertices.is_empty());
    }

    #[test]
    fn dirty_cache_15_story_tower_single_beam_drag_rebuilds_one_element() {
        let mut proj = BimProject::empty();
        let poly = [
            P2(0.0, 0.0),
            P2(21_000.0, 0.0),
            P2(21_000.0, 14_000.0),
            P2(0.0, 14_000.0),
        ];
        let spec = AutoFrameSpec {
            system: StructuralSystemKind::RcMomentFrame,
            stories: 15,
            target_bay_mm: 7_000.0,
            ..AutoFrameSpec::default()
        };
        crate::core::commit_auto_frame_to_project(&mut proj, &poly, &spec);
        let vis = BimCategoryVisibility::default();
        let mut cache = BimDirtyMeshCache::default();

        // Warm cache
        let _ = cache.rebuild(&make_input(&proj, EarthBimLens::Clean), &vis, false, 1);
        assert!(cache.telemetry.last_total_elements > 400);

        // Drag 1 beam on mid-height floor
        let mid_idx = proj.runs.len() / 2;
        proj.runs[mid_idx].end.0 += 250.0;

        let t0 = std::time::Instant::now();
        let _ = cache.rebuild(&make_input(&proj, EarthBimLens::Clean), &vis, false, 2);
        let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;

        assert_eq!(cache.telemetry.last_mode, DirtyMeshRebuildMode::Incremental);
        assert_eq!(cache.telemetry.last_rebuilt_elements, 1);
        assert!(
            cache.telemetry.hit_ratio() > 0.99,
            "Expected >99% cache hit, got {:.2}%",
            cache.telemetry.hit_ratio() * 100.0
        );
        assert!(
            elapsed_ms < 25.0,
            "Expected fast incremental rebuild on 15-story tower, took {elapsed_ms:.2} ms"
        );
    }
}
