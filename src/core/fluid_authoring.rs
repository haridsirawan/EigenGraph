//! fluid_authoring.rs — Fluid BIM Stage 2 (`v1.0.1`): Cities: Skylines 2-Grade Direct-Manipulation Kernel.
//!
//! Pure-Rust, WASM-safe authoring state, magnetic multi-snap solver, translucent Ghost Preview
//! generator (with clash/unsupported/cost/carbon deltas), compact Floating Cursor HUD Pill,
//! `PageUp`/`PageDown` elevation stepper, Grid/Bay Fill parametric generator, Upgrade/Replace Brush,
//! and Smart Bulldoze load-path dependency preview — 100% compiled into native IFCX & `BimProject`.

use crate::core::bim::{
    swept_ribbon_ring, BimColumn, BimProject, BimRun, BimSlab, RunCategory, RunJustify,
};
use crate::core::bim_topology::{
    AlignmentCurve, BimTopologyGraph, BulldozeDependencyReport, TopologyElementRef, WallJustify,
    DEFAULT_JUNCTION_WELD_TOL_MM,
};
use crate::core::geom::P2;
use serde::{Deserialize, Serialize};

/// Unified 6-mode authoring palette shared across walls, beams, braces, MEP runs, and corridors.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum FluidDrawMode {
    #[default]
    Straight,
    /// Three-click circular arc (`start -> mid -> end`).
    SimpleCurve,
    /// Quadratic Bézier spline (`start -> control -> end`).
    ComplexBezier,
    /// Multi-segment continuous chain until `Esc` or right-click.
    ContinuousChain,
    /// Drag-rectangle bay fill spawning columns, beams, and slab automatically.
    GridBayFill,
    /// Click or swipe existing elements to upgrade profile, material, or thickness.
    UpgradeReplace,
}

impl FluidDrawMode {
    pub const ALL: [Self; 6] = [
        Self::Straight,
        Self::SimpleCurve,
        Self::ComplexBezier,
        Self::ContinuousChain,
        Self::GridBayFill,
        Self::UpgradeReplace,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Straight => "Straight",
            Self::SimpleCurve => "Simple Curve",
            Self::ComplexBezier => "Bezier",
            Self::ContinuousChain => "Chain",
            Self::GridBayFill => "Bay Fill",
            Self::UpgradeReplace => "Upgrade",
        }
    }

    pub fn short_chip(self) -> &'static str {
        match self {
            Self::Straight => "Line",
            Self::SimpleCurve => "Arc",
            Self::ComplexBezier => "Curve",
            Self::ContinuousChain => "Chain",
            Self::GridBayFill => "Bay",
            Self::UpgradeReplace => "Upg",
        }
    }

    pub fn cycle_next(self) -> Self {
        match self {
            Self::Straight => Self::SimpleCurve,
            Self::SimpleCurve => Self::ComplexBezier,
            Self::ComplexBezier => Self::ContinuousChain,
            Self::ContinuousChain => Self::GridBayFill,
            Self::GridBayFill => Self::UpgradeReplace,
            Self::UpgradeReplace => Self::Straight,
        }
    }
}

/// Magnetic snap glyph shown inside the compact Cursor HUD Pill.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FluidSnapGlyph {
    None,
    Grid,
    Endpoint,
    Midpoint,
    Center,
    Perpendicular,
    Parallel,
    AngleLock,
}

impl FluidSnapGlyph {
    pub fn badge(self) -> &'static str {
        match self {
            Self::None => "",
            Self::Grid => "SG",
            Self::Endpoint => "SE",
            Self::Midpoint => "SM",
            Self::Center => "SC",
            Self::Perpendicular => "⊥",
            Self::Parallel => "∥",
            Self::AngleLock => "∠",
        }
    }
}

/// User-toggleable magnetic snap configuration (hold `Alt` to bypass temporarily).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct FluidSnapConfig {
    pub enabled: bool,
    pub grid_spacing_mm: f64,
    pub snap_endpoints: bool,
    pub snap_midpoints: bool,
    pub snap_centers: bool,
    pub snap_angles_deg: f64,
    pub snap_perp_parallel: bool,
    pub snap_radius_mm: f64,
}

impl Default for FluidSnapConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            grid_spacing_mm: 500.0,
            snap_endpoints: true,
            snap_midpoints: true,
            snap_centers: true,
            snap_angles_deg: 15.0,
            snap_perp_parallel: true,
            snap_radius_mm: 450.0,
        }
    }
}

/// Resolved snap coordinate plus diagnostic glyph and guide metadata.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct FluidSnapResult {
    pub point: P2,
    pub glyph: FluidSnapGlyph,
    pub angle_deg: Option<f64>,
    pub length_mm: Option<f64>,
}

