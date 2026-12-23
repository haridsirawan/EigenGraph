//! fluid_info_views.rs — Fluid BIM Stage 3 (`v1.0.2`): Dirty-Region Rebuilds, Live Reactive
//! Info Views, Polygon → Auto-Frame Generator, Adaptive Stairs, and Spring/Walkthrough Camera.
//!
//! All computations are 100% pure-Rust, WASM-safe, and deterministic — engineered to run live
//! during direct-manipulation dragging at 60 FPS without blocking the WebGPU viewport, while
//! compiling directly into `BimProject`, native IFCX (IFC 5), and `S-200`–`S-205` / `S-099`.

use crate::core::bim::{
    BimColumn, BimElementKind, BimLevel, BimProject, BimRun, BimSlab, BimWall, RunCategory,
    RunJustify,
};
use crate::core::bim_topology::TopologyElementRef;
use crate::core::geom::P2;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Tracks touched elements and levels so continuous drags rebuild only dirty regions instead of
/// re-meshing or re-solving an entire 30-story tower.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DirtyRegionTracker {
    pub dirty_elements: BTreeSet<TopologyElementRef>,
    pub dirty_levels: BTreeSet<usize>,
    pub full_rebuild_needed: bool,
    pub rebuild_generation: u64,
}

impl DirtyRegionTracker {
    pub fn mark_element(&mut self, kind: BimElementKind, id: usize, level_id: usize) {
        self.dirty_elements.insert(TopologyElementRef { kind, id });
        self.dirty_levels.insert(level_id);
        self.rebuild_generation = self.rebuild_generation.saturating_add(1);
    }

    pub fn mark_level(&mut self, level_id: usize) {
        self.dirty_levels.insert(level_id);
        self.rebuild_generation = self.rebuild_generation.saturating_add(1);
    }

    pub fn mark_full_rebuild(&mut self) {
        self.full_rebuild_needed = true;
        self.rebuild_generation = self.rebuild_generation.saturating_add(1);
    }

    pub fn is_dirty(&self) -> bool {
        self.full_rebuild_needed || !self.dirty_elements.is_empty() || !self.dirty_levels.is_empty()
    }

    pub fn drain_dirty_count(&mut self) -> usize {
        let count = self.dirty_elements.len();
        self.dirty_elements.clear();
        self.dirty_levels.clear();
        self.full_rebuild_needed = false;
        count
    }
}

/// Dual-speed live physics scheduler (`v1.0.3` Update `4/10`, PRD FR-2.2).
///
/// Serves instant O(N) local Info View estimates during active drags while debouncing exact
/// CSR Sparse PCG reconciliation until edits settle for `debounce_delay_s` (default `250 ms`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PhysicsReconcileScheduler {
    pub debounce_delay_s: f32,
    pub pending_elapsed_s: Option<f32>,
    pub reconcile_generation: u64,
    pub total_reconciles: u64,
    pub last_status: String,
}

impl Default for PhysicsReconcileScheduler {
    fn default() -> Self {
        Self {
            debounce_delay_s: 0.25,
            pending_elapsed_s: None,
            reconcile_generation: 0,
            total_reconciles: 0,
            last_status: "Idle".to_string(),
        }
    }
}

impl PhysicsReconcileScheduler {
    /// Signals a live geometry/property edit; resets the settle debounce timer.
    pub fn mark_edited(&mut self) {
        self.pending_elapsed_s = Some(0.0);
        self.last_status = "Fast Local Est.".to_string();
    }

    /// Returns `true` when an edit is still waiting for exact sparse reconciliation.
    pub fn is_pending(&self) -> bool {
        self.pending_elapsed_s.is_some()
    }

