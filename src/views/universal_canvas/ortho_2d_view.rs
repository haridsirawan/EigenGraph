//! ortho_2d_view.rs — Dedicated Pure-Vector Orthographic 2D Plan, Elevation & Section Views
//! Decoupled from the 3D Real Earth WebGPU viewport so all 38 Revit+AutoCAD drafting tools
//! operate cleanly in exact millimeters on true structural levels & cut planes (`Update 6/10 -> v1.0.5`).

use super::*;
use crate::core::gis::SiteParcelBoundary;
use crate::core::{BimElementKind, BimProject};
use crate::models::{NavigationPillar, StructuralMember};
use crate::theme::MacTheme;
use egui::{Align2, Color32, CornerRadius, Pos2, Rect, Stroke, StrokeKind, Ui, Vec2};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Active orthographic 2D architectural/structural documentation sheet view mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Ortho2DViewMode {
    #[default]
    Earth3D,
    FloorPlan,
    ElevationSouth,
    ElevationNorth,
    ElevationEast,
    ElevationWest,
    SectionX,
    SectionY,
}

impl Ortho2DViewMode {
    /// All 7 dedicated 2D sheet modes in canonical switcher order.
    pub const ALL_2D: [Self; 7] = [
        Self::FloorPlan,
        Self::ElevationSouth,
        Self::ElevationNorth,
        Self::ElevationEast,
        Self::ElevationWest,
        Self::SectionX,
        Self::SectionY,
    ];

    pub fn is_active(self) -> bool {
        self != Self::Earth3D
    }

    pub fn is_plan(self) -> bool {
        self == Self::FloorPlan
    }

    pub fn is_elevation(self) -> bool {
        matches!(
            self,
            Self::ElevationSouth
                | Self::ElevationNorth
                | Self::ElevationEast
                | Self::ElevationWest
        )
    }

    pub fn is_section(self) -> bool {
        matches!(self, Self::SectionX | Self::SectionY)
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::Earth3D => "Earth 3D",
            Self::FloorPlan => "Plan 2D",
            Self::ElevationSouth => "Elev S",
            Self::ElevationNorth => "Elev N",
            Self::ElevationEast => "Elev E",
            Self::ElevationWest => "Elev W",
            Self::SectionX => "Sec X",
            Self::SectionY => "Sec Y",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Earth3D => "3D Real Earth",
            Self::FloorPlan => "2D FLOOR PLAN",
            Self::ElevationSouth => "SOUTH ELEVATION",
            Self::ElevationNorth => "NORTH ELEVATION",
            Self::ElevationEast => "EAST ELEVATION",
            Self::ElevationWest => "WEST ELEVATION",
            Self::SectionX => "SECTION X-X",
            Self::SectionY => "SECTION Y-Y",
        }
    }

    pub fn scope_prefix(self) -> &'static str {
        match self {
            Self::Earth3D | Self::FloorPlan => "",
            Self::ElevationSouth => "elev:s",
            Self::ElevationNorth => "elev:n",
            Self::ElevationEast => "elev:e",
            Self::ElevationWest => "elev:w",
            Self::SectionX => "sec:x",
            Self::SectionY => "sec:y",
        }
    }
}

/// Projected BIM element rectangle on an elevation or section sheet `(h_mm, z_mm)`.
#[derive(Debug, Clone, PartialEq)]
pub struct OrthoProjectedRect {
    pub kind: BimElementKind,
    pub id: usize,
    pub label: String,
    pub min_h_mm: f64,
    pub max_h_mm: f64,
    pub min_z_mm: f64,
    pub max_z_mm: f64,
    pub is_cut: bool,
    pub depth_order: f64,
}

/// Horizontal structural level datum line projected on elevations and sections.
#[derive(Debug, Clone, PartialEq)]
pub struct OrthoProjectedDatumLine {
    pub name: String,
    pub elevation_mm: f64,
}

/// Vertical structural grid axis line projected on elevations and sections.
#[derive(Debug, Clone, PartialEq)]
pub struct OrthoProjectedGridAxis {
    pub label: String,
    pub coord_mm: f64,
}

/// Pure-Rust orthographic elevation or section cut projection result.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct OrthoSectionProjection {
    pub mode: Ortho2DViewMode,
    pub ground_z_mm: f64,
    pub level_datums: Vec<OrthoProjectedDatumLine>,
    pub grid_axes: Vec<OrthoProjectedGridAxis>,
    pub rects: Vec<OrthoProjectedRect>,
}

/// Resolves the active orthographic alignment frame `(origin_mm, azimuth_rad)`.
/// When `align_to_parcel` is enabled, prefers the site parcel's principal OBB edge azimuth
/// (`compute_parcel_principal_azimuth_deg`), falling back to the longest structural grid angle.
pub fn resolve_ortho_alignment_frame(
    align_to_parcel: bool,
    bim: &BimProject,
    parcel: Option<&SiteParcelBoundary>,
) -> ([f64; 2], f64) {
    if !align_to_parcel {
        return ([0.0, 0.0], 0.0);
    }
    if let Some(p) = parcel {
        if p.local_enu_m.len() >= 3 {
            let az_deg = crate::core::gis::compute_parcel_principal_azimuth_deg(&p.local_enu_m);
            let n = p.local_enu_m.len() as f64;
            let cx = p.local_enu_m.iter().map(|pt| pt[0]).sum::<f64>() / n * 1000.0;
            let cy = p.local_enu_m.iter().map(|pt| pt[1]).sum::<f64>() / n * 1000.0;
            return ([cx, cy], az_deg.to_radians());
        }
    }
    if let Some(g) = bim.grids.iter().max_by(|a, b| {
        let la = (a.end.0 - a.start.0).hypot(a.end.1 - a.start.1);
        let lb = (b.end.0 - b.start.0).hypot(b.end.1 - b.start.1);
        la.total_cmp(&lb)
    }) {
        let dx = g.end.0 - g.start.0;
        let dy = g.end.1 - g.start.1;
        if dx.hypot(dy) > 1.0 {
            let mut norm = dy.atan2(dx).to_degrees().rem_euclid(90.0);
            if norm > 45.0 {
                norm -= 90.0;
            }
            let az_deg = if norm.abs() < 0.25 { 0.0 } else { norm };
            let origin = bim
                .plan_extents_mm()
                .map(|(lo, hi)| [0.5 * (lo[0] + hi[0]), 0.5 * (lo[1] + hi[1])])
                .unwrap_or([0.0, 0.0]);
            return (origin, az_deg.to_radians());
        }
    }
    ([0.0, 0.0], 0.0)
}

/// Rotates world XY millimeters into parcel/grid-aligned sheet coordinates `(u_mm, v_mm)`.
#[inline]
pub fn world_xy_to_sheet_uv(pt_mm: [f64; 2], origin_mm: [f64; 2], az_rad: f64) -> [f64; 2] {
    if az_rad.abs() < 1e-6 {
        return pt_mm;
    }
    let c = az_rad.cos();
    let s = az_rad.sin();
    let dx = pt_mm[0] - origin_mm[0];
    let dy = pt_mm[1] - origin_mm[1];
    [dx * c + dy * s, -dx * s + dy * c]
}

/// Exact inverse transform from parcel/grid-aligned sheet coordinates `(u_mm, v_mm)` to world XY millimeters.
#[inline]
pub fn sheet_uv_to_world_xy(uv_mm: [f64; 2], origin_mm: [f64; 2], az_rad: f64) -> [f64; 2] {
    if az_rad.abs() < 1e-6 {
        return uv_mm;
    }
    let c = az_rad.cos();
    let s = az_rad.sin();
    [
        origin_mm[0] + uv_mm[0] * c - uv_mm[1] * s,
        origin_mm[1] + uv_mm[0] * s + uv_mm[1] * c,
    ]
}

/// Projects 3D BIM structural geometry onto an orthographic Elevation or Section sheet
/// in world XY coordinates (backward-compatible 5-argument wrapper).
pub fn project_bim_elevation_or_section(
    bim: &BimProject,
    mode: Ortho2DViewMode,
    cut_offset_mm: f64,
    section_depth_mm: f64,
    parcel: Option<&SiteParcelBoundary>,
) -> OrthoSectionProjection {
    project_bim_elevation_or_section_aligned(
        bim,
        mode,
        cut_offset_mm,
        section_depth_mm,
        parcel,
        false,
    )
}

/// Projects 3D BIM structural geometry onto an orthographic Elevation or Section sheet,
/// optionally rotating into the parcel/grid principal `U-V` frame so skewed lots keep orthogonal
/// grid axes, elevation bubbles, and bay dimensions intact.
pub fn project_bim_elevation_or_section_aligned(
    bim: &BimProject,
    mode: Ortho2DViewMode,
    cut_offset_mm: f64,
    section_depth_mm: f64,
    parcel: Option<&SiteParcelBoundary>,
    align_to_parcel: bool,
) -> OrthoSectionProjection {
    let mut out = OrthoSectionProjection {
        mode,
        ground_z_mm: 0.0,
        ..Default::default()
    };
    if !mode.is_elevation() && !mode.is_section() {
        return out;
    }

    let (origin_mm, az_rad) = resolve_ortho_alignment_frame(align_to_parcel, bim, parcel);
    let map_xy = |x: f64, y: f64| -> (f64, f64) {
        let [u, v] = world_xy_to_sheet_uv([x, y], origin_mm, az_rad);
        match mode {
            Ortho2DViewMode::ElevationSouth => (u, v),
            Ortho2DViewMode::ElevationNorth => (-u, -v),
            Ortho2DViewMode::ElevationEast => (v, -u),
            Ortho2DViewMode::ElevationWest => (-v, u),
            Ortho2DViewMode::SectionX => (u, v - cut_offset_mm),
            Ortho2DViewMode::SectionY => (v, u - cut_offset_mm),
            _ => (u, v),
        }
    };

    let depth_limit = section_depth_mm.max(1000.0);
    let check_cut = |depth_min: f64, depth_max: f64| -> Option<(bool, f64)> {
        let depth_mid = 0.5 * (depth_min + depth_max);
        if mode.is_section() {
            if depth_max < -60.0 || depth_min > depth_limit {
                return None;
            }
            let spans_plane = depth_min <= 60.0 && depth_max >= -60.0;
            Some((spans_plane, depth_mid))
        } else {
            Some((false, depth_mid))
        }
    };

    // 1. Level datum lines
    let mut sorted_levels = bim.levels.clone();
    sorted_levels.sort_by(|a, b| a.elevation_mm.total_cmp(&b.elevation_mm));
    for lvl in &sorted_levels {
        out.level_datums.push(OrthoProjectedDatumLine {
            name: lvl.name.clone(),
            elevation_mm: lvl.elevation_mm,
        });
    }

    // 2. Vertical structural grid axes perpendicular to the sheet view direction
    for g in &bim.grids {
        let [u0, v0] = world_xy_to_sheet_uv([g.start.0, g.start.1], origin_mm, az_rad);
        let [u1, v1] = world_xy_to_sheet_uv([g.end.0, g.end.1], origin_mm, az_rad);
        let (h0, _) = map_xy(g.start.0, g.start.1);
        let (h1, _) = map_xy(g.end.0, g.end.1);
        let dh = (h1 - h0).abs();
        let total = (u1 - u0).hypot(v1 - v0).max(1.0);
        if dh / total < 0.25 {
            out.grid_axes.push(OrthoProjectedGridAxis {
                label: g.label.clone(),
                coord_mm: 0.5 * (h0 + h1),
            });
        }
    }
    out.grid_axes.sort_by(|a, b| a.coord_mm.total_cmp(&b.coord_mm));

    // 3. Isolated footings
    for ft in &bim.footings {
        let z_top = bim.level_elevation(ft.level_id);
        let z_bot = z_top - ft.thickness_mm.max(200.0);
        let hw = ft.width_mm * 0.5;
        let hl = ft.length_mm * 0.5;
        let corners = [
            map_xy(ft.pos.0 - hw, ft.pos.1 - hl),
            map_xy(ft.pos.0 + hw, ft.pos.1 - hl),
            map_xy(ft.pos.0 + hw, ft.pos.1 + hl),
            map_xy(ft.pos.0 - hw, ft.pos.1 + hl),
        ];
        let min_h = corners.iter().map(|c| c.0).fold(f64::INFINITY, f64::min);
        let max_h = corners.iter().map(|c| c.0).fold(f64::NEG_INFINITY, f64::max);
        let min_d = corners.iter().map(|c| c.1).fold(f64::INFINITY, f64::min);
        let max_d = corners.iter().map(|c| c.1).fold(f64::NEG_INFINITY, f64::max);
        if let Some((is_cut, depth_order)) = check_cut(min_d, max_d) {
            out.rects.push(OrthoProjectedRect {
                kind: BimElementKind::Footing,
                id: ft.id,
                label: ft.name.clone(),
                min_h_mm: min_h,
                max_h_mm: max_h,
                min_z_mm: z_bot,
                max_z_mm: z_top,
                is_cut,
                depth_order,
            });
        }
    }

    // 4. Structural walls
    for w in &bim.walls {
        let z0 = bim.level_elevation(w.base_level_id);
        let z1 = w
            .top_level_id
            .map(|id| bim.level_elevation(id))
            .unwrap_or(z0 + w.unconnected_height_mm.max(2000.0));
        let (min_z, max_z) = (z0.min(z1), z0.max(z1));
        let dx = w.end.0 - w.start.0;
        let dy = w.end.1 - w.start.1;
        let len = dx.hypot(dy).max(1.0);
        let nx = -dy / len * w.thickness_mm * 0.5;
        let ny = dx / len * w.thickness_mm * 0.5;
        let corners = [
            map_xy(w.start.0 + nx, w.start.1 + ny),
            map_xy(w.start.0 - nx, w.start.1 - ny),
            map_xy(w.end.0 + nx, w.end.1 + ny),
            map_xy(w.end.0 - nx, w.end.1 - ny),
        ];
        let min_h = corners.iter().map(|c| c.0).fold(f64::INFINITY, f64::min);
        let max_h = corners.iter().map(|c| c.0).fold(f64::NEG_INFINITY, f64::max);
        let min_d = corners.iter().map(|c| c.1).fold(f64::INFINITY, f64::min);
        let max_d = corners.iter().map(|c| c.1).fold(f64::NEG_INFINITY, f64::max);
        if let Some((is_cut, depth_order)) = check_cut(min_d, max_d) {
            out.rects.push(OrthoProjectedRect {
                kind: BimElementKind::Wall,
                id: w.id,
                label: w.name.clone(),
                min_h_mm: min_h,
                max_h_mm: max_h,
                min_z_mm: min_z,
                max_z_mm: max_z,
                is_cut,
                depth_order,
            });
        }
    }

    // 5. Structural slabs / roof plates
    for sl in &bim.slabs {
        if sl.boundary.is_empty() {
            continue;
        }
        let z_top = bim.level_elevation(sl.level_id);
        let z_bot = z_top - sl.thickness_mm.max(100.0);
        let mut min_h = f64::INFINITY;
        let mut max_h = f64::NEG_INFINITY;
        let mut min_d = f64::INFINITY;
        let mut max_d = f64::NEG_INFINITY;
        for pt in &sl.boundary {
            let (h, d) = map_xy(pt.0, pt.1);
            min_h = min_h.min(h);
            max_h = max_h.max(h);
            min_d = min_d.min(d);
            max_d = max_d.max(d);
        }
        if let Some((is_cut, depth_order)) = check_cut(min_d, max_d) {
            out.rects.push(OrthoProjectedRect {
                kind: BimElementKind::Slab,
                id: sl.id,
                label: sl.name.clone(),
                min_h_mm: min_h,
                max_h_mm: max_h,
                min_z_mm: z_bot,
                max_z_mm: z_top,
                is_cut,
                depth_order,
            });
        }
    }

    // 6. Structural beams / runs
    for r in &bim.runs {
        let z_lvl = bim.level_elevation(r.level_id);
        let z_top = z_lvl + r.start_offset_mm.max(r.end_offset_mm);
        let z_bot = z_top - r.depth_mm.max(150.0);
        let dx = r.end.0 - r.start.0;
        let dy = r.end.1 - r.start.1;
        let len = dx.hypot(dy).max(1.0);
        let hw = r.width_mm.max(120.0) * 0.5;
        let nx = -dy / len * hw;
        let ny = dx / len * hw;
        let corners = [
            map_xy(r.start.0 + nx, r.start.1 + ny),
            map_xy(r.start.0 - nx, r.start.1 - ny),
            map_xy(r.end.0 + nx, r.end.1 + ny),
            map_xy(r.end.0 - nx, r.end.1 - ny),
        ];
        let min_h = corners.iter().map(|c| c.0).fold(f64::INFINITY, f64::min);
        let max_h = corners.iter().map(|c| c.0).fold(f64::NEG_INFINITY, f64::max);
        let min_d = corners.iter().map(|c| c.1).fold(f64::INFINITY, f64::min);
        let max_d = corners.iter().map(|c| c.1).fold(f64::NEG_INFINITY, f64::max);
        if let Some((is_cut, depth_order)) = check_cut(min_d, max_d) {
            out.rects.push(OrthoProjectedRect {
                kind: BimElementKind::Run,
                id: r.id,
                label: r.name.clone(),
                min_h_mm: min_h,
                max_h_mm: max_h,
                min_z_mm: z_bot,
                max_z_mm: z_top,
                is_cut,
                depth_order,
            });
        }
    }

    // 7. Structural columns
    for col in &bim.columns {
        let z0 = bim.level_elevation(col.base_level_id);
        let z1 = bim.level_elevation(col.top_level_id);
        let (min_z, max_z) = (z0.min(z1), z0.max(z1));
        let ring = col.footprint_ring();
        let mut min_h = f64::INFINITY;
        let mut max_h = f64::NEG_INFINITY;
        let mut min_d = f64::INFINITY;
        let mut max_d = f64::NEG_INFINITY;
        for pt in ring {
            let (h, d) = map_xy(pt.0, pt.1);
            min_h = min_h.min(h);
            max_h = max_h.max(h);
            min_d = min_d.min(d);
            max_d = max_d.max(d);
        }
        if let Some((is_cut, depth_order)) = check_cut(min_d, max_d) {
            out.rects.push(OrthoProjectedRect {
                kind: BimElementKind::Column,
                id: col.id,
                label: col.name.clone(),
                min_h_mm: min_h,
                max_h_mm: max_h,
                min_z_mm: min_z,
                max_z_mm: max_z,
                is_cut,
                depth_order,
            });
        }
    }

    // Painter's order: draw far background elements first, cut plane elements boldly on top.
    out.rects.sort_by(|a, b| {
        a.is_cut
            .cmp(&b.is_cut)
            .then_with(|| b.depth_order.total_cmp(&a.depth_order))
    });
    out
}