/// Evaluates magnetic multi-snap against project endpoints, midpoints, columns, angle guides, and grid.
pub fn evaluate_fluid_snap(
    raw_pt: P2,
    anchor: Option<P2>,
    project: &BimProject,
    cfg: &FluidSnapConfig,
    alt_bypass: bool,
) -> FluidSnapResult {
    let base_angle = anchor.map(|a| {
        let d = raw_pt - a;
        d.1.atan2(d.0).to_degrees()
    });
    let base_len = anchor.map(|a| a.dist(raw_pt));

    if !cfg.enabled || alt_bypass {
        return FluidSnapResult {
            point: raw_pt,
            glyph: FluidSnapGlyph::None,
            angle_deg: base_angle,
            length_mm: base_len,
        };
    }

    let r = cfg.snap_radius_mm.max(50.0);
    let mut best: Option<(P2, f64, FluidSnapGlyph)> = None;
    let mut consider = |p: P2, glyph: FluidSnapGlyph, priority_bias: f64| {
        let d = p.dist(raw_pt);
        if d <= r {
            let score = d - priority_bias;
            if best.is_none_or(|(_, bs, _)| score < bs) {
                best = Some((p, score, glyph));
            }
        }
    };

    if cfg.snap_centers {
        for c in &project.columns {
            consider(c.pos, FluidSnapGlyph::Center, 40.0);
        }
        for f in &project.footings {
            consider(f.pos, FluidSnapGlyph::Center, 30.0);
        }
    }
    if cfg.snap_endpoints {
        for w in &project.walls {
            consider(w.start, FluidSnapGlyph::Endpoint, 35.0);
            consider(w.end, FluidSnapGlyph::Endpoint, 35.0);
        }
        for run in &project.runs {
            consider(run.start, FluidSnapGlyph::Endpoint, 35.0);
            consider(run.end, FluidSnapGlyph::Endpoint, 35.0);
        }
    }
    if cfg.snap_midpoints {
        for w in &project.walls {
            consider(w.effective_alignment().point_at(0.5), FluidSnapGlyph::Midpoint, 20.0);
        }
        for run in &project.runs {
            consider(run.effective_alignment().point_at(0.5), FluidSnapGlyph::Midpoint, 20.0);
        }
    }

    if let Some((pt, _, glyph)) = best {
        return FluidSnapResult {
            point: pt,
            glyph,
            angle_deg: anchor.map(|a| (pt - a).1.atan2((pt - a).0).to_degrees()),
            length_mm: anchor.map(|a| a.dist(pt)),
        };
    }

    // Angle lock (15°/45°/90°), perpendicular/parallel guides from anchor
    if let Some(a) = anchor {
        let d = raw_pt - a;
        let len = d.length();
        if len > 50.0 {
            let raw_deg = d.1.atan2(d.0).to_degrees();
            if cfg.snap_angles_deg > 0.5 {
                let step = cfg.snap_angles_deg;
                let snapped_deg = (raw_deg / step).round() * step;
                if (raw_deg - snapped_deg).abs() <= 4.0 {
                    let rad = snapped_deg.to_radians();
                    let snapped_pt = P2(a.0 + len * rad.cos(), a.1 + len * rad.sin());
                    let glyph = if cfg.snap_perp_parallel
                        && ((snapped_deg.rem_euclid(90.0)).abs() < 0.5
                            || (snapped_deg.rem_euclid(90.0) - 90.0).abs() < 0.5)
                    {
                        FluidSnapGlyph::Perpendicular
                    } else {
                        FluidSnapGlyph::AngleLock
                    };
                    return FluidSnapResult {
                        point: snapped_pt,
                        glyph,
                        angle_deg: Some(snapped_deg),
                        length_mm: Some(len),
                    };
                }
            }
        }
    }

    // Fallback to uniform plan grid
    let step = cfg.grid_spacing_mm.max(50.0);
    let gx = (raw_pt.0 / step).round() * step;
    let gy = (raw_pt.1 / step).round() * step;
    let gp = P2(gx, gy);
    if gp.dist(raw_pt) <= r * 0.9 {
        return FluidSnapResult {
            point: gp,
            glyph: FluidSnapGlyph::Grid,
            angle_deg: anchor.map(|a| (gp - a).1.atan2((gp - a).0).to_degrees()),
            length_mm: anchor.map(|a| a.dist(gp)),
        };
    }

    FluidSnapResult {
        point: raw_pt,
        glyph: FluidSnapGlyph::None,
        angle_deg: base_angle,
        length_mm: base_len,
    }
}

/// Elevation stepping increment for `PageUp`/`PageDown` or `Alt+Scroll`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ElevationStepMode {
    Fine250mm,
    #[default]
    HalfMeter,
    OneStory,
}

impl ElevationStepMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Fine250mm => "0.25m",
            Self::HalfMeter => "0.50m",
            Self::OneStory => "1 Story",
        }
    }

    pub fn delta_mm(self, story_height_mm: f64) -> f64 {
        match self {
            Self::Fine250mm => 250.0,
            Self::HalfMeter => 500.0,
            Self::OneStory => story_height_mm.max(2800.0),
        }
    }

    pub fn cycle_next(self) -> Self {
        match self {
            Self::Fine250mm => Self::HalfMeter,
            Self::HalfMeter => Self::OneStory,
            Self::OneStory => Self::Fine250mm,
        }
    }
}

/// Live placement elevation controller (`PageUp`/`PageDown` + mobile `Z- / Z+` chips).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ElevationStepper {
    pub step_mode: ElevationStepMode,
    pub offset_mm: f64,
    pub min_offset_mm: f64,
    pub max_offset_mm: f64,
    pub default_story_height_mm: f64,
}