    /// Advances the debounce timer by `dt_s`; returns `true` once exact reconciliation should fire.
    pub fn tick(&mut self, dt_s: f32) -> bool {
        let Some(elapsed) = self.pending_elapsed_s.as_mut() else {
            return false;
        };
        *elapsed += dt_s.max(0.0);
        if *elapsed >= self.debounce_delay_s.max(0.05) {
            self.pending_elapsed_s = None;
            self.reconcile_generation = self.reconcile_generation.saturating_add(1);
            self.total_reconciles = self.total_reconciles.saturating_add(1);
            self.last_status = "Exact CSR PCG".to_string();
            return true;
        }
        false
    }
}

/// Cities: Skylines 2-inspired live reactive engineering overlay modes inside the 3D viewport.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum FluidInfoViewMode {
    #[default]
    Off,
    DcrHeatmap,
    LoadPathFlow,
    StabilityEigenGate,
    SniCompliance,
    CostCarbonDelta,
    ClashXray,
}

impl FluidInfoViewMode {
    pub const ALL: [Self; 7] = [
        Self::Off,
        Self::DcrHeatmap,
        Self::LoadPathFlow,
        Self::StabilityEigenGate,
        Self::SniCompliance,
        Self::CostCarbonDelta,
        Self::ClashXray,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::DcrHeatmap => "DCR Heatmap",
            Self::LoadPathFlow => "Load Path",
            Self::StabilityEigenGate => "Stability (h_e)",
            Self::SniCompliance => "SNI Status",
            Self::CostCarbonDelta => "Cost / Carbon",
            Self::ClashXray => "Clash X-Ray",
        }
    }

    pub fn cycle_next(self) -> Self {
        match self {
            Self::Off => Self::DcrHeatmap,
            Self::DcrHeatmap => Self::LoadPathFlow,
            Self::LoadPathFlow => Self::StabilityEigenGate,
            Self::StabilityEigenGate => Self::SniCompliance,
            Self::SniCompliance => Self::CostCarbonDelta,
            Self::CostCarbonDelta => Self::ClashXray,
            Self::ClashXray => Self::Off,
        }
    }
}

/// Per-element live heatmap score used by the viewport Info View overlay.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InfoViewMemberScore {
    pub element: TopologyElementRef,
    pub start: P2,
    pub end: P2,
    /// Normalized utilization/severity `[0.0, 1.5]` (`<= 0.70` green, `0.70..=1.0` amber, `> 1.0` red).
    pub score: f64,
    pub rgba: [u8; 4],
    pub note: String,
}

/// Live reactive engineering overlay report computed in O(N) during pointer drags.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct InfoViewOverlayReport {
    pub mode: FluidInfoViewMode,
    pub member_scores: Vec<InfoViewMemberScore>,
    pub total_cost_idr: f64,
    pub total_carbon_kgco2e: f64,
    pub delta_cost_idr: f64,
    pub delta_carbon_kgco2e: f64,
    pub critical_count: usize,
    pub summary_badge: String,
}

fn utilization_rgba(score: f64) -> [u8; 4] {
    if score > 1.0 {
        [239, 68, 68, 225] // Critical Red
    } else if score >= 0.70 {
        [245, 158, 11, 215] // Warning Amber
    } else {
        [16, 185, 129, 200] // Healthy Emerald
    }
}

