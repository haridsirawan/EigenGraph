//! slab_audit.rs — SNI 2847:2019 / ACI 318-19 3D Slab Service Deflection,
//! Flexural Crack-Width & Two-Way Punching-Shear Perimeter (`b0`) Auditor (`Update 5/10 -> v0.9.5`).

use serde::{Deserialize, Serialize};

use crate::core::bim::BimProject;
use crate::core::geom::P2;

/// Selectable scalar metric mapped across the 3D WebGPU slab surface contour.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum SlabContourMetric {
    #[default]
    Deflection,
    CrackWidth,
    PunchingShear,
}

impl SlabContourMetric {
    pub fn label(self) -> &'static str {
        match self {
            Self::Deflection => "Deflection (δ)",
            Self::CrackWidth => "Crack Width (wk)",
            Self::PunchingShear => "Punching (b0)",
        }
    }
}

/// Compliance status classification against serviceability and punching strength limits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum SlabComplianceStatus {
    #[default]
    Pass,
    Warning,
    Fail,
}

impl SlabComplianceStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Pass => "PASS",
            Self::Warning => "WARN",
            Self::Fail => "FAIL",
        }
    }

    pub fn from_ratio(ratio: f64) -> Self {
        if ratio > 1.00 {
            Self::Fail
        } else if ratio > 0.85 {
            Self::Warning
        } else {
            Self::Pass
        }
    }
}

/// Input parameters for SNI 2847 / ACI 318 slab serviceability & punching-shear audit.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SlabAuditConfig {
    pub metric: SlabContourMetric,
    pub fc_mpa: f64,
    pub fy_mpa: f64,
    pub service_dl_kpa: f64,
    pub service_ll_kpa: f64,
    pub deflection_limit_ratio: f64,
    pub max_crack_width_mm: f64,
    pub cover_mm: f64,
    pub rebar_dia_mm: f64,
    pub grid_nx: usize,
    pub grid_ny: usize,
}

impl Default for SlabAuditConfig {
    fn default() -> Self {
        Self {
            metric: SlabContourMetric::Deflection,
            fc_mpa: 30.0,
            fy_mpa: 420.0,
            service_dl_kpa: 4.8,
            service_ll_kpa: 2.5,
            deflection_limit_ratio: 240.0,
            max_crack_width_mm: 0.30,
            cover_mm: 25.0,
            rebar_dia_mm: 12.0,
            grid_nx: 12,
            grid_ny: 12,
        }
    }
}

/// Sampled contour cell on a slab top surface for WebGPU color mapping.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SlabContourCell {
    pub slab_id: usize,
    pub level_id: usize,
    pub x_m: f64,
    pub y_m: f64,
    pub z_m: f64,
    pub dx_m: f64,
    pub dy_m: f64,
    pub deflection_mm: f64,
    pub deflection_ratio: f64,
    pub crack_width_mm: f64,
    pub crack_ratio: f64,
    pub punching_proximity_ratio: f64,
    pub governing_ratio: f64,
}

/// Two-way punching-shear critical section `b0` (`d/2` from column or pedestal face).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PunchingShearZone {
    pub support_id: usize,
    pub support_kind: String,
    pub support_name: String,
    pub level_id: usize,
    pub center_xy_m: [f64; 2],
    pub z_m: f64,
    pub c1_mm: f64,
    pub c2_mm: f64,
    pub eff_depth_d_mm: f64,
    pub b0_mm: f64,
    pub alpha_s: f64,
    pub tributary_area_m2: f64,
    pub vu_kn: f64,
    pub phi_vc_kn: f64,
    pub dcr: f64,
    pub status: SlabComplianceStatus,
}

/// Per-slab analytical panel summary row.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SlabPanelSummary {
    pub slab_id: usize,
    pub slab_name: String,
    pub level_id: usize,
    pub elevation_m: f64,
    pub thickness_mm: f64,
    pub span_x_m: f64,
    pub span_y_m: f64,
    pub max_deflection_mm: f64,
    pub allowable_deflection_mm: f64,
    pub span_over_deflection: f64,
    pub max_crack_width_mm: f64,
    pub max_punching_dcr: f64,
    pub status: SlabComplianceStatus,
}