impl Default for ElevationStepper {
    fn default() -> Self {
        Self {
            step_mode: ElevationStepMode::HalfMeter,
            offset_mm: 0.0,
            min_offset_mm: -12_000.0,
            max_offset_mm: 120_000.0,
            default_story_height_mm: 3500.0,
        }
    }
}

impl ElevationStepper {
    pub fn step_up(&mut self) -> f64 {
        let d = self.step_mode.delta_mm(self.default_story_height_mm);
        self.offset_mm = (self.offset_mm + d).clamp(self.min_offset_mm, self.max_offset_mm);
        self.offset_mm
    }

    pub fn step_down(&mut self) -> f64 {
        let d = self.step_mode.delta_mm(self.default_story_height_mm);
        self.offset_mm = (self.offset_mm - d).clamp(self.min_offset_mm, self.max_offset_mm);
        self.offset_mm
    }

    pub fn reset(&mut self) {
        self.offset_mm = 0.0;
    }

    /// Returns true when the placement floats above ground/base slab and benefits from auto-piers.
    pub fn needs_auto_support_pier(&self) -> bool {
        self.offset_mm >= 1200.0
    }
}

/// Visual tint applied to the translucent WebGPU/overlay Ghost Preview before click commit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum FluidGhostTint {
    #[default]
    Valid,
    Warning,
    Clash,
    BulldozeImpact,
}

impl FluidGhostTint {
    /// Returns RGBA byte color `(r, g, b, a)` matching EigenGraph's dark/daylight glass palette.
    pub fn rgba(self) -> [u8; 4] {
        match self {
            Self::Valid => [16, 185, 129, 170],          // Emerald valid placement
            Self::Warning => [245, 158, 11, 190],        // Amber long-span / pier hint
            Self::Clash => [239, 68, 68, 210],           // Red hard clash / invalid
            Self::BulldozeImpact => [249, 115, 22, 220], // Orange load-path removal warning
        }
    }
}

/// Non-mutating ghost preview geometry computed every hover/drag frame prior to commit.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FluidGhostPreview {
    pub curve: AlignmentCurve,
    pub centerline_chords: Vec<P2>,
    pub footprint_ring: Vec<P2>,
    pub elevation_mm: f64,
    pub width_mm: f64,
    pub tint: FluidGhostTint,
    pub radius_mm: Option<f64>,
    pub length_mm: f64,
    pub angle_deg: f64,
    pub est_cost_delta_idr: f64,
    pub est_carbon_delta_kgco2e: f64,
    pub status_note: Option<String>,
}

/// Builds a translucent Ghost Preview payload with live span warning, clash heuristic, and cost/carbon delta.
pub fn build_ghost_preview(
    curve: AlignmentCurve,
    width_mm: f64,
    depth_mm: f64,
    elevation_mm: f64,
    is_steel: bool,
    justify: WallJustify,
    snap_glyph: FluidSnapGlyph,
) -> (FluidGhostPreview, CursorHudPill) {
    let centered = justify.to_centerline(&curve, width_mm);
    let chords = centered.adaptive_tessellate(8.0, 48);
    let ring = swept_ribbon_ring(&chords, width_mm * 0.5);
    let len_mm = centered.length_mm();
    let len_m = len_mm * 1e-3;
    let d = centered.end() - centered.start();
    let angle_deg = d.1.atan2(d.0).to_degrees();
    let radius_mm = centered.radius_mm();

    // Engineering heuristics for live feedback before commit:
    let vol_m3 = len_m * (width_mm * 1e-3) * (depth_mm * 1e-3);
    let (est_cost_delta_idr, est_carbon_delta_kgco2e) = if is_steel {
        let steel_kg = vol_m3 * 7850.0 * 0.14; // equivalent I-section area ratio
        (steel_kg * 42_000.0, steel_kg * 1.85)
    } else {
        (vol_m3 * 1_650_000.0, vol_m3 * 310.0)
    };

    let (tint, status_note) = if len_mm < 250.0 {
        (FluidGhostTint::Clash, Some("Span < 0.25m".to_string()))
    } else if radius_mm.is_some_and(|r| r < width_mm * 2.0) {
        (FluidGhostTint::Clash, Some("Tight curve radius".to_string()))
    } else if (!is_steel && len_m > 9.0) || (is_steel && len_m > 22.0) {
        (
            FluidGhostTint::Warning,
            Some(format!("Long span {len_m:.1}m — check deflection")),
        )
    } else if elevation_mm >= 1200.0 {
        (
            FluidGhostTint::Warning,
            Some(format!("Elevated +{:.2}m — auto pier ready", elevation_mm * 1e-3)),
        )
    } else {
        (FluidGhostTint::Valid, None)
    };

    let pill = CursorHudPill {
        length_m: len_m,
        angle_deg,
        radius_m: radius_mm.map(|r| r * 1e-3),
        elevation_m: elevation_mm * 1e-3,
        snap_badge: snap_glyph.badge().to_string(),
        tint,
        extra_note: status_note.clone(),
    };

    let preview = FluidGhostPreview {
        curve: centered,
        centerline_chords: chords,
        footprint_ring: ring,
        elevation_mm,
        width_mm,
        tint,
        radius_mm,
        length_mm: len_mm,
        angle_deg,
        est_cost_delta_idr,
        est_carbon_delta_kgco2e,
        status_note,
    };
    (preview, pill)
}