fn default_true_ortho() -> bool {
    true
}

fn default_section_depth_mm() -> f64 {
    6000.0
}

fn default_px_per_mm() -> f64 {
    0.032
}

fn default_section_line_axis() -> Ortho2DViewMode {
    Ortho2DViewMode::SectionX
}

/// Persistent state for dedicated orthographic 2D Floor Plan, Elevation & Section sheets.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ortho2DViewState {
    pub mode: Ortho2DViewMode,
    pub active_level_idx: usize,
    #[serde(default = "default_true_ortho")]
    pub show_underlay_below: bool,
    #[serde(default)]
    pub show_dcr_colors: bool,
    #[serde(default = "default_true_ortho")]
    pub show_member_tags: bool,
    #[serde(default = "default_true_ortho")]
    pub show_auto_dimensions: bool,
    #[serde(default)]
    pub align_to_parcel: bool,
    #[serde(default = "default_section_line_axis")]
    pub section_line_axis: Ortho2DViewMode,
    #[serde(default = "default_true_ortho")]
    pub show_section_line_in_plan: bool,
    #[serde(skip)]
    pub dragging_section_line: bool,
    #[serde(default)]
    pub section_cut_offset_mm: f64,
    #[serde(default = "default_section_depth_mm")]
    pub section_depth_mm: f64,
    #[serde(default)]
    pub pan_mm: [f64; 2],
    #[serde(default = "default_px_per_mm")]
    pub px_per_mm: f64,
    #[serde(default)]
    pub entity_view_scopes: BTreeMap<usize, String>,
}

impl Default for Ortho2DViewState {
    fn default() -> Self {
        Self {
            mode: Ortho2DViewMode::Earth3D,
            active_level_idx: 0,
            show_underlay_below: true,
            show_dcr_colors: false,
            show_member_tags: true,
            show_auto_dimensions: true,
            align_to_parcel: false,
            section_line_axis: Ortho2DViewMode::SectionX,
            show_section_line_in_plan: true,
            dragging_section_line: false,
            section_cut_offset_mm: 0.0,
            section_depth_mm: default_section_depth_mm(),
            pan_mm: [0.0, 0.0],
            px_per_mm: default_px_per_mm(),
            entity_view_scopes: BTreeMap::new(),
        }
    }
}

impl Ortho2DViewState {
    pub fn is_active(&self) -> bool {
        self.mode.is_active()
    }

    /// Canonical scope key for entity filtering (`""` for Earth3D / Plan L0).
    pub fn active_view_key(&self) -> String {
        match self.mode {
            Ortho2DViewMode::Earth3D => String::new(),
            Ortho2DViewMode::FloorPlan => {
                if self.active_level_idx == 0 {
                    String::new()
                } else {
                    format!("plan:{}", self.active_level_idx)
                }
            }
            other => other.scope_prefix().to_string(),
        }
    }

    /// Tags a newly authored 2D CAD entity with the active sheet scope key so annotations on
    /// Elevations, Sections, and upper floor plans never clutter 3D Real Earth or other sheets.
    pub fn tag_entity_to_active_view(&mut self, entity_id: usize) {
        let key = self.active_view_key();
        if !key.is_empty() {
            self.entity_view_scopes.insert(entity_id, key);
        }
    }

    /// Returns whether CAD entity `entity_id` belongs to the active sheet (or 3D Real Earth).
    pub fn is_entity_visible_in_current_view(&self, entity_id: usize) -> bool {
        let scope = self
            .entity_view_scopes
            .get(&entity_id)
            .map(String::as_str)
            .unwrap_or("");
        if self.mode == Ortho2DViewMode::Earth3D {
            scope.is_empty()
        } else {
            scope == self.active_view_key().as_str()
        }
    }

    /// Converts orthographic sheet coordinates `(x_mm, y_mm)` (`+Y` up) to screen pixels.
    pub fn world_to_screen(&self, rect: Rect, pt_mm: [f64; 2]) -> Pos2 {
        let c = rect.center();
        let s = self.px_per_mm.max(1e-4);
        Pos2::new(
            c.x + ((pt_mm[0] - self.pan_mm[0]) * s) as f32,
            c.y - ((pt_mm[1] - self.pan_mm[1]) * s) as f32,
        )
    }

    /// Converts screen pixels back to exact orthographic sheet millimeters `(x_mm, y_mm)`.
    pub fn screen_to_world(&self, rect: Rect, screen: Pos2) -> [f64; 2] {
        let c = rect.center();
        let s = self.px_per_mm.max(1e-4);
        [
            self.pan_mm[0] + (screen.x - c.x) as f64 / s,
            self.pan_mm[1] - (screen.y - c.y) as f64 / s,
        ]
    }

    pub fn pan_by_pixels(&mut self, dx: f32, dy: f32) {
        let s = self.px_per_mm.max(1e-4);
        self.pan_mm[0] -= dx as f64 / s;
        self.pan_mm[1] += dy as f64 / s;
    }

    pub fn zoom_at_screen(&mut self, factor: f64, focus: Option<Pos2>, rect: Rect) {
        let old_world = focus.map(|p| self.screen_to_world(rect, p));
        let next = (self.px_per_mm * factor.clamp(0.25, 4.0)).clamp(0.002, 0.8);
        self.px_per_mm = next;
        if let (Some(p), Some(ow)) = (focus, old_world) {
            let nw = self.screen_to_world(rect, p);
            self.pan_mm[0] += ow[0] - nw[0];
            self.pan_mm[1] += ow[1] - nw[1];
        }
    }

    /// Fits the orthographic camera smoothly around `bim` (and optional `parcel`) extents.
    pub fn fit_to_bim(
        &mut self,
        bim: &BimProject,
        parcel: Option<&SiteParcelBoundary>,
        rect: Rect,
    ) {
        let (mut min_x, mut min_y, mut max_x, mut max_y) =
            (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);

        if self.mode.is_elevation() || self.mode.is_section() {
            let proj = project_bim_elevation_or_section_aligned(
                bim,
                self.mode,
                self.section_cut_offset_mm,
                self.section_depth_mm,
                parcel,
                self.align_to_parcel,
            );
            for r in &proj.rects {
                min_x = min_x.min(r.min_h_mm);
                max_x = max_x.max(r.max_h_mm);
                min_y = min_y.min(r.min_z_mm);
                max_y = max_y.max(r.max_z_mm);
            }
            for d in &proj.level_datums {
                min_y = min_y.min(d.elevation_mm);
                max_y = max_y.max(d.elevation_mm);
            }
            for g in &proj.grid_axes {
                min_x = min_x.min(g.coord_mm);
                max_x = max_x.max(g.coord_mm);
            }
        } else {
            let (origin_mm, az_rad) =
                resolve_ortho_alignment_frame(self.align_to_parcel, bim, parcel);
            if let Some((lo, hi)) = bim.plan_extents_mm() {
                for corner in [
                    [lo[0], lo[1]],
                    [hi[0], lo[1]],
                    [hi[0], hi[1]],
                    [lo[0], hi[1]],
                ] {
                    let uv = world_xy_to_sheet_uv(corner, origin_mm, az_rad);
                    min_x = min_x.min(uv[0]);
                    max_x = max_x.max(uv[0]);
                    min_y = min_y.min(uv[1]);
                    max_y = max_y.max(uv[1]);
                }
            }
            if let Some(p) = parcel {
                for &[ex, ey] in &p.local_enu_m {
                    let uv = world_xy_to_sheet_uv([ex * 1000.0, ey * 1000.0], origin_mm, az_rad);
                    min_x = min_x.min(uv[0]);
                    max_x = max_x.max(uv[0]);
                    min_y = min_y.min(uv[1]);
                    max_y = max_y.max(uv[1]);
                }
            }
        }

        if !min_x.is_finite() || !min_y.is_finite() || !max_x.is_finite() || !max_y.is_finite() {
            self.pan_mm = [0.0, if self.mode.is_plan() { 0.0 } else { 4000.0 }];
            self.px_per_mm = 0.028;
            return;
        }

        let span_x = (max_x - min_x).max(6000.0);
        let span_y = (max_y - min_y).max(6000.0);
        self.pan_mm = [0.5 * (min_x + max_x), 0.5 * (min_y + max_y)];
        let usable_w = (rect.width() as f64 * 0.72).max(160.0);
        let usable_h = (rect.height() as f64 * 0.68).max(140.0);
        self.px_per_mm = (usable_w / span_x).min(usable_h / span_y).clamp(0.004, 0.25);
    }

    /// Resolves `(level_id, name, elevation_mm)` for the active level index (clamped).
    pub fn resolved_active_level(&self, bim: &BimProject) -> (usize, String, f64) {
        let mut sorted = bim.levels.clone();
        sorted.sort_by(|a, b| a.elevation_mm.total_cmp(&b.elevation_mm));
        if sorted.is_empty() {
            return (1, "Level 0".to_string(), 0.0);
        }
        let idx = self.active_level_idx.min(sorted.len() - 1);
        let lvl = &sorted[idx];
        (lvl.id, lvl.name.clone(), lvl.elevation_mm)
    }
}

fn point_to_seg_dist_2d(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let len2 = dx * dx + dy * dy;
    if len2 < 1e-6 {
        return (p[0] - a[0]).hypot(p[1] - a[1]);
    }
    let t = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / len2).clamp(0.0, 1.0);
    let qx = a[0] + t * dx;
    let qy = a[1] + t * dy;
    (p[0] - qx).hypot(p[1] - qy)
}

fn point_in_poly_2d(p: [f64; 2], poly: &[crate::core::P2]) -> bool {
    if poly.len() < 3 {
        return false;
    }
    let mut inside = false;
    let mut j = poly.len() - 1;
    for i in 0..poly.len() {
        let (xi, yi) = (poly[i].0, poly[i].1);
        let (xj, yj) = (poly[j].0, poly[j].1);
        let intersect = ((yi > p[1]) != (yj > p[1]))
            && (p[0] < (xj - xi) * (p[1] - yi) / ((yj - yi).abs().max(1e-9) * (yj - yi).signum()) + xi);
        if intersect {
            inside = !inside;
        }
        j = i;
    }
    inside
}

fn cluster_coords_mm(raw: &[f64], merge_tol_mm: f64) -> Vec<f64> {
    let mut vals: Vec<f64> = raw.iter().copied().filter(|v| v.is_finite()).collect();
    vals.sort_by(|a, b| a.total_cmp(b));
    let mut out: Vec<f64> = Vec::new();
    for v in vals {
        if let Some(last) = out.last_mut() {
            if (v - *last).abs() <= merge_tol_mm {
                continue;
            }
        }
        out.push(v);
    }
    out
}

fn xml_esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

fn member_dcr_for_label(members: &[StructuralMember], label: &str) -> Option<f64> {
    members
        .iter()
        .find(|m| m.name.eq_ignore_ascii_case(label) || m.name.contains(label))
        .map(|m| m.utilization)
}

fn dcr_color_egui(theme: &MacTheme, util: f64) -> Color32 {
    if util >= 0.85 {
        theme.accent_red
    } else if util >= 0.65 {
        theme.accent_orange
    } else {
        theme.accent_green
    }
}

fn dcr_color_hex(util: f64) -> &'static str {
    if util >= 0.85 {
        "#DC2626"
    } else if util >= 0.65 {
        "#D97706"
    } else {
        "#16A34A"
    }
}