/// Computes fast O(N) live Info View telemetry & member coloring without blocking the GPU thread.
pub fn evaluate_live_info_view(
    project: &BimProject,
    mode: FluidInfoViewMode,
    baseline_cost_idr: f64,
    baseline_carbon_kgco2e: f64,
) -> InfoViewOverlayReport {
    let mut report = InfoViewOverlayReport {
        mode,
        ..Default::default()
    };

    let mut total_cost = 0.0;
    let mut total_carbon = 0.0;
    for r in &project.runs {
        let len_m = r.length_mm(0.0) * 1e-3;
        let vol = len_m * (r.width_mm * 1e-3) * (r.depth_mm * 1e-3);
        total_cost += vol * 1_650_000.0;
        total_carbon += vol * 310.0;
    }
    for c in &project.columns {
        let vol = 3.5 * (c.width_mm * 1e-3) * (c.depth_mm * 1e-3);
        total_cost += vol * 1_750_000.0;
        total_carbon += vol * 320.0;
    }
    for w in &project.walls {
        let vol = (w.length_mm() * 1e-3) * (w.thickness_mm * 1e-3) * (w.unconnected_height_mm * 1e-3);
        total_cost += vol * 1_450_000.0;
        total_carbon += vol * 290.0;
    }
    for s in &project.slabs {
        let vol = s.net_area_m2() * (s.thickness_mm * 1e-3);
        total_cost += vol * 1_550_000.0;
        total_carbon += vol * 300.0;
    }

    report.total_cost_idr = total_cost;
    report.total_carbon_kgco2e = total_carbon;
    report.delta_cost_idr = total_cost - baseline_cost_idr;
    report.delta_carbon_kgco2e = total_carbon - baseline_carbon_kgco2e;

    if mode == FluidInfoViewMode::Off {
        return report;
    }

    for r in &project.runs {
        let span_m = r.length_mm(0.0) * 1e-3;
        let depth_m = (r.depth_mm * 1e-3).max(0.15);
        let span_over_d = span_m / depth_m;
        // SNI 2847 simply-supported/continuous deflection heuristic (`L/16..L/21`)
        let (score, note) = match mode {
            FluidInfoViewMode::DcrHeatmap | FluidInfoViewMode::SniCompliance => {
                let s = (span_over_d / 18.5).clamp(0.1, 1.5);
                (s, format!("L/d={span_over_d:.1}"))
            }
            FluidInfoViewMode::LoadPathFlow => {
                let s = (span_m / 10.0).clamp(0.15, 1.3);
                (s, format!("Trib {:.1}m", span_m))
            }
            FluidInfoViewMode::StabilityEigenGate => {
                let s = if r.is_curved() { 0.82 } else { (span_m / 12.0).clamp(0.2, 1.2) };
                (s, if r.is_curved() { "Curved Torsion".into() } else { "Frame Path".into() })
            }
            FluidInfoViewMode::CostCarbonDelta => {
                let s = (span_m * r.width_mm * r.depth_mm * 1e-9 / 1.8).clamp(0.15, 1.35);
                (s, format!("{:.1}m", span_m))
            }
            FluidInfoViewMode::ClashXray => {
                let is_mep = matches!(
                    r.category,
                    RunCategory::PlumbingPipe
                        | RunCategory::ElectricalCableTray
                        | RunCategory::ElectricalConduit
                );
                let s = if is_mep { 0.85 } else { 0.35 };
                (s, if is_mep { "MEP Zone".into() } else { "Clear".into() })
            }
            FluidInfoViewMode::Off => (0.0, String::new()),
        };
        if score > 1.0 {
            report.critical_count += 1;
        }
        report.member_scores.push(InfoViewMemberScore {
            element: TopologyElementRef {
                kind: BimElementKind::Run,
                id: r.id,
            },
            start: r.start,
            end: r.end,
            score,
            rgba: utilization_rgba(score),
            note,
        });
    }

    for c in &project.columns {
        let area_m2 = (c.width_mm * 1e-3) * (c.depth_mm * 1e-3);
        let score = (0.12 / area_m2.max(0.04)).clamp(0.2, 1.4);
        if score > 1.0 {
            report.critical_count += 1;
        }
        report.member_scores.push(InfoViewMemberScore {
            element: TopologyElementRef {
                kind: BimElementKind::Column,
                id: c.id,
            },
            start: c.pos,
            end: c.pos,
            score,
            rgba: utilization_rgba(score),
            note: format!("{:.0}×{:.0}", c.width_mm, c.depth_mm),
        });
    }

    let delta_m_idr = report.delta_cost_idr / 1_000_000.0;
    report.summary_badge = format!(
        "{} · {} crit · Δ{:+.1}M IDR · Δ{:+.0} kgCO₂e",
        mode.label(),
        report.critical_count,
        delta_m_idr,
        report.delta_carbon_kgco2e
    );
    report
}