/// Compact 1-line floating metric badge positioned next to the cursor during authoring.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CursorHudPill {
    pub length_m: f64,
    pub angle_deg: f64,
    pub radius_m: Option<f64>,
    pub elevation_m: f64,
    pub snap_badge: String,
    pub tint: FluidGhostTint,
    pub extra_note: Option<String>,
}

impl CursorHudPill {
    /// Formats a terse single-line engineering HUD readout (`L 6.00m · 0° · R 5.0m · Z +3.50m [SE]`).
    pub fn format_line(&self) -> String {
        let mut s = format!("L {:.2}m · {:.0}°", self.length_m, self.angle_deg);
        if let Some(r) = self.radius_m {
            s.push_str(&format!(" · R {:.1}m", r));
        }
        if self.elevation_m.abs() > 0.01 {
            s.push_str(&format!(" · Z {:+.2}m", self.elevation_m));
        }
        if !self.snap_badge.is_empty() {
            s.push_str(&format!(" [{}]", self.snap_badge));
        }
        if let Some(note) = &self.extra_note {
            s.push_str(&format!(" · {note}"));
        }
        s
    }
}

/// Specification for the CS2-inspired Upgrade / Replace Brush (`2-lane -> 4-lane` equivalent).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UpgradeBrushSpec {
    pub target_profile_name: String,
    pub width_mm: f64,
    pub depth_or_thickness_mm: f64,
    pub mark_structural: bool,
}

impl Default for UpgradeBrushSpec {
    fn default() -> Self {
        Self {
            target_profile_name: "B400x600".to_string(),
            width_mm: 400.0,
            depth_or_thickness_mm: 600.0,
            mark_structural: true,
        }
    }
}

/// Capacity, cost, and carbon delta computed when upgrading an existing member.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UpgradeDeltaSummary {
    pub element: Option<TopologyElementRef>,
    pub old_label: String,
    pub new_label: String,
    /// Relative flexural stiffness / section-area ratio (`new / old`).
    pub stiffness_ratio: f64,
    pub delta_cost_idr: f64,
    pub delta_carbon_kgco2e: f64,
}

/// Applies the Upgrade/Replace brush directly to a targeted BIM element and returns the engineering delta.
pub fn apply_upgrade_brush_to_element(
    project: &mut BimProject,
    target: TopologyElementRef,
    spec: &UpgradeBrushSpec,
) -> Option<UpgradeDeltaSummary> {
    match target.kind {
        crate::core::bim::BimElementKind::Run => {
            let r = project.runs.iter_mut().find(|r| r.id == target.id)?;
            let old_label = format!("{} ({:.0}x{:.0})", r.profile_name, r.width_mm, r.depth_mm);
            let old_vol = r.length_mm(0.0) * 1e-3 * (r.width_mm * 1e-3) * (r.depth_mm * 1e-3);
            let old_i = r.width_mm * r.depth_mm.powi(3);
            r.width_mm = spec.width_mm.max(100.0);
            r.depth_mm = spec.depth_or_thickness_mm.max(150.0);
            r.profile_name = spec.target_profile_name.clone();
            let new_vol = r.length_mm(0.0) * 1e-3 * (r.width_mm * 1e-3) * (r.depth_mm * 1e-3);
            let new_i = r.width_mm * r.depth_mm.powi(3);
            let dvol = new_vol - old_vol;
            Some(UpgradeDeltaSummary {
                element: Some(target),
                old_label,
                new_label: format!("{} ({:.0}x{:.0})", r.profile_name, r.width_mm, r.depth_mm),
                stiffness_ratio: new_i / old_i.max(1.0),
                delta_cost_idr: dvol * 1_650_000.0,
                delta_carbon_kgco2e: dvol * 310.0,
            })
        }
        crate::core::bim::BimElementKind::Column => {
            let c = project.columns.iter_mut().find(|c| c.id == target.id)?;
            let old_label = format!("{} ({:.0}x{:.0})", c.profile_name, c.width_mm, c.depth_mm);
            let old_area = (c.width_mm * 1e-3) * (c.depth_mm * 1e-3);
            c.width_mm = spec.width_mm.max(150.0);
            c.depth_mm = spec.depth_or_thickness_mm.max(150.0);
            c.profile_name = spec.target_profile_name.clone();
            let new_area = (c.width_mm * 1e-3) * (c.depth_mm * 1e-3);
            let dvol = (new_area - old_area) * 3.5;
            Some(UpgradeDeltaSummary {
                element: Some(target),
                old_label,
                new_label: format!("{} ({:.0}x{:.0})", c.profile_name, c.width_mm, c.depth_mm),
                stiffness_ratio: new_area / old_area.max(1e-6),
                delta_cost_idr: dvol * 1_750_000.0,
                delta_carbon_kgco2e: dvol * 320.0,
            })
        }
        crate::core::bim::BimElementKind::Wall => {
            let w = project.walls.iter_mut().find(|w| w.id == target.id)?;
            let old_label = format!("Wall t={:.0}mm", w.thickness_mm);
            let old_vol = w.length_mm() * 1e-3 * (w.thickness_mm * 1e-3) * (w.unconnected_height_mm * 1e-3);
            let old_t = w.thickness_mm;
            w.thickness_mm = spec.width_mm.max(100.0);
            w.is_structural = spec.mark_structural;
            let new_vol = w.length_mm() * 1e-3 * (w.thickness_mm * 1e-3) * (w.unconnected_height_mm * 1e-3);
            let dvol = new_vol - old_vol;
            Some(UpgradeDeltaSummary {
                element: Some(target),
                old_label,
                new_label: format!(
                    "{} t={:.0}mm",
                    if w.is_structural { "ShearWall" } else { "Wall" },
                    w.thickness_mm
                ),
                stiffness_ratio: w.thickness_mm / old_t.max(1.0),
                delta_cost_idr: dvol * 1_450_000.0,
                delta_carbon_kgco2e: dvol * 290.0,
            })
        }
        _ => None,
    }
}