/// Direct BIM hit-testing in orthographic 2D Plan, Elevation, or Section sheets (exact mm).
/// Priority in `FloorPlan`: Columns -> Walls -> Beams/Runs -> Footings -> Slabs.
/// Priority in `Elevation*`/`Section*`: reverse painter's order (cut/front members first).
pub fn pick_bim_element_in_ortho_2d(
    bim: &BimProject,
    ortho: &Ortho2DViewState,
    world_mm: [f64; 2],
    tol_mm: f64,
    parcel: Option<&SiteParcelBoundary>,
) -> Option<(BimElementKind, usize)> {
    let tol = tol_mm.max(60.0);
    let (origin_mm, az_rad) =
        resolve_ortho_alignment_frame(ortho.align_to_parcel, bim, parcel);
    if ortho.mode == Ortho2DViewMode::FloorPlan {
        let world_mm = sheet_uv_to_world_xy(world_mm, origin_mm, az_rad);
        let mut sorted_lvls = bim.levels.clone();
        sorted_lvls.sort_by(|a, b| a.elevation_mm.total_cmp(&b.elevation_mm));
        let (lvl_id, _, lvl_elev) = ortho.resolved_active_level(bim);
        let active_idx = sorted_lvls
            .iter()
            .position(|l| l.id == lvl_id)
            .unwrap_or(0);
        let cut_z = lvl_elev + 1200.0;

        // 1. Columns spanning cut plane
        for col in bim.columns.iter().rev() {
            let z0 = bim.level_elevation(col.base_level_id);
            let z1 = bim.level_elevation(col.top_level_id);
            if cut_z < z0.min(z1) - 100.0 || cut_z > z0.max(z1) + 100.0 {
                continue;
            }
            let ring = col.footprint_ring();
            if point_in_poly_2d(world_mm, &ring) {
                return Some((BimElementKind::Column, col.id));
            }
            let r_hit = col.width_mm.max(col.depth_mm) * 0.5 + tol;
            if (world_mm[0] - col.pos.0).hypot(world_mm[1] - col.pos.1) <= r_hit {
                return Some((BimElementKind::Column, col.id));
            }
        }

        // 2. Walls spanning cut plane
        for w in bim.walls.iter().rev() {
            let z0 = bim.level_elevation(w.base_level_id);
            let z1 = w
                .top_level_id
                .map(|id| bim.level_elevation(id))
                .unwrap_or(z0 + w.unconnected_height_mm.max(2000.0));
            if cut_z < z0.min(z1) - 100.0 || cut_z > z0.max(z1) + 100.0 {
                continue;
            }
            let d = point_to_seg_dist_2d(world_mm, [w.start.0, w.start.1], [w.end.0, w.end.1]);
            if d <= w.thickness_mm * 0.5 + tol {
                return Some((BimElementKind::Wall, w.id));
            }
        }

        // 3. Beams / runs on active level
        for r in bim.runs.iter().rev() {
            if r.level_id != lvl_id {
                continue;
            }
            let d = point_to_seg_dist_2d(world_mm, [r.start.0, r.start.1], [r.end.0, r.end.1]);
            if d <= r.width_mm.max(150.0) * 0.5 + tol {
                return Some((BimElementKind::Run, r.id));
            }
        }

        // 4. Footings on foundation / lowest level
        if active_idx == 0 {
            for ft in bim.footings.iter().rev() {
                let ring = ft.footprint_ring();
                if point_in_poly_2d(world_mm, &ring)
                    || (world_mm[0] - ft.pos.0).abs() <= ft.width_mm * 0.5 + tol
                        && (world_mm[1] - ft.pos.1).abs() <= ft.length_mm * 0.5 + tol
                {
                    return Some((BimElementKind::Footing, ft.id));
                }
            }
        }

        // 5. Slabs on active level
        for sl in bim.slabs.iter().rev() {
            if sl.level_id != lvl_id || sl.boundary.len() < 3 {
                continue;
            }
            if point_in_poly_2d(world_mm, &sl.boundary) {
                return Some((BimElementKind::Slab, sl.id));
            }
        }
        None
    } else if ortho.mode.is_elevation() || ortho.mode.is_section() {
        let proj = project_bim_elevation_or_section_aligned(
            bim,
            ortho.mode,
            ortho.section_cut_offset_mm,
            ortho.section_depth_mm,
            parcel,
            ortho.align_to_parcel,
        );
        for r in proj.rects.iter().rev() {
            if world_mm[0] >= r.min_h_mm - tol
                && world_mm[0] <= r.max_h_mm + tol
                && world_mm[1] >= r.min_z_mm - tol
                && world_mm[1] <= r.max_z_mm + tol
            {
                return Some((r.kind, r.id));
            }
        }
        None
    } else {
        None
    }
}