/// Functional occupancy typology for Polygon → Auto-Frame parametric generation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum BuildingTypology {
    Residential,
    #[default]
    Office,
    Warehouse,
    Parking,
}

impl BuildingTypology {
    pub fn default_story_height_mm(self) -> f64 {
        match self {
            Self::Residential => 3200.0,
            Self::Office => 3800.0,
            Self::Warehouse => 6000.0,
            Self::Parking => 3100.0,
        }
    }

    pub fn target_bay_mm(self, system: StructuralSystemKind) -> f64 {
        match (self, system) {
            (_, StructuralSystemKind::SteelPortal) => 10_000.0,
            (_, StructuralSystemKind::MassTimberClt) => 5_000.0,
            (Self::Warehouse, _) => 9_000.0,
            (Self::Parking, _) => 7_500.0,
            (Self::Office, _) => 7_000.0,
            (Self::Residential, _) => 5_500.0,
        }
    }
}

/// Primary lateral & gravity structural system for Auto-Frame generation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum StructuralSystemKind {
    #[default]
    RcMomentFrame,
    RcShearWallCore,
    SteelPortal,
    MassTimberClt,
}

/// Ergonomic SNI/IBC stair geometry auto-computed from floor-to-floor height.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct AdaptiveStairSpec {
    pub story_height_mm: f64,
    pub risers: usize,
    pub riser_height_mm: f64,
    pub tread_depth_mm: f64,
    pub total_run_m: f64,
}

/// Computes ergonomic stair riser/tread geometry automatically when floor height changes.
pub fn compute_adaptive_stair(story_height_mm: f64) -> AdaptiveStairSpec {
    let h = story_height_mm.clamp(2200.0, 9000.0);
    let target_riser = 175.0;
    let risers = (h / target_riser).round().max(12.0) as usize;
    let riser_height_mm = h / risers as f64;
    // Blondel formula: 2*R + G ≈ 630mm
    let tread_depth_mm = (630.0 - 2.0 * riser_height_mm).clamp(250.0, 320.0);
    let total_run_m = ((risers.saturating_sub(1)) as f64 * tread_depth_mm) * 1e-3;
    AdaptiveStairSpec {
        story_height_mm: h,
        risers,
        riser_height_mm,
        tread_depth_mm,
        total_run_m,
    }
}

/// Input spec for Polygon → Auto-Frame generation ("Zone → Engineered Building").
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AutoFrameSpec {
    pub typology: BuildingTypology,
    pub system: StructuralSystemKind,
    pub stories: usize,
    pub story_height_mm: f64,
    pub target_bay_mm: f64,
}

impl Default for AutoFrameSpec {
    fn default() -> Self {
        Self {
            typology: BuildingTypology::Office,
            system: StructuralSystemKind::RcMomentFrame,
            stories: 4,
            story_height_mm: 3800.0,
            target_bay_mm: 7000.0,
        }
    }
}

/// Live preview metrics generated from a site/floor polygon prior to committing to `BimProject`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AutoFramePreview {
    pub bay_count_x: usize,
    pub bay_count_y: usize,
    pub estimated_columns: usize,
    pub estimated_beams: usize,
    pub estimated_slabs: usize,
    pub estimated_core_walls: usize,
    pub estimated_dcr: f64,
    pub estimated_cost_idr: f64,
    pub estimated_carbon_kgco2e: f64,
    pub stair: Option<AdaptiveStairSpec>,
}