/// Generates an engineered rectangular bay frame (columns, beams, and slab) from two dragged corners.
pub fn generate_grid_bay_fill(
    project: &mut BimProject,
    corner_a: P2,
    corner_b: P2,
    base_level_id: usize,
    top_level_id: usize,
    target_bay_mm: f64,
) -> (usize, usize, usize) {
    let min_x = corner_a.0.min(corner_b.0);
    let max_x = corner_a.0.max(corner_b.0);
    let min_y = corner_a.1.min(corner_b.1);
    let max_y = corner_a.1.max(corner_b.1);
    let span_x = (max_x - min_x).max(1000.0);
    let span_y = (max_y - min_y).max(1000.0);
    let bay = target_bay_mm.clamp(3000.0, 12_000.0);
    let nx = (span_x / bay).ceil().max(1.0) as usize;
    let ny = (span_y / bay).ceil().max(1.0) as usize;
    let dx = span_x / nx as f64;
    let dy = span_y / ny as f64;

    let mut added_cols = 0usize;
    let mut added_beams = 0usize;
    for ix in 0..=nx {
        let x = min_x + ix as f64 * dx;
        for iy in 0..=ny {
            let y = min_y + iy as f64 * dy;
            let id = project.next_id;
            project.next_id += 1;
            project.columns.push(BimColumn {
                id,
                name: format!("CF-{ix}-{iy}"),
                base_level_id,
                top_level_id,
                pos: P2(x, y),
                width_mm: 400.0,
                depth_mm: 400.0,
                rotation_deg: 0.0,
                is_round: false,
                is_wf_profile: false,
                profile_name: "K400x400".into(),
            });
            added_cols += 1;

            if ix < nx {
                let bid = project.next_id;
                project.next_id += 1;
                project.runs.push(BimRun {
                    id: bid,
                    name: format!("BX-{ix}-{iy}"),
                    category: RunCategory::StructuralBeam,
                    level_id: top_level_id,
                    start: P2(x, y),
                    end: P2(x + dx, y),
                    start_offset_mm: 0.0,
                    end_offset_mm: 0.0,
                    justify: RunJustify::Top,
                    profile_name: "B300x500".into(),
                    width_mm: 300.0,
                    depth_mm: 500.0,
                    is_round: false,
                    is_wf_profile: false,
                    system_name: "BayFill".into(),
                    alignment: None,
                });
                added_beams += 1;
            }
            if iy < ny {
                let bid = project.next_id;
                project.next_id += 1;
                project.runs.push(BimRun {
                    id: bid,
                    name: format!("BY-{ix}-{iy}"),
                    category: RunCategory::StructuralBeam,
                    level_id: top_level_id,
                    start: P2(x, y),
                    end: P2(x, y + dy),
                    start_offset_mm: 0.0,
                    end_offset_mm: 0.0,
                    justify: RunJustify::Top,
                    profile_name: "B300x500".into(),
                    width_mm: 300.0,
                    depth_mm: 500.0,
                    is_round: false,
                    is_wf_profile: false,
                    system_name: "BayFill".into(),
                    alignment: None,
                });
                added_beams += 1;
            }
        }
    }

    let sid = project.next_id;
    project.next_id += 1;
    project.slabs.push(BimSlab {
        id: sid,
        name: format!("SF-{sid}"),
        level_id: top_level_id,
        boundary: vec![
            P2(min_x, min_y),
            P2(max_x, min_y),
            P2(max_x, max_y),
            P2(min_x, max_y),
        ],
        openings: Vec::new(),
        thickness_mm: 150.0,
        is_roof: false,
        roof_slope_deg: 0.0,
        boundary_curves: Vec::new(),
    });

    (added_cols, added_beams, 1)
}

/// Mid-stroke numeric keyboard entry buffer (`6.5`, `@45`, `R12`, `6.5@30`) for exact Fluid BIM
/// dimension locking directly inside the live Cursor HUD Pill.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NumericStrokeInput {
    pub buffer: String,
    pub locked_length_mm: Option<f64>,
    pub locked_angle_deg: Option<f64>,
    pub locked_radius_mm: Option<f64>,
    pub last_error: Option<String>,
}