/// Complete building slab serviceability & punching-shear audit report.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SlabAuditReport {
    pub config: SlabAuditConfig,
    pub panels: Vec<SlabPanelSummary>,
    pub cells: Vec<SlabContourCell>,
    pub punching_zones: Vec<PunchingShearZone>,
    pub max_deflection_mm: f64,
    pub max_crack_width_mm: f64,
    pub max_punching_dcr: f64,
    pub governing_status: SlabComplianceStatus,
    pub pass_count: usize,
    pub warning_count: usize,
    pub fail_count: usize,
}

impl SlabAuditReport {
    /// Returns the active normalized demand/capacity ratio (`0.0..1.5+`) for color-ramping a contour cell.
    pub fn cell_active_ratio(&self, cell: &SlabContourCell) -> f64 {
        match self.config.metric {
            SlabContourMetric::Deflection => cell.deflection_ratio,
            SlabContourMetric::CrackWidth => cell.crack_ratio,
            SlabContourMetric::PunchingShear => cell.punching_proximity_ratio,
        }
    }
}

fn point_in_ring(pt: P2, ring: &[P2]) -> bool {
    if ring.len() < 3 {
        return false;
    }
    let mut inside = false;
    let mut j = ring.len() - 1;
    for i in 0..ring.len() {
        let xi = ring[i].0;
        let yi = ring[i].1;
        let xj = ring[j].0;
        let yj = ring[j].1;
        let intersect = ((yi > pt.1) != (yj > pt.1))
            && (pt.0 < (xj - xi) * (pt.1 - yi) / ((yj - yi) + 1e-12) + xi);
        if intersect {
            inside = !inside;
        }
        j = i;
    }
    inside
}

fn ring_bounds_m(ring: &[P2]) -> ([f64; 2], [f64; 2]) {
    let mut min_x = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for p in ring {
        min_x = min_x.min(p.0 * 1e-3);
        max_x = max_x.max(p.0 * 1e-3);
        min_y = min_y.min(p.1 * 1e-3);
        max_y = max_y.max(p.1 * 1e-3);
    }
    ([min_x, min_y], [max_x, max_y])
}

fn characteristic_bay_spans_m(
    project: &BimProject,
    min_xy: [f64; 2],
    max_xy: [f64; 2],
    support_pts_m: &[[f64; 2]],
) -> (f64, f64) {
    let box_x = (max_xy[0] - min_xy[0]).max(2.0);
    let box_y = (max_xy[1] - min_xy[1]).max(2.0);

    let min_positive_gap = |coords: Vec<f64>, fallback: f64| -> f64 {
        let mut s = coords;
        s.sort_by(|a, b| a.total_cmp(b));
        s.dedup_by(|a, b| (*a - *b).abs() < 0.4);
        let mut gaps: Vec<f64> = s
            .windows(2)
            .map(|w| w[1] - w[0])
            .filter(|&g| g >= 1.8)
            .collect();
        if gaps.is_empty() {
            fallback.clamp(2.0, 14.0)
        } else {
            gaps.sort_by(|a, b| a.total_cmp(b));
            gaps[gaps.len() / 2].clamp(2.0, 14.0)
        }
    };

    let mut xs: Vec<f64> = support_pts_m.iter().map(|p| p[0]).collect();
    let mut ys: Vec<f64> = support_pts_m.iter().map(|p| p[1]).collect();
    if xs.len() < 2 {
        for g in &project.grids {
            if (g.end.0 - g.start.0).abs() <= (g.end.1 - g.start.1).abs() {
                let gx = 0.5 * (g.start.0 + g.end.0) * 1e-3;
                if gx >= min_xy[0] - 0.5 && gx <= max_xy[0] + 0.5 {
                    xs.push(gx);
                }
            } else {
                let gy = 0.5 * (g.start.1 + g.end.1) * 1e-3;
                if gy >= min_xy[1] - 0.5 && gy <= max_xy[1] + 0.5 {
                    ys.push(gy);
                }
            }
        }
    }
    (min_positive_gap(xs, box_x), min_positive_gap(ys, box_y))
}

