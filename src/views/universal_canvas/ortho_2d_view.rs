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

/// Projects 3D BIM structural geometry onto an orthographic Elevation or Section sheet.
pub fn project_bim_elevation_or_section(
    bim: &BimProject,
    mode: Ortho2DViewMode,
    cut_offset_mm: f64,
    section_depth_mm: f64,
    _parcel: Option<&SiteParcelBoundary>,
) -> OrthoSectionProjection {
    let mut out = OrthoSectionProjection {
        mode,
        ground_z_mm: 0.0,
        ..Default::default()
    };
    if !mode.is_elevation() && !mode.is_section() {
        return out;
    }

    let map_xy = |x: f64, y: f64| -> (f64, f64) {
        match mode {
            Ortho2DViewMode::ElevationSouth => (x, y),
            Ortho2DViewMode::ElevationNorth => (-x, -y),
            Ortho2DViewMode::ElevationEast => (y, -x),
            Ortho2DViewMode::ElevationWest => (-y, x),
            Ortho2DViewMode::SectionX => (x, y - cut_offset_mm),
            Ortho2DViewMode::SectionY => (y, x - cut_offset_mm),
            _ => (x, y),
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
        let (h0, _) = map_xy(g.start.0, g.start.1);
        let (h1, _) = map_xy(g.end.0, g.end.1);
        let dh = (h1 - h0).abs();
        let dx = (g.end.0 - g.start.0).abs();
        let dy = (g.end.1 - g.start.1).abs();
        let total = dx.hypot(dy).max(1.0);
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

/// Persistent state for dedicated orthographic 2D Floor Plan, Elevation & Section sheets.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ortho2DViewState {
    pub mode: Ortho2DViewMode,
    pub active_level_idx: usize,
    #[serde(default = "default_true_ortho")]
    pub show_underlay_below: bool,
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
            let proj = project_bim_elevation_or_section(
                bim,
                self.mode,
                self.section_cut_offset_mm,
                self.section_depth_mm,
                parcel,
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
            if let Some((lo, hi)) = bim.plan_extents_mm() {
                min_x = lo[0];
                min_y = lo[1];
                max_x = hi[0];
                max_y = hi[1];
            }
            if let Some(p) = parcel {
                for &[ex, ey] in &p.local_enu_m {
                    min_x = min_x.min(ex * 1000.0);
                    max_x = max_x.max(ex * 1000.0);
                    min_y = min_y.min(ey * 1000.0);
                    max_y = max_y.max(ey * 1000.0);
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

fn ortho_nav_button_rects(rect: Rect, mode: Ortho2DViewMode) -> Vec<(String, &'static str, Rect)> {
    let mut items: Vec<(String, &'static str, f32)> = vec![
        ("earth".to_string(), "Earth 3D", 64.0),
        ("plan".to_string(), "Plan", 42.0),
        ("elev_s".to_string(), "Elev S", 48.0),
        ("sec_x".to_string(), "Sec X", 44.0),
        ("sec_y".to_string(), "Sec Y", 44.0),
        ("fit".to_string(), "Fit", 34.0),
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
    /// Handles clicks on the canvas-native top-right 2D View Switcher strip (zero `egui::Area`).
    pub(super) fn interact_ortho_2d_nav_hud(
        &mut self,
        ui: &Ui,
        rect: Rect,
        bim: &BimProject,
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
            self.paint_ortho_elev_sec_contents(&clip, rect, theme, bim, &to_screen);
        }

        // Top-left Sheet Header Badge + Metric Scale Bar
        let header_txt = match self.ortho_2d.mode {
            Ortho2DViewMode::FloorPlan => {
                let (_, lname, elev) = self.ortho_2d.resolved_active_level(bim);
                format!(
                    "{} · {} ({:+.2} m)",
                    self.ortho_2d.mode.display_name(),
                    lname,
                    elev * 0.001
                )
            }
            Ortho2DViewMode::SectionX => format!(
                "{} · Y = {:+.1} m",
                self.ortho_2d.mode.display_name(),
                self.ortho_2d.section_cut_offset_mm * 0.001
            ),
            Ortho2DViewMode::SectionY => format!(
                "{} · X = {:+.1} m",
                self.ortho_2d.mode.display_name(),
                self.ortho_2d.section_cut_offset_mm * 0.001
            ),
            other => other.display_name().to_string(),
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

        // Site Parcel property boundary & buildable setback
        if let Some(ref parcel) = self.active_site_parcel {
            if parcel.local_enu_m.len() >= 3 {
                let pts: Vec<Pos2> = parcel
                    .local_enu_m
                    .iter()
                    .map(|&[ex, ey]| to_screen([ex * 1000.0, ey * 1000.0]))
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
                        to_screen(mm)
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
                        [to_screen([r.start.0, r.start.1]), to_screen([r.end.0, r.end.1])],
                        Stroke::new(1.0, below_col),
                    );
                }
            }
            for w in &bim.walls {
                if w.base_level_id == below_id {
                    clip.line_segment(
                        [to_screen([w.start.0, w.start.1]), to_screen([w.end.0, w.end.1])],
                        Stroke::new(1.2, below_col),
                    );
                }
            }
        }

        // Structural Grid axes & bubbles
        for g in &bim.grids {
            let s0 = to_screen([g.start.0, g.start.1]);
            let s1 = to_screen([g.end.0, g.end.1]);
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
            let pts: Vec<Pos2> = rm.outer_ring.iter().map(|p| to_screen([p.0, p.1])).collect();
            if pts.len() >= 3 {
                clip.add(egui::Shape::convex_polygon(
                    pts,
                    theme.accent_green.gamma_multiply(0.08),
                    Stroke::NONE,
                ));
            }
            let c = to_screen([rm.seed_point.0, rm.seed_point.1]);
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
                let ring: Vec<Pos2> = ft.footprint_ring().into_iter().map(|p| to_screen([p.0, p.1])).collect();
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
            let pts: Vec<Pos2> = sl.boundary.iter().map(|p| to_screen([p.0, p.1])).collect();
            clip.add(egui::Shape::convex_polygon(
                pts,
                theme.accent_blue.gamma_multiply(0.06),
                Stroke::new(1.0, theme.border_subtle),
            ));
        }

        // Beams / runs on active level
        for r in &bim.runs {
            if r.level_id != lvl_id {
                continue;
            }
            let is_sel = self.highlighted_bim_element == Some((BimElementKind::Run, r.id));
            let col = if is_sel {
                Color32::from_rgb(56, 189, 248)
            } else if active_pillar == NavigationPillar::AnalysisSimulation {
                let util = self
                    .earth_fem_cache
                    .member_for_bim(BimElementKind::Run, r.id, members)
                    .map(|m| m.utilization)
                    .unwrap_or(0.45);
                if util >= 0.85 {
                    theme.accent_red
                } else if util >= 0.65 {
                    theme.accent_orange
                } else {
                    theme.accent_green
                }
            } else {
                theme.accent_green.gamma_multiply(0.75)
            };
            clip.line_segment(
                [to_screen([r.start.0, r.start.1]), to_screen([r.end.0, r.end.1])],
                Stroke::new(if is_sel { 4.2 } else { 2.0 }, col),
            );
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
            let ring: Vec<Pos2> = w.footprint_ring().into_iter().map(|p| to_screen([p.0, p.1])).collect();
            let fill = if is_sel {
                Color32::from_rgb(56, 189, 248).gamma_multiply(0.6)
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
            let ring: Vec<Pos2> = col.footprint_ring().into_iter().map(|p| to_screen([p.0, p.1])).collect();
            let fill = if is_sel {
                Color32::from_rgb(56, 189, 248)
            } else if active_pillar == NavigationPillar::AnalysisSimulation {
                let util = self
                    .earth_fem_cache
                    .member_for_bim(BimElementKind::Column, col.id, members)
                    .map(|m| m.utilization)
                    .unwrap_or(0.45);
                if util >= 0.85 {
                    theme.accent_red.gamma_multiply(0.88)
                } else if util >= 0.65 {
                    theme.accent_orange.gamma_multiply(0.88)
                } else {
                    theme.accent_green.gamma_multiply(0.88)
                }
            } else {
                theme.accent_blue.gamma_multiply(0.82)
            };
            clip.add(egui::Shape::convex_polygon(
                ring,
                fill,
                Stroke::new(if is_sel { 2.2 } else { 1.4 }, theme.text_primary),
            ));
            let cp = to_screen([col.pos.0, col.pos.1]);
            if rect.expand(12.0).contains(cp) {
                clip.text(
                    cp + Vec2::new(0.0, -10.0),
                    Align2::CENTER_BOTTOM,
                    &col.name,
                    egui::FontId::monospace(8.5),
                    theme.text_secondary,
                );
            }
        }
    }

    fn paint_ortho_elev_sec_contents(
        &self,
        clip: &egui::Painter,
        rect: Rect,
        theme: &MacTheme,
        bim: &BimProject,
        to_screen: &impl Fn([f64; 2]) -> Pos2,
    ) {
        let proj = project_bim_elevation_or_section(
            bim,
            self.ortho_2d.mode,
            self.ortho_2d.section_cut_offset_mm,
            self.ortho_2d.section_depth_mm,
            self.active_site_parcel.as_ref(),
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
        for r in &proj.rects {
            let p0 = to_screen([r.min_h_mm, r.max_z_mm]);
            let p1 = to_screen([r.max_h_mm, r.min_z_mm]);
            let er = Rect::from_two_pos(p0, p1);
            let (base_fill, stroke_col, stroke_w) = match r.kind {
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
            };
            clip.rect_filled(er, CornerRadius::ZERO, base_fill);
            clip.rect_stroke(er, CornerRadius::ZERO, Stroke::new(stroke_w, stroke_col), StrokeKind::Inside);
        }
    }

    /// Renders the canvas-native top-right 2D View Switcher strip (zero `egui::Area`).
    pub(super) fn paint_ortho_2d_nav_hud(
        &self,
        painter: &egui::Painter,
        rect: Rect,
        theme: &MacTheme,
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
    }
}