impl NumericStrokeInput {
    pub fn push_char(&mut self, ch: char) {
        if self.buffer.len() >= 24 {
            return;
        }
        if ch.is_ascii_digit() || matches!(ch, '.' | '@' | 'r' | 'R' | '-') {
            self.buffer.push(ch);
            self.last_error = None;
        }
    }

    pub fn pop_char(&mut self) {
        self.buffer.pop();
        self.last_error = None;
    }

    pub fn clear(&mut self) {
        self.buffer.clear();
        self.locked_length_mm = None;
        self.locked_angle_deg = None;
        self.locked_radius_mm = None;
        self.last_error = None;
    }

    pub fn is_empty(&self) -> bool {
        self.buffer.is_empty()
            && self.locked_length_mm.is_none()
            && self.locked_angle_deg.is_none()
            && self.locked_radius_mm.is_none()
    }

    /// Parses the current buffer (`6.5`, `6.5m`, `@45`, `6.5@30`, `R12`) and locks exact constraints.
    pub fn parse_and_lock(&mut self) -> Result<String, String> {
        let raw = self.buffer.trim();
        if raw.is_empty() {
            return Err("Empty numeric entry".to_string());
        }
        let lower = raw.to_ascii_lowercase();
        let summary = if let Some(rest) = lower.strip_prefix('r') {
            let clean = rest.trim_end_matches('m').trim();
            let rad_m = clean
                .parse::<f64>()
                .map_err(|_| format!("Invalid radius '{raw}' (use e.g. R12)"))?;
            if !(0.25..=500.0).contains(&rad_m) {
                return Err("Radius must be between 0.25m and 500m".to_string());
            }
            self.locked_radius_mm = Some(rad_m * 1000.0);
            format!("R={rad_m:.2}m")
        } else if let Some((len_s, ang_s)) = lower.split_once('@') {
            let mut parts = Vec::new();
            if !len_s.trim().is_empty() {
                let len_m = len_s
                    .trim()
                    .trim_end_matches('m')
                    .parse::<f64>()
                    .map_err(|_| format!("Invalid length in '{raw}' (use e.g. 6.5@45)"))?;
                if !(0.1..=500.0).contains(&len_m) {
                    return Err("Length must be between 0.1m and 500m".to_string());
                }
                self.locked_length_mm = Some(len_m * 1000.0);
                parts.push(format!("L={len_m:.2}m"));
            }
            let ang_clean = ang_s.trim().trim_end_matches("deg").trim();
            let ang_deg = ang_clean
                .parse::<f64>()
                .map_err(|_| format!("Invalid angle in '{raw}' (use e.g. @45)"))?;
            if !(-360.0..=360.0).contains(&ang_deg) {
                return Err("Angle must be between -360° and 360°".to_string());
            }
            self.locked_angle_deg = Some(ang_deg);
            parts.push(format!("θ={ang_deg:.1}°"));
            parts.join(" ")
        } else {
            let clean = lower.trim_end_matches('m').trim();
            let len_m = clean
                .parse::<f64>()
                .map_err(|_| format!("Invalid numeric value '{raw}' (use 6.5, @45, R12, 6.5@30)"))?;
            if !(0.1..=500.0).contains(&len_m) {
                return Err("Length must be between 0.1m and 500m".to_string());
            }
            self.locked_length_mm = Some(len_m * 1000.0);
            format!("L={len_m:.2}m")
        };
        self.buffer.clear();
        self.last_error = None;
        Ok(summary)
    }

    /// Applies any locked length/angle constraints onto a candidate target point relative to `anchor`.
    pub fn apply_constraint(&self, anchor: P2, candidate: P2) -> P2 {
        let d = candidate - anchor;
        let cur_len = d.length();
        let cur_ang = if cur_len > 1e-6 {
            d.1.atan2(d.0)
        } else {
            0.0
        };
        let len = self.locked_length_mm.unwrap_or(cur_len);
        let ang = self
            .locked_angle_deg
            .map(f64::to_radians)
            .unwrap_or(cur_ang);
        P2(anchor.0 + len * ang.cos(), anchor.1 + len * ang.sin())
    }

    /// Returns a compact HUD readout of active typed input or locked numeric constraints.
    pub fn format_hint(&self) -> Option<String> {
        if !self.buffer.is_empty() {
            return Some(format!("⌨ {}↵", self.buffer));
        }
        let mut locks = Vec::new();
        if let Some(l) = self.locked_length_mm {
            locks.push(format!("L={:.2}m🔒", l * 1e-3));
        }
        if let Some(a) = self.locked_angle_deg {
            locks.push(format!("θ={:.1}°🔒", a));
        }
        if let Some(r) = self.locked_radius_mm {
            locks.push(format!("R={:.2}m🔒", r * 1e-3));
        }
        if locks.is_empty() {
            self.last_error.clone()
        } else {
            Some(locks.join(" "))
        }
    }
}