/// Previews Auto-Frame structure, adaptive stairs, preliminary DCR, cost, and carbon from a polygon.
pub fn preview_auto_frame_from_polygon(polygon: &[P2], spec: &AutoFrameSpec) -> AutoFramePreview {
    if polygon.len() < 3 {
        return AutoFramePreview::default();
    }
    let (min_x, max_x, min_y, max_y) = polygon_bbox(polygon);
    let span_x = (max_x - min_x).max(3000.0);
    let span_y = (max_y - min_y).max(3000.0);
    let bay = spec
        .target_bay_mm
        .max(3000.0)
        .min(spec.typology.target_bay_mm(spec.system) * 1.4);
    let nx = (span_x / bay).ceil().max(1.0) as usize;
    let ny = (span_y / bay).ceil().max(1.0) as usize;
    let stories = spec.stories.clamp(1, 60);

    let cols_per_floor = (nx + 1) * (ny + 1);
    let beams_per_floor = nx * (ny + 1) + ny * (nx + 1);
    let core_walls = if spec.system == StructuralSystemKind::RcShearWallCore {
        4 * stories
    } else {
        0
    };
    let floor_area_m2 = (span_x * 1e-3) * (span_y * 1e-3);
    let gfa_m2 = floor_area_m2 * stories as f64;
    let unit_cost_idr_m2 = match spec.system {
        StructuralSystemKind::RcMomentFrame => 4_800_000.0,
        StructuralSystemKind::RcShearWallCore => 5_400_000.0,
        StructuralSystemKind::SteelPortal => 4_200_000.0,
        StructuralSystemKind::MassTimberClt => 5_900_000.0,
    };
    let unit_carbon_m2 = match spec.system {
        StructuralSystemKind::MassTimberClt => 195.0,
        StructuralSystemKind::SteelPortal => 380.0,
        StructuralSystemKind::RcMomentFrame => 440.0,
        StructuralSystemKind::RcShearWallCore => 495.0,
    };
    let max_bay_m = (span_x / nx as f64).max(span_y / ny as f64) * 1e-3;
    let est_dcr = (max_bay_m / 9.5).clamp(0.32, 0.96);

    AutoFramePreview {
        bay_count_x: nx,
        bay_count_y: ny,
        estimated_columns: cols_per_floor * stories,
        estimated_beams: beams_per_floor * stories,
        estimated_slabs: stories,
        estimated_core_walls: core_walls,
        estimated_dcr: est_dcr,
        estimated_cost_idr: gfa_m2 * unit_cost_idr_m2,
        estimated_carbon_kgco2e: gfa_m2 * unit_carbon_m2,
        stair: Some(compute_adaptive_stair(spec.story_height_mm)),
    }
}