/// SNI 2847 §22.6.5.2 / ACI 318 two-way shear capacity `phi * Vc` (kN) around perimeter `b0`.
fn compute_sni_punching_phi_vc_kn(
    fc_mpa: f64,
    c1_mm: f64,
    c2_mm: f64,
    d_mm: f64,
    b0_mm: f64,
    alpha_s: f64,
) -> f64 {
    let sqrt_fc = fc_mpa.max(15.0).sqrt();
    let beta_c = (c1_mm.max(c2_mm) / c1_mm.min(c2_mm).max(50.0)).max(1.0);
    let vc_a = 0.33 * sqrt_fc;
    let vc_b = 0.17 * (1.0 + 2.0 / beta_c) * sqrt_fc;
    let vc_c = 0.083 * (alpha_s * d_mm / b0_mm.max(100.0) + 2.0) * sqrt_fc;
    let vc_mpa = vc_a.min(vc_b).min(vc_c);
    0.75 * vc_mpa * b0_mm * d_mm * 1e-3
}

/// Evaluates slab service deflection (`L/240` / `L/360`), flexural crack width (`wk`),
/// and critical two-way punching-shear perimeters (`b0`) across all slabs & footings.
pub fn evaluate_slab_audit(project: &BimProject, config: SlabAuditConfig) -> SlabAuditReport {
    let fc = config.fc_mpa.clamp(17.0, 90.0);
    let fy = config.fy_mpa.clamp(240.0, 600.0);
    let ec_mpa = 4700.0 * fc.sqrt();
    let fr_mpa = 0.62 * fc.sqrt();
    let qs_kpa = (config.service_dl_kpa + config.service_ll_kpa).max(1.0);
    let qu_kpa = (1.2 * config.service_dl_kpa + 1.6 * config.service_ll_kpa).max(1.5);
    let nx = config.grid_nx.clamp(4, 24);
    let ny = config.grid_ny.clamp(4, 24);

    let level_elev_m = |lid: usize| -> f64 {
        project
            .levels
            .iter()
            .find(|l| l.id == lid)
            .map(|l| l.elevation_mm * 1e-3)
            .unwrap_or(0.0)
    };

    let mut report = SlabAuditReport {
        config,
        ..Default::default()
    };

    for slab in &project.slabs {
        if slab.boundary.len() < 3 {
            continue;
        }
        let z_m = level_elev_m(slab.level_id);
        let (min_xy, max_xy) = ring_bounds_m(&slab.boundary);
        let bw_x = (max_xy[0] - min_xy[0]).max(0.5);
        let bw_y = (max_xy[1] - min_xy[1]).max(0.5);

        let cols: Vec<_> = project
            .columns
            .iter()
            .filter(|c| {
                (c.top_level_id == slab.level_id || c.base_level_id == slab.level_id)
                    && c.pos.0 * 1e-3 >= min_xy[0] - 0.65
                    && c.pos.0 * 1e-3 <= max_xy[0] + 0.65
                    && c.pos.1 * 1e-3 >= min_xy[1] - 0.65
                    && c.pos.1 * 1e-3 <= max_xy[1] + 0.65
            })
            .collect();
        let support_pts_m: Vec<[f64; 2]> =
            cols.iter().map(|c| [c.pos.0 * 1e-3, c.pos.1 * 1e-3]).collect();
        let (span_x_m, span_y_m) =
            characteristic_bay_spans_m(project, min_xy, max_xy, &support_pts_m);
        let l_short_m = span_x_m.min(span_y_m);
        let l_long_m = span_x_m.max(span_y_m);

        let h_mm = slab.thickness_mm.max(100.0);
        let d_mm = (h_mm - config.cover_mm - config.rebar_dia_mm).clamp(60.0, h_mm - 15.0);
        let ig_mm4_per_m = 1000.0 * h_mm.powi(3) / 12.0;
        let mcr_knm_per_m = fr_mpa * ig_mm4_per_m / (0.5 * h_mm) * 1e-6;
        // Two-way continuous plate moment coefficient (~0.045 * qs * L^2 * plate aspect share)
        let aspect = (l_short_m / l_long_m).clamp(0.4, 1.0);
        let alpha_m = 0.048 / (1.0 + 0.45 * aspect.powi(4));
        let ma_knm_per_m = (alpha_m * qs_kpa * l_short_m * l_short_m).max(1.0);
        let icr_mm4_per_m = 0.34 * ig_mm4_per_m;
        let mcr_ma_ratio = (mcr_knm_per_m / ma_knm_per_m).min(1.0);
        let ie_mm4_per_m = (mcr_ma_ratio.powi(3) * ig_mm4_per_m
            + (1.0 - mcr_ma_ratio.powi(3)) * icr_mm4_per_m)
            .min(ig_mm4_per_m);

        // Two-way flexural rigidity D = E*I/(1 - nu^2) in N*mm^2 per mm width -> kN*m
        let ei_knm2_per_m = (ec_mpa * ie_mm4_per_m * 1e-9) / (1.0 - 0.04);
        let navier_c = 0.00406 / (1.0 + (l_short_m / l_long_m).powi(4));
        let immediate_defl_mm =
            navier_c * qs_kpa * l_short_m.powi(4) / ei_knm2_per_m.max(50.0) * 1000.0;
        // Include sustained creep multiplier (DL + 0.3 LL sustained factor)
        let max_defl_mm = (immediate_defl_mm * 1.65).max(0.2);
        let allow_defl_mm = (l_short_m * 1000.0) / config.deflection_limit_ratio.max(120.0);
        let span_over_defl = (l_short_m * 1000.0) / max_defl_mm.max(0.05);

        // Gergely-Lutz flexural crack width at tension face (assuming rho ~ 0.0042 @ 150mm spacing)
        let as_prov_mm2_per_m = (std::f64::consts::PI * 0.25 * config.rebar_dia_mm.powi(2))
            * (1000.0 / 150.0);
        let fs_mpa = (ma_knm_per_m * 1e6 / (0.87 * as_prov_mm2_per_m * d_mm)).clamp(55.0, 0.65 * fy);
        let dc_mm = config.cover_mm + 0.5 * config.rebar_dia_mm;
        let area_a_mm2 = 2.0 * dc_mm * 150.0;
        let max_wk_mm = 1.1e-5 * 1.35 * fs_mpa * (dc_mm * area_a_mm2).cbrt();

        // Column punching-shear zones (b0 at d/2)
        let mut slab_max_b0_dcr = 0.0_f64;
        let mut slab_punch_centers: Vec<([f64; 2], f64, f64)> = Vec::new();
        for c in &cols {
            let cx = c.pos.0 * 1e-3;
            let cy = c.pos.1 * 1e-3;
            let near_x = (cx - min_xy[0]).abs() <= 0.75 || (cx - max_xy[0]).abs() <= 0.75;
            let near_y = (cy - min_xy[1]).abs() <= 0.75 || (cy - max_xy[1]).abs() <= 0.75;
            let (sides, alpha_s, trib_mult, unbal_mult) = match (near_x, near_y) {
                (true, true) => (2usize, 20.0, 0.30, 1.25),
                (true, false) | (false, true) => (3usize, 30.0, 0.55, 1.15),
                (false, false) => (4usize, 40.0, 1.00, 1.00),
            };
            let c1 = c.width_mm.max(150.0);
            let c2 = c.depth_mm.max(150.0);
            let b0_mm = match sides {
                2 => (c1 + 0.5 * d_mm) + (c2 + 0.5 * d_mm),
                3 => (c1 + d_mm) + 2.0 * (c2 + 0.5 * d_mm),
                _ => 2.0 * (c1 + d_mm) + 2.0 * (c2 + d_mm),
            };
            let phi_vc_kn = compute_sni_punching_phi_vc_kn(fc, c1, c2, d_mm, b0_mm, alpha_s);
            let trib_area_m2 = (span_x_m * span_y_m * trib_mult).max(2.0);
            let vu_kn = qu_kpa * trib_area_m2 * unbal_mult;
            let dcr = vu_kn / phi_vc_kn.max(1.0);
            let status = SlabComplianceStatus::from_ratio(dcr);
            slab_max_b0_dcr = slab_max_b0_dcr.max(dcr);
            slab_punch_centers.push(([cx, cy], (c1.max(c2) + d_mm) * 0.5e-3 + 0.55, dcr));
            report.punching_zones.push(PunchingShearZone {
                support_id: c.id,
                support_kind: "Column".to_string(),
                support_name: c.name.clone(),
                level_id: slab.level_id,
                center_xy_m: [cx, cy],
                z_m,
                c1_mm: c1,
                c2_mm: c2,
                eff_depth_d_mm: d_mm,
                b0_mm,
                alpha_s,
                tributary_area_m2: trib_area_m2,
                vu_kn,
                phi_vc_kn,
                dcr,
                status,
            });
        }

        // Sample interior surface contour grid
        let dx_m = bw_x / nx as f64;
        let dy_m = bw_y / ny as f64;
        for ix in 0..nx {
            for iy in 0..ny {
                let x_m = min_xy[0] + (ix as f64 + 0.5) * dx_m;
                let y_m = min_xy[1] + (iy as f64 + 0.5) * dy_m;
                let pt_mm = P2(x_m * 1000.0, y_m * 1000.0);
                if !point_in_ring(pt_mm, &slab.boundary)
                    || slab.openings.iter().any(|op| point_in_ring(pt_mm, op))
                {
                    continue;
                }
                let u = ((x_m - min_xy[0]) / bw_x).clamp(0.0, 1.0);
                let v = ((y_m - min_xy[1]) / bw_y).clamp(0.0, 1.0);
                let global_bowl =
                    (std::f64::consts::PI * u).sin().max(0.05) * (std::f64::consts::PI * v).sin().max(0.05);
                let support_damp = if support_pts_m.is_empty() {
                    1.0
                } else {
                    let min_dist = support_pts_m
                        .iter()
                        .map(|s| (x_m - s[0]).hypot(y_m - s[1]))
                        .fold(f64::INFINITY, f64::min);
                    (min_dist / (0.45 * l_short_m).max(0.8)).clamp(0.18, 1.0)
                };
                let shape = (0.35 * global_bowl + 0.65 * global_bowl.sqrt() * support_damp).clamp(0.12, 1.0);
                let local_defl = max_defl_mm * shape;
                let local_defl_ratio = local_defl / allow_defl_mm.max(0.1);
                let local_wk = max_wk_mm * (0.28 + 0.72 * shape);
                let local_crack_ratio = local_wk / config.max_crack_width_mm.max(0.05);

                let mut punch_prox = 0.08_f64;
                for &(ctr, r_zone, dcr) in &slab_punch_centers {
                    let dist = (x_m - ctr[0]).hypot(y_m - ctr[1]);
                    let falloff = (-((dist / r_zone.max(0.45)).powi(2))).exp();
                    punch_prox = punch_prox.max(dcr * (0.20 + 0.80 * falloff));
                }

                let governing_ratio = local_defl_ratio.max(local_crack_ratio).max(punch_prox);
                report.cells.push(SlabContourCell {
                    slab_id: slab.id,
                    level_id: slab.level_id,
                    x_m,
                    y_m,
                    z_m,
                    dx_m,
                    dy_m,
                    deflection_mm: local_defl,
                    deflection_ratio: local_defl_ratio,
                    crack_width_mm: local_wk,
                    crack_ratio: local_crack_ratio,
                    punching_proximity_ratio: punch_prox,
                    governing_ratio,
                });
            }
        }

        let defl_util = max_defl_mm / allow_defl_mm.max(0.1);
        let wk_util = max_wk_mm / config.max_crack_width_mm.max(0.05);
        let panel_gov = defl_util.max(wk_util).max(slab_max_b0_dcr);
        let status = SlabComplianceStatus::from_ratio(panel_gov);

        match status {
            SlabComplianceStatus::Pass => report.pass_count += 1,
            SlabComplianceStatus::Warning => report.warning_count += 1,
            SlabComplianceStatus::Fail => report.fail_count += 1,
        }
        report.max_deflection_mm = report.max_deflection_mm.max(max_defl_mm);
        report.max_crack_width_mm = report.max_crack_width_mm.max(max_wk_mm);
        report.max_punching_dcr = report.max_punching_dcr.max(slab_max_b0_dcr);

        report.panels.push(SlabPanelSummary {
            slab_id: slab.id,
            slab_name: slab.name.clone(),
            level_id: slab.level_id,
            elevation_m: z_m,
            thickness_mm: h_mm,
            span_x_m,
            span_y_m,
            max_deflection_mm: max_defl_mm,
            allowable_deflection_mm: allow_defl_mm,
            span_over_deflection: span_over_defl,
            max_crack_width_mm: max_wk_mm,
            max_punching_dcr: slab_max_b0_dcr,
            status,
        });
    }

    // Foundation footing two-way punching shear audit
    for ftg in &project.footings {
        let z_m = level_elev_m(ftg.level_id);
        let (c1, c2) = project
            .columns
            .iter()
            .min_by(|a, b| a.pos.dist(ftg.pos).total_cmp(&b.pos.dist(ftg.pos)))
            .filter(|c| c.pos.dist(ftg.pos) <= 1000.0)
            .map(|c| (c.width_mm.max(200.0), c.depth_mm.max(200.0)))
            .unwrap_or((350.0, 350.0));
        let d_mm = (ftg.thickness_mm - 75.0).max(150.0);
        let b0_mm = 2.0 * (c1 + d_mm) + 2.0 * (c2 + d_mm);
        let phi_vc_kn = compute_sni_punching_phi_vc_kn(fc, c1, c2, d_mm, b0_mm, 40.0);
        let ftg_area_m2 = (ftg.width_mm * ftg.length_mm * 1e-6).max(1.0);
        let crit_area_m2 = ((c1 + d_mm) * (c2 + d_mm) * 1e-6).min(ftg_area_m2 * 0.75);
        // Net upward soil pressure scaled from baseline factored gravity demand (1.2*4.8 + 1.6*2.5 = 9.76 kPa)
        let baseline_qu_kpa = 1.2 * 4.8 + 1.6 * 2.5;
        let load_scale = (qu_kpa / baseline_qu_kpa).max(0.15);
        let col_vu_approx_kn = (ftg_area_m2 * 145.0 * load_scale).max(180.0 * load_scale);
        let vu_kn = col_vu_approx_kn * (1.0 - crit_area_m2 / ftg_area_m2);
        let dcr = vu_kn / phi_vc_kn.max(1.0);
        report.max_punching_dcr = report.max_punching_dcr.max(dcr);
        report.punching_zones.push(PunchingShearZone {
            support_id: ftg.id,
            support_kind: "Footing".to_string(),
            support_name: ftg.name.clone(),
            level_id: ftg.level_id,
            center_xy_m: [ftg.pos.0 * 1e-3, ftg.pos.1 * 1e-3],
            z_m,
            c1_mm: c1,
            c2_mm: c2,
            eff_depth_d_mm: d_mm,
            b0_mm,
            alpha_s: 40.0,
            tributary_area_m2: ftg_area_m2,
            vu_kn,
            phi_vc_kn,
            dcr,
            status: SlabComplianceStatus::from_ratio(dcr),
        });
    }

    report.governing_status = if report.fail_count > 0 || report.max_punching_dcr > 1.00 {
        SlabComplianceStatus::Fail
    } else if report.warning_count > 0 || report.max_punching_dcr > 0.85 {
        SlabComplianceStatus::Warning
    } else {
        SlabComplianceStatus::Pass
    };
    report
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_v0945_slab_deflection_crack_width_and_punching_b0_sni2847() {
        let proj = BimProject::sample_bimcraft_building();
        let rep_240 = evaluate_slab_audit(&proj, SlabAuditConfig::default());
        assert!(!rep_240.panels.is_empty(), "Sample building must yield slab panels");
        assert!(!rep_240.cells.is_empty(), "Sample building must yield 3D slab contour cells");
        assert!(
            !rep_240.punching_zones.is_empty(),
            "Sample building must yield b0 punching-shear critical perimeters"
        );
        assert!(rep_240.max_deflection_mm > 0.0);
        assert!(rep_240.max_crack_width_mm > 0.0);
        assert!(rep_240.max_punching_dcr > 0.0);

        // L/360 limit must yield 1.5x stricter deflection_ratio than L/240
        let mut cfg_360 = SlabAuditConfig::default();
        cfg_360.deflection_limit_ratio = 360.0;
        let rep_360 = evaluate_slab_audit(&proj, cfg_360);
        assert!(
            rep_360.cells[0].deflection_ratio > rep_240.cells[0].deflection_ratio * 1.45,
            "L/360 must increase deflection utilization ratio over L/240"
        );

        // Higher concrete strength f'c increases phi_Vc and reduces punching DCR
        let mut cfg_high_fc = SlabAuditConfig::default();
        cfg_high_fc.fc_mpa = 45.0;
        let rep_high_fc = evaluate_slab_audit(&proj, cfg_high_fc);
        assert!(
            rep_high_fc.punching_zones[0].phi_vc_kn > rep_240.punching_zones[0].phi_vc_kn,
            "Higher f'c must increase punching shear capacity phi_Vc"
        );
        assert!(
            rep_high_fc.punching_zones[0].dcr < rep_240.punching_zones[0].dcr,
            "Higher f'c must lower punching shear DCR"
        );
    }
}