/// Complete live authoring controller owned by the 3D spatial workspace viewport.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct FluidAuthoringState {
    pub active: bool,
    pub draw_mode: FluidDrawMode,
    pub wall_justify: WallJustify,
    pub snap: FluidSnapConfig,
    pub elevation: ElevationStepper,
    pub upgrade_brush: UpgradeBrushSpec,
    pub smart_bulldoze_active: bool,
    pub pending_points: Vec<P2>,
    pub ghost_preview: Option<FluidGhostPreview>,
    pub cursor_pill: Option<CursorHudPill>,
    pub last_upgrade_delta: Option<UpgradeDeltaSummary>,
    pub bulldoze_preview: Option<BulldozeDependencyReport>,
    // Fluid BIM v1.0.3 (2/10): Mid-stroke numeric entry (`6.5`, `@45`, `R12`, `6.5@30`)
    #[serde(default)]
    pub numeric_input: NumericStrokeInput,
    // Fluid BIM Stage 3 (v1.0.2): Dirty-region tracking, live Info Views, Spring/Walkthrough camera
    #[serde(default)]
    pub info_view_mode: crate::core::fluid_info_views::FluidInfoViewMode,
    #[serde(default)]
    pub baseline_cost_idr: f64,
    #[serde(default)]
    pub baseline_carbon_kgco2e: f64,
    #[serde(default)]
    pub cached_info_view: Option<crate::core::fluid_info_views::InfoViewOverlayReport>,
    #[serde(default)]
    pub dirty_tracker: crate::core::fluid_info_views::DirtyRegionTracker,
    #[serde(default)]
    pub reconcile_scheduler: crate::core::fluid_info_views::PhysicsReconcileScheduler,
    #[serde(default)]
    pub spring_camera: crate::core::fluid_info_views::SpringCameraState,
    #[serde(default)]
    pub walkthrough: crate::core::fluid_info_views::WalkthroughState,
    #[serde(default)]
    pub auto_frame_spec: crate::core::fluid_info_views::AutoFrameSpec,
    #[serde(default)]
    pub last_auto_frame_preview: Option<crate::core::fluid_info_views::AutoFramePreview>,
    #[serde(default)]
    pub last_stair_spec: Option<crate::core::fluid_info_views::AdaptiveStairSpec>,
}

impl FluidAuthoringState {
    /// Cycles `WallJustify` (`Center -> ExteriorFace -> InteriorFace`) when `Tab` is pressed.
    pub fn cycle_wall_justify(&mut self) -> WallJustify {
        self.wall_justify = match self.wall_justify {
            WallJustify::Center => WallJustify::ExteriorFace,
            WallJustify::ExteriorFace => WallJustify::InteriorFace,
            WallJustify::InteriorFace => WallJustify::Center,
        };
        self.wall_justify
    }

    /// Updates the Smart Bulldoze load-path dependency warning when hovering an existing element.
    pub fn update_bulldoze_hover(&mut self, project: &BimProject, target: Option<TopologyElementRef>) {
        if !self.smart_bulldoze_active {
            self.bulldoze_preview = None;
            return;
        }
        let Some(t) = target else {
            self.bulldoze_preview = None;
            return;
        };
        let graph = BimTopologyGraph::from_bim_project(project, DEFAULT_JUNCTION_WELD_TOL_MM);
        self.bulldoze_preview = Some(graph.dependent_elements_if_removed(t));
    }

    /// Updates the live ghost preview & cursor pill from pending points and the current hover point.
    pub fn update_hover_preview(
        &mut self,
        project: &BimProject,
        raw_pt: P2,
        alt_bypass: bool,
        width_mm: f64,
        depth_mm: f64,
        is_steel: bool,
    ) {
        let anchor = self.pending_points.last().copied();
        let snap = evaluate_fluid_snap(raw_pt, anchor, project, &self.snap, alt_bypass);
        let constrained_pt = if let Some(a) = anchor {
            self.numeric_input.apply_constraint(a, snap.point)
        } else {
            snap.point
        };
        let curve = match (self.draw_mode, self.pending_points.as_slice()) {
            (FluidDrawMode::Straight | FluidDrawMode::ContinuousChain, [a]) => {
                AlignmentCurve::from_line(*a, constrained_pt)
            }
            (FluidDrawMode::SimpleCurve, [a, mid]) => AlignmentCurve::Arc3Pt {
                start: *a,
                mid: *mid,
                end: constrained_pt,
            },
            (FluidDrawMode::ComplexBezier, [a, ctrl]) => AlignmentCurve::QuadBezier {
                start: *a,
                control: *ctrl,
                end: constrained_pt,
            },
            _ => {
                self.ghost_preview = None;
                self.cursor_pill = None;
                return;
            }
        };
        let (preview, mut pill) = build_ghost_preview(
            curve,
            width_mm,
            depth_mm,
            self.elevation.offset_mm,
            is_steel,
            self.wall_justify,
            snap.glyph,
        );
        if let Some(hint) = self.numeric_input.format_hint() {
            pill.extra_note = Some(match pill.extra_note.take() {
                Some(existing) => format!("{existing} · {hint}"),
                None => hint,
            });
        }
        self.ghost_preview = Some(preview);
        self.cursor_pill = Some(pill);
    }