/// Generates a pure-vector A3 landscape (`1600×1131`, 0% raster, zero `<image>`) SVG sheet
/// for the active orthographic 2D Plan, Elevation, or Section view.
pub fn render_ortho_2d_sheet_svg(
    bim: &BimProject,
    ortho: &Ortho2DViewState,
    members: &[StructuralMember],
    parcel: Option<&SiteParcelBoundary>,
    entities: &[CanvasEntity],
) -> String {
    let w_px = 1600.0_f64;
    let h_px = 1131.0_f64;
    let draw_x0 = 70.0_f64;
    let draw_y0 = 70.0_f64;
    let draw_w = 1460.0_f64;
    let draw_h = 880.0_f64;

    let effective_mode = if ortho.mode.is_active() {
        ortho.mode
    } else {
        Ortho2DViewMode::FloorPlan
    };

    let mut min_x = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    let (origin_mm, az_rad) =
        resolve_ortho_alignment_frame(ortho.align_to_parcel, bim, parcel);
    let to_uv = |x: f64, y: f64| -> (f64, f64) {
        let uv = world_xy_to_sheet_uv([x, y], origin_mm, az_rad);
        (uv[0], uv[1])
    };

    let elev_proj = if effective_mode.is_elevation() || effective_mode.is_section() {
        let p = project_bim_elevation_or_section_aligned(
            bim,
            effective_mode,
            ortho.section_cut_offset_mm,
            ortho.section_depth_mm,
            parcel,
            ortho.align_to_parcel,
        );
        for r in &p.rects {
            min_x = min_x.min(r.min_h_mm);
            max_x = max_x.max(r.max_h_mm);
            min_y = min_y.min(r.min_z_mm);
            max_y = max_y.max(r.max_z_mm);
        }
        for d in &p.level_datums {
            min_y = min_y.min(d.elevation_mm);
            max_y = max_y.max(d.elevation_mm);
        }
        for g in &p.grid_axes {
            min_x = min_x.min(g.coord_mm);
            max_x = max_x.max(g.coord_mm);
        }
        Some(p)
    } else {
        if let Some((lo, hi)) = bim.plan_extents_mm() {
            for corner in [
                [lo[0], lo[1]],
                [hi[0], lo[1]],
                [hi[0], hi[1]],
                [lo[0], hi[1]],
            ] {
                let (u, v) = to_uv(corner[0], corner[1]);
                min_x = min_x.min(u);
                max_x = max_x.max(u);
                min_y = min_y.min(v);
                max_y = max_y.max(v);
            }
        }
        if let Some(p) = parcel {
            for &[ex, ey] in &p.local_enu_m {
                let (u, v) = to_uv(ex * 1000.0, ey * 1000.0);
                min_x = min_x.min(u);
                max_x = max_x.max(u);
                min_y = min_y.min(v);
                max_y = max_y.max(v);
            }
        }
        None
    };

    if !min_x.is_finite() || !max_x.is_finite() || !min_y.is_finite() || !max_y.is_finite() {
        min_x = -6000.0;
        max_x = 12000.0;
        min_y = -6000.0;
        max_y = 12000.0;
    }
    let span_x = (max_x - min_x).max(4000.0);
    let span_y = (max_y - min_y).max(4000.0);
    let scale = ((draw_w * 0.78) / span_x).min((draw_h * 0.78) / span_y);
    let cx = 0.5 * (min_x + max_x);
    let cy = 0.5 * (min_y + max_y);
    let map = |x: f64, y: f64| -> (f64, f64) {
        (
            draw_x0 + draw_w * 0.5 + (x - cx) * scale,
            draw_y0 + draw_h * 0.5 - (y - cy) * scale,
        )
    };

    let scale_denom = ((0.001 / scale.max(1e-6)) * 96.0 / 25.4 * 1000.0).max(1.0);
    let (_, lvl_name, lvl_elev) = ortho.resolved_active_level(bim);
    let base_subtitle = match effective_mode {
        Ortho2DViewMode::FloorPlan => {
            format!("{} · EL {:+.2} m", lvl_name, lvl_elev * 0.001)
        }
        Ortho2DViewMode::SectionX => {
            format!("CUT Y = {:+.1} m", ortho.section_cut_offset_mm * 0.001)
        }
        Ortho2DViewMode::SectionY => {
            format!("CUT X = {:+.1} m", ortho.section_cut_offset_mm * 0.001)
        }
        other => other.display_name().to_string(),
    };
    let subtitle = if ortho.align_to_parcel && az_rad.abs() >= 1e-6 {
        format!("{base_subtitle} · PARCEL U-V {:+.1}°", az_rad.to_degrees())
    } else {
        base_subtitle
    };

    let mut s = String::with_capacity(8192);
    s.push_str(&format!(
        r###"<svg xmlns="http://www.w3.org/2000/svg" width="{w_px:.0}" height="{h_px:.0}" viewBox="0 0 {w_px:.0} {h_px:.0}">"###
    ));
    s.push_str(
        r###"<rect width="1600" height="1131" fill="#FFFFFF"/>
<rect x="24" y="24" width="1552" height="1083" fill="none" stroke="#0F172A" stroke-width="2.2"/>
<rect x="34" y="34" width="1532" height="1063" fill="none" stroke="#475569" stroke-width="0.9"/>"###,
    );

    if let Some(proj) = elev_proj {
        // Ground line
        let (_, gy) = map(0.0, proj.ground_z_mm);
        s.push_str(&format!(
            r###"<line x1="60" y1="{gy:.1}" x2="1540" y2="{gy:.1}" stroke="#15803D" stroke-width="2.0"/>"###
        ));

        // Vertical grids
        for g in &proj.grid_axes {
            let (gx, _) = map(g.coord_mm, 0.0);
            s.push_str(&format!(
                r###"<line x1="{gx:.1}" y1="90" x2="{gx:.1}" y2="930" stroke="#2563EB" stroke-opacity="0.45" stroke-width="0.9" stroke-dasharray="10,5"/>
<circle cx="{gx:.1}" cy="76" r="14" fill="#FFFFFF" stroke="#2563EB" stroke-width="1.3"/>
<text x="{gx:.1}" y="80" text-anchor="middle" font-family="monospace" font-size="11" fill="#1D4ED8">{}</text>"###,
                xml_esc(&g.label)
            ));
        }

        // Level datum lines
        for d in &proj.level_datums {
            let (_, ly) = map(0.0, d.elevation_mm);
            s.push_str(&format!(
                r###"<line x1="60" y1="{ly:.1}" x2="1500" y2="{ly:.1}" stroke="#C2410C" stroke-opacity="0.45" stroke-width="0.9" stroke-dasharray="8,4"/>
<text x="68" y="{:.1}" font-family="monospace" font-size="10.5" fill="#9A3412">{} EL {:+.2} m</text>"###,
                ly - 4.0,
                xml_esc(&d.name),
                d.elevation_mm * 0.001
            ));
        }

        // Projected structural rectangles
        for r in &proj.rects {
            let (x0, y0) = map(r.min_h_mm, r.max_z_mm);
            let (x1, y1) = map(r.max_h_mm, r.min_z_mm);
            let rx = x0.min(x1);
            let ry = y0.min(y1);
            let rw = (x1 - x0).abs().max(1.2);
            let rh = (y1 - y0).abs().max(1.2);
            let (fill, stroke) = if ortho.show_dcr_colors {
                let u = member_dcr_for_label(members, &r.label).unwrap_or(0.45);
                (dcr_color_hex(u), "#0F172A")
            } else {
                match r.kind {
                    BimElementKind::Column => (if r.is_cut { "#93C5FD" } else { "#DBEAFE" }, "#1E3A8A"),
                    BimElementKind::Wall => (if r.is_cut { "#94A3B8" } else { "#E2E8F0" }, "#334155"),
                    BimElementKind::Slab => (if r.is_cut { "#BFDBFE" } else { "#EFF6FF" }, "#1E40AF"),
                    BimElementKind::Run => (if r.is_cut { "#86EFAC" } else { "#DCFCE7" }, "#166534"),
                    BimElementKind::Footing => (if r.is_cut { "#FDBA74" } else { "#FFEDD5" }, "#9A3412"),
                }
            };
            let sw = if r.is_cut { 2.0 } else { 0.9 };
            s.push_str(&format!(
                r###"<rect x="{rx:.1}" y="{ry:.1}" width="{rw:.1}" height="{rh:.1}" fill="{fill}" fill-opacity="0.72" stroke="{stroke}" stroke-width="{sw:.1}"/>"###
            ));
            if ortho.show_member_tags && rw >= 38.0 && rh >= 14.0 {
                s.push_str(&format!(
                    r###"<text x="{:.1}" y="{:.1}" text-anchor="middle" font-family="monospace" font-size="8.5" fill="#0F172A">{}</text>"###,
                    rx + rw * 0.5,
                    ry + rh * 0.5 + 3.0,
                    xml_esc(&r.label)
                ));
            }
        }

        // Auto dimensions: bottom bay spans & right story heights
        if ortho.show_auto_dimensions {
            let xs = cluster_coords_mm(
                &proj.grid_axes.iter().map(|g| g.coord_mm).collect::<Vec<_>>(),
                250.0,
            );
            if xs.len() >= 2 {
                let dim_y = 928.0;
                for w in xs.windows(2) {
                    let (ax, _) = map(w[0], 0.0);
                    let (bx, _) = map(w[1], 0.0);
                    let span_m = (w[1] - w[0]) * 0.001;
                    s.push_str(&format!(
                        r###"<line x1="{ax:.1}" y1="{dim_y:.1}" x2="{bx:.1}" y2="{dim_y:.1}" stroke="#0F172A" stroke-width="0.9"/>
<line x1="{ax:.1}" y1="{:.1}" x2="{ax:.1}" y2="{:.1}" stroke="#0F172A" stroke-width="0.9"/>
<line x1="{bx:.1}" y1="{:.1}" x2="{bx:.1}" y2="{:.1}" stroke="#0F172A" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" text-anchor="middle" font-family="monospace" font-size="9.5" fill="#0F172A">{span_m:.2} m</text>"###,
                        dim_y - 5.0,
                        dim_y + 5.0,
                        dim_y - 5.0,
                        dim_y + 5.0,
                        0.5 * (ax + bx),
                        dim_y - 6.0
                    ));
                }
                let (ax, _) = map(xs[0], 0.0);
                let (bx, _) = map(*xs.last().unwrap(), 0.0);
                let tot_m = (xs.last().unwrap() - xs[0]) * 0.001;
                s.push_str(&format!(
                    r###"<line x1="{ax:.1}" y1="950" x2="{bx:.1}" y2="950" stroke="#0F172A" stroke-width="1.2"/>
<text x="{:.1}" y="945" text-anchor="middle" font-family="monospace" font-size="10" font-weight="bold" fill="#0F172A">TOTAL {tot_m:.2} m</text>"###,
                    0.5 * (ax + bx)
                ));
            }
            let ys = cluster_coords_mm(
                &proj.level_datums.iter().map(|d| d.elevation_mm).collect::<Vec<_>>(),
                150.0,
            );
            if ys.len() >= 2 {
                let dim_x = 1495.0;
                for w in ys.windows(2) {
                    let (_, ay) = map(0.0, w[0]);
                    let (_, by) = map(0.0, w[1]);
                    let dh_m = (w[1] - w[0]) * 0.001;
                    s.push_str(&format!(
                        r###"<line x1="{dim_x:.1}" y1="{ay:.1}" x2="{dim_x:.1}" y2="{by:.1}" stroke="#0F172A" stroke-width="0.9"/>
<line x1="{:.1}" y1="{ay:.1}" x2="{:.1}" y2="{ay:.1}" stroke="#0F172A" stroke-width="0.9"/>
<line x1="{:.1}" y1="{by:.1}" x2="{:.1}" y2="{by:.1}" stroke="#0F172A" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" text-anchor="start" font-family="monospace" font-size="9.0" fill="#0F172A">{dh_m:.2} m</text>"###,
                        dim_x - 5.0,
                        dim_x + 5.0,
                        dim_x - 5.0,
                        dim_x + 5.0,
                        dim_x + 7.0,
                        0.5 * (ay + by) + 3.0
                    ));
                }
            }
        }
    } else {
        // 2D Floor Plan (in optional parcel/grid-aligned U-V frame)
        let (lvl_id, _, _) = ortho.resolved_active_level(bim);
        let cut_z = lvl_elev + 1200.0;
        let map_plan = |x: f64, y: f64| -> (f64, f64) {
            let (u, v) = to_uv(x, y);
            map(u, v)
        };

        // True-North compass indicator when aligned to rotated parcel/grid
        if ortho.align_to_parcel && az_rad.abs() >= 1e-6 {
            let cx_n = 76.0_f64;
            let cy_n = 86.0_f64;
            let r_n = 20.0_f64;
            let nx = cx_n + az_rad.sin() * (r_n - 4.0);
            let ny = cy_n - az_rad.cos() * (r_n - 4.0);
            s.push_str(&format!(
                r###"<circle cx="{cx_n:.1}" cy="{cy_n:.1}" r="{r_n:.1}" fill="#F8FAFC" stroke="#334155" stroke-width="1.2"/>
<line x1="{cx_n:.1}" y1="{cy_n:.1}" x2="{nx:.1}" y2="{ny:.1}" stroke="#DC2626" stroke-width="2.0"/>
<circle cx="{nx:.1}" cy="{ny:.1}" r="2.6" fill="#DC2626"/>
<text x="{cx_n:.1}" y="{:.1}" text-anchor="middle" font-family="monospace" font-size="9" font-weight="bold" fill="#0F172A">N ({:+.1}°)</text>"###,
                cy_n + r_n + 12.0,
                az_rad.to_degrees()
            ));
        }

        // Site parcel boundary
        if let Some(p) = parcel {
            if p.local_enu_m.len() >= 3 {
                let pts: String = p
                    .local_enu_m
                    .iter()
                    .map(|&[ex, ey]| {
                        let (px, py) = map_plan(ex * 1000.0, ey * 1000.0);
                        format!("{px:.1},{py:.1}")
                    })
                    .collect::<Vec<_>>()
                    .join(" ");
                s.push_str(&format!(
                    r###"<polygon points="{pts}" fill="none" stroke="#15803D" stroke-width="2.0"/>"###
                ));
            }
        }

        // Grids + bubbles
        let mut grid_xs = Vec::new();
        let mut grid_ys = Vec::new();
        for g in &bim.grids {
            let (u0, v0) = to_uv(g.start.0, g.start.1);
            let (u1, v1) = to_uv(g.end.0, g.end.1);
            let (x0, y0) = map(u0, v0);
            let (x1, y1) = map(u1, v1);
            s.push_str(&format!(
                r###"<line x1="{x0:.1}" y1="{y0:.1}" x2="{x1:.1}" y2="{y1:.1}" stroke="#2563EB" stroke-opacity="0.45" stroke-width="0.9" stroke-dasharray="10,5"/>
<circle cx="{x1:.1}" cy="{y1:.1}" r="13" fill="#FFFFFF" stroke="#2563EB" stroke-width="1.3"/>
<text x="{x1:.1}" y="{:.1}" text-anchor="middle" font-family="monospace" font-size="10.5" fill="#1D4ED8">{}</text>"###,
                y1 + 3.5,
                xml_esc(&g.label)
            ));
            if (u1 - u0).abs() < (v1 - v0).abs() * 0.25 {
                grid_xs.push(0.5 * (u0 + u1));
            } else if (v1 - v0).abs() < (u1 - u0).abs() * 0.25 {
                grid_ys.push(0.5 * (v0 + v1));
            }
        }

        // Slabs
        for sl in &bim.slabs {
            if sl.level_id != lvl_id || sl.boundary.len() < 3 {
                continue;
            }
            let pts: String = sl
                .boundary
                .iter()
                .map(|p| {
                    let (px, py) = map_plan(p.0, p.1);
                    format!("{px:.1},{py:.1}")
                })
                .collect::<Vec<_>>()
                .join(" ");
            s.push_str(&format!(
                r###"<polygon points="{pts}" fill="#EFF6FF" fill-opacity="0.55" stroke="#64748B" stroke-width="0.9"/>"###
            ));
        }

        // Footings on lowest level
        if ortho.active_level_idx == 0 {
            for ft in &bim.footings {
                let pts: String = ft
                    .footprint_ring()
                    .into_iter()
                    .map(|p| {
                        let (px, py) = map_plan(p.0, p.1);
                        format!("{px:.1},{py:.1}")
                    })
                    .collect::<Vec<_>>()
                    .join(" ");
                s.push_str(&format!(
                    r###"<polygon points="{pts}" fill="#FFEDD5" fill-opacity="0.5" stroke="#C2410C" stroke-width="1.1"/>"###
                ));
            }
        }

        // Beams / runs
        for r in &bim.runs {
            if r.level_id != lvl_id {
                continue;
            }
            let (x0, y0) = map_plan(r.start.0, r.start.1);
            let (x1, y1) = map_plan(r.end.0, r.end.1);
            let col = if ortho.show_dcr_colors {
                let u = member_dcr_for_label(members, &r.name).unwrap_or(0.45);
                dcr_color_hex(u)
            } else {
                "#15803D"
            };
            s.push_str(&format!(
                r###"<line x1="{x0:.1}" y1="{y0:.1}" x2="{x1:.1}" y2="{y1:.1}" stroke="{col}" stroke-width="2.2"/>"###
            ));
            if ortho.show_member_tags && (x1 - x0).hypot(y1 - y0) >= 48.0 {
                s.push_str(&format!(
                    r###"<text x="{:.1}" y="{:.1}" text-anchor="middle" font-family="monospace" font-size="8.5" fill="#0F172A">{} {:.0}x{:.0}</text>"###,
                    0.5 * (x0 + x1),
                    0.5 * (y0 + y1) - 4.0,
                    xml_esc(&r.name),
                    r.width_mm,
                    r.depth_mm
                ));
            }
        }

        // Walls
        for w in &bim.walls {
            let z0 = bim.level_elevation(w.base_level_id);
            let z1 = w
                .top_level_id
                .map(|id| bim.level_elevation(id))
                .unwrap_or(z0 + w.unconnected_height_mm.max(2000.0));
            if cut_z < z0.min(z1) - 100.0 || cut_z > z0.max(z1) + 100.0 {
                continue;
            }
            let pts: String = w
                .footprint_ring()
                .into_iter()
                .map(|p| {
                    let (px, py) = map_plan(p.0, p.1);
                    format!("{px:.1},{py:.1}")
                })
                .collect::<Vec<_>>()
                .join(" ");
            s.push_str(&format!(
                r###"<polygon points="{pts}" fill="#94A3B8" stroke="#0F172A" stroke-width="1.3"/>"###
            ));
        }

        // Columns
        for col in &bim.columns {
            let z0 = bim.level_elevation(col.base_level_id);
            let z1 = bim.level_elevation(col.top_level_id);
            if cut_z < z0.min(z1) - 100.0 || cut_z > z0.max(z1) + 100.0 {
                continue;
            }
            let pts: String = col
                .footprint_ring()
                .into_iter()
                .map(|p| {
                    let (px, py) = map_plan(p.0, p.1);
                    format!("{px:.1},{py:.1}")
                })
                .collect::<Vec<_>>()
                .join(" ");
            let fill = if ortho.show_dcr_colors {
                let u = member_dcr_for_label(members, &col.name).unwrap_or(0.45);
                dcr_color_hex(u)
            } else {
                "#2563EB"
            };
            s.push_str(&format!(
                r###"<polygon points="{pts}" fill="{fill}" stroke="#0F172A" stroke-width="1.3"/>"###
            ));
            if ortho.show_member_tags {
                let (cxp, cyp) = map_plan(col.pos.0, col.pos.1);
                s.push_str(&format!(
                    r###"<text x="{cxp:.1}" y="{:.1}" text-anchor="middle" font-family="monospace" font-size="8.5" fill="#0F172A">{} ({:.0}x{:.0})</text>"###,
                    cyp - 10.0,
                    xml_esc(&col.name),
                    col.width_mm,
                    col.depth_mm
                ));
            }
        }

        // Auto exterior dimensions
        if ortho.show_auto_dimensions {
            if grid_xs.is_empty() {
                grid_xs = bim
                    .columns
                    .iter()
                    .map(|c| to_uv(c.pos.0, c.pos.1).0)
                    .collect();
            }
            if grid_ys.is_empty() {
                grid_ys = bim
                    .columns
                    .iter()
                    .map(|c| to_uv(c.pos.0, c.pos.1).1)
                    .collect();
            }
            let xs = cluster_coords_mm(&grid_xs, 250.0);
            let ys = cluster_coords_mm(&grid_ys, 250.0);
            if xs.len() >= 2 {
                let (_, top_y) = map(0.0, max_y);
                let dy = (top_y - 42.0).max(88.0);
                for w in xs.windows(2) {
                    let (ax, _) = map(w[0], 0.0);
                    let (bx, _) = map(w[1], 0.0);
                    let span_m = (w[1] - w[0]) * 0.001;
                    s.push_str(&format!(
                        r###"<line x1="{ax:.1}" y1="{dy:.1}" x2="{bx:.1}" y2="{dy:.1}" stroke="#0F172A" stroke-width="0.9"/>
<line x1="{ax:.1}" y1="{:.1}" x2="{ax:.1}" y2="{:.1}" stroke="#0F172A" stroke-width="0.9"/>
<line x1="{bx:.1}" y1="{:.1}" x2="{bx:.1}" y2="{:.1}" stroke="#0F172A" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" text-anchor="middle" font-family="monospace" font-size="9.0" fill="#0F172A">{span_m:.2} m</text>"###,
                        dy - 4.0,
                        dy + 4.0,
                        dy - 4.0,
                        dy + 4.0,
                        0.5 * (ax + bx),
                        dy - 5.0
                    ));
                }
                let (ax, _) = map(xs[0], 0.0);
                let (bx, _) = map(*xs.last().unwrap(), 0.0);
                let tot_m = (xs.last().unwrap() - xs[0]) * 0.001;
                let dy2 = (dy - 20.0).max(66.0);
                s.push_str(&format!(
                    r###"<line x1="{ax:.1}" y1="{dy2:.1}" x2="{bx:.1}" y2="{dy2:.1}" stroke="#0F172A" stroke-width="1.2"/>
<text x="{:.1}" y="{:.1}" text-anchor="middle" font-family="monospace" font-size="9.5" font-weight="bold" fill="#0F172A">TOTAL {tot_m:.2} m</text>"###,
                    0.5 * (ax + bx),
                    dy2 - 5.0
                ));
            }
            if ys.len() >= 2 {
                let (left_x, _) = map(min_x, 0.0);
                let dx = (left_x - 42.0).max(68.0);
                for w in ys.windows(2) {
                    let (_, ay) = map(0.0, w[0]);
                    let (_, by) = map(0.0, w[1]);
                    let span_m = (w[1] - w[0]) * 0.001;
                    s.push_str(&format!(
                        r###"<line x1="{dx:.1}" y1="{ay:.1}" x2="{dx:.1}" y2="{by:.1}" stroke="#0F172A" stroke-width="0.9"/>
<line x1="{:.1}" y1="{ay:.1}" x2="{:.1}" y2="{ay:.1}" stroke="#0F172A" stroke-width="0.9"/>
<line x1="{:.1}" y1="{by:.1}" x2="{:.1}" y2="{by:.1}" stroke="#0F172A" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" text-anchor="end" font-family="monospace" font-size="9.0" fill="#0F172A">{span_m:.2} m</text>"###,
                        dx - 4.0,
                        dx + 4.0,
                        dx - 4.0,
                        dx + 4.0,
                        dx - 6.0,
                        0.5 * (ay + by) + 3.0
                    ));
                }
            }
        }
    }

    // View-scoped pure-vector 2D CAD annotations
    for ent in entities {
        if !ortho.is_entity_visible_in_current_view(ent.id) {
            continue;
        }
        let stroke = format!(
            "#{:02X}{:02X}{:02X}",
            ent.color_rgb[0], ent.color_rgb[1], ent.color_rgb[2]
        );
        match &ent.kind {
            CanvasShapeKind::Line { start_mm, end_mm }
            | CanvasShapeKind::CenterLine { start_mm, end_mm }
            | CanvasShapeKind::Dimension { start_mm, end_mm }
            | CanvasShapeKind::SectionMark { start_mm, end_mm, .. } => {
                let (x0, y0) = map(start_mm[0], start_mm[1]);
                let (x1, y1) = map(end_mm[0], end_mm[1]);
                s.push_str(&format!(
                    r###"<line x1="{x0:.1}" y1="{y0:.1}" x2="{x1:.1}" y2="{y1:.1}" stroke="{stroke}" stroke-width="{:.1}"/>"###,
                    ent.stroke_width.max(0.9)
                ));
            }
            CanvasShapeKind::Polyline { points_mm, closed } => {
                if points_mm.len() >= 2 {
                    let pts: String = points_mm
                        .iter()
                        .map(|p| {
                            let (px, py) = map(p[0], p[1]);
                            format!("{px:.1},{py:.1}")
                        })
                        .collect::<Vec<_>>()
                        .join(" ");
                    let tag = if *closed { "polygon" } else { "polyline" };
                    s.push_str(&format!(
                        r###"<{tag} points="{pts}" fill="none" stroke="{stroke}" stroke-width="{:.1}"/>"###,
                        ent.stroke_width.max(0.9)
                    ));
                }
            }
            CanvasShapeKind::Rectangle { min_mm, max_mm } => {
                let (x0, y0) = map(min_mm[0], max_mm[1]);
                let (x1, y1) = map(max_mm[0], min_mm[1]);
                s.push_str(&format!(
                    r###"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" fill="none" stroke="{stroke}" stroke-width="{:.1}"/>"###,
                    x0.min(x1),
                    y0.min(y1),
                    (x1 - x0).abs(),
                    (y1 - y0).abs(),
                    ent.stroke_width.max(0.9)
                ));
            }
            CanvasShapeKind::Circle { center_mm, radius_mm } => {
                let (cxp, cyp) = map(center_mm[0], center_mm[1]);
                let rp = (radius_mm * scale).max(1.5);
                s.push_str(&format!(
                    r###"<circle cx="{cxp:.1}" cy="{cyp:.1}" r="{rp:.1}" fill="none" stroke="{stroke}" stroke-width="{:.1}"/>"###,
                    ent.stroke_width.max(0.9)
                ));
            }
            CanvasShapeKind::MText { pos_mm, text }
            | CanvasShapeKind::Callout { pos_mm, text } => {
                let (tx, ty) = map(pos_mm[0], pos_mm[1]);
                s.push_str(&format!(
                    r###"<text x="{tx:.1}" y="{ty:.1}" font-family="sans-serif" font-size="11" fill="{stroke}">{}</text>"###,
                    xml_esc(text)
                ));
            }
            _ => {}
        }
    }

    // Architectural A3 title block (bottom-right)
    let elem_count = bim.columns.len() + bim.runs.len() + bim.walls.len() + bim.slabs.len() + bim.footings.len();
    s.push_str(&format!(
        r###"<rect x="1080" y="972" width="486" height="125" fill="#F8FAFC" stroke="#0F172A" stroke-width="1.4"/>
<line x1="1080" y1="1012" x2="1566" y2="1012" stroke="#0F172A" stroke-width="0.9"/>
<line x1="1080" y1="1055" x2="1566" y2="1055" stroke="#0F172A" stroke-width="0.9"/>
<text x="1096" y="998" font-family="sans-serif" font-size="15" font-weight="bold" fill="#0F172A">EIGENGRAPH · {}</text>
<text x="1096" y="1038" font-family="monospace" font-size="11.5" fill="#334155">{}</text>
<text x="1096" y="1080" font-family="monospace" font-size="10.5" fill="#475569">A3 PURE-VECTOR SVG · SCALE 1:{scale_denom:.0} · {elem_count} BIM ELEMS</text>
<text x="48" y="1084" font-family="monospace" font-size="9.5" fill="#64748B">PROJECT: {} · 0% RASTER ARCHIVAL SHEET</text>
</svg>"###,
        xml_esc(effective_mode.display_name()),
        xml_esc(&subtitle),
        xml_esc(&bim.project_name)
    ));
    s
}