/// Generates and appends a multi-story engineered frame inside `project` from a site polygon.
pub fn commit_auto_frame_to_project(
    project: &mut BimProject,
    polygon: &[P2],
    spec: &AutoFrameSpec,
) -> AutoFramePreview {
    let preview = preview_auto_frame_from_polygon(polygon, spec);
    if polygon.len() < 3 || preview.estimated_columns == 0 {
        return preview;
    }
    let (min_x, max_x, min_y, max_y) = polygon_bbox(polygon);
    let nx = preview.bay_count_x;
    let ny = preview.bay_count_y;
    let dx = (max_x - min_x) / nx as f64;
    let dy = (max_y - min_y) / ny as f64;
    let stories = spec.stories.clamp(1, 60);
    let story_h = spec.story_height_mm.max(2600.0);

    let base_elev = project
        .levels
        .first()
        .map(|l| l.elevation_mm)
        .unwrap_or(0.0);
    let mut level_ids = Vec::with_capacity(stories + 1);
    if let Some(first) = project.levels.first() {
        level_ids.push(first.id);
    } else {
        let lid = project.next_id;
        project.next_id += 1;
        project.levels.push(BimLevel {
            id: lid,
            name: "Ground (+0.00m)".into(),
            elevation_mm: base_elev,
        });
        level_ids.push(lid);
    }
    for s in 1..=stories {
        let elev = base_elev + s as f64 * story_h;
        let lid = project.next_id;
        project.next_id += 1;
        project.levels.push(BimLevel {
            id: lid,
            name: format!("L{s} ({:+.2}m)", elev * 1e-3),
            elevation_mm: elev,
        });
        level_ids.push(lid);
    }

    for s in 0..stories {
        let l_bot = level_ids[s];
        let l_top = level_ids[s + 1];
        for ix in 0..=nx {
            let x = min_x + ix as f64 * dx;
            for iy in 0..=ny {
                let y = min_y + iy as f64 * dy;
                let cid = project.next_id;
                project.next_id += 1;
                project.columns.push(BimColumn {
                    id: cid,
                    name: format!("AF-C{s}-{ix}{iy}"),
                    base_level_id: l_bot,
                    top_level_id: l_top,
                    pos: P2(x, y),
                    width_mm: if spec.system == StructuralSystemKind::SteelPortal { 350.0 } else { 450.0 },
                    depth_mm: if spec.system == StructuralSystemKind::SteelPortal { 350.0 } else { 450.0 },
                    rotation_deg: 0.0,
                    is_round: false,
                    is_wf_profile: spec.system == StructuralSystemKind::SteelPortal,
                    profile_name: if spec.system == StructuralSystemKind::SteelPortal {
                        "WF350x350".into()
                    } else {
                        "K450x450".into()
                    },
                });
                if ix < nx {
                    let bid = project.next_id;
                    project.next_id += 1;
                    project.runs.push(BimRun {
                        id: bid,
                        name: format!("AF-BX{s}-{ix}{iy}"),
                        category: RunCategory::StructuralBeam,
                        level_id: l_top,
                        start: P2(x, y),
                        end: P2(x + dx, y),
                        start_offset_mm: 0.0,
                        end_offset_mm: 0.0,
                        justify: RunJustify::Top,
                        profile_name: "B300x550".into(),
                        width_mm: 300.0,
                        depth_mm: 550.0,
                        is_round: false,
                        is_wf_profile: spec.system == StructuralSystemKind::SteelPortal,
                        system_name: "AutoFrame".into(),
                        alignment: None,
                    });
                }
                if iy < ny {
                    let bid = project.next_id;
                    project.next_id += 1;
                    project.runs.push(BimRun {
                        id: bid,
                        name: format!("AF-BY{s}-{ix}{iy}"),
                        category: RunCategory::StructuralBeam,
                        level_id: l_top,
                        start: P2(x, y),
                        end: P2(x, y + dy),
                        start_offset_mm: 0.0,
                        end_offset_mm: 0.0,
                        justify: RunJustify::Top,
                        profile_name: "B300x550".into(),
                        width_mm: 300.0,
                        depth_mm: 550.0,
                        is_round: false,
                        is_wf_profile: spec.system == StructuralSystemKind::SteelPortal,
                        system_name: "AutoFrame".into(),
                        alignment: None,
                    });
                }
            }
        }
        let sid = project.next_id;
        project.next_id += 1;
        project.slabs.push(BimSlab {
            id: sid,
            name: format!("AF-S{s}"),
            level_id: l_top,
            boundary: polygon.to_vec(),
            openings: Vec::new(),
            thickness_mm: 160.0,
            is_roof: s + 1 == stories,
            roof_slope_deg: 0.0,
            boundary_curves: Vec::new(),
        });

        if spec.system == StructuralSystemKind::RcShearWallCore {
            let cx = 0.5 * (min_x + max_x);
            let cy = 0.5 * (min_y + max_y);
            let hw = 1800.0;
            let corners = [
                (P2(cx - hw, cy - hw), P2(cx + hw, cy - hw)),
                (P2(cx + hw, cy - hw), P2(cx + hw, cy + hw)),
                (P2(cx + hw, cy + hw), P2(cx - hw, cy + hw)),
                (P2(cx - hw, cy + hw), P2(cx - hw, cy - hw)),
            ];
            for (k, (a, b)) in corners.into_iter().enumerate() {
                let wid = project.next_id;
                project.next_id += 1;
                project.walls.push(BimWall {
                    id: wid,
                    name: format!("CORE-{s}-{k}"),
                    base_level_id: l_bot,
                    top_level_id: Some(l_top),
                    unconnected_height_mm: story_h,
                    start: a,
                    end: b,
                    thickness_mm: 250.0,
                    is_structural: true,
                    layers: BimWall::default_compound_layers(250.0),
                    openings: Vec::new(),
                    alignment: None,
                });
            }
        }
    }
    preview
}