    /// Cycles through all 6 unified Fluid BIM authoring modes.
    pub fn cycle_draw_mode(&mut self) -> FluidDrawMode {
        self.draw_mode = match self.draw_mode {
            FluidDrawMode::Straight => FluidDrawMode::SimpleCurve,
            FluidDrawMode::SimpleCurve => FluidDrawMode::ComplexBezier,
            FluidDrawMode::ComplexBezier => FluidDrawMode::ContinuousChain,
            FluidDrawMode::ContinuousChain => FluidDrawMode::GridBayFill,
            FluidDrawMode::GridBayFill => FluidDrawMode::UpgradeReplace,
            FluidDrawMode::UpgradeReplace => FluidDrawMode::Straight,
        };
        self.draw_mode
    }

    /// Cycles through all 7 live reactive Info View overlays.
    pub fn cycle_info_view_mode(&mut self) -> crate::core::fluid_info_views::FluidInfoViewMode {
        self.info_view_mode = self.info_view_mode.cycle_next();
        self.cached_info_view = None;
        self.info_view_mode
    }

    /// Clears transient drag/hover preview state and numeric stroke locks without losing mode prefs.
    pub fn cancel_stroke(&mut self) {
        self.pending_points.clear();
        self.ghost_preview = None;
        self.cursor_pill = None;
        self.bulldoze_preview = None;
        self.numeric_input.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::bim::BimElementKind;

    #[test]
    fn fluid_snap_prefers_column_center_and_respects_alt_bypass() {
        let mut p = BimProject::empty();
        let lvl = p.levels[0].id;
        p.columns.push(BimColumn {
            id: 1,
            name: "C1".into(),
            base_level_id: lvl,
            top_level_id: lvl,
            pos: P2(6000.0, 0.0),
            width_mm: 400.0,
            depth_mm: 400.0,
            rotation_deg: 0.0,
            is_round: false,
            is_wf_profile: false,
            profile_name: "K400x400".into(),
        });
        let cfg = FluidSnapConfig::default();
        let hit = evaluate_fluid_snap(P2(6120.0, 80.0), Some(P2(0.0, 0.0)), &p, &cfg, false);
        assert_eq!(hit.glyph, FluidSnapGlyph::Center);
        assert_eq!(hit.point, P2(6000.0, 0.0));

        let free = evaluate_fluid_snap(P2(6120.0, 80.0), Some(P2(0.0, 0.0)), &p, &cfg, true);
        assert_eq!(free.glyph, FluidSnapGlyph::None);
        assert_eq!(free.point, P2(6120.0, 80.0));
    }

    #[test]
    fn ghost_preview_cursor_pill_and_elevation_stepper_work_together() {
        let mut state = FluidAuthoringState::default();
        state.active = true;
        state.draw_mode = FluidDrawMode::SimpleCurve;
        state.elevation.step_mode = ElevationStepMode::OneStory;
        assert_eq!(state.elevation.step_up(), 3500.0);
        assert!(state.elevation.needs_auto_support_pier());

        let project = BimProject::empty();
        state.pending_points.push(P2(0.0, 0.0));
        state.pending_points.push(P2(5000.0, 5000.0));
        state.update_hover_preview(&project, P2(10000.0, 0.0), false, 300.0, 500.0, false);

        let ghost = state.ghost_preview.as_ref().expect("ghost preview");
        assert!(ghost.centerline_chords.len() >= 10);
        assert!(ghost.est_cost_delta_idr > 0.0);
        assert_eq!(ghost.tint, FluidGhostTint::Warning); // long span / elevated pier hint

        let line = state.cursor_pill.as_ref().unwrap().format_line();
        assert!(line.contains("R 5.0m"));
        assert!(line.contains("Z +3.50m"));
    }

    #[test]
    fn grid_bay_fill_upgrade_brush_and_smart_bulldoze_pipeline() {
        let mut project = BimProject::empty();
        let l0 = project.levels[0].id;
        project.levels.push(crate::core::bim::BimLevel {
            id: 2,
            name: "L2 (+3.5m)".into(),
            elevation_mm: 3500.0,
        });
        let (cols, beams, slabs) =
            generate_grid_bay_fill(&mut project, P2(0.0, 0.0), P2(12000.0, 6000.0), l0, 2, 6000.0);
        assert_eq!(cols, 6); // 3x2 grid of columns
        assert_eq!(beams, 7); // 4 X-beams + 3 Y-beams
        assert_eq!(slabs, 1);

        let first_beam_id = project.runs[0].id;
        let delta = apply_upgrade_brush_to_element(
            &mut project,
            TopologyElementRef {
                kind: BimElementKind::Run,
                id: first_beam_id,
            },
            &UpgradeBrushSpec::default(),
        )
        .expect("upgrade delta");
        assert!(delta.stiffness_ratio > 2.0);
        assert!(delta.delta_cost_idr > 0.0);

        let mut state = FluidAuthoringState::default();
        state.smart_bulldoze_active = true;
        let col_id = project.columns[0].id;
        state.update_bulldoze_hover(
            &project,
            Some(TopologyElementRef {
                kind: BimElementKind::Column,
                id: col_id,
            }),
        );
        let warn = state.bulldoze_preview.as_ref().unwrap();
        assert!(!warn.dependent_elements.is_empty());
    }
}