/// Generates a tamper-evident, self-contained HTML5 pure-vector A3 print pack containing all
/// 7 orthographic 2D sheets (`FloorPlan` + `Elevation S/N/E/W` + `Section X-X / Y-Y`, 0% raster).
pub fn render_ortho_2d_sheet_pack_html(
    bim: &BimProject,
    ortho: &Ortho2DViewState,
    members: &[StructuralMember],
    parcel: Option<&SiteParcelBoundary>,
    entities: &[CanvasEntity],
) -> String {
    let mut sheets: Vec<(Ortho2DViewMode, String)> = Vec::with_capacity(Ortho2DViewMode::ALL_2D.len());
    let mut canonical = String::new();
    for mode in Ortho2DViewMode::ALL_2D {
        let mut sheet_ortho = ortho.clone();
        sheet_ortho.mode = mode;
        let svg = render_ortho_2d_sheet_svg(bim, &sheet_ortho, members, parcel, entities);
        canonical.push_str(mode.display_name());
        canonical.push(':');
        canonical.push_str(&svg);
        canonical.push('\n');
        sheets.push((mode, svg));
    }
    let digest = crate::core::Sha256Hasher::digest(canonical.as_bytes());
    let sha256_hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let (_, az_rad) = resolve_ortho_alignment_frame(ortho.align_to_parcel, bim, parcel);
    let align_label = if ortho.align_to_parcel && az_rad.abs() >= 1e-6 {
        format!("PARCEL U-V ({:+.1}°)", az_rad.to_degrees())
    } else if ortho.align_to_parcel {
        "PARCEL U-V (0.0°)".to_string()
    } else {
        "WORLD ENU (0.0°)".to_string()
    };

    let mut html = String::with_capacity(canonical.len() + 4096);
    html.push_str(
        r###"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8"/>
<title>EigenGraph 2D Orthographic Pure-Vector Sheet Pack (A3)</title>
<style>
  @page { size: A3 landscape; margin: 0; }
  body { margin: 0; padding: 0; background: #0f172a; font-family: ui-sans-serif, system-ui, -apple-system, sans-serif; color: #0f172a; }
  .sheet { background: #ffffff; width: 1600px; min-height: 1131px; margin: 16px auto; page-break-after: always; box-shadow: 0 12px 32px rgba(0,0,0,0.35); overflow: hidden; }
  .cover { padding: 72px 88px; box-sizing: border-box; height: 1131px; display: flex; flex-direction: column; justify-content: space-between; }
  table { width: 100%; border-collapse: collapse; margin-top: 28px; font-size: 14px; }
  th, td { border: 1px solid #cbd5e1; padding: 10px 14px; text-align: left; }
  th { background: #f1f5f9; font-family: monospace; font-size: 12px; letter-spacing: 0.04em; }
  .seal { font-family: monospace; font-size: 12px; background: #f8fafc; border: 1px solid #94a3b8; padding: 12px 16px; word-break: break-all; }
  svg { display: block; width: 1600px; height: 1131px; }
  @media print { body { background: #ffffff; } .sheet { margin: 0; box-shadow: none; width: 100%; height: auto; } svg { width: 100%; height: auto; } }
</style>
</head>
<body>
<section class="sheet cover">
  <div>
    <div style="font-family:monospace;font-size:13px;color:#2563eb;font-weight:700;letter-spacing:0.08em;">EIGENGRAPH · 100% PURE-VECTOR A3 DOCUMENTATION PACK</div>
    <h1 style="margin:12px 0 6px;font-size:42px;color:#0f172a;">"###,
    );
    html.push_str(&xml_esc(&bim.project_name));
    html.push_str(&format!(
        r###"</h1>
    <p style="margin:0;color:#475569;font-size:16px;">7 Orthographic Architectural &amp; Structural Sheets · Alignment: <strong>{}</strong> · Zero Raster Content</p>
    <table>
      <thead><tr><th>SHEET</th><th>VIEW TITLE</th><th>PROJECTION MODE</th><th>DCR OVERLAY</th><th>AUTO-DIMS</th></tr></thead>
      <tbody>"###,
        xml_esc(&align_label)
    ));
    for (idx, (mode, _)) in sheets.iter().enumerate() {
        html.push_str(&format!(
            r###"<tr><td><code>A3-{:02}</code></td><td>{}</td><td><code>{}</code></td><td>{}</td><td>{}</td></tr>"###,
            idx + 1,
            xml_esc(mode.display_name()),
            xml_esc(mode.short_label()),
            if ortho.show_dcr_colors { "ON" } else { "OFF" },
            if ortho.show_auto_dimensions { "ON" } else { "OFF" },
        ));
    }
    html.push_str(&format!(
        r###"</tbody>
    </table>
  </div>
  <div>
    <div class="seal"><strong>SHA-256 SEAL:</strong> {sha256_hex}</div>
    <div style="margin-top:10px;font-family:monospace;font-size:11px;color:#64748b;">DETERMINISTIC PURE-VECTOR EXPORT · 0% RASTER · GENERATED FROM NATIVE IFCX / BIM MODEL</div>
  </div>
</section>
"###
    ));
    for (idx, (mode, svg)) in sheets.iter().enumerate() {
        html.push_str(&format!(
            r###"<section class="sheet" data-sheet="A3-{:02}" data-view="{}">{}</section>
"###,
            idx + 1,
            xml_esc(mode.short_label()),
            svg
        ));
    }
    html.push_str("</body>\n</html>\n");
    html
}

/// Applies an incremental direct-2D quick resize delta `(dw_mm, dd_mm)` to the selected BIM element
/// and refreshes its profile label / default compound layers.
pub fn quick_resize_bim_element_mm(
    bim: &mut BimProject,
    target: (BimElementKind, usize),
    dw_mm: f64,
    dd_mm: f64,
) -> Option<String> {
    let (kind, id) = target;
    match kind {
        BimElementKind::Column => {
            let col = bim.columns.iter_mut().find(|c| c.id == id)?;
            col.width_mm = (col.width_mm + dw_mm).clamp(200.0, 2000.0);
            col.depth_mm = (col.depth_mm + dd_mm).clamp(200.0, 2000.0);
            col.profile_name = if col.is_wf_profile {
                format!("H {:.0}x{:.0}", col.depth_mm, col.width_mm)
            } else {
                format!("C{:.0}x{:.0}", col.width_mm, col.depth_mm)
            };
            Some(format!(
                "Resized {} -> {:.0}x{:.0} mm",
                col.name, col.width_mm, col.depth_mm
            ))
        }
        BimElementKind::Run => {
            let run = bim.runs.iter_mut().find(|r| r.id == id)?;
            run.width_mm = (run.width_mm + dw_mm).clamp(150.0, 1200.0);
            run.depth_mm = (run.depth_mm + dd_mm).clamp(200.0, 2000.0);
            run.profile_name = if run.is_wf_profile {
                format!("WF {:.0}x{:.0}", run.depth_mm, run.width_mm)
            } else {
                format!("B{:.0}x{:.0}", run.width_mm, run.depth_mm)
            };
            Some(format!(
                "Resized {} -> {:.0}x{:.0} mm",
                run.name, run.width_mm, run.depth_mm
            ))
        }
        BimElementKind::Wall => {
            let w = bim.walls.iter_mut().find(|w| w.id == id)?;
            w.thickness_mm = (w.thickness_mm + dw_mm).clamp(100.0, 1000.0);
            w.layers = crate::core::BimWall::default_compound_layers(w.thickness_mm);
            Some(format!("Resized {} -> t={:.0} mm", w.name, w.thickness_mm))
        }
        BimElementKind::Slab => {
            let sl = bim.slabs.iter_mut().find(|s| s.id == id)?;
            sl.thickness_mm = (sl.thickness_mm + dw_mm).clamp(80.0, 600.0);
            Some(format!("Resized {} -> t={:.0} mm", sl.name, sl.thickness_mm))
        }
        BimElementKind::Footing => {
            let ft = bim.footings.iter_mut().find(|f| f.id == id)?;
            ft.width_mm = (ft.width_mm + dw_mm).clamp(600.0, 6000.0);
            ft.length_mm = (ft.length_mm + dd_mm).clamp(600.0, 6000.0);
            Some(format!(
                "Resized {} -> {:.0}x{:.0} mm",
                ft.name, ft.width_mm, ft.length_mm
            ))
        }
    }
}

/// Sets exact section dimensions in millimeters on the selected BIM element (`/view2d edit`).
pub fn set_bim_element_dimensions_mm(
    bim: &mut BimProject,
    target: (BimElementKind, usize),
    w_mm: f64,
    d_mm: Option<f64>,
) -> Option<String> {
    let (kind, id) = target;
    match kind {
        BimElementKind::Column => {
            let col = bim.columns.iter_mut().find(|c| c.id == id)?;
            col.width_mm = w_mm.clamp(200.0, 2000.0);
            col.depth_mm = d_mm.unwrap_or(w_mm).clamp(200.0, 2000.0);
            col.profile_name = if col.is_wf_profile {
                format!("H {:.0}x{:.0}", col.depth_mm, col.width_mm)
            } else {
                format!("C{:.0}x{:.0}", col.width_mm, col.depth_mm)
            };
            Some(format!(
                "Set {} -> {:.0}x{:.0} mm ({})",
                col.name, col.width_mm, col.depth_mm, col.profile_name
            ))
        }
        BimElementKind::Run => {
            let run = bim.runs.iter_mut().find(|r| r.id == id)?;
            run.width_mm = w_mm.clamp(150.0, 1200.0);
            let default_d = if run.depth_mm > 150.0 {
                run.depth_mm
            } else {
                (w_mm * 1.6).clamp(250.0, 2000.0)
            };
            run.depth_mm = d_mm.unwrap_or(default_d).clamp(200.0, 2000.0);
            run.profile_name = if run.is_wf_profile {
                format!("WF {:.0}x{:.0}", run.depth_mm, run.width_mm)
            } else {
                format!("B{:.0}x{:.0}", run.width_mm, run.depth_mm)
            };
            Some(format!(
                "Set {} -> {:.0}x{:.0} mm ({})",
                run.name, run.width_mm, run.depth_mm, run.profile_name
            ))
        }
        BimElementKind::Wall => {
            let w = bim.walls.iter_mut().find(|w| w.id == id)?;
            w.thickness_mm = w_mm.clamp(100.0, 1000.0);
            w.layers = crate::core::BimWall::default_compound_layers(w.thickness_mm);
            Some(format!("Set {} -> t={:.0} mm", w.name, w.thickness_mm))
        }
        BimElementKind::Slab => {
            let sl = bim.slabs.iter_mut().find(|s| s.id == id)?;
            sl.thickness_mm = w_mm.clamp(80.0, 600.0);
            Some(format!("Set {} -> t={:.0} mm", sl.name, sl.thickness_mm))
        }
        BimElementKind::Footing => {
            let ft = bim.footings.iter_mut().find(|f| f.id == id)?;
            ft.width_mm = w_mm.clamp(600.0, 6000.0);
            ft.length_mm = d_mm.unwrap_or(w_mm).clamp(600.0, 6000.0);
            Some(format!(
                "Set {} -> {:.0}x{:.0} mm",
                ft.name, ft.width_mm, ft.length_mm
            ))
        }
    }
}

fn describe_selected_bim_element(
    bim: &BimProject,
    target: (BimElementKind, usize),
) -> Option<(String, f64, f64)> {
    let (kind, id) = target;
    match kind {
        BimElementKind::Column => bim
            .columns
            .iter()
            .find(|c| c.id == id)
            .map(|c| (format!("{} · {:.0}x{:.0}", c.name, c.width_mm, c.depth_mm), 50.0, 50.0)),
        BimElementKind::Run => bim
            .runs
            .iter()
            .find(|r| r.id == id)
            .map(|r| (format!("{} · {:.0}x{:.0}", r.name, r.width_mm, r.depth_mm), 0.0, 50.0)),
        BimElementKind::Wall => bim
            .walls
            .iter()
            .find(|w| w.id == id)
            .map(|w| (format!("{} · t{:.0}", w.name, w.thickness_mm), 25.0, 0.0)),
        BimElementKind::Slab => bim
            .slabs
            .iter()
            .find(|s| s.id == id)
            .map(|s| (format!("{} · t{:.0}", s.name, s.thickness_mm), 25.0, 0.0)),
        BimElementKind::Footing => bim
            .footings
            .iter()
            .find(|f| f.id == id)
            .map(|f| (format!("{} · {:.0}x{:.0}", f.name, f.width_mm, f.length_mm), 100.0, 100.0)),
    }
}

fn ortho_quick_edit_rects(rect: Rect) -> Option<(Rect, Rect, Rect, Rect)> {
    if rect.width() < 280.0 || rect.height() < 200.0 {
        return None;
    }
    let bar_w = (rect.width() - 28.0).min(248.0);
    let container = Rect::from_min_size(
        Pos2::new(rect.left() + 14.0, rect.bottom() - 40.0),
        Vec2::new(bar_w, 26.0),
    );
    let clear_r = Rect::from_min_size(
        Pos2::new(container.right() - 26.0, container.top() + 3.0),
        Vec2::new(22.0, 20.0),
    );
    let plus_r = Rect::from_min_size(
        Pos2::new(clear_r.left() - 26.0, container.top() + 3.0),
        Vec2::new(22.0, 20.0),
    );
    let minus_r = Rect::from_min_size(
        Pos2::new(plus_r.left() - 26.0, container.top() + 3.0),
        Vec2::new(22.0, 20.0),
    );
    Some((container, minus_r, plus_r, clear_r))
}

fn ortho_nav_button_rects(rect: Rect, mode: Ortho2DViewMode) -> Vec<(String, &'static str, Rect)> {
    let mut items: Vec<(String, &'static str, f32)> = vec![
        ("earth".to_string(), "Earth 3D", 64.0),
        ("plan".to_string(), "Plan", 42.0),
        ("elev_s".to_string(), "Elev S", 48.0),
        ("sec_x".to_string(), "Sec X", 44.0),
        ("sec_y".to_string(), "Sec Y", 44.0),
        ("uv".to_string(), "U-V", 32.0),
        ("dcr".to_string(), "DCR", 34.0),
        ("dims".to_string(), "Dims", 38.0),
        ("svg".to_string(), "SVG", 34.0),
        ("pack".to_string(), "Pack", 38.0),
        ("fit".to_string(), "Fit", 30.0),
    ];
    if mode == Ortho2DViewMode::FloorPlan {
        items.push(("lvl_prev".to_string(), "L-", 28.0));
        items.push(("lvl_next".to_string(), "L+", 28.0));
    } else if mode.is_section() {
        items.push(("cut_prev".to_string(), "-1m", 32.0));
        items.push(("cut_next".to_string(), "+1m", 32.0));
    }

    let gap = 4.0;
    let total_w: f32 =
        items.iter().map(|(_, _, w)| *w).sum::<f32>() + gap * (items.len().saturating_sub(1)) as f32;
    let mut x = (rect.right() - 14.0 - total_w).max(rect.left() + 14.0);
    let y = rect.top() + 14.0;
    let mut out = Vec::with_capacity(items.len());
    for (id, label, w) in items {
        if x + w > rect.right() - 8.0 {
            break;
        }
        out.push((id, label, Rect::from_min_size(Pos2::new(x, y), Vec2::new(w, 22.0))));
        x += w + gap;
    }
    out
}

impl UniversalCanvasState {
    /// Aligns the active orthographic Section plane (`SectionX` / `SectionY`) to the most recently
    /// authored `CanvasShapeKind::SectionMark` cut line in world coordinates (returns cut offset mm).
    pub fn sync_section_cut_from_last_section_mark(&mut self) -> Option<f64> {
        for ent in self.entities.iter().rev() {
            if let CanvasShapeKind::SectionMark { start_mm, end_mm, .. } = &ent.kind {
                let dx = (end_mm[0] - start_mm[0]).abs();
                let dy = (end_mm[1] - start_mm[1]).abs();
                let offset_mm = if dx >= dy {
                    self.ortho_2d.mode = Ortho2DViewMode::SectionX;
                    0.5 * (start_mm[1] + end_mm[1])
                } else {
                    self.ortho_2d.mode = Ortho2DViewMode::SectionY;
                    0.5 * (start_mm[0] + end_mm[0])
                };
                self.ortho_2d.section_cut_offset_mm = offset_mm;
                self.globe_mode = false;
                self.status_message = Some(format!(
                    "Synced {} cut plane to SectionMark ({:+.2} m)",
                    self.ortho_2d.mode.display_name(),
                    offset_mm * 0.001
                ));
                return Some(offset_mm);
            }
        }
        None
    }

    /// Computes the `(a_uv, b_uv, axis)` endpoints of the interactive section cut line shown in
    /// 2D `FloorPlan` mode in sheet-aligned `U-V` millimeters.
    pub(super) fn ortho_plan_section_line_endpoints_uv(
        &self,
        bim: &BimProject,
    ) -> ([f64; 2], [f64; 2], Ortho2DViewMode) {
        let (origin_mm, az_rad) = resolve_ortho_alignment_frame(
            self.ortho_2d.align_to_parcel,
            bim,
            self.active_site_parcel.as_ref(),
        );
        let mut min_u = f64::INFINITY;
        let mut max_u = f64::NEG_INFINITY;
        let mut min_v = f64::INFINITY;
        let mut max_v = f64::NEG_INFINITY;
        if let Some((lo, hi)) = bim.plan_extents_mm() {
            for corner in [
                [lo[0], lo[1]],
                [hi[0], lo[1]],
                [hi[0], hi[1]],
                [lo[0], hi[1]],
            ] {
                let uv = world_xy_to_sheet_uv(corner, origin_mm, az_rad);
                min_u = min_u.min(uv[0]);
                max_u = max_u.max(uv[0]);
                min_v = min_v.min(uv[1]);
                max_v = max_v.max(uv[1]);
            }
        }
        if let Some(p) = self.active_site_parcel.as_ref() {
            for &[ex, ey] in &p.local_enu_m {
                let uv = world_xy_to_sheet_uv([ex * 1000.0, ey * 1000.0], origin_mm, az_rad);
                min_u = min_u.min(uv[0]);
                max_u = max_u.max(uv[0]);
                min_v = min_v.min(uv[1]);
                max_v = max_v.max(uv[1]);
            }
        }
        if !min_u.is_finite() || !min_v.is_finite() {
            min_u = -6000.0;
            max_u = 12000.0;
            min_v = -6000.0;
            max_v = 12000.0;
        }
        let pad = 2500.0;
        let axis = if self.ortho_2d.section_line_axis == Ortho2DViewMode::SectionY {
            Ortho2DViewMode::SectionY
        } else {
            Ortho2DViewMode::SectionX
        };
        let off = self.ortho_2d.section_cut_offset_mm;
        if axis == Ortho2DViewMode::SectionY {
            ([off, min_v - pad], [off, max_v + pad], axis)
        } else {
            ([min_u - pad, off], [max_u + pad, off], axis)
        }
    }

    /// Hit-tests the interactive section cut line in 2D `FloorPlan` mode.
    /// Returns `Some(true)` when hitting either circular end handle, `Some(false)` when hitting
    /// the cut line shaft, or `None` when outside tolerance.
    pub(super) fn hit_test_ortho_section_line(
        &self,
        screen_pos: Pos2,
        rect: Rect,
        bim: &BimProject,
    ) -> Option<bool> {
        if self.ortho_2d.mode != Ortho2DViewMode::FloorPlan
            || !self.ortho_2d.show_section_line_in_plan
        {
            return None;
        }
        let (a_uv, b_uv, _) = self.ortho_plan_section_line_endpoints_uv(bim);
        let sa = self.ortho_2d.world_to_screen(rect, a_uv);
        let sb = self.ortho_2d.world_to_screen(rect, b_uv);
        if (screen_pos - sa).length() <= 15.0 || (screen_pos - sb).length() <= 15.0 {
            return Some(true);
        }
        let d = point_to_seg_dist_2d(
            [screen_pos.x as f64, screen_pos.y as f64],
            [sa.x as f64, sa.y as f64],
            [sb.x as f64, sb.y as f64],
        );
        if d <= 10.0 {
            Some(false)
        } else {
            None
        }
    }

    /// Handles clicks on the canvas-native top-right 2D View Switcher strip and bottom-left
    /// direct 2D Quick Edit capsule (zero `egui::Area`).
    pub(super) fn interact_ortho_2d_nav_hud(
        &mut self,
        ui: &Ui,
        rect: Rect,
        bim: &mut BimProject,
        members: &[StructuralMember],
    ) -> bool {
        if !self.ortho_2d.is_active() || rect.width() < 260.0 || rect.height() < 180.0 {
            return false;
        }
        let buttons = ortho_nav_button_rects(rect, self.ortho_2d.mode);
        let mut pointer_in = false;
        let max_lvl = bim.levels.len().saturating_sub(1);
        for (id, _lbl, br) in buttons {
            let resp = ui.interact(
                br,
                egui::Id::new(("eg_ortho_2d_nav_btn", id.as_str())),
                egui::Sense::click(),
            );
            if resp.hovered() {
                pointer_in = true;
            }
            if resp.clicked() {
                pointer_in = true;
                match id.as_str() {
                    "earth" => self.set_ortho_2d_view(Ortho2DViewMode::Earth3D, bim),
                    "plan" => self.set_ortho_2d_view(Ortho2DViewMode::FloorPlan, bim),
                    "elev_s" => self.set_ortho_2d_view(Ortho2DViewMode::ElevationSouth, bim),
                    "sec_x" => self.set_ortho_2d_view(Ortho2DViewMode::SectionX, bim),
                    "sec_y" => self.set_ortho_2d_view(Ortho2DViewMode::SectionY, bim),
                    "uv" => {
                        self.ortho_2d.align_to_parcel = !self.ortho_2d.align_to_parcel;
                        self.ortho_2d
                            .fit_to_bim(bim, self.active_site_parcel.as_ref(), rect);
                        let (_, az_rad) = resolve_ortho_alignment_frame(
                            self.ortho_2d.align_to_parcel,
                            bim,
                            self.active_site_parcel.as_ref(),
                        );
                        self.status_message = Some(if self.ortho_2d.align_to_parcel {
                            format!(
                                "Parcel U-V ortho alignment ON ({:+.1}°)",
                                az_rad.to_degrees()
                            )
                        } else {
                            "Parcel U-V ortho alignment OFF (World ENU)".to_string()
                        });
                    }
                    "dcr" => self.ortho_2d.show_dcr_colors = !self.ortho_2d.show_dcr_colors,
                    "dims" => {
                        self.ortho_2d.show_auto_dimensions = !self.ortho_2d.show_auto_dimensions;
                    }
                    "svg" => {
                        let svg = render_ortho_2d_sheet_svg(
                            bim,
                            &self.ortho_2d,
                            members,
                            self.active_site_parcel.as_ref(),
                            &self.entities,
                        );
                        let slug = self.ortho_2d.mode.short_label().to_ascii_lowercase().replace(' ', "_");
                        let fname = format!("eigengraph_{slug}_a3.svg");
                        let _ = crate::core::web_bridge::save_text_file(&fname, &svg, "image/svg+xml");
                        self.status_message = Some(format!("Exported pure-vector A3 SVG: {fname}"));
                    }
                    "pack" => {
                        let html = render_ortho_2d_sheet_pack_html(
                            bim,
                            &self.ortho_2d,
                            members,
                            self.active_site_parcel.as_ref(),
                            &self.entities,
                        );
                        let fname = "eigengraph_2d_pack_a3.html";
                        let _ = crate::core::web_bridge::save_text_file(fname, &html, "text/html");
                        self.status_message = Some(format!(
                            "Exported 7-sheet pure-vector A3 Pack: {fname} ({} bytes)",
                            html.len()
                        ));
                    }
                    "fit" => {
                        self.ortho_2d
                            .fit_to_bim(bim, self.active_site_parcel.as_ref(), rect);
                    }
                    "lvl_prev" => {
                        self.ortho_2d.active_level_idx =
                            self.ortho_2d.active_level_idx.saturating_sub(1);
                    }
                    "lvl_next" => {
                        self.ortho_2d.active_level_idx =
                            (self.ortho_2d.active_level_idx + 1).min(max_lvl);
                    }
                    "cut_prev" => self.ortho_2d.section_cut_offset_mm -= 1000.0,
                    "cut_next" => self.ortho_2d.section_cut_offset_mm += 1000.0,
                    _ => {}
                }
            }
        }

        // Bottom-left direct 2D quick-edit strip when a BIM element is selected
        if let Some(target) = self.highlighted_bim_element {
            if let Some((_, step_w, step_d)) = describe_selected_bim_element(bim, target) {
                if let Some((bar_r, minus_r, plus_r, clear_r)) = ortho_quick_edit_rects(rect) {
                    if ui.rect_contains_pointer(bar_r) {
                        pointer_in = true;
                    }
                    let r_minus = ui.interact(
                        minus_r,
                        egui::Id::new("eg_ortho_quick_edit_minus"),
                        egui::Sense::click(),
                    );
                    let r_plus = ui.interact(
                        plus_r,
                        egui::Id::new("eg_ortho_quick_edit_plus"),
                        egui::Sense::click(),
                    );
                    let r_clear = ui.interact(
                        clear_r,
                        egui::Id::new("eg_ortho_quick_edit_clear"),
                        egui::Sense::click(),
                    );
                    if r_minus.hovered() || r_plus.hovered() || r_clear.hovered() {
                        pointer_in = true;
                    }
                    if r_minus.clicked() {
                        pointer_in = true;
                        if let Some(msg) =
                            quick_resize_bim_element_mm(bim, target, -step_w, -step_d)
                        {
                            self.webgpu_earth.bim_dirty_cache.invalidate_all();
                            self.earth_fem_cache.clear();
                            self.status_message = Some(msg);
                        }
                    } else if r_plus.clicked() {
                        pointer_in = true;
                        if let Some(msg) =
                            quick_resize_bim_element_mm(bim, target, step_w, step_d)
                        {
                            self.webgpu_earth.bim_dirty_cache.invalidate_all();
                            self.earth_fem_cache.clear();
                            self.status_message = Some(msg);
                        }
                    } else if r_clear.clicked() {
                        pointer_in = true;
                        self.clear_bim_selection();
                    }
                }
            }
        }
        pointer_in
    }

    /// Renders the dedicated pure-vector 2D Floor Plan, Elevation, or Section sheet backdrop.
    pub(super) fn paint_ortho_2d_sheet(
        &self,
        painter: &egui::Painter,
        rect: Rect,
        theme: &MacTheme,
        bim: &BimProject,
        members: &[StructuralMember],
        active_pillar: NavigationPillar,
    ) {
        let clip = painter.with_clip_rect(rect);
        let sheet_bg = if theme.is_dark() {
            Color32::from_rgb(13, 18, 28)
        } else {
            Color32::from_rgb(249, 250, 252)
        };
        clip.rect_filled(rect, CornerRadius::ZERO, sheet_bg);

        let to_screen = |pt: [f64; 2]| self.ortho_2d.world_to_screen(rect, pt);

        // 1. Exact orthographic drafting grid
        let step = self.grid_spacing_mm.max(500.0);
        let tl = self.ortho_2d.screen_to_world(rect, rect.min);
        let br = self.ortho_2d.screen_to_world(rect, rect.max);
        let min_x = (tl[0].min(br[0]) / step).floor() as i64 - 1;
        let max_x = (tl[0].max(br[0]) / step).ceil() as i64 + 1;
        let min_y = (tl[1].min(br[1]) / step).floor() as i64 - 1;
        let max_y = (tl[1].max(br[1]) / step).ceil() as i64 + 1;

        let minor_col = if theme.is_dark() {
            Color32::from_rgba_unmultiplied(80, 108, 148, 22)
        } else {
            Color32::from_rgba_unmultiplied(148, 163, 184, 48)
        };
        let major_col = if theme.is_dark() {
            Color32::from_rgba_unmultiplied(100, 138, 188, 44)
        } else {
            Color32::from_rgba_unmultiplied(100, 116, 139, 76)
        };
        if (max_x - min_x) <= 140 {
            for ix in min_x..=max_x {
                let x = ix as f64 * step;
                let col = if ix % 5 == 0 { major_col } else { minor_col };
                clip.line_segment(
                    [to_screen([x, min_y as f64 * step]), to_screen([x, max_y as f64 * step])],
                    Stroke::new(0.65, col),
                );
            }
        }
        if (max_y - min_y) <= 140 {
            for iy in min_y..=max_y {
                let y = iy as f64 * step;
                let col = if iy % 5 == 0 { major_col } else { minor_col };
                clip.line_segment(
                    [to_screen([min_x as f64 * step, y]), to_screen([max_x as f64 * step, y])],
                    Stroke::new(0.65, col),
                );
            }
        }

        // Origin axes
        let o = to_screen([0.0, 0.0]);
        clip.line_segment([o, o + Vec2::new(34.0, 0.0)], Stroke::new(1.5, theme.accent_red));
        clip.line_segment([o, o - Vec2::new(0.0, 34.0)], Stroke::new(1.5, theme.accent_green));
        clip.circle_filled(o, 2.8, theme.accent_blue);

        if self.ortho_2d.mode == Ortho2DViewMode::FloorPlan {
            self.paint_ortho_floor_plan_contents(&clip, rect, theme, bim, members, active_pillar, &to_screen);
        } else {
            self.paint_ortho_elev_sec_contents(&clip, rect, theme, bim, members, active_pillar, &to_screen);
        }

        // Top-left Sheet Header Badge + Metric Scale Bar
        let (_, az_rad) = resolve_ortho_alignment_frame(
            self.ortho_2d.align_to_parcel,
            bim,
            self.active_site_parcel.as_ref(),
        );
        let align_suffix = if self.ortho_2d.align_to_parcel && az_rad.abs() >= 1e-6 {
            format!(" · U-V {:+.1}°", az_rad.to_degrees())
        } else {
            String::new()
        };
        let header_txt = match self.ortho_2d.mode {
            Ortho2DViewMode::FloorPlan => {
                let (_, lname, elev) = self.ortho_2d.resolved_active_level(bim);
                format!(
                    "{} · {} ({:+.2} m){align_suffix}",
                    self.ortho_2d.mode.display_name(),
                    lname,
                    elev * 0.001
                )
            }
            Ortho2DViewMode::SectionX => format!(
                "{} · Y = {:+.1} m{align_suffix}",
                self.ortho_2d.mode.display_name(),
                self.ortho_2d.section_cut_offset_mm * 0.001
            ),
            Ortho2DViewMode::SectionY => format!(
                "{} · X = {:+.1} m{align_suffix}",
                self.ortho_2d.mode.display_name(),
                self.ortho_2d.section_cut_offset_mm * 0.001
            ),
            other => format!("{}{align_suffix}", other.display_name()),
        };
        let mpp = (0.001 / self.ortho_2d.px_per_mm.max(1e-4)).max(1e-4);
        let (_, bar_px, scale_lbl) = crate::core::gis::nice_metric_scale_bar(mpp, 100.0);
        let h_w = (header_txt.len() as f32 * 5.9 + 20.0)
            .max(bar_px + 72.0)
            .min((rect.width() - 28.0).max(120.0));
        let h_rect = Rect::from_min_size(Pos2::new(rect.left() + 14.0, rect.top() + 42.0), Vec2::new(h_w, 38.0));
        clip.rect_filled(h_rect, CornerRadius::same(7), theme.bg_card.gamma_multiply(0.88));
        clip.rect_stroke(
            h_rect,
            CornerRadius::same(7),
            Stroke::new(1.0, theme.border_subtle),
            StrokeKind::Inside,
        );
        clip.text(
            h_rect.left_top() + Vec2::new(9.0, 10.0),
            Align2::LEFT_CENTER,
            header_txt,
            egui::FontId::monospace(9.5),
            theme.text_primary,
        );
        let bx0 = h_rect.left() + 9.0;
        let bx1 = (bx0 + bar_px).min(h_rect.right() - 54.0);
        let by = h_rect.bottom() - 8.0;
        clip.line_segment([Pos2::new(bx0, by), Pos2::new(bx1, by)], Stroke::new(1.5, theme.accent_blue));
        clip.line_segment([Pos2::new(bx0, by - 3.5), Pos2::new(bx0, by + 0.5)], Stroke::new(1.5, theme.accent_blue));
        clip.line_segment([Pos2::new(bx1, by - 3.5), Pos2::new(bx1, by + 0.5)], Stroke::new(1.5, theme.accent_blue));
        clip.text(
            Pos2::new(bx1 + 6.0, by - 1.5),
            Align2::LEFT_CENTER,
            scale_lbl,
            egui::FontId::monospace(8.8),
            theme.text_muted,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn paint_ortho_floor_plan_contents(
        &self,
        clip: &egui::Painter,
        rect: Rect,
        theme: &MacTheme,
        bim: &BimProject,
        members: &[StructuralMember],
        active_pillar: NavigationPillar,
        to_screen: &impl Fn([f64; 2]) -> Pos2,
    ) {
        let mut sorted_lvls = bim.levels.clone();
        sorted_lvls.sort_by(|a, b| a.elevation_mm.total_cmp(&b.elevation_mm));
        let (lvl_id, _, lvl_elev) = self.ortho_2d.resolved_active_level(bim);
        let cut_z = lvl_elev + 1200.0;
        let active_idx = sorted_lvls
            .iter()
            .position(|l| l.id == lvl_id)
            .unwrap_or(0);
        let (origin_mm, az_rad) = resolve_ortho_alignment_frame(
            self.ortho_2d.align_to_parcel,
            bim,
            self.active_site_parcel.as_ref(),
        );
        let to_uv = |pt: [f64; 2]| world_xy_to_sheet_uv(pt, origin_mm, az_rad);
        let to_sheet = |pt: [f64; 2]| to_screen(to_uv(pt));

        // Site Parcel property boundary & buildable setback
        if let Some(ref parcel) = self.active_site_parcel {
            if parcel.local_enu_m.len() >= 3 {
                let pts: Vec<Pos2> = parcel
                    .local_enu_m
                    .iter()
                    .map(|&[ex, ey]| to_sheet([ex * 1000.0, ey * 1000.0]))
                    .collect();
                for i in 0..pts.len() {
                    clip.line_segment(
                        [pts[i], pts[(i + 1) % pts.len()]],
                        Stroke::new(2.0, theme.accent_green),
                    );
                }
            }
            if parcel.buildable_polygon_lat_lon.len() >= 3 {
                let sb: Vec<Pos2> = parcel
                    .buildable_polygon_lat_lon
                    .iter()
                    .map(|&(la, lo)| {
                        let mm = SlippyMapState::lat_lon_to_world_mm(parcel.anchor_lat_lon, la, lo);
                        to_sheet(mm)
                    })
                    .collect();
                for i in 0..sb.len() {
                    clip.line_segment(
                        [sb[i], sb[(i + 1) % sb.len()]],
                        Stroke::new(1.2, theme.accent_orange.gamma_multiply(0.8)),
                    );
                }
            }
        }

        // Halftone underlay of the level directly below
        if self.ortho_2d.show_underlay_below && active_idx > 0 {
            let below_id = sorted_lvls[active_idx - 1].id;
            let below_col = theme.text_muted.gamma_multiply(0.24);
            for r in &bim.runs {
                if r.level_id == below_id {
                    clip.line_segment(
                        [to_sheet([r.start.0, r.start.1]), to_sheet([r.end.0, r.end.1])],
                        Stroke::new(1.0, below_col),
                    );
                }
            }
            for w in &bim.walls {
                if w.base_level_id == below_id {
                    clip.line_segment(
                        [to_sheet([w.start.0, w.start.1]), to_sheet([w.end.0, w.end.1])],
                        Stroke::new(1.2, below_col),
                    );
                }
            }
        }

        // Structural Grid axes & bubbles
        for g in &bim.grids {
            let s0 = to_sheet([g.start.0, g.start.1]);
            let s1 = to_sheet([g.end.0, g.end.1]);
            clip.line_segment([s0, s1], Stroke::new(1.0, theme.accent_blue.gamma_multiply(0.45)));
            clip.circle_filled(s1, 9.5, theme.bg_card);
            clip.circle_stroke(s1, 9.5, Stroke::new(1.2, theme.accent_blue));
            clip.text(s1, Align2::CENTER_CENTER, &g.label, egui::FontId::monospace(9.5), theme.accent_blue);
        }

        // Level-scoped rooms
        for rm in &bim.rooms {
            if rm.level_id != lvl_id {
                continue;
            }
            let pts: Vec<Pos2> = rm.outer_ring.iter().map(|p| to_sheet([p.0, p.1])).collect();
            if pts.len() >= 3 {
                clip.add(egui::Shape::convex_polygon(
                    pts,
                    theme.accent_green.gamma_multiply(0.08),
                    Stroke::NONE,
                ));
            }
            let c = to_sheet([rm.seed_point.0, rm.seed_point.1]);
            clip.text(
                c,
                Align2::CENTER_CENTER,
                format!("{} ({:.0} m²)", rm.number, rm.area_m2),
                egui::FontId::proportional(9.5),
                theme.text_muted,
            );
        }

        // Footings (visible on foundation / lowest level)
        if active_idx == 0 {
            for ft in &bim.footings {
                let ring: Vec<Pos2> = ft.footprint_ring().into_iter().map(|p| to_sheet([p.0, p.1])).collect();
                clip.add(egui::Shape::convex_polygon(
                    ring,
                    theme.accent_orange.gamma_multiply(0.14),
                    Stroke::new(1.1, theme.accent_orange.gamma_multiply(0.6)),
                ));
            }
        }

        // Slabs on active level
        for sl in &bim.slabs {
            if sl.level_id != lvl_id || sl.boundary.len() < 3 {
                continue;
            }
            let pts: Vec<Pos2> = sl.boundary.iter().map(|p| to_sheet([p.0, p.1])).collect();
            clip.add(egui::Shape::convex_polygon(
                pts,
                theme.accent_blue.gamma_multiply(0.06),
                Stroke::new(1.0, theme.border_subtle),
            ));
        }

        // Beams / runs on active level
        let show_dcr =
            self.ortho_2d.show_dcr_colors || active_pillar == NavigationPillar::AnalysisSimulation;
        for r in &bim.runs {
            if r.level_id != lvl_id {
                continue;
            }
            let is_sel = self.highlighted_bim_element == Some((BimElementKind::Run, r.id));
            let col = if is_sel {
                Color32::from_rgb(56, 189, 248)
            } else if show_dcr {
                let util = self
                    .earth_fem_cache
                    .member_for_bim(BimElementKind::Run, r.id, members)
                    .map(|m| m.utilization)
                    .unwrap_or(0.45);
                dcr_color_egui(theme, util)
            } else {
                theme.accent_green.gamma_multiply(0.75)
            };
            let s0 = to_sheet([r.start.0, r.start.1]);
            let s1 = to_sheet([r.end.0, r.end.1]);
            clip.line_segment([s0, s1], Stroke::new(if is_sel { 4.2 } else { 2.0 }, col));
            if self.ortho_2d.show_member_tags && (s1 - s0).length() >= 48.0 {
                let mid = s0.lerp(s1, 0.5);
                clip.text(
                    mid + Vec2::new(0.0, -5.0),
                    Align2::CENTER_BOTTOM,
                    format!("{} {:.0}×{:.0}", r.name, r.width_mm, r.depth_mm),
                    egui::FontId::monospace(8.0),
                    theme.text_secondary,
                );
            }
        }

        // Walls spanning cut plane
        for w in &bim.walls {
            let z0 = bim.level_elevation(w.base_level_id);
            let z1 = w
                .top_level_id
                .map(|id| bim.level_elevation(id))
                .unwrap_or(z0 + w.unconnected_height_mm.max(2000.0));
            if cut_z < z0.min(z1) - 100.0 || cut_z > z0.max(z1) + 100.0 {
                continue;
            }
            let is_sel = self.highlighted_bim_element == Some((BimElementKind::Wall, w.id));
            let ring: Vec<Pos2> = w.footprint_ring().into_iter().map(|p| to_sheet([p.0, p.1])).collect();
            let fill = if is_sel {
                Color32::from_rgb(56, 189, 248).gamma_multiply(0.6)
            } else if show_dcr {
                let util = self
                    .earth_fem_cache
                    .member_for_bim(BimElementKind::Wall, w.id, members)
                    .map(|m| m.utilization)
                    .unwrap_or(0.42);
                dcr_color_egui(theme, util)
            } else if theme.is_dark() {
                Color32::from_rgb(72, 88, 112)
            } else {
                Color32::from_rgb(148, 163, 184)
            };
            clip.add(egui::Shape::convex_polygon(
                ring,
                fill.gamma_multiply(0.85),
                Stroke::new(if is_sel { 2.2 } else { 1.4 }, theme.text_primary.gamma_multiply(0.85)),
            ));
        }

        // Columns spanning cut plane
        for col in &bim.columns {
            let z0 = bim.level_elevation(col.base_level_id);
            let z1 = bim.level_elevation(col.top_level_id);
            if cut_z < z0.min(z1) - 100.0 || cut_z > z0.max(z1) + 100.0 {
                continue;
            }
            let is_sel = self.highlighted_bim_element == Some((BimElementKind::Column, col.id));
            let ring: Vec<Pos2> = col.footprint_ring().into_iter().map(|p| to_sheet([p.0, p.1])).collect();
            let fill = if is_sel {
                Color32::from_rgb(56, 189, 248)
            } else if show_dcr {
                let util = self
                    .earth_fem_cache
                    .member_for_bim(BimElementKind::Column, col.id, members)
                    .map(|m| m.utilization)
                    .unwrap_or(0.45);
                dcr_color_egui(theme, util).gamma_multiply(0.88)
            } else {
                theme.accent_blue.gamma_multiply(0.82)
            };
            clip.add(egui::Shape::convex_polygon(
                ring,
                fill,
                Stroke::new(if is_sel { 2.2 } else { 1.4 }, theme.text_primary),
            ));
            let cp = to_sheet([col.pos.0, col.pos.1]);
            if self.ortho_2d.show_member_tags && rect.expand(12.0).contains(cp) {
                let lbl = if self.ortho_2d.px_per_mm >= 0.014 {
                    format!("{} ({:.0}×{:.0})", col.name, col.width_mm, col.depth_mm)
                } else {
                    col.name.clone()
                };
                clip.text(
                    cp + Vec2::new(0.0, -10.0),
                    Align2::CENTER_BOTTOM,
                    lbl,
                    egui::FontId::monospace(8.5),
                    theme.text_secondary,
                );
            }
        }

        // Rotated True-North compass indicator when aligned to parcel/grid U-V frame
        if self.ortho_2d.align_to_parcel && az_rad.abs() >= 1e-6 {
            let nc = Pos2::new(rect.left() + 30.0, rect.top() + 104.0);
            let nr = 14.0_f32;
            clip.circle_filled(nc, nr, theme.bg_card.gamma_multiply(0.88));
            clip.circle_stroke(nc, nr, Stroke::new(1.0, theme.border_subtle));
            let ndir = Vec2::new(az_rad.sin() as f32, -(az_rad.cos() as f32));
            let tip = nc + ndir * (nr - 2.5);
            clip.line_segment([nc, tip], Stroke::new(1.8, theme.accent_red));
            clip.circle_filled(tip, 2.2, theme.accent_red);
            clip.text(
                nc + Vec2::new(0.0, nr + 7.5),
                Align2::CENTER_CENTER,
                format!("N {:+.1}°", az_rad.to_degrees()),
                egui::FontId::monospace(7.6),
                theme.text_secondary,
            );
        }

        // Interactive live section cut line (`X-X` or `Y-Y`) in 2D Floor Plan
        if self.ortho_2d.show_section_line_in_plan {
            let (a_uv, b_uv, axis) = self.ortho_plan_section_line_endpoints_uv(bim);
            let sa = to_screen(a_uv);
            let sb = to_screen(b_uv);
            let sec_col = if self.ortho_2d.dragging_section_line {
                Color32::from_rgb(245, 158, 11)
            } else {
                Color32::from_rgb(14, 165, 233)
            };
            let total_len = (sb - sa).length();
            if total_len > 8.0 {
                let dir = (sb - sa) / total_len;
                let mut pos_d = 0.0_f32;
                while pos_d < total_len {
                    let end_d = (pos_d + 10.0).min(total_len);
                    clip.line_segment(
                        [sa + dir * pos_d, sa + dir * end_d],
                        Stroke::new(2.0, sec_col),
                    );
                    pos_d += 16.0;
                }
            }
            let handle_lbl = if axis == Ortho2DViewMode::SectionY { "Y" } else { "X" };
            for h_pt in [sa, sb] {
                clip.circle_filled(h_pt, 10.5, theme.bg_card);
                clip.circle_stroke(h_pt, 10.5, Stroke::new(1.8, sec_col));
                clip.text(
                    h_pt,
                    Align2::CENTER_CENTER,
                    handle_lbl,
                    egui::FontId::monospace(9.0),
                    sec_col,
                );
            }
            let view_n = if axis == Ortho2DViewMode::SectionY {
                Vec2::new(1.0, 0.0)
            } else {
                Vec2::new(0.0, -1.0)
            };
            for h_pt in [sa, sb] {
                let tri = vec![
                    h_pt + view_n * 15.0,
                    h_pt + view_n * 10.0 + Vec2::new(-view_n.y, view_n.x) * 4.5,
                    h_pt + view_n * 10.0 - Vec2::new(-view_n.y, view_n.x) * 4.5,
                ];
                clip.add(egui::Shape::convex_polygon(tri, sec_col, Stroke::NONE));
            }
            let mid = sa.lerp(sb, 0.5);
            let tag = if axis == Ortho2DViewMode::SectionY {
                format!("Y-Y · X={:+.1}m", self.ortho_2d.section_cut_offset_mm * 0.001)
            } else {
                format!("X-X · Y={:+.1}m", self.ortho_2d.section_cut_offset_mm * 0.001)
            };
            clip.text(
                mid + view_n * 9.0,
                Align2::CENTER_BOTTOM,
                tag,
                egui::FontId::monospace(8.2),
                sec_col,
            );
        }

        // Automatic exterior bay & overall span dimensions (Plan, in aligned U-V frame)
        if self.ortho_2d.show_auto_dimensions {
            let mut gxs: Vec<f64> = Vec::new();
            let mut gys: Vec<f64> = Vec::new();
            for g in &bim.grids {
                let g0 = to_uv([g.start.0, g.start.1]);
                let g1 = to_uv([g.end.0, g.end.1]);
                if (g1[0] - g0[0]).abs() < (g1[1] - g0[1]).abs() * 0.25 {
                    gxs.push(0.5 * (g0[0] + g1[0]));
                } else if (g1[1] - g0[1]).abs() < (g1[0] - g0[0]).abs() * 0.25 {
                    gys.push(0.5 * (g0[1] + g1[1]));
                }
            }
            if gxs.is_empty() {
                gxs = bim.columns.iter().map(|c| to_uv([c.pos.0, c.pos.1])[0]).collect();
            }
            if gys.is_empty() {
                gys = bim.columns.iter().map(|c| to_uv([c.pos.0, c.pos.1])[1]).collect();
            }
            let xs = cluster_coords_mm(&gxs, 250.0);
            let ys = cluster_coords_mm(&gys, 250.0);
            let dim_col = theme.text_secondary.gamma_multiply(0.85);
            if xs.len() >= 2 && !ys.is_empty() {
                let y_ref = *ys.last().unwrap();
                let dy = to_screen([0.0, y_ref]).y - 26.0;
                for w in xs.windows(2) {
                    let ax = to_screen([w[0], y_ref]).x;
                    let bx = to_screen([w[1], y_ref]).x;
                    clip.line_segment([Pos2::new(ax, dy), Pos2::new(bx, dy)], Stroke::new(0.9, dim_col));
                    clip.line_segment([Pos2::new(ax, dy - 3.5), Pos2::new(ax, dy + 3.5)], Stroke::new(0.9, dim_col));
                    clip.line_segment([Pos2::new(bx, dy - 3.5), Pos2::new(bx, dy + 3.5)], Stroke::new(0.9, dim_col));
                    clip.text(
                        Pos2::new(0.5 * (ax + bx), dy - 4.0),
                        Align2::CENTER_BOTTOM,
                        format!("{:.2} m", (w[1] - w[0]) * 0.001),
                        egui::FontId::monospace(8.2),
                        dim_col,
                    );
                }
                let ax = to_screen([xs[0], y_ref]).x;
                let bx = to_screen([*xs.last().unwrap(), y_ref]).x;
                let dy2 = dy - 16.0;
                clip.line_segment([Pos2::new(ax, dy2), Pos2::new(bx, dy2)], Stroke::new(1.1, theme.text_primary));
                clip.text(
                    Pos2::new(0.5 * (ax + bx), dy2 - 3.5),
                    Align2::CENTER_BOTTOM,
                    format!("TOTAL {:.2} m", (xs.last().unwrap() - xs[0]) * 0.001),
                    egui::FontId::monospace(8.6),
                    theme.text_primary,
                );
            }
            if ys.len() >= 2 && !xs.is_empty() {
                let x_ref = xs[0];
                let dx = to_screen([x_ref, 0.0]).x - 28.0;
                for w in ys.windows(2) {
                    let ay = to_screen([x_ref, w[0]]).y;
                    let by = to_screen([x_ref, w[1]]).y;
                    clip.line_segment([Pos2::new(dx, ay), Pos2::new(dx, by)], Stroke::new(0.9, dim_col));
                    clip.line_segment([Pos2::new(dx - 3.5, ay), Pos2::new(dx + 3.5, ay)], Stroke::new(0.9, dim_col));
                    clip.line_segment([Pos2::new(dx - 3.5, by), Pos2::new(dx + 3.5, by)], Stroke::new(0.9, dim_col));
                    clip.text(
                        Pos2::new(dx - 5.0, 0.5 * (ay + by)),
                        Align2::RIGHT_CENTER,
                        format!("{:.2} m", (w[1] - w[0]) * 0.001),
                        egui::FontId::monospace(8.2),
                        dim_col,
                    );
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn paint_ortho_elev_sec_contents(
        &self,
        clip: &egui::Painter,
        rect: Rect,
        theme: &MacTheme,
        bim: &BimProject,
        members: &[StructuralMember],
        active_pillar: NavigationPillar,
        to_screen: &impl Fn([f64; 2]) -> Pos2,
    ) {
        let proj = project_bim_elevation_or_section_aligned(
            bim,
            self.ortho_2d.mode,
            self.ortho_2d.section_cut_offset_mm,
            self.ortho_2d.section_depth_mm,
            self.active_site_parcel.as_ref(),
            self.ortho_2d.align_to_parcel,
        );

        // Ground grade line + hatch ticks
        let gy = to_screen([0.0, proj.ground_z_mm]).y;
        clip.line_segment(
            [Pos2::new(rect.left(), gy), Pos2::new(rect.right(), gy)],
            Stroke::new(2.0, theme.accent_green.gamma_multiply(0.75)),
        );
        let mut hx = rect.left() + 8.0;
        while hx < rect.right() {
            clip.line_segment(
                [Pos2::new(hx, gy), Pos2::new(hx - 6.0, gy + 7.0)],
                Stroke::new(0.9, theme.accent_green.gamma_multiply(0.4)),
            );
            hx += 16.0;
        }

        // Vertical structural grid axes
        for g in &proj.grid_axes {
            let gx = to_screen([g.coord_mm, 0.0]).x;
            clip.line_segment(
                [Pos2::new(gx, rect.top() + 86.0), Pos2::new(gx, rect.bottom() - 18.0)],
                Stroke::new(0.9, theme.accent_blue.gamma_multiply(0.35)),
            );
            let bc = Pos2::new(gx, rect.top() + 94.0);
            clip.circle_filled(bc, 9.5, theme.bg_card);
            clip.circle_stroke(bc, 9.5, Stroke::new(1.1, theme.accent_blue));
            clip.text(bc, Align2::CENTER_CENTER, &g.label, egui::FontId::monospace(9.0), theme.accent_blue);
        }

        // Horizontal level datum lines
        for d in &proj.level_datums {
            let ly = to_screen([0.0, d.elevation_mm]).y;
            clip.line_segment(
                [Pos2::new(rect.left() + 12.0, ly), Pos2::new(rect.right() - 12.0, ly)],
                Stroke::new(0.9, theme.accent_orange.gamma_multiply(0.42)),
            );
            let tri = vec![
                Pos2::new(rect.left() + 18.0, ly),
                Pos2::new(rect.left() + 12.0, ly - 6.0),
                Pos2::new(rect.left() + 24.0, ly - 6.0),
            ];
            clip.add(egui::Shape::convex_polygon(tri, theme.accent_orange, Stroke::NONE));
            clip.text(
                Pos2::new(rect.left() + 28.0, ly - 3.0),
                Align2::LEFT_BOTTOM,
                format!("{}  EL {:+.2} m", d.name, d.elevation_mm * 0.001),
                egui::FontId::monospace(9.0),
                theme.accent_orange,
            );
        }

        // Projected BIM structural members (cut elements poché bold on top)
        let show_dcr =
            self.ortho_2d.show_dcr_colors || active_pillar == NavigationPillar::AnalysisSimulation;
        for r in &proj.rects {
            let p0 = to_screen([r.min_h_mm, r.max_z_mm]);
            let p1 = to_screen([r.max_h_mm, r.min_z_mm]);
            let er = Rect::from_two_pos(p0, p1);
            let is_sel = self.highlighted_bim_element == Some((r.kind, r.id));
            let (base_fill, stroke_col, stroke_w) = if is_sel {
                (
                    Color32::from_rgb(56, 189, 248).gamma_multiply(0.68),
                    Color32::from_rgb(56, 189, 248),
                    2.6,
                )
            } else if show_dcr {
                let util = self
                    .earth_fem_cache
                    .member_for_bim(r.kind, r.id, members)
                    .map(|m| m.utilization)
                    .unwrap_or(0.45);
                let dc = dcr_color_egui(theme, util);
                (
                    dc.gamma_multiply(if r.is_cut { 0.65 } else { 0.34 }),
                    dc,
                    if r.is_cut { 2.0 } else { 1.0 },
                )
            } else {
                match r.kind {
                    BimElementKind::Column => (
                        if r.is_cut {
                            theme.accent_blue.gamma_multiply(0.55)
                        } else {
                            theme.accent_blue.gamma_multiply(0.22)
                        },
                        theme.text_primary,
                        if r.is_cut { 2.2 } else { 1.0 },
                    ),
                    BimElementKind::Wall => (
                        if r.is_cut {
                            Color32::from_rgb(100, 116, 139).gamma_multiply(0.72)
                        } else {
                            Color32::from_rgb(100, 116, 139).gamma_multiply(0.28)
                        },
                        theme.text_primary,
                        if r.is_cut { 2.1 } else { 0.9 },
                    ),
                    BimElementKind::Slab => (
                        if r.is_cut {
                            theme.accent_blue.gamma_multiply(0.45)
                        } else {
                            theme.accent_blue.gamma_multiply(0.18)
                        },
                        theme.text_primary,
                        if r.is_cut { 2.0 } else { 0.9 },
                    ),
                    BimElementKind::Run => (
                        if r.is_cut {
                            theme.accent_green.gamma_multiply(0.52)
                        } else {
                            theme.accent_green.gamma_multiply(0.24)
                        },
                        theme.accent_green,
                        if r.is_cut { 1.9 } else { 1.0 },
                    ),
                    BimElementKind::Footing => (
                        theme.accent_orange.gamma_multiply(if r.is_cut { 0.48 } else { 0.22 }),
                        theme.accent_orange,
                        if r.is_cut { 1.9 } else { 1.0 },
                    ),
                }
            };
            clip.rect_filled(er, CornerRadius::ZERO, base_fill);
            clip.rect_stroke(er, CornerRadius::ZERO, Stroke::new(stroke_w, stroke_col), StrokeKind::Inside);
            if self.ortho_2d.show_member_tags && er.width() >= 36.0 && er.height() >= 14.0 {
                clip.text(
                    er.center(),
                    Align2::CENTER_CENTER,
                    &r.label,
                    egui::FontId::monospace(8.0),
                    theme.text_primary,
                );
            }
        }

        // Automatic exterior bay spans (bottom) and story height chain (right)
        if self.ortho_2d.show_auto_dimensions {
            let dim_col = theme.text_secondary.gamma_multiply(0.85);
            let xs = cluster_coords_mm(
                &proj.grid_axes.iter().map(|g| g.coord_mm).collect::<Vec<_>>(),
                250.0,
            );
            if xs.len() >= 2 {
                let dim_y = (gy + 28.0).min(rect.bottom() - 32.0);
                for w in xs.windows(2) {
                    let ax = to_screen([w[0], 0.0]).x;
                    let bx = to_screen([w[1], 0.0]).x;
                    clip.line_segment([Pos2::new(ax, dim_y), Pos2::new(bx, dim_y)], Stroke::new(0.9, dim_col));
                    clip.line_segment([Pos2::new(ax, dim_y - 3.5), Pos2::new(ax, dim_y + 3.5)], Stroke::new(0.9, dim_col));
                    clip.line_segment([Pos2::new(bx, dim_y - 3.5), Pos2::new(bx, dim_y + 3.5)], Stroke::new(0.9, dim_col));
                    clip.text(
                        Pos2::new(0.5 * (ax + bx), dim_y - 3.5),
                        Align2::CENTER_BOTTOM,
                        format!("{:.2} m", (w[1] - w[0]) * 0.001),
                        egui::FontId::monospace(8.2),
                        dim_col,
                    );
                }
            }
            let ys = cluster_coords_mm(
                &proj.level_datums.iter().map(|d| d.elevation_mm).collect::<Vec<_>>(),
                150.0,
            );
            if ys.len() >= 2 {
                let dim_x = rect.right() - 56.0;
                for w in ys.windows(2) {
                    let ay = to_screen([0.0, w[0]]).y;
                    let by = to_screen([0.0, w[1]]).y;
                    clip.line_segment([Pos2::new(dim_x, ay), Pos2::new(dim_x, by)], Stroke::new(0.9, dim_col));
                    clip.line_segment([Pos2::new(dim_x - 3.5, ay), Pos2::new(dim_x + 3.5, ay)], Stroke::new(0.9, dim_col));
                    clip.line_segment([Pos2::new(dim_x - 3.5, by), Pos2::new(dim_x + 3.5, by)], Stroke::new(0.9, dim_col));
                    clip.text(
                        Pos2::new(dim_x + 5.0, 0.5 * (ay + by)),
                        Align2::LEFT_CENTER,
                        format!("{:.2}m", (w[1] - w[0]) * 0.001),
                        egui::FontId::monospace(8.0),
                        dim_col,
                    );
                }
                let ay = to_screen([0.0, ys[0]]).y;
                let by = to_screen([0.0, *ys.last().unwrap()]).y;
                let dx2 = rect.right() - 16.0;
                clip.line_segment([Pos2::new(dx2, ay), Pos2::new(dx2, by)], Stroke::new(1.1, theme.text_primary));
                clip.text(
                    Pos2::new(dx2 - 4.0, 0.5 * (ay + by)),
                    Align2::RIGHT_CENTER,
                    format!("H {:.2}m", (ys.last().unwrap() - ys[0]) * 0.001),
                    egui::FontId::monospace(8.2),
                    theme.text_primary,
                );
            }
        }
    }

    /// Renders the canvas-native top-right 2D View Switcher strip and bottom-left direct 2D
    /// Quick Edit capsule (zero `egui::Area`).
    pub(super) fn paint_ortho_2d_nav_hud(
        &self,
        painter: &egui::Painter,
        rect: Rect,
        theme: &MacTheme,
        bim: &BimProject,
    ) {
        if !self.ortho_2d.is_active() || rect.width() < 260.0 || rect.height() < 180.0 {
            return;
        }
        let clip = painter.with_clip_rect(rect);
        for (id, label, br) in ortho_nav_button_rects(rect, self.ortho_2d.mode) {
            let active = match id.as_str() {
                "plan" => self.ortho_2d.mode == Ortho2DViewMode::FloorPlan,
                "elev_s" => self.ortho_2d.mode == Ortho2DViewMode::ElevationSouth,
                "sec_x" => self.ortho_2d.mode == Ortho2DViewMode::SectionX,
                "sec_y" => self.ortho_2d.mode == Ortho2DViewMode::SectionY,
                "uv" => self.ortho_2d.align_to_parcel,
                "dcr" => self.ortho_2d.show_dcr_colors,
                "dims" => self.ortho_2d.show_auto_dimensions,
                _ => false,
            };
            let is_earth = id == "earth";
            let bg = if active {
                theme.accent_blue.gamma_multiply(0.28)
            } else if is_earth {
                theme.accent_green.gamma_multiply(0.22)
            } else {
                theme.bg_card.gamma_multiply(0.90)
            };
            let stroke_col = if active {
                theme.accent_blue
            } else if is_earth {
                theme.accent_green
            } else {
                theme.border_subtle
            };
            let fg = if active {
                theme.accent_blue
            } else if is_earth {
                theme.accent_green
            } else {
                theme.text_primary
            };
            clip.rect_filled(br, CornerRadius::same(6), bg);
            clip.rect_stroke(br, CornerRadius::same(6), Stroke::new(1.0, stroke_col), StrokeKind::Inside);
            clip.text(br.center(), Align2::CENTER_CENTER, label, egui::FontId::monospace(8.8), fg);
        }

        // Bottom-left direct 2D Quick Edit strip when a BIM element is selected
        if let Some(target) = self.highlighted_bim_element {
            if let Some((desc, step_w, step_d)) = describe_selected_bim_element(bim, target) {
                if let Some((bar_r, minus_r, plus_r, clear_r)) = ortho_quick_edit_rects(rect) {
                    let step_lbl = step_w.max(step_d);
                    clip.rect_filled(
                        bar_r,
                        CornerRadius::same(7),
                        theme.bg_card.gamma_multiply(0.94),
                    );
                    clip.rect_stroke(
                        bar_r,
                        CornerRadius::same(7),
                        Stroke::new(1.1, Color32::from_rgb(56, 189, 248)),
                        StrokeKind::Inside,
                    );
                    clip.text(
                        Pos2::new(bar_r.left() + 8.0, bar_r.center().y),
                        Align2::LEFT_CENTER,
                        format!("{desc} (±{step_lbl:.0})"),
                        egui::FontId::monospace(8.6),
                        theme.text_primary,
                    );
                    for (br, sym, col) in [
                        (minus_r, "-", theme.accent_orange),
                        (plus_r, "+", theme.accent_green),
                        (clear_r, "×", theme.text_muted),
                    ] {
                        clip.rect_filled(br, CornerRadius::same(5), col.gamma_multiply(0.18));
                        clip.rect_stroke(
                            br,
                            CornerRadius::same(5),
                            Stroke::new(0.9, col),
                            StrokeKind::Inside,
                        );
                        clip.text(
                            br.center(),
                            Align2::CENTER_CENTER,
                            sym,
                            egui::FontId::monospace(10.5),
                            col,
                        );
                    }
                }
            }
        }
    }
}