/// Smooth spring-damped orbit/pan/zoom camera state (`damping_enabled = false` for instant CAD feel).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SpringCameraState {
    pub damping_enabled: bool,
    pub stiffness: f32,
    pub current_yaw_deg: f32,
    pub target_yaw_deg: f32,
    pub current_pitch_deg: f32,
    pub target_pitch_deg: f32,
    pub current_zoom: f32,
    pub target_zoom: f32,
}

impl Default for SpringCameraState {
    fn default() -> Self {
        Self {
            damping_enabled: true,
            stiffness: 12.0,
            current_yaw_deg: 0.0,
            target_yaw_deg: 0.0,
            current_pitch_deg: 32.0,
            target_pitch_deg: 32.0,
            current_zoom: 16.0,
            target_zoom: 16.0,
        }
    }
}

impl SpringCameraState {
    /// Advances the spring-damped camera by frame delta `dt_s` (returns `true` if still settling).
    pub fn step(&mut self, dt_s: f32) -> bool {
        if !self.damping_enabled {
            self.current_yaw_deg = self.target_yaw_deg;
            self.current_pitch_deg = self.target_pitch_deg;
            self.current_zoom = self.target_zoom;
            return false;
        }
        let alpha = (1.0 - (-self.stiffness.max(1.0) * dt_s.clamp(0.001, 0.1)).exp()).clamp(0.0, 1.0);
        self.current_yaw_deg += (self.target_yaw_deg - self.current_yaw_deg) * alpha;
        self.current_pitch_deg += (self.target_pitch_deg - self.current_pitch_deg) * alpha;
        self.current_zoom += (self.target_zoom - self.current_zoom) * alpha;
        let rem = (self.target_yaw_deg - self.current_yaw_deg).abs()
            + (self.target_pitch_deg - self.current_pitch_deg).abs()
            + (self.target_zoom - self.current_zoom).abs();
        rem > 0.01
    }
}

/// First-person eye-level walkthrough controller (`WASD` + mouse look inside your BIM model).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct WalkthroughState {
    pub active: bool,
    pub eye_pos_mm: [f64; 3],
    pub eye_height_mm: f64,
    pub yaw_deg: f64,
    pub pitch_deg: f64,
    pub walk_speed_mps: f64,
}

impl Default for WalkthroughState {
    fn default() -> Self {
        Self {
            active: false,
            eye_pos_mm: [0.0, -4000.0, 1650.0],
            eye_height_mm: 1650.0,
            yaw_deg: 0.0,
            pitch_deg: 0.0,
            walk_speed_mps: 3.5,
        }
    }
}

impl WalkthroughState {
    /// Applies normalized horizontal input `(forward, strafe)` over delta time `dt_s`.
    pub fn step_move(&mut self, forward: f64, strafe: f64, dt_s: f64) {
        if !self.active {
            return;
        }
        let rad = self.yaw_deg.to_radians();
        let fwd = [rad.sin(), rad.cos()];
        let right = [rad.cos(), -rad.sin()];
        let dist_mm = self.walk_speed_mps * 1000.0 * dt_s.clamp(0.0, 0.2);
        self.eye_pos_mm[0] += (fwd[0] * forward + right[0] * strafe) * dist_mm;
        self.eye_pos_mm[1] += (fwd[1] * forward + right[1] * strafe) * dist_mm;
    }

    pub fn look_delta(&mut self, yaw_delta_deg: f64, pitch_delta_deg: f64) {
        self.yaw_deg = (self.yaw_deg + yaw_delta_deg) % 360.0;
        self.pitch_deg = (self.pitch_deg + pitch_delta_deg).clamp(-75.0, 75.0);
    }

    pub fn snap_to_floor_elevation(&mut self, floor_elev_mm: f64) {
        self.eye_pos_mm[2] = floor_elev_mm + self.eye_height_mm;
    }
}

fn polygon_bbox(polygon: &[P2]) -> (f64, f64, f64, f64) {
    let mut min_x = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for p in polygon {
        min_x = min_x.min(p.0);
        max_x = max_x.max(p.0);
        min_y = min_y.min(p.1);
        max_y = max_y.max(p.1);
    }
    (min_x, max_x, min_y, max_y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dirty_tracker_info_view_and_adaptive_stairs() {
        let mut tracker = DirtyRegionTracker::default();
        tracker.mark_element(BimElementKind::Column, 10, 1);
        tracker.mark_element(BimElementKind::Run, 11, 2);
        assert!(tracker.is_dirty());
        assert_eq!(tracker.drain_dirty_count(), 2);
        assert!(!tracker.is_dirty());

        let stair_low = compute_adaptive_stair(3000.0);
        let stair_tall = compute_adaptive_stair(4500.0);
        assert!(stair_tall.risers > stair_low.risers);
        assert!(stair_low.riser_height_mm >= 150.0 && stair_low.riser_height_mm <= 200.0);
    }

    #[test]
    fn auto_frame_generator_and_live_info_view_pipeline() {
        let mut project = BimProject::empty();
        let poly = vec![
            P2(0.0, 0.0),
            P2(14000.0, 0.0),
            P2(14000.0, 12000.0),
            P2(0.0, 12000.0),
        ];
        let spec = AutoFrameSpec {
            typology: BuildingTypology::Office,
            system: StructuralSystemKind::RcShearWallCore,
            stories: 3,
            story_height_mm: 3800.0,
            target_bay_mm: 7000.0,
        };
        let prev = preview_auto_frame_from_polygon(&poly, &spec);
        assert_eq!(prev.bay_count_x, 2);
        assert_eq!(prev.bay_count_y, 2);
        assert_eq!(prev.estimated_core_walls, 12);
        assert!(prev.stair.is_some());

        commit_auto_frame_to_project(&mut project, &poly, &spec);
        assert_eq!(project.columns.len(), prev.estimated_columns);
        assert_eq!(project.runs.len(), prev.estimated_beams);
        assert_eq!(project.walls.len(), prev.estimated_core_walls);

        let report = evaluate_live_info_view(
            &project,
            FluidInfoViewMode::DcrHeatmap,
            0.0,
            0.0,
        );
        assert!(!report.member_scores.is_empty());
        assert!(report.total_cost_idr > 0.0);
        assert!(report.summary_badge.contains("DCR Heatmap"));
    }

    #[test]
    fn spring_camera_settles_and_walkthrough_moves_eye_position() {
        let mut cam = SpringCameraState::default();
        cam.target_yaw_deg = 45.0;
        let mut moving = true;
        for _ in 0..80 {
            moving = cam.step(0.02);
        }
        assert!(!moving || (cam.current_yaw_deg - 45.0).abs() < 0.2);

        let mut walk = WalkthroughState::default();
        walk.active = true;
        walk.snap_to_floor_elevation(3500.0);
        assert_eq!(walk.eye_pos_mm[2], 5150.0);
        let y0 = walk.eye_pos_mm[1];
        walk.step_move(1.0, 0.0, 0.2);
        assert!(walk.eye_pos_mm[1] > y0);
    }

    #[test]
    fn physics_reconcile_scheduler_debounces_edits_until_settle() {
        let mut sched = PhysicsReconcileScheduler::default();
        assert!(!sched.is_pending());
        assert!(!sched.tick(0.5));

        sched.mark_edited();
        assert!(sched.is_pending());
        assert_eq!(sched.last_status, "Fast Local Est.");
        assert!(!sched.tick(0.10));
        sched.mark_edited();
        assert!(!sched.tick(0.15));
        assert_eq!(sched.total_reconciles, 0);

        assert!(sched.tick(0.12));
        assert!(!sched.is_pending());
        assert_eq!(sched.total_reconciles, 1);
        assert_eq!(sched.last_status, "Exact CSR PCG");
        assert!(!sched.tick(1.0));
    }
}
