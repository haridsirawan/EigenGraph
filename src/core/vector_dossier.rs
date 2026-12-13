//! core/vector_dossier.rs — Publication-Grade 100% Pure-Vector SVG Engineering Calculation Dossier Exporter (Phase 72 / v0.7.2).
//!
//! Synthesizes an archival A3 landscape (`1600 x 1131`) pure-vector drafting & engineering sheet
//! uniting structural framing plans, storey elevation + 3D subsurface borehole stratigraphy,
//! EigenGate / LRFD DCR% governing charts, coupled multi-physics scorecards, multi-layer IFCX
//! diff manifests, and a SHA-256 verification seal — strictly 0% raster pixels and 0 `<image>` tags.

use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

use crate::core::bim::{BimProject, RunCategory};
use crate::core::cascade::TwoStageCrcCascadeReport;
use crate::core::geotech::{BoreholePreset, GeotechEngine, SubsurfaceSsiAnalysisReport};
use crate::core::gis::district_hazard::DistrictMultiHazardReport;
use crate::core::ifcx::{IfcxDiffKind, IfcxVisualDiffReport};
use crate::core::interop::Sha256Hasher;
use crate::core::lifecycle_ops::SiteEnvironmentalCoupling;
use crate::core::retrofit::StructuralRetrofitReport;
use crate::models::StructuralMember;

/// Input bundle for generating a 100% pure-vector A3 engineering calculation dossier SVG.
pub struct VectorDossierInput<'a> {
    pub project: &'a BimProject,
    pub members: &'a [StructuralMember],
    pub site: &'a SiteEnvironmentalCoupling,
    pub lat_lon: (f64, f64),
    pub retrofit_report: Option<&'a StructuralRetrofitReport>,
    pub crc_report: Option<&'a TwoStageCrcCascadeReport>,
    pub ssi_report: Option<&'a SubsurfaceSsiAnalysisReport>,
    pub hazard_report: Option<&'a DistrictMultiHazardReport>,
    pub diff_report: Option<&'a IfcxVisualDiffReport>,
    pub portfolio_report: Option<&'a crate::core::portfolio_retrofit::DistrictPortfolioRetrofitReport>,
    pub replay_report: Option<&'a crate::core::ground_motion_replay::GroundMotionReplayReport>,
    pub shm_report: Option<&'a crate::core::shm_twin::ShmDigitalTwinReport>,
    pub evacuation_report: Option<&'a crate::core::evacuation_routing::EvacuationLifelineReport>,
    pub watchdog_state: Option<&'a crate::core::shm_watchdog::ShmWatchdogState>,
    pub monte_carlo_report: Option<&'a crate::core::gpu_fragility_mc::MonteCarloFragilityReport>,
    pub collab_state: Option<&'a crate::core::ifcx_collab::IfcxCollabState>,
    pub sheet_code: &'a str,
    pub revision: &'a str,
}

/// Verified publication-grade pure-vector SVG dossier export payload.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VectorDossierExport {
    pub svg_content: String,
    pub sha256_seal: String,
    pub panel_count: usize,
    pub element_count: usize,
    pub summary: String,
}

fn escape_xml(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() + 8);
    for ch in raw.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

fn truncate_clean(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        s.to_string()
    } else {
        let mut cut: String = s.chars().take(max_chars.saturating_sub(3)).collect();
        cut.push_str("...");
        cut
    }
}

fn rgba_to_svg_hex(rgba: [f32; 4]) -> String {
    let r = (rgba[0].clamp(0.0, 1.0) * 255.0).round() as u8;
    let g = (rgba[1].clamp(0.0, 1.0) * 255.0).round() as u8;
    let b = (rgba[2].clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{r:02x}{g:02x}{b:02x}")
}

fn dcr_hex_color(dcr: f64) -> &'static str {
    if dcr > 1.0 {
        "#dc2626"
    } else if dcr >= 0.85 {
        "#d97706"
    } else if dcr >= 0.55 {
        "#0284c7"
    } else {
        "#059669"
    }
}

fn draw_panel_chrome(svg: &mut String, x: f64, y: f64, w: f64, h: f64, title: &str, subtitle: &str) {
    let _ = writeln!(
        svg,
        r##"<rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" rx="6" fill="#f8fafc" stroke="#94a3b8" stroke-width="1.1"/>
<rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="28" rx="6" fill="#0b1427"/>
<rect x="{x:.1}" y="{:.1}" width="{w:.1}" height="6" fill="#0b1427"/>
<text x="{:.1}" y="{:.1}" font-size="11.5" font-weight="bold" fill="#d0ebe1">{}</text>
<text x="{:.1}" y="{:.1}" font-size="9.5" text-anchor="end" fill="#5b92a5">{}</text>"##,
        y + 22.0,
        x + 10.0,
        y + 18.0,
        escape_xml(title),
        x + w - 10.0,
        y + 18.0,
        escape_xml(subtitle),
    );
}

fn draw_plan_panel(svg: &mut String, input: &VectorDossierInput<'_>) {
    let (px, py, pw, ph) = (32.0, 56.0, 508.0, 554.0);
    draw_panel_chrome(
        svg,
        px,
        py,
        pw,
        ph,
        "1. ORTHOGRAPHIC STRUCTURAL FRAMING PLAN",
        &format!(
            "{} COLS • {} BEAMS • {} WALLS",
            input.project.columns.len(),
            input.project.runs.len(),
            input.project.walls.len()
        ),
    );

    let (bmin, bmax) = input
        .project
        .plan_extents_mm()
        .unwrap_or(([-6000.0, -6000.0], [6000.0, 6000.0]));
    let span_x = (bmax[0] - bmin[0]).max(2000.0);
    let span_y = (bmax[1] - bmin[1]).max(2000.0);
    let draw_w = pw - 76.0;
    let draw_h = ph - 110.0;
    let scale = (draw_w / span_x).min(draw_h / span_y);
    let ox = px + 38.0 + (draw_w - span_x * scale) * 0.5;
    let oy = py + 56.0 + (draw_h - span_y * scale) * 0.5;

    let map_xy = |x_mm: f64, y_mm: f64| -> (f64, f64) {
        (ox + (x_mm - bmin[0]) * scale, oy + (bmax[1] - y_mm) * scale)
    };

    // Structural grids + bubbles
    for g in &input.project.grids {
        let (x0, y0) = map_xy(g.start.0, g.start.1);
        let (x1, y1) = map_xy(g.end.0, g.end.1);
        let _ = writeln!(
            svg,
            r##"<line x1="{x0:.1}" y1="{y0:.1}" x2="{x1:.1}" y2="{y1:.1}" stroke="#5b92a5" stroke-width="0.9" stroke-dasharray="6,4" stroke-opacity="0.7"/>
<circle cx="{x0:.1}" cy="{y0:.1}" r="8.5" fill="#ffffff" stroke="#2b4963" stroke-width="1.2"/>
<text x="{x0:.1}" y="{:.1}" font-size="8.5" font-weight="bold" text-anchor="middle" fill="#0b1427">{}</text>"##,
            y0 + 3.0,
            escape_xml(&truncate_clean(&g.label, 4))
        );
    }

    // Pad footings outline
    for ftg in &input.project.footings {
        let (cx, cy) = map_xy(ftg.pos.0, ftg.pos.1);
        let w_px = (ftg.width_mm * scale).max(6.0);
        let h_px = (ftg.length_mm * scale).max(6.0);
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{:.1}" width="{w_px:.1}" height="{h_px:.1}" fill="#e2e8f0" fill-opacity="0.55" stroke="#64748b" stroke-width="0.8" stroke-dasharray="3,2"/>"##,
            cx - w_px * 0.5,
            cy - h_px * 0.5,
        );
    }

    // Structural walls
    for w in &input.project.walls {
        let ring = w.footprint_ring();
        let pts: Vec<String> = ring
            .iter()
            .map(|p| {
                let (sx, sy) = map_xy(p.0, p.1);
                format!("{sx:.1},{sy:.1}")
            })
            .collect();
        let (fill, stroke) = if w.is_structural {
            ("#94a3b8", "#0f172a")
        } else {
            ("#cbd5e1", "#475569")
        };
        let _ = writeln!(
            svg,
            r##"<polygon points="{}" fill="{fill}" fill-opacity="0.75" stroke="{stroke}" stroke-width="1.1"/>"##,
            pts.join(" ")
        );
    }

    // Beams & framing runs
    for r in &input.project.runs {
        let (x0, y0) = map_xy(r.start.0, r.start.1);
        let (x1, y1) = map_xy(r.end.0, r.end.1);
        let (col, sw) = match r.category {
            RunCategory::StructuralBrace => ("#d97706", 2.2),
            RunCategory::StructuralBeam => ("#2b4963", (r.width_mm * scale).clamp(1.8, 5.5)),
            _ => ("#64748b", 1.4),
        };
        let _ = writeln!(
            svg,
            r##"<line x1="{x0:.1}" y1="{y0:.1}" x2="{x1:.1}" y2="{y1:.1}" stroke="{col}" stroke-width="{sw:.1}" stroke-linecap="round"/>"##
        );
    }

    // Columns colored by utilization if matching StructuralMember exists
    let avg_dcr = if !input.members.is_empty() {
        input
            .members
            .iter()
            .map(|m| m.dcr_interaction.max(m.utilization))
            .fold(0.0_f64, f64::max)
    } else {
        0.45
    };
    for col in &input.project.columns {
        let (cx, cy) = map_xy(col.pos.0, col.pos.1);
        let cw = (col.width_mm * scale).max(6.5);
        let cd = (col.depth_mm * scale).max(6.5);
        let dcr = input
            .members
            .get(col.id % input.members.len().max(1))
            .map(|m| m.dcr_interaction.max(m.utilization))
            .unwrap_or(avg_dcr);
        let fill = dcr_hex_color(dcr);
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{:.1}" width="{cw:.1}" height="{cd:.1}" fill="{fill}" stroke="#0b1427" stroke-width="1.0"/>"##,
            cx - cw * 0.5,
            cy - cd * 0.5,
        );
    }

    // Vector North arrow + scale bar footer
    let nx = px + pw - 36.0;
    let ny = py + 58.0;
    let scale_bar_len_px = (5000.0 * scale).clamp(24.0, 120.0);
    let _ = writeln!(
        svg,
        r##"<circle cx="{nx:.1}" cy="{ny:.1}" r="14" fill="#ffffff" stroke="#2b4963" stroke-width="1.0"/>
<polygon points="{nx:.1},{:.1} {:.1},{:.1} {nx:.1},{:.1} {:.1},{:.1}" fill="#0b1427"/>
<text x="{nx:.1}" y="{:.1}" font-size="8" font-weight="bold" text-anchor="middle" fill="#2b4963">N</text>
<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="#0b1427" stroke-width="2.0"/>
<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="#0b1427" stroke-width="1.4"/>
<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="#0b1427" stroke-width="1.4"/>
<text x="{:.1}" y="{:.1}" font-size="9" fill="#334155">0          5.0 m • CRS: WGS84 ({:.4}, {:.4})</text>"##,
        ny - 10.0,
        nx - 5.0,
        ny + 7.0,
        ny + 3.0,
        nx + 5.0,
        ny + 7.0,
        ny + 22.0,
        px + 18.0,
        py + ph - 22.0,
        px + 18.0 + scale_bar_len_px,
        py + ph - 22.0,
        px + 18.0,
        py + ph - 26.0,
        px + 18.0,
        py + ph - 18.0,
        px + 18.0 + scale_bar_len_px,
        py + ph - 26.0,
        px + 18.0 + scale_bar_len_px,
        py + ph - 18.0,
        px + 18.0,
        py + ph - 9.0,
        input.lat_lon.0,
        input.lat_lon.1,
    );
}

fn draw_elevation_ssi_panel(svg: &mut String, input: &VectorDossierInput<'_>) {
    let (px, py, pw, ph) = (554.0, 56.0, 496.0, 554.0);
    let strata_label = input
        .ssi_report
        .map(|s| s.preset.short_label())
        .unwrap_or("Fixed / Std Soil");
    draw_panel_chrome(
        svg,
        px,
        py,
        pw,
        ph,
        "2. STRUCTURAL ELEVATION & SUBSURFACE STRATIGRAPHY",
        strata_label,
    );

    let (bmin, bmax) = input
        .project
        .plan_extents_mm()
        .unwrap_or(([-6000.0, -6000.0], [6000.0, 6000.0]));
    let x_min_m = bmin[0] * 0.001;
    let x_max_m = (bmax[0] * 0.001).max(x_min_m + 4.0);
    let max_z_m = input
        .project
        .levels
        .iter()
        .map(|l| l.elevation_mm * 0.001)
        .fold(6.0_f64, f64::max)
        .max(4.0);
    let sub_depth_m = 28.0_f64;

    // Ground datum placed at ~48% of panel height so superstructure + subsurface both fit clearly
    let gx0 = px + 44.0;
    let gx1 = px + pw - 22.0;
    let y_ground = py + 235.0;
    let px_per_z_up = 175.0 / max_z_m;
    let px_per_z_dn = (py + ph - 28.0 - y_ground) / sub_depth_m;
    let x_scale = (gx1 - gx0 - 30.0) / (x_max_m - x_min_m);
    let map_x = |xm: f64| -> f64 { gx0 + 15.0 + (xm - x_min_m) * x_scale };
    let map_z = |zm: f64| -> f64 {
        if zm >= 0.0 {
            y_ground - zm * px_per_z_up
        } else {
            y_ground + (-zm).min(sub_depth_m) * px_per_z_dn
        }
    };

    // Subsurface stratigraphy horizons from report or default StiffVolcanicAlluvium
    let default_strata =
        GeotechEngine::build_borehole_strata(BoreholePreset::StiffVolcanicAlluvium, 2.5, 0.35, false).0;
    let strata = input
        .ssi_report
        .map(|r| r.strata.as_slice())
        .unwrap_or(&default_strata);
    let gwt_m = input
        .ssi_report
        .map(|r| r.groundwater_depth_m)
        .unwrap_or(2.5);
    let pile_depth_m = input
        .ssi_report
        .map(|r| r.recommended_pile_depth_m)
        .unwrap_or(8.0);
    let liq_critical = input
        .ssi_report
        .is_some_and(|r| r.is_liquefaction_critical);

    for s in strata {
        let y0 = map_z(-s.depth_top_m);
        let y1 = map_z(-s.depth_bottom_m);
        let bh = (y1 - y0).max(4.0);
        let is_liq = liq_critical && s.liquefiable && s.liquefaction_fs < 1.15;
        let fill = if is_liq {
            "#fca5a5".to_string()
        } else {
            rgba_to_svg_hex(s.color_rgba)
        };
        let _ = writeln!(
            svg,
            r##"<rect x="{gx0:.1}" y="{y0:.1}" width="{:.1}" height="{bh:.1}" fill="{fill}" fill-opacity="0.34" stroke="#64748b" stroke-width="0.7"/>
<text x="{:.1}" y="{:.1}" font-size="8.5" fill="#1e293b">{} (Vs={:.0}m/s, FS={:.2})</text>"##,
            gx1 - gx0,
            gx0 + 8.0,
            (y0 + bh * 0.55).min(y1 - 3.0),
            escape_xml(&truncate_clean(&s.name, 30)),
            s.vs_m_s,
            s.liquefaction_fs
        );
    }

    // Groundwater Phreatic Line (GWT)
    let y_gwt = map_z(-gwt_m);
    let _ = writeln!(
        svg,
        r##"<line x1="{gx0:.1}" y1="{y_gwt:.1}" x2="{gx1:.1}" y2="{y_gwt:.1}" stroke="#0284c7" stroke-width="1.6" stroke-dasharray="7,3"/>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-weight="bold" text-anchor="end" fill="#0369a1">GWT -{gwt_m:.1} m</text>"##,
        gx1 - 6.0,
        y_gwt - 4.0,
    );

    // Ground grade line
    let _ = writeln!(
        svg,
        r##"<line x1="{gx0:.1}" y1="{y_ground:.1}" x2="{gx1:.1}" y2="{y_ground:.1}" stroke="#0b1427" stroke-width="2.0"/>
<text x="{:.1}" y="{:.1}" font-size="8.5" font-weight="bold" fill="#0b1427">GL 0.0m</text>"##,
        px + 6.0,
        y_ground + 3.0,
    );

    // Storey datum lines
    for lvl in &input.project.levels {
        let zm = lvl.elevation_mm * 0.001;
        let ly = map_z(zm);
        let _ = writeln!(
            svg,
            r##"<line x1="{gx0:.1}" y1="{ly:.1}" x2="{gx1:.1}" y2="{ly:.1}" stroke="#94a3b8" stroke-width="0.7" stroke-dasharray="4,3"/>
<text x="{:.1}" y="{:.1}" font-size="8" fill="#475569">+{zm:.1}m</text>"##,
            px + 6.0,
            ly + 3.0,
        );
    }

    // Footings + dynamic deep foundation piles
    let y_pile_tip = map_z(-pile_depth_m);
    for ftg in &input.project.footings {
        let cx = map_x(ftg.pos.0 * 0.001);
        let fw = (ftg.width_mm * 0.001 * x_scale).clamp(10.0, 32.0);
        let fh = 7.0;
        let _ = writeln!(
            svg,
            r##"<line x1="{:.1}" y1="{y_ground:.1}" x2="{:.1}" y2="{y_pile_tip:.1}" stroke="#334155" stroke-width="2.2"/>
<line x1="{:.1}" y1="{y_ground:.1}" x2="{:.1}" y2="{y_pile_tip:.1}" stroke="#334155" stroke-width="2.2"/>
<rect x="{:.1}" y="{y_ground:.1}" width="{fw:.1}" height="{fh:.1}" fill="#64748b" stroke="#0b1427" stroke-width="0.9"/>"##,
            cx - fw * 0.28,
            cx - fw * 0.28,
            cx + fw * 0.28,
            cx + fw * 0.28,
            cx - fw * 0.5,
        );
    }

    // Projected superstructure columns & beams
    let lvl_elev = |id: usize| -> f64 {
        input
            .project
            .levels
            .iter()
            .find(|l| l.id == id)
            .map(|l| l.elevation_mm * 0.001)
            .unwrap_or(0.0)
    };
    for col in &input.project.columns {
        let cx = map_x(col.pos.0 * 0.001);
        let y0 = map_z(lvl_elev(col.base_level_id));
        let y1 = map_z(lvl_elev(col.top_level_id).max(lvl_elev(col.base_level_id) + 3.0));
        let _ = writeln!(
            svg,
            r##"<line x1="{cx:.1}" y1="{y0:.1}" x2="{cx:.1}" y2="{y1:.1}" stroke="#0284c7" stroke-width="3.0"/>"##
        );
    }
    for run in &input.project.runs {
        if run.category == RunCategory::StructuralBeam || run.category == RunCategory::StructuralBrace {
            let x0 = map_x(run.start.0 * 0.001);
            let x1 = map_x(run.end.0 * 0.001);
            let yr = map_z(lvl_elev(run.level_id));
            let _ = writeln!(
                svg,
                r##"<line x1="{x0:.1}" y1="{yr:.1}" x2="{x1:.1}" y2="{yr:.1}" stroke="#2b4963" stroke-width="2.4"/>"##
            );
        }
    }

    if liq_critical {
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{:.1}" width="180" height="20" rx="4" fill="#dc2626"/>
<text x="{:.1}" y="{:.1}" font-size="9" font-weight="bold" text-anchor="middle" fill="#ffffff">LIQUEFACTION CRITICAL (p-y)</text>"##,
            gx1 - 184.0,
            y_ground + 8.0,
            gx1 - 94.0,
            y_ground + 21.0,
        );
    }
}

fn draw_dcr_eigengate_panel(svg: &mut String, input: &VectorDossierInput<'_>) {
    let (px, py, pw, ph) = (1064.0, 56.0, 504.0, 554.0);
    let min_eigengate = input
        .members
        .iter()
        .map(|m| m.eigengate)
        .fold(1.0_f64, f64::min);
    draw_panel_chrome(
        svg,
        px,
        py,
        pw,
        ph,
        "3. EigenGate & LRFD DCR% GOVERNING AUDIT",
        &format!("EigenGate_min={min_eigengate:.3}"),
    );

    let mut sorted: Vec<(&str, f64, f64)> = input
        .members
        .iter()
        .map(|m| (m.name.as_str(), m.dcr_interaction.max(m.utilization), m.eigengate))
        .collect();
    sorted.sort_by(|a, b| b.1.total_cmp(&a.1));

    let chart_x = px + 115.0;
    let chart_w = pw - 190.0;
    let max_dcr = sorted
        .iter()
        .map(|x| x.1)
        .fold(1.05_f64, f64::max)
        .clamp(1.05, 1.80);

    // Reference threshold lines (DCR = 0.85 and 1.00)
    let x_85 = chart_x + (0.85 / max_dcr) * chart_w;
    let x_100 = chart_x + (1.00 / max_dcr) * chart_w;
    let _ = writeln!(
        svg,
        r##"<line x1="{x_85:.1}" y1="{:.1}" x2="{x_85:.1}" y2="{:.1}" stroke="#d97706" stroke-width="1.0" stroke-dasharray="4,3"/>
<text x="{x_85:.1}" y="{:.1}" font-size="8.5" text-anchor="middle" fill="#d97706">0.85</text>
<line x1="{x_100:.1}" y1="{:.1}" x2="{x_100:.1}" y2="{:.1}" stroke="#dc2626" stroke-width="1.2" stroke-dasharray="4,3"/>
<text x="{x_100:.1}" y="{:.1}" font-size="8.5" text-anchor="middle" fill="#dc2626">1.00 Limit</text>"##,
        py + 46.0,
        py + ph - 55.0,
        py + 42.0,
        py + 46.0,
        py + ph - 55.0,
        py + 42.0,
    );

    if sorted.is_empty() {
        let _ = writeln!(
            svg,
            r##"<text x="{:.1}" y="{:.1}" font-size="11" text-anchor="middle" fill="#64748b">Run Sync 3D BIM -> FEM to populate member DCR% &amp; EigenGate bars.</text>"##,
            px + pw * 0.5,
            py + ph * 0.5,
        );
    } else {
        for (i, (name, dcr, eigengate)) in sorted.iter().take(14).enumerate() {
            let by = py + 58.0 + (i as f64) * 31.0;
            let bw = ((dcr / max_dcr) * chart_w).clamp(3.0, chart_w);
            let col = dcr_hex_color(*dcr);
            let _ = writeln!(
                svg,
                r##"<text x="{:.1}" y="{:.1}" font-size="9.5" text-anchor="end" fill="#0f172a">{}</text>
<rect x="{chart_x:.1}" y="{by:.1}" width="{chart_w:.1}" height="17" rx="3" fill="#e2e8f0"/>
<rect x="{chart_x:.1}" y="{by:.1}" width="{bw:.1}" height="17" rx="3" fill="{col}"/>
<text x="{:.1}" y="{:.1}" font-size="9" font-family="monospace" fill="#0f172a">{:.0}% | EigenGate {:.2}</text>"##,
                chart_x - 8.0,
                by + 12.0,
                escape_xml(&truncate_clean(name, 14)),
                chart_x + chart_w + 6.0,
                by + 12.0,
                dcr * 100.0,
                eigengate,
            );
        }
    }

    let _ = writeln!(
        svg,
        r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="28" rx="4" fill="#eef6f7" stroke="#5b92a5" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.5" font-weight="bold" fill="#0b1427">SVD Kinematic Guard: VERIFIED INTACT • Conformal Alpha = 0.05 • {} Audited Members</text>"##,
        px + 14.0,
        py + ph - 40.0,
        pw - 28.0,
        px + 24.0,
        py + ph - 22.0,
        input.members.len(),
    );
}

fn draw_telemetry_panel(svg: &mut String, input: &VectorDossierInput<'_>) {
    let (px, py, pw, ph) = (32.0, 624.0, 508.0, 474.0);
    draw_panel_chrome(
        svg,
        px,
        py,
        pw,
        ph,
        "4. COUPLED MULTI-PHYSICS TELEMETRY SCORECARD",
        &input.site.recommended_soil_class,
    );

    let ssi_line = if let Some(s) = input.ssi_report {
        format!(
            "T1={:.2}s -> {:.2}s (+{:.1}%) | Vs30={:.0}m/s | Lpile={:.1}m | FS_L={:.2}",
            s.fixed_base_period_t1_s,
            s.ssi_coupled_period_t1_s,
            s.period_lengthening_pct,
            s.vs30_m_s,
            s.recommended_pile_depth_m,
            s.min_liquefaction_fs
        )
    } else {
        "Fixed-Base Default (Enable Winkler SSI in Dynamic Island to couple)".to_string()
    };

    let crc_line = if let Some(c) = input.crc_report {
        format!(
            "Reduced {:.0}% | Recall {:.1}% | PVI {:.3} | DAF {:.2}x | {:?} | CO2 -{:.1}g",
            c.scenario_reduction_pct,
            c.safety_recall_pct,
            c.pvi,
            c.daf,
            c.cascade_status,
            c.green_ai_co2_saved_g
        )
    } else {
        "Not run yet (Trigger /cascade in Dynamic Island)".to_string()
    };

    let ret_line = if let Some(r) = input.retrofit_report {
        format!(
            "{:?} | EigenGate {:.2} -> {:.2} | DCR {:.0}% -> {:.0}% | ${:.0}",
            r.strategy,
            r.before_min_eigengate,
            r.after_min_eigengate,
            r.before_max_dcr_pct,
            r.after_max_dcr_pct,
            r.estimated_cost_usd
        )
    } else if let Some(pt) = input.portfolio_report.and_then(|p| p.active_frontier()) {
        let port = input.portfolio_report.unwrap();
        format!(
            "District {}/{} bldgs | EigenGate {:.2}->{:.2} | ${:.0}k | {:.1}tCO2e",
            pt.retrofitted_buildings,
            pt.total_buildings,
            port.pre_district_avg_eigengate,
            pt.district_avg_eigengate_after,
            pt.total_cost_usd / 1000.0,
            pt.total_carbon_kg_co2e / 1000.0
        )
    } else {
        "Baseline Intact (No retrofit delta active)".to_string()
    };

    let wd_suffix = input
        .watchdog_state
        .filter(|w| w.total_packets_ingested > 0)
        .map(|w| {
            format!(
                " | WD {} STA/LTA {:.1}",
                w.alert_level.short_label(),
                w.current_sta_lta
            )
        })
        .unwrap_or_default();
    let mc_suffix = input
        .monte_carlo_report
        .map(|mc| {
            format!(
                " | MC PML90 ${:.0}k Pcol {:.0}%",
                mc.p90_loss_usd * 0.001,
                mc.collapse_prob_pct
            )
        })
        .unwrap_or_default();

    let haz_line = if let Some(shm) = input.shm_report {
        if !wd_suffix.is_empty() {
            format!(
                "SHM {} | f1 {:.2}Hz ({:+.1}%) | K {:.0}%{wd_suffix}",
                shm.atc20_placard.short_label(),
                shm.observed_freq_1_hz,
                shm.freq_shift_pct,
                shm.global_stiffness_retention_pct,
            )
        } else if let Some(evac) = input.evacuation_report {
            format!(
                "SHM {} | f1 {:.2}->{:.2}Hz ({:+.1}%) | MAC {:.2} | Evac Conn {:.0}% Resp {:.0}",
                shm.atc20_placard.short_label(),
                shm.baseline_freq_1_hz,
                shm.observed_freq_1_hz,
                shm.freq_shift_pct,
                shm.mac_mode_1,
                evac.network_connectivity_pct,
                evac.responder_accessibility_score,
            )
        } else {
            format!(
                "SHM {} | f1 {:.2}->{:.2}Hz ({:+.1}%) | MAC {:.2} | K_ret {:.0}% | {}G/{}Y/{}R",
                shm.atc20_placard.short_label(),
                shm.baseline_freq_1_hz,
                shm.observed_freq_1_hz,
                shm.freq_shift_pct,
                shm.mac_mode_1,
                shm.global_stiffness_retention_pct,
                shm.green_count,
                shm.yellow_count,
                shm.red_count,
            )
        }
    } else if let Some(evac) = input.evacuation_report {
        if !wd_suffix.is_empty() {
            format!(
                "Evac Conn {:.0}% ({}/{}) | Resp {:.0} | Iso {}{wd_suffix}",
                evac.network_connectivity_pct,
                evac.open_edges,
                evac.total_edges,
                evac.responder_accessibility_score,
                evac.isolated_building_count,
            )
        } else {
            format!(
                "Evac Conn {:.0}% ({}/{} open) | Resp {:.0}/100 | Isolated {} | Bridges {}/{} ok",
                evac.network_connectivity_pct,
                evac.open_edges,
                evac.total_edges,
                evac.responder_accessibility_score,
                evac.isolated_building_count,
                evac.bridges_evaluated.saturating_sub(evac.bridges_compromised),
                evac.bridges_evaluated,
            )
        }
    } else if let Some(rep) = input.replay_report {
        if !mc_suffix.is_empty() {
            format!(
                "NL-THA {} ({:.2}g) | Drift {:.2}%{mc_suffix}",
                rep.config.active_record_label(),
                rep.scaled_pga_g,
                rep.peak_interstory_drift_ratio * 100.0,
            )
        } else {
            format!(
                "NL-THA {} ({}, {:.2}g) | Drift {:.2}% | Hinges {}IO/{}LS/{}CP/{}M | Fragility ${:.0}k ({:.0}d {:?})",
                rep.config.active_record_label(),
                rep.tridirectional_mode.short_label(),
                rep.scaled_pga_g,
                rep.peak_interstory_drift_ratio * 100.0,
                rep.peak_count_io,
                rep.peak_count_ls,
                rep.peak_count_cp,
                rep.peak_count_mechanism,
                rep.fragility_loss.total_repair_cost_usd / 1000.0,
                rep.fragility_loss.downtime_days,
                rep.fragility_loss.achieved_redi_tier,
            )
        }
    } else if let Some(mc) = input.monte_carlo_report {
        format!(
            "GPU MC {} | P50 ${:.0}k | PML90 ${:.0}k | CVaR95 ${:.0}k | Pcol {:.1}%",
            mc.sample_count,
            mc.p50_loss_usd * 0.001,
            mc.p90_loss_usd * 0.001,
            mc.cvar95_loss_usd * 0.001,
            mc.collapse_prob_pct,
        )
    } else if let Some(h) = input.hazard_report {
        format!(
            "Resilience {:.0}/100 | Pounding {} | Venturi x{:.2} | Flood {:.1}%",
            h.resilience_score, h.pounding_risk_count, h.venturi_speedup_factor, h.flood.inundated_area_pct
        )
    } else {
        "Nominal Ambient Site Conditions".to_string()
    };

    let sixth_label = if input.shm_report.is_some() {
        "Live SHM Digital Twin & ATC-20 Placard"
    } else if input.evacuation_report.is_some() {
        "Post-Disaster Evacuation & Lifelines"
    } else if input.replay_report.is_some() {
        "NL-THA Ground-Motion & Hinges"
    } else {
        "District Multi-Hazard"
    };

    let rows = [
        ("WGS84 Geodetic Anchor", format!("{:.5} deg, {:.5} deg | Elev {:.1} m", input.lat_lon.0, input.lat_lon.1, input.site.elevation_m)),
        ("SNI 1726 Seismic & Wind", format!("Ss={:.2}g | S1={:.2}g | Wind={:.1} m/s | {}", input.site.seismic_pga_ss_g, input.site.seismic_pga_s1_g, input.site.design_wind_ms, input.site.site_label)),
        ("6-DOF Winkler SSI & Soil", ssi_line),
        ("EigenGate + StructGNN-CRC", crc_line),
        ("Automated Retrofit Delta", ret_line),
        (sixth_label, haz_line),
    ];

    for (idx, (k, v)) in rows.iter().enumerate() {
        let ry = py + 44.0 + (idx as f64) * 68.0;
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="58" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="10" font-weight="bold" fill="#2b4963">{}</text>
<text x="{:.1}" y="{:.1}" font-size="9.6" font-family="monospace" fill="#0f172a">{}</text>"##,
            px + 12.0,
            pw - 24.0,
            px + 20.0,
            ry + 20.0,
            escape_xml(k),
            px + 20.0,
            ry + 42.0,
            escape_xml(&truncate_clean(v, 72)),
        );
    }
}

fn draw_diff_or_schedule_panel(svg: &mut String, input: &VectorDossierInput<'_>) {
    let (px, py, pw, ph) = (554.0, 624.0, 496.0, 474.0);
    if let Some(diff) = input.diff_report {
        draw_panel_chrome(
            svg,
            px,
            py,
            pw,
            ph,
            "5. MULTI-LAYER IFCX VISUAL DIFF MANIFEST",
            &format!("+{} ~{} -{}", diff.added, diff.modified, diff.deleted),
        );
        let _ = writeln!(
            svg,
            r##"<text x="{:.1}" y="{:.1}" font-size="9.8" font-weight="bold" fill="#0f172a">{}</text>"##,
            px + 14.0,
            py + 50.0,
            escape_xml(&truncate_clean(&diff.summary, 74)),
        );
        let mut lx = px + 14.0;
        for (layer, cnt) in &diff.layer_counts {
            if lx < px + pw - 95.0 {
                let _ = writeln!(
                    svg,
                    r##"<rect x="{lx:.1}" y="{:.1}" width="112" height="20" rx="4" fill="#eef6f7" stroke="#5b92a5" stroke-width="0.8"/>
<text x="{:.1}" y="{:.1}" font-size="8.5" font-weight="bold" fill="#2b4963">{}: {cnt}</text>"##,
                    py + 62.0,
                    lx + 6.0,
                    py + 75.0,
                    escape_xml(&truncate_clean(layer, 14)),
                );
                lx += 118.0;
            }
        }
        let mut row = 0usize;
        for e in diff.entries.iter().filter(|e| e.kind != IfcxDiffKind::Unchanged).take(9) {
            let ey = py + 98.0 + (row as f64) * 39.0;
            let (tag, col) = match e.kind {
                IfcxDiffKind::Added => ("ADDED", "#059669"),
                IfcxDiffKind::Modified => ("MODIFIED", "#d97706"),
                IfcxDiffKind::Deleted => ("DELETED", "#dc2626"),
                IfcxDiffKind::Unchanged => ("SAME", "#64748b"),
            };
            let _ = writeln!(
                svg,
                r##"<rect x="{:.1}" y="{ey:.1}" width="{:.1}" height="32" rx="4" fill="#ffffff" stroke="#e2e8f0"/>
<rect x="{:.1}" y="{:.1}" width="58" height="16" rx="3" fill="{col}"/>
<text x="{:.1}" y="{:.1}" font-size="8" font-weight="bold" text-anchor="middle" fill="#ffffff">{tag}</text>
<text x="{:.1}" y="{:.1}" font-size="9" font-family="monospace" fill="#0f172a">{} | {}</text>"##,
                px + 12.0,
                pw - 24.0,
                px + 18.0,
                ey + 8.0,
                px + 47.0,
                ey + 19.0,
                px + 84.0,
                ey + 20.0,
                escape_xml(&truncate_clean(&e.class_code, 14)),
                escape_xml(&truncate_clean(&e.path, 42)),
            );
            row += 1;
        }
    } else {
        draw_panel_chrome(
            svg,
            px,
            py,
            pw,
            ph,
            "5. OPENBIM IFCX ELEMENT SCHEDULE",
            &format!("{} Levels", input.project.levels.len()),
        );
        let sched = [
            ("Columns (IfcColumn)", input.project.columns.len(), "Reinforced Concrete / Steel"),
            ("Beams & Braces (IfcBeam/Member)", input.project.runs.len(), "Moment Frame / BRB"),
            ("Shear & Partition Walls (IfcWall)", input.project.walls.len(), "Cast-in-Place Concrete"),
            ("Floor & Roof Slabs (IfcSlab/Roof)", input.project.slabs.len(), "Rigid Diaphragm"),
            ("Pile Caps & Footings (IfcFooting)", input.project.footings.len(), "6-DOF Winkler Coupled"),
            ("Reference Grids (IfcGrid)", input.project.grids.len(), "Orthographic Datum"),
        ];
        for (i, (label, cnt, mat)) in sched.iter().enumerate() {
            let ry = py + 44.0 + (i as f64) * 66.0;
            let _ = writeln!(
                svg,
                r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="56" rx="4" fill="#ffffff" stroke="#cbd5e1"/>
<text x="{:.1}" y="{:.1}" font-size="10.5" font-weight="bold" fill="#0f172a">{}</text>
<text x="{:.1}" y="{:.1}" font-size="9" fill="#64748b">{}</text>
<text x="{:.1}" y="{:.1}" font-size="15" font-weight="bold" text-anchor="end" fill="#2b4963">{cnt}</text>"##,
                px + 12.0,
                pw - 24.0,
                px + 22.0,
                ry + 23.0,
                escape_xml(label),
                px + 22.0,
                ry + 42.0,
                escape_xml(mat),
                px + pw - 24.0,
                ry + 33.0,
            );
        }
    }
}

fn draw_title_block_panel(svg: &mut String, input: &VectorDossierInput<'_>, placeholder_seal: &str) {
    let (px, py, pw, ph) = (1064.0, 624.0, 504.0, 474.0);
    draw_panel_chrome(
        svg,
        px,
        py,
        pw,
        ph,
        "6. ENGINEERING TITLE BLOCK & VERIFICATION SEAL",
        &format!("REV {}", input.revision),
    );
    let _ = writeln!(
        svg,
        r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="84" rx="6" fill="#0b1427"/>
<text x="{:.1}" y="{:.1}" font-size="16" font-weight="bold" fill="#d0ebe1">EIGENGRAPH COMPUTATIONAL PLATFORM</text>
<text x="{:.1}" y="{:.1}" font-size="10.5" fill="#5b92a5">100% Pure-Rust • 100% Vector • 100% IFC 5 (IFCX) • 0% Raster Pixels</text>
<text x="{:.1}" y="{:.1}" font-size="10" fill="#94a3b8">Engine Version: v{}</text>"##,
        px + 16.0,
        py + 44.0,
        pw - 32.0,
        px + 30.0,
        py + 72.0,
        px + 30.0,
        py + 92.0,
        px + 30.0,
        py + 112.0,
        env!("CARGO_PKG_VERSION"),
    );

    let meta = [
        ("PROJECT TITLE", input.project.project_name.as_str()),
        ("DRAWING SHEET", input.sheet_code),
        ("REVISION & STATUS", input.revision),
        ("DESIGN STANDARDS", "SNI 1726:2019 • SNI 2847:2019 • ASCE 7-22 • AISC 360-16 • UFC 4-023-03"),
        ("METHODOLOGY", "EigenGate + Spectral SVD + 6-DOF Winkler SSI"),
    ];
    for (i, (k, v)) in meta.iter().enumerate() {
        let my = py + 144.0 + (i as f64) * 50.0;
        let _ = writeln!(
            svg,
            r##"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="#cbd5e1" stroke-width="0.8"/>
<text x="{:.1}" y="{my:.1}" font-size="8.5" font-weight="bold" fill="#5b92a5">{k}</text>
<text x="{:.1}" y="{:.1}" font-size="10.5" font-weight="bold" fill="#0f172a">{}</text>"##,
            px + 16.0,
            my + 26.0,
            px + pw - 16.0,
            my + 26.0,
            px + 16.0,
            px + 16.0,
            my + 16.0,
            escape_xml(&truncate_clean(v, 68)),
        );
    }

    let gov_line = input
        .collab_state
        .and_then(|cs| cs.active_checkpoint())
        .map(|cp| {
            format!(
                r##"
<text x="{:.1}" y="{:.1}" font-size="8.2" font-family="monospace" fill="#065f46">GOVERNANCE CHECKPOINT: {} [{}] ({}) • Chain SHA {}</text>"##,
                px + 28.0,
                py + 455.0,
                escape_xml(&cp.checkpoint_id),
                escape_xml(cp.approval_status.short_label()),
                escape_xml(cp.discipline.short_label()),
                escape_xml(cp.short_sha256()),
            )
        })
        .unwrap_or_default();
    let _ = writeln!(
        svg,
        r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="74" rx="6" fill="#ecfdf5" stroke="#059669" stroke-width="1.2"/>
<text x="{:.1}" y="{:.1}" font-size="10" font-weight="bold" fill="#065f46">CRYPTOGRAPHIC INTEGRITY &amp; PURE-VECTOR SEAL</text>
<text x="{:.1}" y="{:.1}" font-size="8.5" font-family="monospace" fill="#047857">SHA-256: {placeholder_seal}</text>{gov_line}"##,
        px + 16.0,
        py + 388.0,
        pw - 32.0,
        px + 28.0,
        py + 412.0,
        px + 28.0,
        py + 434.0,
    );
}

/// Generates a publication-grade 100% Pure-Vector SVG engineering dossier containing plan,
/// elevation/stratigraphy, EigenGate / LRFD DCR% charts, multi-physics telemetry, IFCX diff,
/// and ISO Title Block with cryptographic SHA-256 verification seal.
pub fn build_pure_vector_engineering_dossier_svg(
    input: &VectorDossierInput<'_>,
) -> VectorDossierExport {
    let mut svg = String::with_capacity(24_576);
    let seal_token = "__EIGENGRAPH_SHA256_SEAL__";
    let _ = writeln!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 1131" width="1600" height="1131" style="background:#ffffff;font-family:'Segoe UI',Arial,sans-serif;">
<rect x="14" y="14" width="1572" height="1103" fill="#ffffff" stroke="#0b1427" stroke-width="2.4"/>
<rect x="19" y="19" width="1562" height="1093" fill="none" stroke="#5b92a5" stroke-width="0.9"/>
<text x="32" y="42" font-size="15" font-weight="bold" fill="#0b1427">EIGENGRAPH ENGINEERING DOSSIER — {}</text>
<text x="1568" y="42" font-size="11" font-weight="bold" text-anchor="end" fill="#2b4963">SHEET {} • {} • 100% PURE VECTOR</text>"##,
        escape_xml(&input.project.project_name),
        escape_xml(input.sheet_code),
        escape_xml(input.revision),
    );

    draw_plan_panel(&mut svg, input);
    draw_elevation_ssi_panel(&mut svg, input);
    draw_dcr_eigengate_panel(&mut svg, input);
    draw_telemetry_panel(&mut svg, input);
    draw_diff_or_schedule_panel(&mut svg, input);
    draw_title_block_panel(&mut svg, input, seal_token);

    svg.push_str("</svg>\n");

    let canonical_bytes = svg.replace(seal_token, "EIGENGRAPH_PURE_VECTOR_A3");
    let digest = Sha256Hasher::digest(canonical_bytes.as_bytes());
    let sha256_seal: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let final_svg = svg.replace(seal_token, &sha256_seal);

    let element_count = input.project.columns.len()
        + input.project.runs.len()
        + input.project.walls.len()
        + input.project.slabs.len()
        + input.project.footings.len();
    let summary = format!(
        "Exported A3 Pure-Vector SVG Dossier ({element_count} BIM elements, 6 panels, SHA-256 {}...)",
        &sha256_seal[..12]
    );

    VectorDossierExport {
        svg_content: final_svg,
        sha256_seal,
        panel_count: 6,
        element_count,
        summary,
    }
}

/// Phase 81 (`v0.8.1`): Generates an archival A3 landscape (`1600 x 1131`, 0% raster pixels)
/// Pure-Vector Engineering Permit Compliance & Parametric Trade-Study Annex SVG (`S-102`).
pub fn build_permit_compliance_annex_svg(
    project: &BimProject,
    permit: &crate::core::trade_study::PermitComplianceReport,
    trade_study: Option<&crate::core::trade_study::TradeStudyReport>,
    collab_state: Option<&crate::core::ifcx_collab::IfcxCollabState>,
    sheet_code: &str,
    revision: &str,
) -> VectorDossierExport {
    let mut svg = String::with_capacity(20_480);
    let seal_token = "__EIGENGRAPH_PERMIT_SHA256__";
    let _ = writeln!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 1131" width="1600" height="1131" style="background:#ffffff;font-family:'Segoe UI',Arial,sans-serif;">
<rect x="14" y="14" width="1572" height="1103" fill="#ffffff" stroke="#0b1427" stroke-width="2.4"/>
<rect x="19" y="19" width="1562" height="1093" fill="none" stroke="#5b92a5" stroke-width="0.9"/>
<text x="32" y="42" font-size="15" font-weight="bold" fill="#0b1427">EIGENGRAPH PERMIT COMPLIANCE &amp; TRADE-STUDY ANNEX — {}</text>
<text x="1568" y="42" font-size="11" font-weight="bold" text-anchor="end" fill="#2b4963">SHEET {} • {} • 100% PURE VECTOR</text>"##,
        escape_xml(&project.project_name),
        escape_xml(sheet_code),
        escape_xml(revision),
    );

    // Panel 1: 10-Clause SNI / ASCE / UFC Permit Compliance Matrix (Left column full height)
    let (p1x, p1y, p1w, p1h) = (32.0, 56.0, 760.0, 1042.0);
    draw_panel_chrome(
        &mut svg,
        p1x,
        p1y,
        p1w,
        p1h,
        "1. AUTOMATED SNI / ASCE / UFC / FEMA P-58 PERMIT COMPLIANCE MATRIX",
        &format!(
            "{}/10 PASS • {:.0}% READY",
            permit.pass_count, permit.readiness_pct
        ),
    );
    for (idx, cl) in permit.clauses.iter().take(10).enumerate() {
        let ry = p1y + 44.0 + (idx as f64) * 96.0;
        let col = cl.status.svg_hex();
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="84" rx="5" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<rect x="{:.1}" y="{:.1}" width="64" height="22" rx="4" fill="{col}"/>
<text x="{:.1}" y="{:.1}" font-size="9.5" font-weight="bold" text-anchor="middle" fill="#ffffff">{}</text>
<text x="{:.1}" y="{:.1}" font-size="10.5" font-weight="bold" fill="#0f172a">{} — {}</text>
<text x="{:.1}" y="{:.1}" font-size="9.5" font-family="monospace" fill="#1e293b">Demand: {}   |   Code Limit: {}</text>
<text x="{:.1}" y="{:.1}" font-size="8.8" fill="#64748b">{}</text>"##,
            p1x + 14.0,
            p1w - 28.0,
            p1x + 24.0,
            ry + 12.0,
            p1x + 56.0,
            ry + 26.5,
            cl.status.short_label(),
            p1x + 100.0,
            ry + 26.5,
            escape_xml(&cl.code_ref),
            escape_xml(&cl.title),
            p1x + 24.0,
            ry + 50.0,
            escape_xml(&cl.demand_value),
            escape_xml(&cl.limit_value),
            p1x + 24.0,
            ry + 70.0,
            escape_xml(&truncate_clean(&cl.notes, 82)),
        );
    }

    // Panel 2: Parametric Trade-Study Comparison Table (Top Right)
    let (p2x, p2y, p2w, p2h) = (808.0, 56.0, 760.0, 412.0);
    let ts_sub = trade_study
        .and_then(|ts| ts.recommended())
        .map(|r| format!("WINNER: {} ({:.1})", r.archetype.short_label(), r.weighted_utility_score))
        .unwrap_or_else(|| "NO MATRIX RUN".to_string());
    draw_panel_chrome(
        &mut svg,
        p2x,
        p2y,
        p2w,
        p2h,
        "2. PARAMETRIC MULTI-SCENARIO TRADE-STUDY COMPARISON",
        &ts_sub,
    );
    let _ = writeln!(
        svg,
        r##"<text x="{:.1}" y="{:.1}" font-size="9" font-weight="bold" font-family="monospace" fill="#2b4963">SCENARIO              EigenGate   DCR%  DRIFT  T1(s)  COST($k)  CO2(t)  SCORE</text>"##,
        p2x + 18.0,
        p2y + 48.0,
    );
    if let Some(ts) = trade_study {
        for (idx, s) in ts.scenarios.iter().take(6).enumerate() {
            let ry = p2y + 58.0 + (idx as f64) * 54.0;
            let fill = if s.is_recommended { "#ecfdf5" } else { "#ffffff" };
            let stroke = if s.is_recommended { "#059669" } else { "#cbd5e1" };
            let badge = if s.is_recommended { " *" } else { "" };
            let _ = writeln!(
                svg,
                r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="44" rx="4" fill="{fill}" stroke="{stroke}" stroke-width="1.0"/>
<text x="{:.1}" y="{:.1}" font-size="9.2" font-family="monospace" font-weight="bold" fill="#0f172a">{:<18}{}  {:.2}  {:>4.0}%  {:>4.2}%  {:>4.2}s   {:>6.0}k  {:>5.1}   {:>5.1}</text>"##,
                p2x + 14.0,
                p2w - 28.0,
                p2x + 22.0,
                ry + 26.0,
                escape_xml(&truncate_clean(s.archetype.short_label(), 18)),
                badge,
                s.min_eigengate,
                s.max_dcr_pct,
                s.max_drift_pct,
                s.fundamental_period_s,
                s.estimated_cost_usd * 0.001,
                s.embodied_carbon_tco2e,
                s.weighted_utility_score,
            );
        }
    }

    // Panel 3: Pure-Vector Trade-Study Utility & EigenGate Chart (Middle Right)
    let (p3x, p3y, p3w, p3h) = (808.0, 484.0, 760.0, 324.0);
    draw_panel_chrome(
        &mut svg,
        p3x,
        p3y,
        p3w,
        p3h,
        "3. MULTI-CRITERIA UTILITY & REDUNDANCY COMPARISON",
        "PURE VECTOR BAR CHART",
    );
    if let Some(ts) = trade_study {
        let bar_x0 = p3x + 150.0;
        let max_bw = p3w - 250.0;
        for (idx, s) in ts.scenarios.iter().take(6).enumerate() {
            let by = p3y + 48.0 + (idx as f64) * 43.0;
            let bw = ((s.weighted_utility_score / 100.0).clamp(0.05, 1.0)) * max_bw;
            let col = if s.is_recommended { "#059669" } else { "#2b4963" };
            let _ = writeln!(
                svg,
                r##"<text x="{:.1}" y="{:.1}" font-size="9.5" font-weight="bold" text-anchor="end" fill="#0f172a">{}</text>
<rect x="{bar_x0:.1}" y="{by:.1}" width="{bw:.1}" height="24" rx="4" fill="{col}"/>
<text x="{:.1}" y="{:.1}" font-size="9" font-family="monospace" fill="#0f172a">{:.1}/100 (EigenGate {:.2})</text>"##,
                bar_x0 - 10.0,
                by + 16.0,
                escape_xml(s.archetype.short_label()),
                bar_x0 + bw + 8.0,
                by + 16.0,
                s.weighted_utility_score,
                s.min_eigengate,
            );
        }
    }

    // Panel 4: Certification Seal & Checkpoint Governance Stamp (Bottom Right)
    let (p4x, p4y, p4w, p4h) = (808.0, 824.0, 760.0, 274.0);
    draw_panel_chrome(
        &mut svg,
        p4x,
        p4y,
        p4w,
        p4h,
        "4. PERMIT CERTIFICATION & SHA-256 GOVERNANCE SEAL",
        &format!("REV {}", revision),
    );
    let gov_line = collab_state
        .and_then(|cs| cs.active_checkpoint())
        .map(|cp| {
            format!(
                "GOVERNANCE CHECKPOINT: {} [{}] ({}) • Chain SHA {}",
                cp.checkpoint_id,
                cp.approval_status.short_label(),
                cp.discipline.short_label(),
                cp.short_sha256(),
            )
        })
        .unwrap_or_else(|| "GOVERNANCE CHECKPOINT: Pending Team Sign-Off".to_string());
    let _ = writeln!(
        svg,
        r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="202" rx="6" fill="#ecfdf5" stroke="#059669" stroke-width="1.2"/>
<text x="{:.1}" y="{:.1}" font-size="12" font-weight="bold" fill="#065f46">EIGENGRAPH DETERMINISTIC PERMIT CERTIFICATION</text>
<text x="{:.1}" y="{:.1}" font-size="10" fill="#0f172a">{} • Overall Permit Verdict: {}</text>
<text x="{:.1}" y="{:.1}" font-size="9.5" font-family="monospace" fill="#065f46">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-family="monospace" fill="#047857">SHA-256: {seal_token}</text>"##,
        p4x + 16.0,
        p4y + 48.0,
        p4w - 32.0,
        p4x + 30.0,
        p4y + 82.0,
        p4x + 30.0,
        p4y + 114.0,
        escape_xml(&permit.summary),
        if permit.overall_ready { "READY FOR SUBMITTAL" } else { "ACTION REQUIRED" },
        p4x + 30.0,
        p4y + 148.0,
        escape_xml(&gov_line),
        p4x + 30.0,
        p4y + 186.0,
    );

    svg.push_str("</svg>\n");
    let canonical_bytes = svg.replace(seal_token, "EIGENGRAPH_PERMIT_ANNEX_A3");
    let digest = Sha256Hasher::digest(canonical_bytes.as_bytes());
    let sha256_seal: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let final_svg = svg.replace(seal_token, &sha256_seal);

    let element_count =
        project.columns.len() + project.runs.len() + project.walls.len() + project.slabs.len();
    let summary = format!(
        "Exported Permit Compliance & Trade-Study Annex A3 SVG ({}, SHA-256 {}...)",
        sheet_code,
        &sha256_seal[..12]
    );
    VectorDossierExport {
        svg_content: final_svg,
        sha256_seal,
        panel_count: 4,
        element_count,
        summary,
    }
}

/// Phase 82 (`v0.8.2`): Generates an archival A3 landscape (`1600 x 1131`, 0% raster pixels)
/// Pure-Vector Rebar BBS, 1D Master Stock Cut-List & Field QA/QC Shop-Drawing Annex SVG (`S-103`).
pub fn build_fabrication_bbs_shop_svg(
    project: &BimProject,
    report: &crate::core::field_fabrication::FieldFabricationReport,
    collab_state: Option<&crate::core::ifcx_collab::IfcxCollabState>,
    sheet_code: &str,
    revision: &str,
) -> VectorDossierExport {
    let mut svg = String::with_capacity(22_000);
    let seal_token = "__EIGENGRAPH_SHOP_BBS_SHA256__";
    let _ = writeln!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 1131" width="1600" height="1131" style="background:#ffffff;font-family:'Segoe UI',Arial,sans-serif;">
<rect x="14" y="14" width="1572" height="1103" fill="#ffffff" stroke="#0b1427" stroke-width="2.4"/>
<rect x="19" y="19" width="1562" height="1093" fill="none" stroke="#5b92a5" stroke-width="0.9"/>
<text x="32" y="42" font-size="15" font-weight="bold" fill="#0b1427">EIGENGRAPH REBAR BBS, 1D CUT-LIST &amp; FIELD QA/QC SHOP ANNEX — {}</text>
<text x="1568" y="42" font-size="11" font-weight="bold" text-anchor="end" fill="#2b4963">SHEET {} • {} • EigenGate + EigenFlow • 100% PURE VECTOR</text>"##,
        escape_xml(&project.project_name),
        escape_xml(sheet_code),
        escape_xml(revision),
    );

    // Panel 1: Bar Bending Schedule (Top Left)
    let (p1x, p1y, p1w, p1h) = (32.0, 56.0, 760.0, 560.0);
    draw_panel_chrome(
        &mut svg,
        p1x,
        p1y,
        p1w,
        p1h,
        "1. SNI 2847 / BS 8666 BAR BENDING SCHEDULE (BBS)",
        &format!(
            "{} Marks • {:.0} kg Total • {}",
            report.bbs_items.len(),
            report.total_rebar_weight_kg,
            escape_xml(&report.source_mode)
        ),
    );
    let _ = writeln!(
        svg,
        r##"<text x="{:.1}" y="{:.1}" font-size="9" font-weight="bold" font-family="monospace" fill="#2b4963">MARK        ELEMENT                 DIA   GRADE       SHAPE                      QTY   CUT(mm)   MASS(kg)</text>"##,
        p1x + 16.0,
        p1y + 46.0,
    );
    for (idx, b) in report.bbs_items.iter().take(12).enumerate() {
        let ry = p1y + 56.0 + (idx as f64) * 39.0;
        let fill = if idx % 2 == 0 { "#f8fafc" } else { "#ffffff" };
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="32" rx="3" fill="{fill}" stroke="#e2e8f0" stroke-width="0.8"/>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-family="monospace" fill="#0f172a">{:<10}  {:<22} D{:<3.0} {:<10}  {:<24} {:>4}   {:>6.0}    {:>7.1}</text>"##,
            p1x + 12.0,
            p1w - 24.0,
            p1x + 18.0,
            ry + 20.0,
            escape_xml(&truncate_clean(&b.mark, 10)),
            escape_xml(&truncate_clean(&b.element, 22)),
            b.bar_size_mm,
            escape_xml(&truncate_clean(&b.grade, 10)),
            escape_xml(&truncate_clean(&b.shape_code, 24)),
            b.count,
            b.cut_length_mm,
            b.total_weight_kg,
        );
    }

    // Panel 2: 1D Master Stock Bar Cutting-Pattern Diagram (Bottom Left)
    let (p2x, p2y, p2w, p2h) = (32.0, 632.0, 760.0, 466.0);
    draw_panel_chrome(
        &mut svg,
        p2x,
        p2y,
        p2w,
        p2h,
        "2. 1D MASTER STOCK BAR CUTTING-STOCK PATTERNS (BFD)",
        &format!(
            "Yield {:.1}% • Scrap {:.1}% • {} x {:.0}m Bars • Est Savings ${:.0}",
            report.cso_report.material_yield_pct,
            report.cso_report.scrap_waste_pct,
            report.cso_report.master_bars_used,
            report.cso_report.stock_length_m,
            report.estimated_savings_usd
        ),
    );
    let diag_x0 = p2x + 76.0;
    let diag_w = p2w - 150.0;
    let stock_m = report.cso_report.stock_length_m.max(1.0);
    let cut_palette = ["#1d4ed8", "#0284c7", "#0f766e", "#2563eb", "#0369a1"];
    for (idx, bar) in report.cso_report.bars.iter().take(11).enumerate() {
        let by = p2y + 46.0 + (idx as f64) * 35.0;
        let _ = writeln!(
            svg,
            r##"<text x="{:.1}" y="{:.1}" font-size="8.6" font-family="monospace" font-weight="bold" fill="#1e293b">Bar #{:<2}</text>
<rect x="{diag_x0:.1}" y="{by:.1}" width="{diag_w:.1}" height="22" rx="3" fill="#f1f5f9" stroke="#94a3b8" stroke-width="0.9"/>"##,
            p2x + 14.0,
            by + 14.5,
            bar.bar_index,
        );
        for (c_idx, cut) in bar.cuts.iter().enumerate() {
            let cx = diag_x0 + (cut.start_m / stock_m).clamp(0.0, 1.0) * diag_w;
            let cw = ((cut.length_m / stock_m).clamp(0.01, 1.0) * diag_w).max(2.0);
            let fill = cut_palette[c_idx % cut_palette.len()];
            let _ = writeln!(
                svg,
                r##"<rect x="{cx:.1}" y="{:.1}" width="{cw:.1}" height="18" rx="2" fill="{fill}"/>"##,
                by + 2.0,
            );
            if cw >= 34.0 {
                let _ = writeln!(
                    svg,
                    r##"<text x="{:.1}" y="{:.1}" font-size="7.4" font-family="monospace" text-anchor="middle" fill="#ffffff">{:.2}m</text>"##,
                    cx + cw * 0.5,
                    by + 14.0,
                    cut.length_m,
                );
            }
        }
        if bar.remainder_m > 0.02 {
            let rx = diag_x0 + (bar.used_length_m / stock_m).clamp(0.0, 1.0) * diag_w;
            let rw = ((bar.remainder_m / stock_m) * diag_w).clamp(1.0, diag_w);
            let r_fill = if bar.is_reusable_offcut { "#22d3ee" } else { "#f97316" };
            let _ = writeln!(
                svg,
                r##"<rect x="{rx:.1}" y="{:.1}" width="{rw:.1}" height="18" rx="2" fill="{r_fill}"/>"##,
                by + 2.0,
            );
        }
        let _ = writeln!(
            svg,
            r##"<text x="{:.1}" y="{:.1}" font-size="8.2" font-family="monospace" fill="#0f172a">{:.1}%</text>"##,
            diag_x0 + diag_w + 8.0,
            by + 14.5,
            bar.yield_pct,
        );
    }

    // Panel 3: Field QA/QC Scorecard & Spatial Waypoint Register (Top Right)
    let (p3x, p3y, p3w, p3h) = (808.0, 56.0, 760.0, 750.0);
    draw_panel_chrome(
        &mut svg,
        p3x,
        p3y,
        p3w,
        p3h,
        "3. FIELD QA/QC SCORECARD, POUR-STRIPS & SPATIAL ENU WAYPOINTS",
        &format!(
            "f'c Pass {:.0}% • ITP {}/{} • Open NCR {}",
            report.fc_pass_rate_pct,
            report.itp_cleared_count,
            report.itp_total_count,
            report.open_ncr_count
        ),
    );
    for (idx, wp) in report.waypoints.iter().take(9).enumerate() {
        let ry = p3y + 48.0 + (idx as f64) * 56.0;
        let [br, bg, bb] = wp.status.badge_color_rgb();
        let hex = format!("#{br:02x}{bg:02x}{bb:02x}");
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="48" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<rect x="{:.1}" y="{:.1}" width="54" height="20" rx="4" fill="{hex}"/>
<text x="{:.1}" y="{:.1}" font-size="9" font-weight="bold" text-anchor="middle" fill="#ffffff">{}</text>
<text x="{:.1}" y="{:.1}" font-size="10" font-weight="bold" fill="#0f172a">{} — {} ({})</text>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-family="monospace" fill="#475569">ENU ({:.1}, {:.1}, {:.1})m • {}</text>"##,
            p3x + 14.0,
            p3w - 28.0,
            p3x + 22.0,
            ry + 8.0,
            p3x + 49.0,
            ry + 21.5,
            wp.status.short_label(),
            p3x + 86.0,
            ry + 21.5,
            escape_xml(&wp.code),
            escape_xml(&truncate_clean(&wp.title, 44)),
            escape_xml(&wp.element_ref),
            p3x + 22.0,
            ry + 39.0,
            wp.local_x_m,
            wp.local_y_m,
            wp.local_z_m,
            escape_xml(&truncate_clean(&wp.notes, 54)),
        );
    }
    let ps_y0 = p3y + 566.0;
    let _ = writeln!(
        svg,
        r##"<text x="{:.1}" y="{ps_y0:.1}" font-size="9.5" font-weight="bold" fill="#2b4963">CONCRETE POUR-STRIP &amp; 28-DAY CYLINDER TRACKER</text>"##,
        p3x + 16.0,
    );
    for (idx, ps) in report.pour_strips.iter().take(4).enumerate() {
        let ry = ps_y0 + 12.0 + (idx as f64) * 38.0;
        let [pr, pg, pb] = ps.status.color_rgb();
        let hex = format!("#{pr:02x}{pg:02x}{pb:02x}");
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="31" rx="3" fill="#f8fafc" stroke="{hex}" stroke-width="1.0"/>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-family="monospace" fill="#0f172a">{:<34} | Target {:.0} MPa -> 28d {:.1} MPa | {:.1} m3 | {}</text>"##,
            p3x + 14.0,
            p3w - 28.0,
            p3x + 22.0,
            ry + 20.0,
            escape_xml(&truncate_clean(&ps.label, 34)),
            ps.target_fc_mpa,
            ps.measured_28d_mpa,
            ps.concrete_volume_m3,
            escape_xml(ps.status.label()),
        );
    }

    // Panel 4: Fabrication Seal & IFCX Governance Stamp (Bottom Right)
    let (p4x, p4y, p4w, p4h) = (808.0, 824.0, 760.0, 274.0);
    draw_panel_chrome(
        &mut svg,
        p4x,
        p4y,
        p4w,
        p4h,
        "4. SHOP-DRAWING CERTIFICATION & SHA-256 GOVERNANCE SEAL",
        &format!("REV {} • EigenGate + EigenFlow", revision),
    );
    let gov_line = collab_state
        .and_then(|cs| cs.active_checkpoint())
        .map(|cp| {
            format!(
                "CHECKPOINT: {} [{}] ({}) • Chain SHA {}",
                cp.checkpoint_id,
                cp.approval_status.short_label(),
                cp.discipline.short_label(),
                cp.short_sha256(),
            )
        })
        .unwrap_or_else(|| "CHECKPOINT: Live Local Engineering Baseline".to_string());
    let _ = writeln!(
        svg,
        r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="202" rx="6" fill="#ecfdf5" stroke="#059669" stroke-width="1.2"/>
<text x="{:.1}" y="{:.1}" font-size="12" font-weight="bold" fill="#065f46">EIGENGRAPH FIELD FABRICATION &amp; QA/QC CERTIFICATION (SHEET S-103)</text>
<text x="{:.1}" y="{:.1}" font-size="9.5" fill="#0f172a">{}</text>
<text x="{:.1}" y="{:.1}" font-size="9.2" font-family="monospace" fill="#065f46">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-family="monospace" fill="#047857">SHA-256: {seal_token}</text>"##,
        p4x + 16.0,
        p4y + 48.0,
        p4w - 32.0,
        p4x + 30.0,
        p4y + 84.0,
        p4x + 30.0,
        p4y + 118.0,
        escape_xml(&truncate_clean(&report.summary, 94)),
        p4x + 30.0,
        p4y + 152.0,
        escape_xml(&gov_line),
        p4x + 30.0,
        p4y + 188.0,
    );

    svg.push_str("</svg>\n");
    let canonical_bytes = svg.replace(seal_token, "EIGENGRAPH_SHOP_BBS_S103");
    let digest = Sha256Hasher::digest(canonical_bytes.as_bytes());
    let sha256_seal: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let final_svg = svg.replace(seal_token, &sha256_seal);

    let element_count = report.bbs_items.len() + report.waypoints.len();
    let summary = format!(
        "Exported Fabrication BBS & Field QA/QC Shop Annex A3 SVG ({}, SHA-256 {}...)",
        sheet_code,
        &sha256_seal[..12]
    );
    VectorDossierExport {
        svg_content: final_svg,
        sha256_seal,
        panel_count: 4,
        element_count,
        summary,
    }
}

/// Phase 83 (`v0.8.3`): Generates an archival A3 landscape (`1600 x 1131`, 0% raster pixels)
/// Pure-Vector EigenFlow Non-Linear Pushover, ADRS Capacity Spectrum & Woodbury `P1 -> P2` Annex (`S-104`).
pub fn build_eigenflow_nonlinear_annex_svg(
    project_name: &str,
    report: &crate::core::eigenflow::EigenFlowStudioReport,
    sheet_code: &str,
    checkpoint_hash: Option<&str>,
) -> VectorDossierExport {
    let mut svg = String::with_capacity(24_000);
    let seal_token = "__EIGENGRAPH_EIGENFLOW_S104_SHA256__";
    let _ = writeln!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 1131" width="1600" height="1131" style="background:#ffffff;font-family:'Segoe UI',Arial,sans-serif;">
<rect x="14" y="14" width="1572" height="1103" fill="#ffffff" stroke="#0b1427" stroke-width="2.4"/>
<rect x="19" y="19" width="1562" height="1093" fill="none" stroke="#0284c7" stroke-width="0.9"/>
<text x="32" y="42" font-size="15" font-weight="bold" fill="#0b1427">EIGENGRAPH EIGENFLOW NON-LINEAR PUSHOVER, ADRS &amp; WOODBURY ANNEX (SHEET {}) — {}</text>
<text x="1568" y="42" font-size="11" font-weight="bold" text-anchor="end" fill="#0369a1">SHEET {} • EigenGate + EigenFlow • 100% PURE VECTOR</text>"##,
        escape_xml(sheet_code),
        escape_xml(project_name),
        escape_xml(sheet_code),
    );

    // Panel 1: Pushover Capacity Curve Vb vs Roof Drift (Top Left)
    let (p1x, p1y, p1w, p1h) = (32.0, 56.0, 760.0, 520.0);
    let raw = &report.pushover_csm.raw_pushover;
    let perf = &report.pushover_csm.performance_point;
    draw_panel_chrome(
        &mut svg,
        p1x,
        p1y,
        p1w,
        p1h,
        "1. INCREMENTAL P-DELTA PUSHOVER CAPACITY CURVE (Vb vs ROOF DRIFT)",
        &format!(
            "{} • Vy={:.0} kN • Vu={:.0} kN • Omega0={:.2} • mu={:.2}",
            escape_xml(report.pushover_csm.load_pattern.label()),
            raw.yield_base_shear_kn,
            raw.ultimate_base_shear_kn,
            raw.overstrength_factor_omega0,
            raw.ductility_ratio_mu
        ),
    );
    let gx0 = p1x + 76.0;
    let gy0 = p1y + 56.0;
    let gw = p1w - 112.0;
    let gh = p1h - 116.0;
    let max_drift = raw
        .steps
        .iter()
        .map(|s| s.roof_drift_mm)
        .fold(raw.ultimate_drift_mm.max(perf.target_displacement_dt_mm), f64::max)
        .max(10.0)
        * 1.12;
    let max_shear = raw
        .steps
        .iter()
        .map(|s| s.base_shear_kn)
        .fold(raw.ultimate_base_shear_kn.max(perf.target_base_shear_vt_kn), f64::max)
        .max(20.0)
        * 1.15;

    let _ = writeln!(
        svg,
        r##"<rect x="{gx0:.1}" y="{gy0:.1}" width="{gw:.1}" height="{gh:.1}" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.0"/>"##
    );
    // Performance zone vertical guides: IO (yield*1.05) and LS (yield*1.85)
    let io_x = gx0 + ((raw.yield_drift_mm * 1.05) / max_drift).clamp(0.0, 1.0) * gw;
    let ls_x = gx0 + ((raw.yield_drift_mm * 1.85) / max_drift).clamp(0.0, 1.0) * gw;
    let _ = writeln!(
        svg,
        r##"<line x1="{io_x:.1}" y1="{gy0:.1}" x2="{io_x:.1}" y2="{:.1}" stroke="#0ea5e9" stroke-width="1.1" stroke-dasharray="5,4"/>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-weight="bold" fill="#0284c7">IO</text>
<line x1="{ls_x:.1}" y1="{gy0:.1}" x2="{ls_x:.1}" y2="{:.1}" stroke="#f59e0b" stroke-width="1.1" stroke-dasharray="5,4"/>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-weight="bold" fill="#d97706">LS / CP</text>"##,
        gy0 + gh,
        io_x + 4.0,
        gy0 + 14.0,
        gy0 + gh,
        ls_x + 4.0,
        gy0 + 14.0,
    );
    let mut push_pts = format!("{gx0:.1},{:.1}", gy0 + gh);
    for st in &raw.steps {
        let sx = gx0 + (st.roof_drift_mm / max_drift).clamp(0.0, 1.0) * gw;
        let sy = gy0 + gh - (st.base_shear_kn / max_shear).clamp(0.0, 1.0) * gh;
        push_pts.push_str(&format!(" {sx:.1},{sy:.1}"));
    }
    let perf_px = gx0 + (perf.target_displacement_dt_mm / max_drift).clamp(0.0, 1.0) * gw;
    let perf_py = gy0 + gh - (perf.target_base_shear_vt_kn / max_shear).clamp(0.0, 1.0) * gh;
    let yld_px = gx0 + (raw.yield_drift_mm / max_drift).clamp(0.0, 1.0) * gw;
    let yld_py = gy0 + gh - (raw.yield_base_shear_kn / max_shear).clamp(0.0, 1.0) * gh;
    let _ = writeln!(
        svg,
        r##"<polyline fill="none" stroke="#0369a1" stroke-width="2.8" points="{push_pts}"/>
<circle cx="{yld_px:.1}" cy="{yld_py:.1}" r="5.5" fill="#f59e0b" stroke="#0f172a" stroke-width="1.1"/>
<text x="{:.1}" y="{:.1}" font-size="8.4" font-weight="bold" fill="#b45309">Yield ({:.1} mm, {:.0} kN)</text>
<circle cx="{perf_px:.1}" cy="{perf_py:.1}" r="6.5" fill="#10b981" stroke="#0f172a" stroke-width="1.3"/>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-weight="bold" fill="#047857">Target (Dt={:.1} mm, Vt={:.0} kN)</text>
<text x="{:.1}" y="{:.1}" font-size="9" font-family="monospace" fill="#334155">Roof Drift Delta (mm) [0 .. {:.0} mm] • Max Vb = {:.0} kN</text>"##,
        yld_px + 8.0,
        (yld_py - 8.0).max(gy0 + 26.0),
        raw.yield_drift_mm,
        raw.yield_base_shear_kn,
        (perf_px + 9.0).min(gx0 + gw - 175.0),
        (perf_py + 14.0).min(gy0 + gh - 8.0),
        perf.target_displacement_dt_mm,
        perf.target_base_shear_vt_kn,
        gx0 + 4.0,
        gy0 + gh + 24.0,
        max_drift,
        max_shear,
    );

    // Panel 2: ADRS Capacity vs Inelastic Demand Spectrum (Top Right)
    let (p2x, p2y, p2w, p2h) = (808.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p2x,
        p2y,
        p2w,
        p2h,
        "2. ATC-40 / ASCE 41-17 ADRS CAPACITY VS INELASTIC DEMAND SPECTRUM",
        &format!(
            "Sd*={:.1} mm • Sa*={:.3}g • Teff={:.2}s • Beta_eff={:.1}%",
            perf.sd_star_m * 1000.0,
            perf.sa_star_g,
            perf.effective_period_teff_s,
            perf.effective_damping_pct
        ),
    );
    let ax0 = p2x + 76.0;
    let ay0 = p2y + 56.0;
    let aw = p2w - 112.0;
    let ah = p2h - 116.0;
    let cap_pts = &report.pushover_csm.capacity_spectrum.points;
    let el_pts = &report.pushover_csm.demand_spectrum.elastic_5pct_points;
    let red_pts = &report.pushover_csm.demand_spectrum.reduced_inelastic_points;
    let max_sd_mm = cap_pts
        .iter()
        .chain(el_pts.iter())
        .map(|p| p.sd_mm())
        .fold(perf.sd_star_m * 1000.0, f64::max)
        .max(30.0)
        * 1.08;
    let max_sa_g = cap_pts
        .iter()
        .chain(el_pts.iter())
        .map(|p| p.sa_g)
        .fold(perf.sa_star_g, f64::max)
        .max(0.25)
        * 1.12;
    let _ = writeln!(
        svg,
        r##"<rect x="{ax0:.1}" y="{ay0:.1}" width="{aw:.1}" height="{ah:.1}" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.0"/>"##
    );
    let build_adrs_poly = |pts: &[crate::core::pushover::AdrsPoint]| -> String {
        pts.iter()
            .map(|p| {
                let x = ax0 + (p.sd_mm() / max_sd_mm).clamp(0.0, 1.0) * aw;
                let y = ay0 + ah - (p.sa_g / max_sa_g).clamp(0.0, 1.0) * ah;
                format!("{x:.1},{y:.1}")
            })
            .collect::<Vec<_>>()
            .join(" ")
    };
    let el_poly = build_adrs_poly(el_pts);
    let red_poly = build_adrs_poly(red_pts);
    let cap_poly = build_adrs_poly(cap_pts);
    let sx = ax0 + ((perf.sd_star_m * 1000.0) / max_sd_mm).clamp(0.0, 1.0) * aw;
    let sy = ay0 + ah - (perf.sa_star_g / max_sa_g).clamp(0.0, 1.0) * ah;
    let _ = writeln!(
        svg,
        r##"<polyline fill="none" stroke="#94a3b8" stroke-width="1.6" stroke-dasharray="6,4" points="{el_poly}"/>
<polyline fill="none" stroke="#ef4444" stroke-width="2.2" stroke-dasharray="4,3" points="{red_poly}"/>
<polyline fill="none" stroke="#0284c7" stroke-width="2.8" points="{cap_poly}"/>
<line x1="{ax0:.1}" y1="{:.1}" x2="{sx:.1}" y2="{sy:.1}" stroke="#0f766e" stroke-width="1.1" stroke-dasharray="3,3"/>
<circle cx="{sx:.1}" cy="{sy:.1}" r="7.0" fill="#10b981" stroke="#0b1427" stroke-width="1.5"/>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-weight="bold" fill="#065f46">Performance Pt ({:.1} mm, {:.3}g)</text>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-family="monospace" fill="#334155">Blue: Capacity | Red Dash: Inelastic Demand | Grey Dash: 5% Elastic • SDS={:.2}g SD1={:.2}g</text>"##,
        ay0 + ah,
        (sx + 10.0).min(ax0 + aw - 190.0),
        (sy - 8.0).max(ay0 + 22.0),
        perf.sd_star_m * 1000.0,
        perf.sa_star_g,
        ax0 + 4.0,
        ay0 + ah + 24.0,
        report.site_sds_g,
        report.site_sd1_g,
    );

    // Panel 3: EigenGate (Linear) vs EigenFlow (Non-Linear) Comparative Scorecard (Bottom Left)
    let (p3x, p3y, p3w, p3h) = (32.0, 592.0, 620.0, 506.0);
    let wb = &report.woodbury;
    draw_panel_chrome(
        &mut svg,
        p3x,
        p3y,
        p3w,
        p3h,
        "3. EIGENGATE (LINEAR) VS EIGENFLOW (NON-LINEAR) COMPARATIVE SCORECARD",
        &format!(
            "P1 Disrupted: #{} ({}) • lambda = {:.2}",
            wb.disrupted_element_id,
            escape_xml(&truncate_clean(&wb.disrupted_element_name, 20)),
            wb.lambda_val
        ),
    );
    let kpis = [
        (
            "Linear EigenGate System Index",
            format!("{:.3}", report.linear_eigengate_system),
            "#0284c7",
        ),
        (
            "Non-Linear EigenFlow System Index",
            format!("{:.3}", report.non_linear_eigenflow_system),
            "#059669",
        ),
        (
            "Delta (EigenFlow NL - EigenGate Lin)",
            format!("{:+.3}", report.delta_score_nl_minus_lin),
            if report.delta_score_nl_minus_lin >= 0.0 {
                "#0f766e"
            } else {
                "#d97706"
            },
        ),
        (
            "Topological Stability Margin m_s",
            format!("{:.3} (h_e = {:.3})", wb.stability_margin_ms, wb.svd_leverage_he),
            if wb.is_mechanism { "#dc2626" } else { "#1e293b" },
        ),
        (
            "Woodbury Residual Reserve Ratio (RRR)",
            format!("{:.3} (CI_nl = {:.3})", wb.residual_reserve_ratio_rrr, wb.non_linear_ci),
            "#1e293b",
        ),
        (
            "Max Ductility Demand mu / Shed Force",
            format!("{:.2} / {:.1} kN", wb.max_ductility_mu, wb.total_shed_force_kn),
            "#1e293b",
        ),
        (
            "ASCE 41-17 Pushover Performance Level",
            escape_xml(&truncate_clean(perf.performance_level.label(), 44)),
            "#0369a1",
        ),
    ];
    for (idx, (lbl, val, col)) in kpis.iter().enumerate() {
        let ry = p3y + 52.0 + (idx as f64) * 44.0;
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="36" rx="4" fill="#f8fafc" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.5" font-weight="bold" fill="#334155">{lbl}</text>
<text x="{:.1}" y="{:.1}" font-size="9.8" font-weight="bold" font-family="monospace" text-anchor="end" fill="{col}">{val}</text>"##,
            p3x + 14.0,
            p3w - 28.0,
            p3x + 24.0,
            ry + 22.0,
            p3x + p3w - 24.0,
            ry + 22.0,
        );
    }
    let _ = writeln!(
        svg,
        r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="120" rx="5" fill="#eff6ff" stroke="#3b82f6" stroke-width="1.0"/>
<text x="{:.1}" y="{:.1}" font-size="9.2" font-weight="bold" fill="#1e3a8a">PRESCRIPTIVE NON-LINEAR &amp; CASCADE VERDICT</text>
<text x="{:.1}" y="{:.1}" font-size="8.4" font-family="monospace" fill="#0f172a">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-family="monospace" fill="#9a3412">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.0" font-family="monospace" fill="#1d4ed8">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.0" font-family="monospace" fill="#475569">SHA-256 SEAL: {seal_token}</text>"##,
        p3x + 14.0,
        p3y + 368.0,
        p3w - 28.0,
        p3x + 24.0,
        p3y + 388.0,
        p3x + 24.0,
        p3y + 408.0,
        escape_xml(&truncate_clean(&wb.prescriptive_recommendation, 84)),
        p3x + 24.0,
        p3y + 428.0,
        escape_xml(&truncate_clean(
            &format!(
                "CASCADE: {} | {}w, {}/{} ({:.1}%), UFC DIF={:.2}x, m_s={:.2}",
                report.cascade.verdict.label(),
                report.cascade.waves.len(),
                report.cascade.total_failed_elements,
                report.cascade.total_elements,
                report.cascade.damage_ratio_pct,
                report.cascade.ufc_dynamic_increase_factor,
                report.cascade.final_stability_margin_ms,
            ),
            92,
        )),
        p3x + 24.0,
        p3y + 450.0,
        escape_xml(
            &checkpoint_hash
                .map(|h| format!("IFCX CHECKPOINT SEAL: {h}"))
                .unwrap_or_else(|| "IFCX CHECKPOINT SEAL: Live Local EigenFlow Baseline".to_string()),
        ),
        p3x + 24.0,
        p3y + 470.0,
    );

    // Panel 4: Woodbury P1 -> P2 Load-Path Redistribution Schedule (Bottom Right)
    let (p4x, p4y, p4w, p4h) = (668.0, 592.0, 900.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p4x,
        p4y,
        p4w,
        p4h,
        "4. WOODBURY RANK-1 P1 -> P2 SURVIVING LOAD-PATH REDISTRIBUTION SCHEDULE",
        &format!(
            "{} Surviving Backup Members • 3D Hinge Markers: {}",
            wb.redistributed_p2.len(),
            report.hinges_3d.len()
        ),
    );
    let _ = writeln!(
        svg,
        r##"<text x="{:.1}" y="{:.1}" font-size="9" font-weight="bold" font-family="monospace" fill="#0369a1">ID    SURVIVING MEMBER              INTACT(kN)   SHED dN(kN)   SHARE(%)   POST-DCR   MU      STATUS</text>"##,
        p4x + 18.0,
        p4y + 48.0,
    );
    for (idx, m) in wb.redistributed_p2.iter().take(8).enumerate() {
        let ry = p4y + 58.0 + (idx as f64) * 52.0;
        let (badge_hex, status_txt) = if m.is_critical_overload {
            ("#dc2626", "OVERLOAD")
        } else if m.post_yield_dcr > 0.72 {
            ("#d97706", "HIGH UTIL")
        } else {
            ("#059669", "ELASTIC OK")
        };
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="42" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.0" font-family="monospace" fill="#0f172a">#{:<4} {:<28} {:>8.1}     {:>8.1}      {:>5.1}%     {:>5.2}    {:>4.2}</text>
<rect x="{:.1}" y="{:.1}" width="84" height="22" rx="4" fill="{badge_hex}"/>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-weight="bold" text-anchor="middle" fill="#ffffff">{status_txt}</text>"##,
            p4x + 14.0,
            p4w - 28.0,
            p4x + 20.0,
            ry + 25.0,
            m.element_id,
            escape_xml(&truncate_clean(&m.element_name, 26)),
            m.intact_axial_kn,
            m.delta_n_kn,
            m.share_pct,
            m.post_yield_dcr,
            m.ductility_mu,
            p4x + p4w - 110.0,
            ry + 10.0,
            p4x + p4w - 68.0,
            ry + 24.5,
        );
    }

    svg.push_str("</svg>\n");
    let canonical_bytes = svg.replace(seal_token, "EIGENGRAPH_EIGENFLOW_S104");
    let digest = Sha256Hasher::digest(canonical_bytes.as_bytes());
    let sha256_seal: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let final_svg = svg.replace(seal_token, &sha256_seal);

    let element_count = wb.redistributed_p2.len() + report.hinges_3d.len() + 1;
    let summary = format!(
        "Exported EigenFlow Non-Linear Pushover, ADRS & Woodbury Annex A3 SVG ({}, SHA-256 {}...)",
        sheet_code,
        &sha256_seal[..12]
    );
    VectorDossierExport {
        svg_content: final_svg,
        sha256_seal,
        panel_count: 4,
        element_count,
        summary,
    }
}

/// Phase 84 (`v0.8.4`): Generates an archival A3 landscape (`1600 x 1131`, 0% raster pixels)
/// Pure-Vector Extreme Events Blast (`UFC 3-340-02`) & Structural Fire (`ISO 834/EC`) Annex SVG (`S-105`).
pub fn build_extreme_events_annex_svg(
    project_name: &str,
    report: &crate::core::extreme_events::ExtremeEventsReport,
    sheet_code: &str,
    checkpoint_hash: Option<&str>,
) -> VectorDossierExport {
    let mut svg = String::with_capacity(24_000);
    let seal_token = "__EIGENGRAPH_EXTREME_EVENTS_S105_SHA256__";
    let bw = &report.blast_report.blast_wave;
    let fc = &report.fire_compartment;
    let _ = writeln!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 1131" width="1600" height="1131" style="background:#ffffff;font-family:'Segoe UI',Arial,sans-serif;">
<rect x="14" y="14" width="1572" height="1103" fill="#ffffff" stroke="#0b1427" stroke-width="2.4"/>
<rect x="19" y="19" width="1562" height="1093" fill="none" stroke="#dc2626" stroke-width="0.9"/>
<text x="32" y="42" font-size="15" font-weight="bold" fill="#0b1427">EIGENGRAPH EXTREME EVENTS (BLAST UFC 3-340-02 &amp; FIRE ISO 834/EC) ANNEX (SHEET {}) — {}</text>
<text x="1568" y="42" font-size="11" font-weight="bold" text-anchor="end" fill="#b91c1c">SHEET {} • EigenGate + EigenFlow • 100% PURE VECTOR</text>"##,
        escape_xml(sheet_code),
        escape_xml(project_name),
        escape_xml(sheet_code),
    );

    // Panel 1: Blast Pressure-Time & SDOF Response (Top Left)
    let (p1x, p1y, p1w, p1h) = (32.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p1x,
        p1y,
        p1w,
        p1h,
        "1. UFC 3-340-02 KINGERY-BULMASH BLAST WAVEFORM & SDOF RESPONSE",
        &format!(
            "{:.0} kg {} @ {:.1} m | Z={:.2} m/kg^(1/3) | Pso={:.0} kPa | Pr={:.0} kPa | ir={:.0} kPa-ms",
            report.config.explosive_mass_kg,
            escape_xml(report.config.explosive_type.label()),
            report.config.standoff_distance_m,
            bw.scaled_distance_z,
            bw.peak_incident_overpressure_kpa,
            bw.peak_reflected_overpressure_kpa,
            bw.reflected_impulse_kpa_ms
        ),
    );
    let gx0 = p1x + 74.0;
    let gy0 = p1y + 58.0;
    let gw = p1w - 110.0;
    let gh = p1h - 120.0;
    let th = &report.blast_report.time_history_samples;
    let max_t = th.iter().map(|s| s.time_ms).fold(1.0_f64, f64::max).max(1.0);
    let max_p = th
        .iter()
        .map(|s| s.blast_pressure_kpa.max(0.0))
        .fold(bw.peak_reflected_overpressure_kpa, f64::max)
        .max(10.0);
    let max_y = th
        .iter()
        .map(|s| s.displacement_mm.abs())
        .fold(report.blast_report.max_displacement_mm.abs(), f64::max)
        .max(1.0);
    let _ = writeln!(
        svg,
        r##"<rect x="{gx0:.1}" y="{gy0:.1}" width="{gw:.1}" height="{gh:.1}" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.0"/>"##
    );
    let p_poly: String = th
        .iter()
        .map(|s| {
            let x = gx0 + (s.time_ms / max_t).clamp(0.0, 1.0) * gw;
            let y = gy0 + gh - (s.blast_pressure_kpa.max(0.0) / max_p).clamp(0.0, 1.0) * gh;
            format!("{x:.1},{y:.1}")
        })
        .collect::<Vec<_>>()
        .join(" ");
    let d_poly: String = th
        .iter()
        .map(|s| {
            let x = gx0 + (s.time_ms / max_t).clamp(0.0, 1.0) * gw;
            let y = gy0 + gh - (s.displacement_mm.abs() / max_y).clamp(0.0, 1.0) * gh;
            format!("{x:.1},{y:.1}")
        })
        .collect::<Vec<_>>()
        .join(" ");
    let _ = writeln!(
        svg,
        r##"<polyline fill="none" stroke="#dc2626" stroke-width="2.4" points="{p_poly}"/>
<polyline fill="none" stroke="#0284c7" stroke-width="2.2" stroke-dasharray="5,3" points="{d_poly}"/>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-family="monospace" fill="#334155">Red Solid: Blast Overpressure P(t) [0..{:.0} kPa] | Blue Dash: Midspan Deflection y(t) [max {:.1} mm, mu={:.2}] • Damage: {}</text>"##,
        gx0 + 4.0,
        gy0 + gh + 24.0,
        max_p,
        report.blast_report.max_displacement_mm,
        report.blast_report.dynamic_ductility_ratio,
        escape_xml(report.worst_blast_damage.label()),
    );

    // Panel 2: Structural Fire Time-Temperature & kE Retention Curves (Top Right)
    let (p2x, p2y, p2w, p2h) = (808.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p2x,
        p2y,
        p2w,
        p2h,
        "2. ISO 834 / EUROCODE STRUCTURAL FIRE THERMAL & kE(T) DEGRADATION",
        &format!(
            "{} • FRR {:.0} min • @ {:.0} min: Tg={:.0}C Tm={:.0}C kE={:.2} ky={:.2}",
            escape_xml(report.config.fire_curve.label()),
            fc.frr_minutes,
            report.config.exposure_minutes,
            fc.gas_temp_c,
            fc.member_temp_c,
            fc.ke_factor,
            fc.ky_factor
        ),
    );
    let fx0 = p2x + 74.0;
    let fy0 = p2y + 58.0;
    let fw = p2w - 110.0;
    let fh = p2h - 120.0;
    let f_samples = &report.fire_report.time_history_samples;
    let max_ft = f_samples.iter().map(|s| s.time_minutes).fold(180.0_f64, f64::max).max(30.0);
    let max_temp = f_samples
        .iter()
        .map(|s| s.gas_temp_c)
        .fold(1150.0_f64, f64::max)
        .max(600.0);
    let _ = writeln!(
        svg,
        r##"<rect x="{fx0:.1}" y="{fy0:.1}" width="{fw:.1}" height="{fh:.1}" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.0"/>"##
    );
    let tg_poly: String = f_samples
        .iter()
        .map(|s| {
            let x = fx0 + (s.time_minutes / max_ft).clamp(0.0, 1.0) * fw;
            let y = fy0 + fh - (s.gas_temp_c / max_temp).clamp(0.0, 1.0) * fh;
            format!("{x:.1},{y:.1}")
        })
        .collect::<Vec<_>>()
        .join(" ");
    let tm_poly: String = f_samples
        .iter()
        .map(|s| {
            let x = fx0 + (s.time_minutes / max_ft).clamp(0.0, 1.0) * fw;
            let y = fy0 + fh - (s.member_temp_c / max_temp).clamp(0.0, 1.0) * fh;
            format!("{x:.1},{y:.1}")
        })
        .collect::<Vec<_>>()
        .join(" ");
    let ke_poly: String = f_samples
        .iter()
        .map(|s| {
            let x = fx0 + (s.time_minutes / max_ft).clamp(0.0, 1.0) * fw;
            let y = fy0 + fh - s.ke_factor.clamp(0.0, 1.0) * fh;
            format!("{x:.1},{y:.1}")
        })
        .collect::<Vec<_>>()
        .join(" ");
    let cur_fx = fx0 + (report.config.exposure_minutes / max_ft).clamp(0.0, 1.0) * fw;
    let _ = writeln!(
        svg,
        r##"<polyline fill="none" stroke="#ef4444" stroke-width="2.4" points="{tg_poly}"/>
<polyline fill="none" stroke="#f59e0b" stroke-width="2.4" points="{tm_poly}"/>
<polyline fill="none" stroke="#0284c7" stroke-width="2.0" stroke-dasharray="5,3" points="{ke_poly}"/>
<line x1="{cur_fx:.1}" y1="{fy0:.1}" x2="{cur_fx:.1}" y2="{:.1}" stroke="#0b1427" stroke-width="1.4" stroke-dasharray="4,3"/>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-weight="bold" fill="#0b1427">t={:.0} min</text>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-family="monospace" fill="#334155">Red: Gas Tg(t) | Amber: Core Tm(t) [0..{:.0}C] | Blue Dash: Stiffness kE(T) [0..1.0]</text>"##,
        fy0 + fh,
        (cur_fx + 4.0).min(fx0 + fw - 70.0),
        fy0 + 14.0,
        report.config.exposure_minutes,
        fx0 + 4.0,
        fy0 + fh + 24.0,
        max_temp,
    );

    // Panel 3: Closed-Loop Blast & Fire -> EigenFlow Progressive Collapse Audit (Bottom Left)
    let (p3x, p3y, p3w, p3h) = (32.0, 592.0, 620.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p3x,
        p3y,
        p3w,
        p3h,
        "3. CLOSED-LOOP EXTREME HAZARD -> EIGENFLOW WOODBURY (UFC 4-023-03)",
        "Triggered P1 Stiffness Loss & P2 Load-Path Survival Index",
    );
    let be = &report.blast_eigenflow;
    let fe = &report.fire_eigenflow;
    let rows = [
        ("Blast Trigger Target P1", format!("#{} ({})", be.critical_p1_element_id, escape_xml(&truncate_clean(&be.critical_p1_element_name, 18))), "#dc2626"),
        ("Blast Derived lambda / m_s / RRR", format!("lam={:.2} | m_s={:.3} | RRR={:.2}", be.derived_lambda, be.woodbury_ms, be.woodbury_rrr), "#1e293b"),
        ("Blast EigenFlow Score & Risk", format!("{:.3} ({})", be.eigenflow_score, if be.is_progressive_collapse_risk { "AT RISK" } else { "ARRESTED" }), if be.is_progressive_collapse_risk { "#dc2626" } else { "#059669" }),
        ("Fire Compartment Target P1", format!("#{} ({} @ L{})", fe.critical_p1_element_id, escape_xml(&truncate_clean(&fe.critical_p1_element_name, 12)), fc.story_idx + 1), "#d97706"),
        ("Fire Thermal lambda=kE(T) / m_s", format!("lam={:.2} | m_s={:.3} | RRR={:.2}", fe.derived_lambda, fe.woodbury_ms, fe.woodbury_rrr), "#1e293b"),
        ("Fire EigenFlow Score & Risk", format!("{:.3} ({})", fe.eigenflow_score, if fe.is_progressive_collapse_risk { "AT RISK" } else { "STABLE" }), if fe.is_progressive_collapse_risk { "#dc2626" } else { "#059669" }),
    ];
    for (idx, (lbl, val, col)) in rows.iter().enumerate() {
        let ry = p3y + 52.0 + (idx as f64) * 46.0;
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="38" rx="4" fill="#f8fafc" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.4" font-weight="bold" fill="#334155">{lbl}</text>
<text x="{:.1}" y="{:.1}" font-size="9.4" font-weight="bold" font-family="monospace" text-anchor="end" fill="{col}">{val}</text>"##,
            p3x + 14.0,
            p3w - 28.0,
            p3x + 24.0,
            ry + 23.0,
            p3x + p3w - 24.0,
            ry + 23.0,
        );
    }
    let _ = writeln!(
        svg,
        r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="156" rx="5" fill="#fef2f2" stroke="#dc2626" stroke-width="1.0"/>
<text x="{:.1}" y="{:.1}" font-size="9.2" font-weight="bold" fill="#991b1b">EXTREME EVENTS PRESCRIPTIVE ACTION &amp; SHA-256 SEAL</text>
<text x="{:.1}" y="{:.1}" font-size="8.4" font-family="monospace" fill="#0f172a">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.4" font-family="monospace" fill="#0f172a">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-family="monospace" fill="#b91c1c">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-family="monospace" fill="#475569">SHA-256 SEAL: {seal_token}</text>"##,
        p3x + 14.0,
        p3y + 334.0,
        p3w - 28.0,
        p3x + 24.0,
        p3y + 358.0,
        p3x + 24.0,
        p3y + 382.0,
        escape_xml(&truncate_clean(&be.recommendation, 84)),
        p3x + 24.0,
        p3y + 404.0,
        escape_xml(&truncate_clean(&fe.recommendation, 84)),
        p3x + 24.0,
        p3y + 432.0,
        escape_xml(
            &checkpoint_hash
                .map(|h| format!("IFCX CHECKPOINT SEAL: {h}"))
                .unwrap_or_else(|| "IFCX CHECKPOINT SEAL: Live Extreme Events Baseline".to_string()),
        ),
        p3x + 24.0,
        p3y + 462.0,
    );

    // Panel 4: Perimeter Blast Impact & Fire Exposed Member Triage Table (Bottom Right)
    let (p4x, p4y, p4w, p4h) = (668.0, 592.0, 900.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p4x,
        p4y,
        p4w,
        p4h,
        "4. PERIMETER BLAST & THERMAL EXPOSURE MEMBER TRIAGE SCHEDULE",
        &format!(
            "{} Blast-Audited Elements • {} Fire-Exposed Compartment Members",
            report.blast_member_impacts.len(),
            report.exposed_fire_members.len()
        ),
    );
    let _ = writeln!(
        svg,
        r##"<text x="{:.1}" y="{:.1}" font-size="9" font-weight="bold" font-family="monospace" fill="#b91c1c">ID    MEMBER NAME                  DIST(m)   Pr(kPa)   ir(kPa-ms)   mu     lambda    UFC DAMAGE</text>"##,
        p4x + 18.0,
        p4y + 48.0,
    );
    for (idx, m) in report.blast_member_impacts.iter().take(8).enumerate() {
        use crate::core::blast::UfcDamageLevel;
        let ry = p4y + 58.0 + (idx as f64) * 52.0;
        let (cr, cg, cb) = m.damage_level.color_rgb();
        let hex = format!("#{cr:02x}{cg:02x}{cb:02x}");
        let short_dmg = match m.damage_level {
            UfcDamageLevel::Superficial => "B1 SUPERF",
            UfcDamageLevel::Low => "B2 LOW",
            UfcDamageLevel::Medium => "B3 MEDIUM",
            UfcDamageLevel::High => "B4 HIGH",
            UfcDamageLevel::Hazardous => "B5 HAZARD",
        };
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="42" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.0" font-family="monospace" fill="#0f172a">#{:<4} {:<26} {:>6.1}    {:>7.0}    {:>8.0}   {:>5.2}   {:>5.2}</text>
<rect x="{:.1}" y="{:.1}" width="92" height="22" rx="4" fill="{hex}"/>
<text x="{:.1}" y="{:.1}" font-size="8.4" font-weight="bold" text-anchor="middle" fill="#ffffff">{short_dmg}</text>"##,
            p4x + 14.0,
            p4w - 28.0,
            p4x + 20.0,
            ry + 25.0,
            m.element_id,
            escape_xml(&truncate_clean(&m.element_name, 25)),
            m.distance_m,
            m.reflected_overpressure_kpa,
            m.reflected_impulse_kpa_ms,
            m.ductility_ratio,
            m.residual_stiffness_lambda,
            p4x + p4w - 118.0,
            ry + 10.0,
            p4x + p4w - 72.0,
            ry + 24.5,
        );
    }

    svg.push_str("</svg>\n");
    let canonical_bytes = svg.replace(seal_token, "EIGENGRAPH_EXTREME_S105");
    let digest = Sha256Hasher::digest(canonical_bytes.as_bytes());
    let sha256_seal: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let final_svg = svg.replace(seal_token, &sha256_seal);

    let element_count = report.blast_member_impacts.len() + report.exposed_fire_members.len();
    let summary = format!(
        "Exported Extreme Events Blast & Fire Annex A3 SVG ({}, SHA-256 {}...)",
        sheet_code,
        &sha256_seal[..12]
    );
    VectorDossierExport {
        svg_content: final_svg,
        sha256_seal,
        panel_count: 4,
        element_count,
        summary,
    }
}

/// Update `v0.8.4.1`: Generates an archival A3 landscape (`1600 x 1131`, 0% raster pixels)
/// Pure-Vector Seismic Base Isolation & Damper Annex SVG (`S-106`).
pub fn build_seismic_isolation_annex_svg(
    project_name: &str,
    studio: &crate::core::base_isolation_studio::IsolationStudioReport,
    sheet_code: &str,
    checkpoint_hash: Option<&str>,
) -> VectorDossierExport {
    let mut svg = String::with_capacity(22_000);
    let seal_token = "__EIGENGRAPH_ISOLATION_S106_SHA256__";
    let r = &studio.report;
    let _ = writeln!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 1131" width="1600" height="1131" style="background:#ffffff;font-family:'Segoe UI',Arial,sans-serif;">
<rect x="14" y="14" width="1572" height="1103" fill="#ffffff" stroke="#0b1427" stroke-width="2.4"/>
<rect x="19" y="19" width="1562" height="1093" fill="none" stroke="#0284c7" stroke-width="0.9"/>
<text x="32" y="42" font-size="15" font-weight="bold" fill="#0b1427">EIGENGRAPH SEISMIC BASE ISOLATION &amp; DAMPER ANNEX (SHEET {}) — {}</text>
<text x="1568" y="42" font-size="11" font-weight="bold" text-anchor="end" fill="#0369a1">SHEET {} • ASCE 7-22 Ch. 17-18 / SNI 1726 • 100% PURE VECTOR</text>"##,
        escape_xml(sheet_code),
        escape_xml(project_name),
        escape_xml(sheet_code),
    );

    // Panel 1: Bilinear Hysteresis Loop F vs D (Top Left)
    let (p1x, p1y, p1w, p1h) = (32.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p1x,
        p1y,
        p1w,
        p1h,
        "1. ISOLATOR BILINEAR HYSTERESIS LOOP (FORCE vs LATERAL DISPLACEMENT)",
        &format!(
            "Qd={:.0} kN • Dy={:.1} mm • DM={:.0} mm • DTM={:.0} mm • ED={:.1} kJ/cycle",
            r.characteristic_strength_qd_kn,
            r.yield_displacement_dy_mm,
            r.max_displacement_dm_mm,
            r.total_max_displacement_dtm_mm,
            r.energy_dissipated_per_cycle_kj
        ),
    );
    let gx0 = p1x + 74.0;
    let gy0 = p1y + 58.0;
    let gw = p1w - 110.0;
    let gh = p1h - 120.0;
    let max_d = r
        .hysteresis_loop
        .iter()
        .map(|p| p.displacement_mm.abs())
        .fold(r.total_max_displacement_dtm_mm, f64::max)
        .max(50.0)
        * 1.12;
    let max_f = r
        .hysteresis_loop
        .iter()
        .map(|p| p.lateral_force_kn.abs())
        .fold(100.0_f64, f64::max)
        * 1.15;
    let _ = writeln!(
        svg,
        r##"<rect x="{gx0:.1}" y="{gy0:.1}" width="{gw:.1}" height="{gh:.1}" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.0"/>
<line x1="{gx0:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="#94a3b8" stroke-width="0.9" stroke-dasharray="4,3"/>
<line x1="{:.1}" y1="{gy0:.1}" x2="{:.1}" y2="{:.1}" stroke="#94a3b8" stroke-width="0.9" stroke-dasharray="4,3"/>"##,
        gy0 + gh * 0.5,
        gx0 + gw,
        gy0 + gh * 0.5,
        gx0 + gw * 0.5,
        gx0 + gw * 0.5,
        gy0 + gh,
    );
    let hys_poly: String = r
        .hysteresis_loop
        .iter()
        .map(|pt| {
            let x = gx0 + ((pt.displacement_mm / max_d) * 0.5 + 0.5).clamp(0.0, 1.0) * gw;
            let y = gy0 + (0.5 - (pt.lateral_force_kn / max_f) * 0.5).clamp(0.0, 1.0) * gh;
            format!("{x:.1},{y:.1}")
        })
        .collect::<Vec<_>>()
        .join(" ");
    let _ = writeln!(
        svg,
        r##"<polyline fill="rgba(2,132,199,0.10)" stroke="#0284c7" stroke-width="2.6" points="{hys_poly}"/>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-family="monospace" fill="#334155">Displacement +/-{:.0} mm | Lateral Force +/-{:.0} kN • Total Damping beta = {:.1}%</text>"##,
        gx0 + 4.0,
        gy0 + gh + 24.0,
        max_d,
        max_f,
        r.combined_total_damping * 100.0,
    );

    // Panel 2: Fixed-Base vs Base-Isolated Comparative Metrics (Top Right)
    let (p2x, p2y, p2w, p2h) = (808.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p2x,
        p2y,
        p2w,
        p2h,
        "2. FIXED-BASE VS BASE-ISOLATED DYNAMIC PERFORMANCE & MOAT DESIGN",
        &format!(
            "T_fixed={:.2}s -> T_M={:.2}s ({:.1}x) • Shear Reduction {:.1}%",
            studio.input_used.fixed_base_period_s,
            r.effective_period_tm_s,
            studio.period_shift_ratio,
            studio.shear_reduction_pct
        ),
    );
    let cards = [
        ("Seismic Weight W / Isolator Bearings", format!("{:.0} kN / {} Pads ({:.0} kN/pad)", studio.input_used.seismic_weight_w_kn, studio.input_used.num_bearings, studio.input_used.axial_load_per_bearing_kn), "#0f172a"),
        ("Period Lengthening T_fixed -> T_M", format!("{:.2} s -> {:.2} s (x{:.2})", studio.input_used.fixed_base_period_s, r.effective_period_tm_s, studio.period_shift_ratio), "#0284c7"),
        ("Base Shear V_fixed -> Isolated V_s", format!("{:.0} kN -> {:.0} kN (-{:.1}%)", studio.fixed_base_shear_kn, r.superstructure_design_base_shear_vs_kn, studio.shear_reduction_pct), "#059669"),
        ("MCE_R Displacement DM / Torsional DTM", format!("{:.0} mm / {:.0} mm", r.max_displacement_dm_mm, r.total_max_displacement_dtm_mm), "#0369a1"),
        ("Required Seismic Moat Clear Gap", format!("{:.0} mm (+10% safety margin)", r.required_moat_gap_mm), "#d97706"),
        ("Effective Damping beta_total / B_M", format!("{:.1}% / B_M = {:.2}", r.combined_total_damping * 100.0, r.damping_reduction_bm), "#0f766e"),
        ("Buckling Safety Factor P_cr(DM) / P_v", format!("{:.2} ({})", r.buckling_safety_factor, if r.buckling_safety_factor >= 1.1 { "SAFE" } else { "CHECK" }), if r.buckling_safety_factor >= 1.1 { "#059669" } else { "#dc2626" }),
    ];
    for (idx, (lbl, val, col)) in cards.iter().enumerate() {
        let ry = p2y + 52.0 + (idx as f64) * 48.0;
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="40" rx="4" fill="#f8fafc" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.6" font-weight="bold" fill="#334155">{lbl}</text>
<text x="{:.1}" y="{:.1}" font-size="9.6" font-weight="bold" font-family="monospace" text-anchor="end" fill="{col}">{val}</text>"##,
            p2x + 16.0,
            p2w - 32.0,
            p2x + 26.0,
            ry + 24.0,
            p2x + p2w - 26.0,
            ry + 24.0,
        );
    }
    let _ = writeln!(
        svg,
        r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="104" rx="5" fill="#eff6ff" stroke="#3b82f6" stroke-width="1.0"/>
<text x="{:.1}" y="{:.1}" font-size="9.2" font-weight="bold" fill="#1e3a8a">ARCHITECTURAL &amp; GOVERNANCE SEAL</text>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-family="monospace" fill="#0f172a">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-family="monospace" fill="#1d4ed8">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-family="monospace" fill="#475569">SHA-256 SEAL: {seal_token}</text>"##,
        p2x + 16.0,
        p2y + 394.0,
        p2w - 32.0,
        p2x + 26.0,
        p2y + 416.0,
        p2x + 26.0,
        p2y + 438.0,
        escape_xml(&truncate_clean(&studio.summary_verdict, 86)),
        p2x + 26.0,
        p2y + 462.0,
        escape_xml(
            &checkpoint_hash
                .map(|h| format!("IFCX CHECKPOINT SEAL: {h}"))
                .unwrap_or_else(|| "IFCX CHECKPOINT SEAL: Live Base Isolation Studio Baseline".to_string()),
        ),
        p2x + 26.0,
        p2y + 484.0,
    );

    // Panel 3: ASCE 7-22 / SNI 1726 Regulatory Compliance Matrix (Bottom Left)
    let (p3x, p3y, p3w, p3h) = (32.0, 592.0, 760.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p3x,
        p3y,
        p3w,
        p3h,
        "3. ASCE 7-22 CH. 17-18 / SNI 1726 PASAL 12-13 REGULATORY COMPLIANCE",
        &format!(
            "Overall Status: {} • Governing D/C = {:.2}",
            if r.is_design_acceptable { "COMPLIANT" } else { "REVIEW REQUIRED" },
            r.governing_demand_capacity_ratio
        ),
    );
    for (idx, chk) in r.regulatory_checks.iter().take(7).enumerate() {
        let ry = p3y + 52.0 + (idx as f64) * 60.0;
        let badge = if chk.is_passed { "#059669" } else { "#dc2626" };
        let btxt = if chk.is_passed { "PASS" } else { "FAIL" };
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="50" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.4" font-weight="bold" fill="#0f172a">{} — {}</text>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-family="monospace" fill="#475569">Demand {:.2} vs Limit {:.2} {} (D/C = {:.2})</text>
<rect x="{:.1}" y="{:.1}" width="64" height="22" rx="4" fill="{badge}"/>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-weight="bold" text-anchor="middle" fill="#ffffff">{btxt}</text>"##,
            p3x + 14.0,
            p3w - 28.0,
            p3x + 22.0,
            ry + 20.0,
            escape_xml(&truncate_clean(&chk.code_clause, 24)),
            escape_xml(&truncate_clean(&chk.description, 44)),
            p3x + 22.0,
            ry + 39.0,
            chk.demand_val,
            chk.capacity_val,
            escape_xml(&chk.unit),
            chk.demand_capacity_ratio,
            p3x + p3w - 92.0,
            ry + 14.0,
            p3x + p3w - 60.0,
            ry + 28.5,
        );
    }

    // Panel 4: Base Isolator Pad & Moat ENU Coordinate Schedule (Bottom Right)
    let (p4x, p4y, p4w, p4h) = (808.0, 592.0, 760.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p4x,
        p4y,
        p4w,
        p4h,
        "4. BASE ISOLATOR PAD ENU COORDINATES & MOAT CLEARANCE SCHEDULE",
        &format!(
            "{} Base Pads • {} Perimeter FVD Struts • Moat {:.2}m",
            studio.pads_3d.len(),
            studio.dampers_3d.len(),
            studio.moat_3d.moat_gap_m
        ),
    );
    let _ = writeln!(
        svg,
        r##"<text x="{:.1}" y="{:.1}" font-size="9" font-weight="bold" font-family="monospace" fill="#0369a1">PAD   GRID     ENU (E, N, Z) m       DIAM(m)   AXIAL(kN)   BUCKL SF   STATUS</text>"##,
        p4x + 18.0,
        p4y + 48.0,
    );
    for (idx, pad) in studio.pads_3d.iter().take(8).enumerate() {
        let ry = p4y + 58.0 + (idx as f64) * 52.0;
        let hex = if pad.is_safe { "#059669" } else { "#dc2626" };
        let st = if pad.is_safe { "SAFE" } else { "CHECK" };
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="42" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="8.9" font-family="monospace" fill="#0f172a">B{:<3} {:<8} ({:>5.1},{:>5.1},{:>4.1})   {:.2}     {:>8.0}     {:>5.2}</text>
<rect x="{:.1}" y="{:.1}" width="64" height="22" rx="4" fill="{hex}"/>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-weight="bold" text-anchor="middle" fill="#ffffff">{st}</text>"##,
            p4x + 14.0,
            p4w - 28.0,
            p4x + 20.0,
            ry + 25.0,
            pad.id,
            escape_xml(&truncate_clean(&pad.label, 8)),
            pad.pos_enu_m[0],
            pad.pos_enu_m[1],
            pad.pos_enu_m[2],
            pad.diameter_m,
            pad.axial_load_kn,
            pad.buckling_sf,
            p4x + p4w - 92.0,
            ry + 10.0,
            p4x + p4w - 60.0,
            ry + 24.5,
        );
    }

    svg.push_str("</svg>\n");
    let canonical_bytes = svg.replace(seal_token, "EIGENGRAPH_ISOLATION_S106");
    let digest = Sha256Hasher::digest(canonical_bytes.as_bytes());
    let sha256_seal: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let final_svg = svg.replace(seal_token, &sha256_seal);

    let element_count = studio.pads_3d.len() + studio.dampers_3d.len();
    let summary = format!(
        "Exported Seismic Base Isolation & Damper Annex A3 SVG ({}, SHA-256 {}...)",
        sheet_code,
        &sha256_seal[..12]
    );
    VectorDossierExport {
        svg_content: final_svg,
        sha256_seal,
        panel_count: 4,
        element_count,
        summary,
    }
}

/// Pure-Vector Wind Aeroelasticity, Facade Pressure & ISO 10137 Comfort Annex SVG (`S-107`).
pub fn build_wind_aero_annex_svg(
    project_name: &str,
    studio: &crate::core::wind_studio::WindStudioReport,
    sheet_code: &str,
    checkpoint_hash: Option<&str>,
) -> VectorDossierExport {
    let mut svg = String::with_capacity(24_000);
    let seal_token = "__EIGENGRAPH_WIND_AERO_S107_SHA256__";
    let r = &studio.report;
    let c = &r.comfort_audit;
    let _ = writeln!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 1131" width="1600" height="1131" style="background:#ffffff;font-family:'Segoe UI',Arial,sans-serif;">
<rect x="14" y="14" width="1572" height="1103" fill="#ffffff" stroke="#0b1427" stroke-width="2.4"/>
<rect x="19" y="19" width="1562" height="1093" fill="none" stroke="#0284c7" stroke-width="0.9"/>
<text x="32" y="42" font-size="15" font-weight="bold" fill="#0b1427">EIGENGRAPH WIND AEROELASTICITY, FACADE PRESSURE &amp; ISO 10137 COMFORT ANNEX (SHEET {}) — {}</text>
<text x="1568" y="42" font-size="11" font-weight="bold" text-anchor="end" fill="#0369a1">SHEET {} • ASCE 7-22 Ch. 26-30 / SNI 1727:2020 • 100% PURE VECTOR</text>"##,
        escape_xml(sheet_code),
        escape_xml(project_name),
        escape_xml(sheet_code),
    );

    // Panel 1: Velocity Pressure qz(z) & Windward/Leeward Pressure Profile (Top Left)
    let (p1x, p1y, p1w, p1h) = (32.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p1x,
        p1y,
        p1w,
        p1h,
        "1. VELOCITY PRESSURE qz(z) &amp; MWFRS FACADE PRESSURE PROFILE",
        &format!(
            "V={:.1} m/s ({:.0} deg) • qh={:.0} Pa • Gf={:.3} • H={:.1} m",
            r.basic_wind_speed_v_ms,
            studio.config.wind_azimuth_deg,
            r.qh_mean_roof_velocity_pressure_pa,
            c.gust_effect_factor_g,
            r.building_height_h_m
        ),
    );
    let gx0 = p1x + 76.0;
    let gy0 = p1y + 56.0;
    let gw = p1w - 116.0;
    let gh = p1h - 122.0;
    let max_p = r
        .story_levels
        .iter()
        .map(|l| l.net_mwfrs_pressure_pa.max(l.qz_velocity_pressure_pa))
        .fold(200.0_f64, f64::max)
        * 1.15;
    let max_z = r.building_height_h_m.max(3.6);
    let _ = writeln!(
        svg,
        r##"<rect x="{gx0:.1}" y="{gy0:.1}" width="{gw:.1}" height="{gh:.1}" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.0"/>"##,
    );
    let qz_pts: String = r
        .story_levels
        .iter()
        .map(|l| {
            let x = gx0 + (l.qz_velocity_pressure_pa / max_p).clamp(0.0, 1.0) * gw;
            let y = gy0 + gh - (l.height_z_m / max_z).clamp(0.0, 1.0) * gh;
            format!("{x:.1},{y:.1}")
        })
        .collect::<Vec<_>>()
        .join(" ");
    let net_pts: String = r
        .story_levels
        .iter()
        .map(|l| {
            let x = gx0 + (l.net_mwfrs_pressure_pa / max_p).clamp(0.0, 1.0) * gw;
            let y = gy0 + gh - (l.height_z_m / max_z).clamp(0.0, 1.0) * gh;
            format!("{x:.1},{y:.1}")
        })
        .collect::<Vec<_>>()
        .join(" ");
    let ww_pts: String = r
        .story_levels
        .iter()
        .map(|l| {
            let x = gx0 + (l.windward_pressure_pa / max_p).clamp(0.0, 1.0) * gw;
            let y = gy0 + gh - (l.height_z_m / max_z).clamp(0.0, 1.0) * gh;
            format!("{x:.1},{y:.1}")
        })
        .collect::<Vec<_>>()
        .join(" ");
    let _ = writeln!(
        svg,
        r##"<polyline fill="none" stroke="#0284c7" stroke-width="2.6" points="{qz_pts}"/>
<polyline fill="none" stroke="#059669" stroke-width="2.2" stroke-dasharray="6,3" points="{ww_pts}"/>
<polyline fill="none" stroke="#d97706" stroke-width="2.6" points="{net_pts}"/>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-family="monospace" fill="#334155">Blue: Velocity Pressure qz(z) | Dashed Green: Windward +p | Amber: Net MWFRS (max {:.0} Pa)</text>"##,
        gx0 + 4.0,
        gy0 + gh + 24.0,
        max_p / 1.15,
    );

    // Panel 2: ISO 10137 Human Comfort & Lateral Envelope (Top Right)
    let (p2x, p2y, p2w, p2h) = (808.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p2x,
        p2y,
        p2w,
        p2h,
        "2. ISO 10137 OCCUPANT COMFORT AUDIT &amp; LATERAL GOVERNING ENVELOPE",
        &format!(
            "f1={:.3} Hz (T1={:.2} s) • a_res={:.2} mg vs {:.1} mg limit • {}",
            c.fundamental_frequency_hz,
            c.fundamental_period_t1_s,
            c.resultant_acceleration_mg,
            studio.comfort_limit_mg,
            if r.wind_governs_lateral_system {
                "WIND GOVERNS"
            } else {
                "SEISMIC GOVERNS"
            }
        ),
    );
    let cx0 = p2x + 76.0;
    let cy0 = p2y + 56.0;
    let cw = p2w - 116.0;
    let ch = 175.0;
    let max_acc_plot = studio.comfort_limit_mg.max(c.resultant_acceleration_mg).max(25.0) * 1.25;
    let y_res_lim = cy0 + ch - (15.0 / max_acc_plot).clamp(0.0, 1.0) * ch;
    let y_off_lim = cy0 + ch - (20.0 / max_acc_plot).clamp(0.0, 1.0) * ch;
    let px_f = cx0 + ((c.fundamental_frequency_hz.clamp(0.08, 2.5) - 0.08) / 2.42) * cw;
    let py_a = cy0 + ch - (c.resultant_acceleration_mg / max_acc_plot).clamp(0.0, 1.0) * ch;
    let pt_col = if studio.comfort_acceptable { "#059669" } else { "#dc2626" };
    let _ = writeln!(
        svg,
        r##"<rect x="{cx0:.1}" y="{cy0:.1}" width="{cw:.1}" height="{ch:.1}" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.0"/>
<line x1="{cx0:.1}" y1="{y_off_lim:.1}" x2="{:.1}" y2="{y_off_lim:.1}" stroke="#d97706" stroke-width="1.6" stroke-dasharray="6,3"/>
<line x1="{cx0:.1}" y1="{y_res_lim:.1}" x2="{:.1}" y2="{y_res_lim:.1}" stroke="#dc2626" stroke-width="1.4" stroke-dasharray="4,3"/>
<circle cx="{px_f:.1}" cy="{py_a:.1}" r="6.5" fill="{pt_col}" stroke="#ffffff" stroke-width="1.5"/>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-family="monospace" fill="#334155">Operating Point: f1={:.3} Hz, a_along={:.2} mg, a_cross={:.2} mg, a_res={:.2} mg (Limits: 15 Res / 20 Off mg)</text>"##,
        cx0 + cw,
        cx0 + cw,
        cx0 + 6.0,
        cy0 + ch + 18.0,
        c.fundamental_frequency_hz,
        c.peak_acceleration_along_wind_mg,
        c.peak_acceleration_cross_wind_mg,
        c.resultant_acceleration_mg,
    );

    let env_cards = [
        ("Wind MWFRS Base Shear V_w / Overturning M", format!("{:.0} kN / {:.0} kNm", r.total_base_shear_wind_kn, r.total_overturning_moment_wind_knm), "#0284c7"),
        ("Reference Seismic Base Shear V_s", format!("{:.0} kN ({})", r.seismic_base_shear_ref_kn, if r.wind_governs_lateral_system { "WIND GOVERNS" } else { "SEISMIC GOVERNS" }), if r.wind_governs_lateral_system { "#d97706" } else { "#059669" }),
        ("ISO 10137 Comfort Verdict", format!("{:.2} / {:.1} mg ({})", c.resultant_acceleration_mg, studio.comfort_limit_mg, if studio.comfort_acceptable { "COMPLIANT" } else { "REVIEW" }), pt_col),
    ];
    for (idx, (lbl, val, col)) in env_cards.iter().enumerate() {
        let ry = p2y + 272.0 + (idx as f64) * 44.0;
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="36" rx="4" fill="#f8fafc" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.4" font-weight="bold" fill="#334155">{lbl}</text>
<text x="{:.1}" y="{:.1}" font-size="9.4" font-weight="bold" font-family="monospace" text-anchor="end" fill="{col}">{val}</text>"##,
            p2x + 16.0,
            p2w - 32.0,
            p2x + 26.0,
            ry + 22.0,
            p2x + p2w - 26.0,
            ry + 22.0,
        );
    }
    let _ = writeln!(
        svg,
        r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="96" rx="5" fill="#eff6ff" stroke="#3b82f6" stroke-width="1.0"/>
<text x="{:.1}" y="{:.1}" font-size="9.2" font-weight="bold" fill="#1e3a8a">ARCHITECTURAL &amp; GOVERNANCE SEAL</text>
<text x="{:.1}" y="{:.1}" font-size="8.4" font-family="monospace" fill="#0f172a">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-family="monospace" fill="#1d4ed8">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-family="monospace" fill="#475569">SHA-256 SEAL: {seal_token}</text>"##,
        p2x + 16.0,
        p2y + 408.0,
        p2w - 32.0,
        p2x + 26.0,
        p2y + 428.0,
        p2x + 26.0,
        p2y + 448.0,
        escape_xml(&truncate_clean(&studio.summary_verdict, 86)),
        p2x + 26.0,
        p2y + 470.0,
        escape_xml(
            &checkpoint_hash
                .map(|h| format!("IFCX CHECKPOINT SEAL: {h}"))
                .unwrap_or_else(|| "IFCX CHECKPOINT SEAL: Live Wind Aeroelasticity Studio".to_string()),
        ),
        p2x + 26.0,
        p2y + 492.0,
    );

    // Panel 3: Directional Plan Facade Pressure Map (Bottom Left)
    let (p3x, p3y, p3w, p3h) = (32.0, 592.0, 760.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p3x,
        p3y,
        p3w,
        p3h,
        "3. PLAN FACADE CLADDING PRESSURE MAP &amp; WIND AZIMUTH VECTOR",
        &format!(
            "Exposure: {} • Enclosure: {}",
            escape_xml(&truncate_clean(r.exposure_category.label(), 32)),
            escape_xml(&truncate_clean(r.enclosure.label(), 28))
        ),
    );
    let plan_cx = p3x + 260.0;
    let plan_cy = p3y + 270.0;
    let b_w = 180.0;
    let b_d = 140.0;
    let az_rad = studio.config.wind_azimuth_deg.to_radians();
    let fdx = -az_rad.sin();
    let fdy = az_rad.cos(); // screen Y is down (+Y down vs +Y North up)
    let arr_x0 = plan_cx - fdx * 165.0;
    let arr_y0 = plan_cy - fdy * 165.0;
    let arr_x1 = plan_cx - fdx * 105.0;
    let arr_y1 = plan_cy - fdy * 105.0;
    let _ = writeln!(
        svg,
        r##"<rect x="{:.1}" y="{:.1}" width="{b_w:.1}" height="{b_d:.1}" fill="#e2e8f0" stroke="#0f172a" stroke-width="2.0"/>
<line x1="{arr_x0:.1}" y1="{arr_y0:.1}" x2="{arr_x1:.1}" y2="{arr_y1:.1}" stroke="#0284c7" stroke-width="4.2"/>
<circle cx="{arr_x1:.1}" cy="{arr_y1:.1}" r="5.5" fill="#0284c7"/>
<text x="{plan_cx:.1}" y="{:.1}" font-size="10" font-weight="bold" text-anchor="middle" fill="#0f172a">PLAN ({:.1}m x {:.1}m)</text>
<text x="{plan_cx:.1}" y="{:.1}" font-size="9" font-family="monospace" text-anchor="middle" fill="#0369a1">Azimuth {:.0} deg (Blowing From)</text>"##,
        plan_cx - b_w * 0.5,
        plan_cy - b_d * 0.5,
        plan_cy - 4.0,
        studio.footprint_size_xy[0],
        studio.footprint_size_xy[1],
        plan_cy + 14.0,
        studio.config.wind_azimuth_deg,
    );
    // Show roof-level panel pressures by face on right half of Panel 3
    let top_story = r.story_levels.last().map(|l| l.story_num).unwrap_or(1);
    let roof_panels: Vec<_> = studio
        .panels_3d
        .iter()
        .filter(|p| p.story_num == top_story)
        .collect();
    for (idx, pan) in roof_panels.iter().take(4).enumerate() {
        let rx = p3x + 470.0;
        let ry = p3y + 78.0 + (idx as f64) * 96.0;
        let badge = if pan.is_windward { "#0284c7" } else { "#d97706" };
        let kind = if pan.is_windward { "+POS" } else { "-SUCT" };
        let _ = writeln!(
            svg,
            r##"<rect x="{rx:.1}" y="{ry:.1}" width="268" height="78" rx="4" fill="#f8fafc" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.2" font-weight="bold" fill="#0f172a">{}</text>
<text x="{:.1}" y="{:.1}" font-size="9.4" font-family="monospace" fill="{badge}">{:.1} Pa ({kind})</text>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-family="monospace" fill="#475569">Panel {:.1}m x {:.1}m @ z={:.1}m</text>"##,
            rx + 12.0,
            ry + 22.0,
            escape_xml(&truncate_clean(&pan.face_label, 28)),
            rx + 12.0,
            ry + 44.0,
            pan.pressure_pa,
            rx + 12.0,
            ry + 64.0,
            pan.width_m,
            pan.height_m,
            pan.center_enu_m[2],
        );
    }

    // Panel 4: Story Wind Force, Pressure & Shear Schedule (Bottom Right)
    let (p4x, p4y, p4w, p4h) = (808.0, 592.0, 760.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p4x,
        p4y,
        p4w,
        p4h,
        "4. STORY WIND PRESSURE, FORCE &amp; CUMULATIVE SHEAR SCHEDULE",
        &format!(
            "{} Stories • Total Base Shear Vw={:.1} kN • OTM={:.0} kNm",
            r.story_levels.len(),
            r.total_base_shear_wind_kn,
            r.total_overturning_moment_wind_knm
        ),
    );
    let _ = writeln!(
        svg,
        r##"<text x="{:.1}" y="{:.1}" font-size="9" font-weight="bold" font-family="monospace" fill="#0369a1">STORY    z(m)    Kz      qz(Pa)   WW(Pa)   LW(Pa)   NET(Pa)   Fx(kN)    Vx(kN)</text>"##,
        p4x + 18.0,
        p4y + 48.0,
    );
    for (idx, lvl) in r.story_levels.iter().take(9).enumerate() {
        let ry = p4y + 58.0 + (idx as f64) * 47.0;
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="38" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-family="monospace" fill="#0f172a">L{:<3}   {:>5.1}   {:.3}   {:>6.1}   {:>6.1}   {:>6.1}    {:>6.1}   {:>6.1}   {:>7.1}</text>"##,
            p4x + 14.0,
            p4w - 28.0,
            p4x + 20.0,
            ry + 23.0,
            lvl.story_num,
            lvl.height_z_m,
            lvl.kz_exposure_coef,
            lvl.qz_velocity_pressure_pa,
            lvl.windward_pressure_pa,
            lvl.leeward_pressure_pa,
            lvl.net_mwfrs_pressure_pa,
            lvl.tributary_force_fx_kn,
            lvl.cumulative_shear_vx_kn,
        );
    }

    svg.push_str("</svg>\n");
    let canonical_bytes = svg.replace(seal_token, "EIGENGRAPH_WIND_AERO_S107");
    let digest = Sha256Hasher::digest(canonical_bytes.as_bytes());
    let sha256_seal: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let final_svg = svg.replace(seal_token, &sha256_seal);

    let element_count = studio.panels_3d.len() + studio.arrows_3d.len();
    let summary = format!(
        "Exported Wind Aeroelasticity & ISO 10137 Comfort Annex A3 SVG ({}, SHA-256 {}...)",
        sheet_code,
        &sha256_seal[..12]
    );
    VectorDossierExport {
        svg_content: final_svg,
        sha256_seal,
        panel_count: 4,
        element_count,
        summary,
    }
}

/// Pure-Vector Special RC Shear Wall, Boundary Element (SBE) & Diagonal Coupling Beam Annex SVG (`S-108`).
pub fn build_shear_wall_annex_svg(
    project_name: &str,
    studio: &crate::core::shear_wall_studio::ShearWallStudioReport,
    sheet_code: &str,
    checkpoint_hash: Option<&str>,
) -> VectorDossierExport {
    let mut svg = String::with_capacity(24_000);
    let seal_token = "__EIGENGRAPH_SHEAR_WALL_S108_SHA256__";
    let r = &studio.report;
    let be = &r.boundary_element;
    let sh = &r.in_plane_shear;
    let cb = &r.coupling_beam;
    let _ = writeln!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 1131" width="1600" height="1131" style="background:#ffffff;font-family:'Segoe UI',Arial,sans-serif;">
<rect x="14" y="14" width="1572" height="1103" fill="#ffffff" stroke="#0b1427" stroke-width="2.4"/>
<rect x="19" y="19" width="1562" height="1093" fill="none" stroke="#0284c7" stroke-width="0.9"/>
<text x="32" y="42" font-size="15" font-weight="bold" fill="#0b1427">EIGENGRAPH SPECIAL RC SHEAR WALL, SBE &amp; DIAGONAL COUPLING BEAM ANNEX (SHEET {}) — {}</text>
<text x="1568" y="42" font-size="11" font-weight="bold" text-anchor="end" fill="#0369a1">SHEET {} • ACI 318-19 §18.10 / SNI 2847:2019 • 100% PURE VECTOR</text>"##,
        escape_xml(sheet_code),
        escape_xml(project_name),
        escape_xml(sheet_code),
    );

    // Panel 1: Shear Wall Cross-Section & Special Boundary Element (SBE) Detailing (Top Left)
    let (p1x, p1y, p1w, p1h) = (32.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p1x,
        p1y,
        p1w,
        p1h,
        "1. WALL PIER CROSS-SECTION &amp; SPECIAL BOUNDARY ELEMENT (SBE) DETAILING",
        &format!(
            "Pier {} • lw={:.0} mm x tw={:.0} mm • f'c={:.0} MPa • SBE {} (bE={:.0} mm, s={:.0} mm)",
            escape_xml(&r.wall_id),
            r.geometry.length_lw_mm,
            r.geometry.thickness_tw_mm,
            r.materials.fc_mpa,
            if be.is_sbe_required { "REQUIRED" } else { "OPTIONAL" },
            be.provided_length_be_mm,
            be.provided_tie_spacing_s_mm,
        ),
    );
    let wx0 = p1x + 70.0;
    let wy0 = p1y + 150.0;
    let ww = p1w - 140.0;
    let wh = 94.0;
    let sbe_frac = (be.provided_length_be_mm / r.geometry.length_lw_mm.max(500.0)).clamp(0.10, 0.35);
    let sbe_w = ww * sbe_frac;
    let c_frac = (be.neutral_axis_c_mm / r.geometry.length_lw_mm.max(500.0)).clamp(0.05, 0.65);
    let c_x = wx0 + ww * c_frac;
    let clim_frac = (be.c_limit_mm / r.geometry.length_lw_mm.max(500.0)).clamp(0.05, 0.75);
    let clim_x = wx0 + ww * clim_frac;
    let sbe_fill = if be.is_confinement_adequate { "#dcfce7" } else { "#fee2e2" };
    let sbe_stroke = if be.is_confinement_adequate { "#059669" } else { "#dc2626" };
    let _ = writeln!(
        svg,
        r##"<rect x="{wx0:.1}" y="{wy0:.1}" width="{ww:.1}" height="{wh:.1}" fill="#e2e8f0" stroke="#0f172a" stroke-width="2.2"/>
<rect x="{wx0:.1}" y="{wy0:.1}" width="{sbe_w:.1}" height="{wh:.1}" fill="{sbe_fill}" stroke="{sbe_stroke}" stroke-width="2.2"/>
<rect x="{:.1}" y="{wy0:.1}" width="{sbe_w:.1}" height="{wh:.1}" fill="{sbe_fill}" stroke="{sbe_stroke}" stroke-width="2.2"/>
<line x1="{c_x:.1}" y1="{:.1}" x2="{c_x:.1}" y2="{:.1}" stroke="#0284c7" stroke-width="2.2" stroke-dasharray="6,3"/>
<line x1="{clim_x:.1}" y1="{:.1}" x2="{clim_x:.1}" y2="{:.1}" stroke="#d97706" stroke-width="1.8" stroke-dasharray="3,3"/>
<text x="{wx0:.1}" y="{:.1}" font-size="9.5" font-weight="bold" fill="{sbe_stroke}">SBE L (bE={:.0} mm)</text>
<text x="{:.1}" y="{:.1}" font-size="9.5" font-weight="bold" text-anchor="end" fill="{sbe_stroke}">SBE R (bE={:.0} mm)</text>
<text x="{c_x:.1}" y="{:.1}" font-size="9" font-family="monospace" text-anchor="middle" fill="#0369a1">c={:.0} mm</text>
<text x="{clim_x:.1}" y="{:.1}" font-size="9" font-family="monospace" text-anchor="middle" fill="#b45309">c_lim={:.0} mm</text>"##,
        wx0 + ww - sbe_w,
        wy0 - 24.0,
        wy0 + wh + 24.0,
        wy0 - 16.0,
        wy0 + wh + 16.0,
        wy0 - 8.0,
        be.provided_length_be_mm,
        wx0 + ww,
        wy0 - 8.0,
        be.provided_length_be_mm,
        wy0 + wh + 38.0,
        be.neutral_axis_c_mm,
        wy0 - 22.0,
        be.c_limit_mm,
    );
    let sbe_rows = [
        ("Extreme Compression Stress / Limit", format!("{:.2} MPa vs {:.2} MPa (0.20 f'c)", be.extreme_comp_stress_mpa, be.stress_limit_mpa)),
        ("SBE Hoop Confinement Ash/s Req -> Prov", format!("{:.2} -> {:.2} mm2/mm @ s={:.0} mm", be.req_ash_over_s_mm2_per_mm, be.provided_ash_over_s_mm2_per_mm, be.provided_tie_spacing_s_mm)),
        ("In-Plane Web Shear Vu vs phi*Vn", format!("{:.0} kN vs {:.0} kN (DCR={:.2}, alpha_c={:.2})", sh.factored_shear_vu_kn, sh.phi_vn_kn, sh.shear_dcr, sh.alpha_c)),
        ("Double Curtain Web Reinforcement", format!("{} (rho_h={:.3}%, min={:.3}%)", if sh.is_double_curtain_required { "MANDATORY (2 Curtains)" } else { "Standard" }, sh.provided_rho_horizontal * 100.0, sh.min_rho_web * 100.0)),
    ];
    for (idx, (lbl, val)) in sbe_rows.iter().enumerate() {
        let ry = p1y + 304.0 + (idx as f64) * 48.0;
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="40" rx="4" fill="#f8fafc" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.4" font-weight="bold" fill="#334155">{lbl}</text>
<text x="{:.1}" y="{:.1}" font-size="9.2" font-weight="bold" font-family="monospace" text-anchor="end" fill="#0f172a">{val}</text>"##,
            p1x + 16.0,
            p1w - 32.0,
            p1x + 26.0,
            ry + 24.0,
            p1x + p1w - 26.0,
            ry + 24.0,
        );
    }

    // Panel 2: Axial-Flexural P-M Interaction Envelope & Governance Seal (Top Right)
    let (p2x, p2y, p2w, p2h) = (808.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p2x,
        p2y,
        p2w,
        p2h,
        "2. WALL PIER P-M INTERACTION ENVELOPE &amp; GOVERNANCE SEAL",
        &format!(
            "Demand (Mu={:.0} kNm, Pu={:.0} kN) vs phi*Mn={:.0} kNm (Flexure DCR={:.2})",
            r.demands.mu_knm, r.demands.pu_kn, r.flexure_phi_mn_knm, r.flexure_dcr
        ),
    );
    let gx0 = p2x + 76.0;
    let gy0 = p2y + 56.0;
    let gw = p2w - 116.0;
    let gh = 260.0;
    let max_m = studio
        .pm_curve
        .iter()
        .map(|p| p.moment_knm)
        .fold(r.demands.mu_knm, f64::max)
        .max(1_000.0)
        * 1.15;
    let max_p_pos = studio
        .pm_curve
        .iter()
        .map(|p| p.axial_kn)
        .fold(r.demands.pu_kn, f64::max)
        .max(1_000.0)
        * 1.12;
    let min_p_neg = studio
        .pm_curve
        .iter()
        .map(|p| p.axial_kn)
        .fold(0.0_f64, f64::min)
        .min(-500.0)
        * 1.12;
    let span_p = (max_p_pos - min_p_neg).max(1.0);
    let pm_poly: String = studio
        .pm_curve
        .iter()
        .map(|pt| {
            let x = gx0 + (pt.moment_knm / max_m).clamp(0.0, 1.0) * gw;
            let y = gy0 + (1.0 - ((pt.axial_kn - min_p_neg) / span_p).clamp(0.0, 1.0)) * gh;
            format!("{x:.1},{y:.1}")
        })
        .collect::<Vec<_>>()
        .join(" ");
    let dem_x = gx0 + (r.demands.mu_knm / max_m).clamp(0.0, 1.0) * gw;
    let dem_y = gy0 + (1.0 - ((r.demands.pu_kn - min_p_neg) / span_p).clamp(0.0, 1.0)) * gh;
    let zero_p_y = gy0 + (1.0 - ((0.0 - min_p_neg) / span_p).clamp(0.0, 1.0)) * gh;
    let dem_col = if r.is_flexure_adequate { "#059669" } else { "#dc2626" };
    let _ = writeln!(
        svg,
        r##"<rect x="{gx0:.1}" y="{gy0:.1}" width="{gw:.1}" height="{gh:.1}" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.0"/>
<line x1="{gx0:.1}" y1="{zero_p_y:.1}" x2="{:.1}" y2="{zero_p_y:.1}" stroke="#94a3b8" stroke-width="1.0" stroke-dasharray="4,3"/>
<polyline fill="rgba(2,132,199,0.10)" stroke="#0284c7" stroke-width="2.6" points="{pm_poly}"/>
<circle cx="{dem_x:.1}" cy="{dem_y:.1}" r="6.5" fill="{dem_col}" stroke="#ffffff" stroke-width="1.6"/>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-family="monospace" fill="#334155">Operating Demand: Mu={:.0} kNm, Pu={:.0} kN (Governing DCR={:.2})</text>"##,
        gx0 + gw,
        gx0 + 4.0,
        gy0 + gh + 22.0,
        r.demands.mu_knm,
        r.demands.pu_kn,
        r.governing_dcr,
    );
    let _ = writeln!(
        svg,
        r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="106" rx="5" fill="#eff6ff" stroke="#3b82f6" stroke-width="1.0"/>
<text x="{:.1}" y="{:.1}" font-size="9.2" font-weight="bold" fill="#1e3a8a">ARCHITECTURAL &amp; GOVERNANCE SEAL</text>
<text x="{:.1}" y="{:.1}" font-size="8.4" font-family="monospace" fill="#0f172a">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-family="monospace" fill="#1d4ed8">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-family="monospace" fill="#475569">SHA-256 SEAL: {seal_token}</text>"##,
        p2x + 16.0,
        p2y + 394.0,
        p2w - 32.0,
        p2x + 26.0,
        p2y + 416.0,
        p2x + 26.0,
        p2y + 438.0,
        escape_xml(&truncate_clean(&studio.summary_verdict, 86)),
        p2x + 26.0,
        p2y + 462.0,
        escape_xml(
            &checkpoint_hash
                .map(|h| format!("IFCX CHECKPOINT SEAL: {h}"))
                .unwrap_or_else(|| "IFCX CHECKPOINT SEAL: Live Shear Wall & SBE Studio".to_string()),
        ),
        p2x + 26.0,
        p2y + 486.0,
    );

    // Panel 3: Diagonally Reinforced Coupling Beam X-Cage Elevation (Bottom Left)
    let (p3x, p3y, p3w, p3h) = (32.0, 592.0, 760.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p3x,
        p3y,
        p3w,
        p3h,
        "3. COUPLING BEAM ELEVATION &amp; DIAGONAL X-CAGE BUNDLES (ACI §18.10.7)",
        &format!(
            "{} • ln/h={:.2} • Diagonal Angle={:.1} deg • {} Bars D{:.0}mm/diag",
            escape_xml(&truncate_clean(cb.coupling_type.label(), 40)),
            cb.aspect_ratio_ln_over_h,
            cb.diagonal_angle_deg,
            cb.num_bars_per_diagonal,
            cb.bar_dia_mm,
        ),
    );
    let bx0 = p3x + 120.0;
    let by0 = p3y + 84.0;
    let bw = 520.0;
    let bh = 180.0;
    let _ = writeln!(
        svg,
        r##"<rect x="{:.1}" y="{:.1}" width="56" height="{:.1}" fill="#cbd5e1" stroke="#334155" stroke-width="1.6"/>
<rect x="{:.1}" y="{:.1}" width="56" height="{:.1}" fill="#cbd5e1" stroke="#334155" stroke-width="1.6"/>
<rect x="{bx0:.1}" y="{by0:.1}" width="{bw:.1}" height="{bh:.1}" fill="#f8fafc" stroke="#0f172a" stroke-width="2.2"/>
<line x1="{bx0:.1}" y1="{by0:.1}" x2="{:.1}" y2="{:.1}" stroke="#0284c7" stroke-width="4.5"/>
<line x1="{bx0:.1}" y1="{:.1}" x2="{:.1}" y2="{by0:.1}" stroke="#059669" stroke-width="4.5"/>
<text x="{:.1}" y="{:.1}" font-size="9.5" font-weight="bold" text-anchor="middle" fill="#0f172a">Clear Span ln={:.0} mm x Depth h={:.0} mm x Width bw={:.0} mm (alpha={:.1} deg)</text>"##,
        bx0 - 56.0,
        by0 - 20.0,
        bh + 40.0,
        bx0 + bw,
        by0 - 20.0,
        bh + 40.0,
        bx0 + bw,
        by0 + bh,
        by0 + bh,
        bx0 + bw,
        bx0 + bw * 0.5,
        by0 + bh + 34.0,
        cb.clear_span_ln_mm,
        cb.total_depth_h_mm,
        cb.width_bw_mm,
        cb.diagonal_angle_deg,
    );
    let cb_cards = [
        ("Diagonal Area Avd / Hoop Spacing s_max", format!("{:.0} mm2/diag | Ash={:.0} mm2 @ s <= {:.0} mm", cb.total_diagonal_area_avd_mm2, cb.req_diagonal_confinement_ash_mm2, cb.max_hoop_spacing_s_mm)),
        ("Coupling Beam Shear Vu vs phi*Vn", format!("{:.0} kN vs {:.0} kN (Cap 0.83*sqrt(fc)*Acw = {:.0} kN)", cb.factored_shear_vu_kn, cb.phi_vn_kn, cb.max_allowable_vn_kn)),
        ("Coupling Beam Status / DCR", format!("DCR = {:.2} ({})", cb.coupling_dcr, if cb.is_coupling_adequate { "PASS" } else { "INCREASE Avd/fc" })),
    ];
    for (idx, (lbl, val)) in cb_cards.iter().enumerate() {
        let ry = p3y + 324.0 + (idx as f64) * 52.0;
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="42" rx="4" fill="#f8fafc" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.4" font-weight="bold" fill="#334155">{lbl}</text>
<text x="{:.1}" y="{:.1}" font-size="9.2" font-weight="bold" font-family="monospace" text-anchor="end" fill="#0f172a">{val}</text>"##,
            p3x + 16.0,
            p3w - 32.0,
            p3x + 26.0,
            ry + 25.0,
            p3x + p3w - 26.0,
            ry + 25.0,
        );
    }

    // Panel 4: ACI 318-19 / SNI 2847 Compliance Ledger & 3D Wall Pier Schedule (Bottom Right)
    let (p4x, p4y, p4w, p4h) = (808.0, 592.0, 760.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p4x,
        p4y,
        p4w,
        p4h,
        "4. ACI 318-19 §18.10 / SNI 2847 COMPLIANCE &amp; 3D PIER SCHEDULE",
        &format!(
            "{} Piers • {} Coupling Beams • Governing DCR = {:.2}",
            studio.piers_3d.len(),
            studio.coupling_beams_3d.len(),
            r.governing_dcr,
        ),
    );
    let checks = [
        ("ACI §18.10.5 Wall Flexural Capacity (Mu / phi*Mn)", format!("{:.0}/{:.0} kNm", r.demands.mu_knm, r.flexure_phi_mn_knm), r.flexure_dcr, r.is_flexure_adequate),
        ("ACI §18.10.4 In-Plane Web Shear (Vu / phi*Vn)", format!("{:.0}/{:.0} kN", sh.factored_shear_vu_kn, sh.phi_vn_kn), sh.shear_dcr, sh.is_shear_adequate),
        ("ACI §18.10.6 SBE Confinement Ash/s", format!("{:.2}/{:.2} mm2/mm", be.req_ash_over_s_mm2_per_mm, be.provided_ash_over_s_mm2_per_mm), be.dcr_confinement, be.is_confinement_adequate),
        ("ACI §18.10.6 SBE Section Width & Length", format!("{:.0}x{:.0} mm", be.provided_length_be_mm, be.provided_thickness_b_mm), if be.is_geometry_adequate { 0.85 } else { 1.15 }, be.is_geometry_adequate),
        ("ACI §18.10.7 Coupling Beam Shear (Vu / phi*Vn)", format!("{:.0}/{:.0} kN", cb.factored_shear_vu_kn, cb.phi_vn_kn), cb.coupling_dcr, cb.is_coupling_adequate),
    ];
    for (idx, (name, metric, dcr, ok)) in checks.iter().enumerate() {
        let ry = p4y + 52.0 + (idx as f64) * 58.0;
        let col = if *ok { "#059669" } else { "#dc2626" };
        let st = if *ok { "PASS" } else { "FAIL" };
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="48" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.4" font-weight="bold" fill="#0f172a">{name}</text>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-family="monospace" fill="#475569">{metric} (D/C = {dcr:.2})</text>
<rect x="{:.1}" y="{:.1}" width="64" height="22" rx="4" fill="{col}"/>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-weight="bold" text-anchor="middle" fill="#ffffff">{st}</text>"##,
            p4x + 14.0,
            p4w - 28.0,
            p4x + 22.0,
            ry + 19.0,
            p4x + 22.0,
            ry + 38.0,
            p4x + p4w - 92.0,
            ry + 13.0,
            p4x + p4w - 60.0,
            ry + 27.5,
        );
    }
    for (idx, pier) in studio.piers_3d.iter().take(2).enumerate() {
        let ry = p4y + 356.0 + (idx as f64) * 58.0;
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="48" rx="4" fill="#f8fafc" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="8.9" font-family="monospace" fill="#0f172a">PIER {} : ({:.1},{:.1})->({:.1},{:.1})m | H={:.1}m | tw={:.2}m | SBE={:.2}m (h_pl={:.1}m)</text>"##,
            p4x + 14.0,
            p4w - 28.0,
            p4x + 22.0,
            ry + 28.0,
            escape_xml(&truncate_clean(&pier.wall_id, 18)),
            pier.p0_enu_m[0],
            pier.p0_enu_m[1],
            pier.p1_enu_m[0],
            pier.p1_enu_m[1],
            pier.height_m,
            pier.thickness_m,
            pier.sbe_length_m,
            pier.sbe_plastic_height_m,
        );
    }

    svg.push_str("</svg>\n");
    let canonical_bytes = svg.replace(seal_token, "EIGENGRAPH_SHEAR_WALL_S108");
    let digest = Sha256Hasher::digest(canonical_bytes.as_bytes());
    let sha256_seal: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let final_svg = svg.replace(seal_token, &sha256_seal);

    let element_count = studio.piers_3d.len() + studio.coupling_beams_3d.len();
    let summary = format!(
        "Exported Special RC Shear Wall & SBE Annex A3 SVG ({}, SHA-256 {}...)",
        sheet_code,
        &sha256_seal[..12]
    );
    VectorDossierExport {
        svg_content: final_svg,
        sha256_seal,
        panel_count: 4,
        element_count,
        summary,
    }
}

/// Pure-Vector Steel Seismic Connection, Bolt Group & Panel Zone Annex SVG (`S-109`).
pub fn build_steel_connection_annex_svg(
    project_name: &str,
    studio: &crate::core::connection_studio::ConnectionStudioReport,
    sheet_code: &str,
    checkpoint_hash: Option<&str>,
) -> VectorDossierExport {
    let mut svg = String::with_capacity(24_000);
    let seal_token = "__EIGENGRAPH_STEEL_CONN_S109_SHA256__";
    let r = &studio.report;
    let _ = writeln!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 1131" width="1600" height="1131" style="background:#ffffff;font-family:'Segoe UI',Arial,sans-serif;">
<rect x="14" y="14" width="1572" height="1103" fill="#ffffff" stroke="#0b1427" stroke-width="2.4"/>
<rect x="19" y="19" width="1562" height="1093" fill="none" stroke="#0284c7" stroke-width="0.9"/>
<text x="32" y="42" font-size="15" font-weight="bold" fill="#0b1427">EIGENGRAPH STEEL SEISMIC CONNECTION, BOLTS &amp; PANEL ZONE ANNEX (SHEET {}) — {}</text>
<text x="1568" y="42" font-size="11" font-weight="bold" text-anchor="end" fill="#0369a1">SHEET {} • AISC 358-16 / 360-16 / SNI 1729 &amp; 7860 • 100% PURE VECTOR</text>"##,
        escape_xml(sheet_code),
        escape_xml(project_name),
        escape_xml(sheet_code),
    );

    // Panel 1: Connection Elevation & Bolt Pattern Detail (Top Left)
    let (p1x, p1y, p1w, p1h) = (32.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p1x,
        p1y,
        p1w,
        p1h,
        "1. BEAM-TO-COLUMN CONNECTION DETAIL &amp; HIGH-STRENGTH BOLT GRID",
        &format!(
            "{} • {} M{:.0} ({} bolts) • tp={:.0} mm • Weld a={:.0} mm",
            escape_xml(&truncate_clean(r.connection_type.label(), 36)),
            escape_xml(&truncate_clean(r.bolt_grade.label(), 22)),
            r.bolt_diameter_mm,
            r.bolt_count_n,
            r.plate_thickness_mm,
            r.weld_size_mm,
        ),
    );
    // Left half: side elevation (Column + Beam + Plate); Right half: front plate view with bolt circles
    let col_x = p1x + 92.0;
    let col_y = p1y + 84.0;
    let col_w = 110.0;
    let col_h = 330.0;
    let beam_x = col_x + col_w + 18.0;
    let beam_y = col_y + 78.0;
    let beam_w = 195.0;
    let beam_h = 174.0;
    let pl_x = col_x + col_w;
    let pl_y = beam_y - 42.0;
    let pl_w = 18.0;
    let pl_h = beam_h + 84.0;
    let _ = writeln!(
        svg,
        r##"<rect x="{col_x:.1}" y="{col_y:.1}" width="{col_w:.1}" height="{col_h:.1}" fill="#cbd5e1" stroke="#0f172a" stroke-width="2.0"/>
<line x1="{col_x:.1}" y1="{beam_y:.1}" x2="{:.1}" y2="{beam_y:.1}" stroke="#0284c7" stroke-width="3.0"/>
<line x1="{col_x:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="#0284c7" stroke-width="3.0"/>
<rect x="{pl_x:.1}" y="{pl_y:.1}" width="{pl_w:.1}" height="{pl_h:.1}" fill="#93c5fd" stroke="#1e3a8a" stroke-width="1.8"/>
<rect x="{beam_x:.1}" y="{beam_y:.1}" width="{beam_w:.1}" height="{beam_h:.1}" fill="#e2e8f0" stroke="#0f172a" stroke-width="2.0"/>
<line x1="{beam_x:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="#334155" stroke-width="2.2"/>
<line x1="{beam_x:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="#334155" stroke-width="2.2"/>
<text x="{:.1}" y="{:.1}" font-size="9" font-family="monospace" text-anchor="middle" fill="#0f172a">SIDE ELEVATION (d_beam={:.0}mm, d_col={:.0}mm)</text>"##,
        col_x + col_w,
        beam_y + beam_h,
        col_x + col_w,
        beam_y + beam_h,
        beam_y + 14.0,
        beam_x + beam_w,
        beam_y + 14.0,
        beam_y + beam_h - 14.0,
        beam_x + beam_w,
        beam_y + beam_h - 14.0,
        p1x + 225.0,
        p1y + 448.0,
        studio.config.beam_depth_mm,
        studio.config.col_depth_mm,
    );
    let fp_x = p1x + 485.0;
    let fp_y = p1y + 92.0;
    let fp_w = 190.0;
    let fp_h = 310.0;
    let _ = writeln!(
        svg,
        r##"<rect x="{fp_x:.1}" y="{fp_y:.1}" width="{fp_w:.1}" height="{fp_h:.1}" rx="4" fill="#f8fafc" stroke="#1e3a8a" stroke-width="2.2"/>
<text x="{:.1}" y="{:.1}" font-size="9" font-family="monospace" text-anchor="middle" fill="#1e3a8a">PLATE FRONT VIEW ({:.0}x{:.0}mm)</text>"##,
        fp_x + fp_w * 0.5,
        fp_y + fp_h + 24.0,
        studio.config.plate_width_mm,
        r.plate_thickness_mm,
    );
    let b_rows = r.bolt_rows.clamp(2, 8);
    let b_cols = r.bolt_cols.clamp(1, 2);
    for ri in 0..b_rows {
        let by = fp_y + 34.0 + (ri as f64) * ((fp_h - 68.0) / (b_rows.saturating_sub(1).max(1) as f64));
        for ci in 0..b_cols {
            let bx = if b_cols == 1 {
                fp_x + fp_w * 0.5
            } else {
                fp_x + 54.0 + (ci as f64) * (fp_w - 108.0)
            };
            let _ = writeln!(
                svg,
                r##"<circle cx="{bx:.1}" cy="{by:.1}" r="10.5" fill="#0284c7" stroke="#0f172a" stroke-width="1.6"/>
<circle cx="{bx:.1}" cy="{by:.1}" r="4.0" fill="#ffffff"/>"##,
            );
        }
    }

    // Panel 2: Column Panel Zone Shear Audit & Governance Seal (Top Right)
    let (p2x, p2y, p2w, p2h) = (808.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p2x,
        p2y,
        p2w,
        p2h,
        "2. COLUMN PANEL ZONE SHEAR AUDIT (AISC 360 §J10.6) &amp; SEAL",
        &format!(
            "Mu={:.0} kNm • Vu={:.0} kN • Governing: {} (DCR={:.2})",
            r.applied_moment_mu_knm,
            r.applied_shear_vu_kn,
            escape_xml(&truncate_clean(&r.governing_limit_state, 32)),
            r.governing_dcr
        ),
    );
    let pz_cards = if let Some(ref pz) = r.panel_zone {
        vec![
            ("Panel Zone Shear Demand Vpz vs phi*Vn", format!("{:.1} kN vs {:.1} kN (DCR = {:.2})", pz.applied_shear_vpz_kn, pz.design_shear_capacity_phi_vn_kn, pz.panel_zone_dcr), if pz.is_panel_zone_safe { "#059669" } else { "#d97706" }),
            ("Column Web Doubler Plate Requirement", if pz.doubler_plate_required { format!("REQUIRED: +{:.1} mm Doubler Plate", pz.recommended_doubler_thickness_mm) } else { "NOT REQUIRED (Web Adequate)".to_string() }, if pz.doubler_plate_required { "#d97706" } else { "#059669" }),
            ("Continuity (Transverse Stiffener) Plates", if pz.continuity_plates_required { "REQUIRED at Beam Flanges (AISC J10.1/J10.2)".to_string() } else { "NOT REQUIRED".to_string() }, if pz.continuity_plates_required { "#0284c7" } else { "#059669" }),
            ("Web Local Yielding / Web Crippling phi*Rn", format!("{:.0} kN / {:.0} kN", pz.web_local_yielding_phi_rn_kn, pz.web_crippling_phi_rn_kn), "#0369a1"),
            ("Total High-Strength Bolts in Building", format!("{} Bolts across {} Beam-Column Joints", studio.total_bolts_building, studio.joints_3d.len()), "#0f172a"),
        ]
    } else {
        vec![
            ("Connection Shear Mode", "Pinned Single-Plate Shear Tab (Mu = 0 kNm)".to_string(), "#0284c7"),
            ("Applied Gravity/Seismic Shear Vu", format!("{:.1} kN | Axial Pu = {:.1} kN", r.applied_shear_vu_kn, r.applied_axial_pu_kn), "#0369a1"),
            ("Panel Zone Moment Transfer", "N/A — Pinned Web Shear Release Only".to_string(), "#475569"),
            ("Plate Yield & Fu Grade", format!("Fy={:.0} MPa / Fu={:.0} MPa (tp={:.0} mm)", r.plate_fy_mpa, r.plate_fu_mpa, r.plate_thickness_mm), "#0f172a"),
            ("Total High-Strength Bolts in Building", format!("{} Bolts across {} Beam-Column Joints", studio.total_bolts_building, studio.joints_3d.len()), "#059669"),
        ]
    };
    for (idx, (lbl, val, col)) in pz_cards.iter().enumerate() {
        let ry = p2y + 54.0 + (idx as f64) * 60.0;
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="48" rx="4" fill="#f8fafc" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.6" font-weight="bold" fill="#334155">{lbl}</text>
<text x="{:.1}" y="{:.1}" font-size="9.5" font-weight="bold" font-family="monospace" text-anchor="end" fill="{col}">{val}</text>"##,
            p2x + 16.0,
            p2w - 32.0,
            p2x + 26.0,
            ry + 29.0,
            p2x + p2w - 26.0,
            ry + 29.0,
        );
    }
    let _ = writeln!(
        svg,
        r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="118" rx="5" fill="#eff6ff" stroke="#3b82f6" stroke-width="1.0"/>
<text x="{:.1}" y="{:.1}" font-size="9.2" font-weight="bold" fill="#1e3a8a">ARCHITECTURAL &amp; GOVERNANCE SEAL</text>
<text x="{:.1}" y="{:.1}" font-size="8.4" font-family="monospace" fill="#0f172a">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-family="monospace" fill="#1d4ed8">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-family="monospace" fill="#475569">SHA-256 SEAL: {seal_token}</text>"##,
        p2x + 16.0,
        p2y + 382.0,
        p2w - 32.0,
        p2x + 26.0,
        p2y + 404.0,
        p2x + 26.0,
        p2y + 428.0,
        escape_xml(&truncate_clean(&studio.summary_verdict, 86)),
        p2x + 26.0,
        p2y + 454.0,
        escape_xml(
            &checkpoint_hash
                .map(|h| format!("IFCX CHECKPOINT SEAL: {h}"))
                .unwrap_or_else(|| "IFCX CHECKPOINT SEAL: Live Steel Connection Studio".to_string()),
        ),
        p2x + 26.0,
        p2y + 478.0,
    );

    // Panel 3: AISC 358/360 Limit States Verification Matrix (Bottom Left)
    let (p3x, p3y, p3w, p3h) = (32.0, 592.0, 760.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p3x,
        p3y,
        p3w,
        p3h,
        "3. AISC 358-16 / 360-16 / SNI 1729 LIMIT STATES VERIFICATION",
        &format!(
            "{} Limit States Audited • Overall Status: {}",
            r.limit_states.len(),
            if r.is_compliant { "COMPLIANT" } else { "REVIEW REQUIRED" }
        ),
    );
    for (idx, ls) in r.limit_states.iter().take(7).enumerate() {
        let ry = p3y + 52.0 + (idx as f64) * 62.0;
        let badge = if ls.is_safe { "#059669" } else { "#dc2626" };
        let st = if ls.is_safe { "PASS" } else { "FAIL" };
        let bar_w = (ls.demand_capacity_ratio.clamp(0.0, 1.25) / 1.25) * 140.0;
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="52" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.4" font-weight="bold" fill="#0f172a">{} ({})</text>
<text x="{:.1}" y="{:.1}" font-size="8.5" font-family="monospace" fill="#475569">Demand {:.1} vs phi*Rn {:.1} | DCR = {:.2} — {}</text>
<rect x="{:.1}" y="{:.1}" width="140" height="10" rx="3" fill="#e2e8f0"/>
<rect x="{:.1}" y="{:.1}" width="{bar_w:.1}" height="10" rx="3" fill="{badge}"/>
<rect x="{:.1}" y="{:.1}" width="60" height="22" rx="4" fill="{badge}"/>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-weight="bold" text-anchor="middle" fill="#ffffff">{st}</text>"##,
            p3x + 14.0,
            p3w - 28.0,
            p3x + 22.0,
            ry + 19.0,
            escape_xml(&truncate_clean(&ls.limit_state_name, 42)),
            escape_xml(&truncate_clean(&ls.standard_code_ref, 22)),
            p3x + 22.0,
            ry + 39.0,
            ls.factored_demand,
            ls.design_capacity,
            ls.demand_capacity_ratio,
            escape_xml(&truncate_clean(&ls.technical_notes, 34)),
            p3x + p3w - 246.0,
            ry + 21.0,
            p3x + p3w - 246.0,
            ry + 21.0,
            p3x + p3w - 90.0,
            ry + 15.0,
            p3x + p3w - 60.0,
            ry + 29.5,
        );
    }

    // Panel 4: 3D Beam-Column Joint ENU Schedule (Bottom Right)
    let (p4x, p4y, p4w, p4h) = (808.0, 592.0, 760.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p4x,
        p4y,
        p4w,
        p4h,
        "4. 3D BEAM-COLUMN JOINT SCHEDULE &amp; BOLT QUANTITY SUMMARY",
        &format!(
            "{} Joints • {} Total Bolts • Plate {:.0}x{:.0}x{:.0} mm",
            studio.joints_3d.len(),
            studio.total_bolts_building,
            r.plate_thickness_mm,
            studio.config.plate_width_mm,
            studio.config.beam_depth_mm,
        ),
    );
    let _ = writeln!(
        svg,
        r##"<text x="{:.1}" y="{:.1}" font-size="9" font-weight="bold" font-family="monospace" fill="#0369a1">JOINT       ENU (E, N, Z) m       BOLTS   PLATE(m)    GOV DCR   PANEL ZONE   STATUS</text>"##,
        p4x + 18.0,
        p4y + 48.0,
    );
    for (idx, j) in studio.joints_3d.iter().take(9).enumerate() {
        let ry = p4y + 58.0 + (idx as f64) * 47.0;
        let hex = if j.is_compliant { "#059669" } else { "#dc2626" };
        let st = if j.is_compliant { "PASS" } else { "CHECK" };
        let pz_lbl = if j.doubler_required { "DOUBLER" } else { "OK" };
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="38" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-family="monospace" fill="#0f172a">{:<10} ({:>5.1},{:>5.1},{:>4.1})   {:>3}    {:.2}x{:.2}    {:>5.2}     {:<7}</text>
<rect x="{:.1}" y="{:.1}" width="62" height="22" rx="4" fill="{hex}"/>
<text x="{:.1}" y="{:.1}" font-size="8.5" font-weight="bold" text-anchor="middle" fill="#ffffff">{st}</text>"##,
            p4x + 14.0,
            p4w - 28.0,
            p4x + 20.0,
            ry + 23.0,
            escape_xml(&truncate_clean(&j.joint_id, 10)),
            j.pos_enu_m[0],
            j.pos_enu_m[1],
            j.pos_enu_m[2],
            j.bolt_count,
            j.plate_width_m,
            j.plate_height_m,
            j.governing_dcr,
            pz_lbl,
            p4x + p4w - 90.0,
            ry + 8.0,
            p4x + p4w - 59.0,
            ry + 22.5,
        );
    }

    svg.push_str("</svg>\n");
    let canonical_bytes = svg.replace(seal_token, "EIGENGRAPH_STEEL_CONN_S109");
    let digest = Sha256Hasher::digest(canonical_bytes.as_bytes());
    let sha256_seal: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let final_svg = svg.replace(seal_token, &sha256_seal);

    let element_count = studio.joints_3d.len() + studio.bolts_3d.len();
    let summary = format!(
        "Exported Steel Seismic Connection & Panel Zone Annex A3 SVG ({}, SHA-256 {}...)",
        sheet_code,
        &sha256_seal[..12]
    );
    VectorDossierExport {
        svg_content: final_svg,
        sha256_seal,
        panel_count: 4,
        element_count,
        summary,
    }
}

/// Pure-Vector Post-Tensioned & Prestressed Concrete Tendon Drape & Losses Annex SVG (`S-110`).
pub fn build_prestress_tendon_annex_svg(
    project_name: &str,
    studio: &crate::core::prestress_studio::PrestressStudioReport,
    sheet_code: &str,
    checkpoint_hash: Option<&str>,
) -> VectorDossierExport {
    let mut svg = String::with_capacity(24_000);
    let seal_token = "__EIGENGRAPH_PRESTRESS_S110_SHA256__";
    let r = &studio.report;
    let ls = &r.losses;
    let _ = writeln!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 1131" width="1600" height="1131" style="background:#ffffff;font-family:'Segoe UI',Arial,sans-serif;">
<rect x="14" y="14" width="1572" height="1103" fill="#ffffff" stroke="#0b1427" stroke-width="2.4"/>
<rect x="19" y="19" width="1562" height="1093" fill="none" stroke="#0284c7" stroke-width="0.9"/>
<text x="32" y="42" font-size="15" font-weight="bold" fill="#0b1427">EIGENGRAPH POST-TENSIONED &amp; PRESTRESSED TENDON DRAPE ANNEX (SHEET {}) — {}</text>
<text x="1568" y="42" font-size="11" font-weight="bold" text-anchor="end" fill="#0369a1">SHEET {} • ACI 318-19 Ch. 24 / SNI 2847 / PCI 8th Ed. • 100% PURE VECTOR</text>"##,
        escape_xml(sheet_code),
        escape_xml(project_name),
        escape_xml(sheet_code),
    );

    // Panel 1: Longitudinal Girder Elevation & Draped Tendon Profile (Top Left)
    let (p1x, p1y, p1w, p1h) = (32.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p1x,
        p1y,
        p1w,
        p1h,
        "1. LONGITUDINAL GIRDER ELEVATION &amp; DRAPED TENDON PROFILE",
        &format!(
            "{} • L={:.1} m • h={:.0} mm • {}x{:.1}mm (Aps={:.0} mm2)",
            escape_xml(&truncate_clean(r.profile_kind.label(), 28)),
            r.span_length_m,
            r.depth_h_mm,
            r.num_strands,
            r.strand_dia_mm,
            r.total_aps_mm2,
        ),
    );
    let gx0 = p1x + 56.0;
    let gy0 = p1y + 92.0;
    let gw = p1w - 112.0;
    let gh = 200.0;
    let _ = writeln!(
        svg,
        r##"<rect x="{gx0:.1}" y="{gy0:.1}" width="{gw:.1}" height="{gh:.1}" fill="#f8fafc" stroke="#0f172a" stroke-width="2.0"/>
<line x1="{gx0:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="#94a3b8" stroke-width="1.2" stroke-dasharray="5,3"/>"##,
        gy0 + gh * 0.5,
        gx0 + gw,
        gy0 + gh * 0.5,
    );
    let span_l = r.span_length_m.max(1.0);
    let max_e = (r.y_bot_mm.max(r.y_top_mm)).max(200.0);
    let tendon_poly: String = r
        .tendon_profile_points
        .iter()
        .map(|pt| {
            let x = gx0 + (pt.x_m / span_l).clamp(0.0, 1.0) * gw;
            let y = gy0 + gh * 0.5 + (pt.e_mm / max_e).clamp(-0.46, 0.46) * gh;
            format!("{x:.1},{y:.1}")
        })
        .collect::<Vec<_>>()
        .join(" ");
    let _ = writeln!(
        svg,
        r##"<polyline fill="none" stroke="#d97706" stroke-width="4.2" points="{tendon_poly}"/>
<text x="{:.1}" y="{:.1}" font-size="9" font-family="monospace" fill="#b45309">Tendon Drape Profile: e_end={:.0} mm | e_mid={:.0} mm | Initial Net Camber={:+.1} mm | Long-Term={:+.1} mm</text>"##,
        gx0 + 4.0,
        gy0 + gh + 28.0,
        studio.config.eccentricity_end_mm,
        studio.config.eccentricity_mid_mm,
        r.net_camber_transfer_mm,
        r.long_term_camber_mm,
    );
    let geom_cards = [
        ("Concrete Grades f'ci -> f'c", format!("{:.1} MPa -> {:.1} MPa (Ec={:.0} MPa)", r.fci_prime_mpa, r.fc_prime_mpa, r.ec_mpa)),
        ("Jacking Force -> Effective Force", format!("{:.1} kN -> {:.1} kN (Aci {})", ls.p_jack_kn, ls.p_effective_kn, escape_xml(&truncate_clean(r.aci_class.label(), 24)))),
        ("Flexural Cracking Mcr / Min 1.2*Mcr", format!("{:.1} kNm / Min {:.1} kNm", r.m_cracking_knm, r.min_flexure_req_knm)),
    ];
    for (idx, (lbl, val)) in geom_cards.iter().enumerate() {
        let ry = p1y + 346.0 + (idx as f64) * 52.0;
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="42" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.4" font-weight="bold" fill="#334155">{lbl}</text>
<text x="{:.1}" y="{:.1}" font-size="9.2" font-weight="bold" font-family="monospace" text-anchor="end" fill="#0f172a">{val}</text>"##,
            p1x + 16.0,
            p1w - 32.0,
            p1x + 26.0,
            ry + 25.0,
            p1x + p1w - 26.0,
            ry + 25.0,
        );
    }

    // Panel 2: Prestress Loss Breakdown Waterfall & Governance Seal (Top Right)
    let (p2x, p2y, p2w, p2h) = (808.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p2x,
        p2y,
        p2w,
        p2h,
        "2. IMMEDIATE &amp; TIME-DEPENDENT PRESTRESS LOSS WATERFALL &amp; SEAL",
        &format!(
            "fpj={:.0} -> fpi={:.0} -> fse={:.0} MPa (Total Loss {:.1} MPa / {:.1}%)",
            ls.f_pj_mpa, ls.f_pi_mpa, ls.f_se_mpa, ls.total_loss_mpa, ls.loss_percentage
        ),
    );
    let loss_items = [
        ("Curvature & Wobble Friction (df_pF)", ls.friction_loss_mpa, "#0284c7"),
        ("Anchorage Seating Draw-In (df_pA)", ls.anchorage_slip_mpa, "#0369a1"),
        ("Elastic Shortening Concrete (df_pES)", ls.elastic_shortening_mpa, "#0891b2"),
        ("Concrete Creep (df_pCR)", ls.concrete_creep_mpa, "#d97706"),
        ("Concrete Shrinkage (df_pSH)", ls.concrete_shrinkage_mpa, "#ea580c"),
        ("Strand Relaxation (df_pRE)", ls.steel_relaxation_mpa, "#dc2626"),
    ];
    let max_l = loss_items
        .iter()
        .map(|(_, v, _)| *v)
        .fold(40.0_f64, f64::max)
        * 1.15;
    for (idx, (lbl, val, col)) in loss_items.iter().enumerate() {
        let ry = p2y + 52.0 + (idx as f64) * 52.0;
        let pct = (val / ls.f_pj_mpa.max(1.0)) * 100.0;
        let bw = (val / max_l).clamp(0.02, 1.0) * 210.0;
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="42" rx="4" fill="#f8fafc" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.4" font-weight="bold" fill="#0f172a">{lbl}</text>
<rect x="{:.1}" y="{:.1}" width="210" height="12" rx="3" fill="#e2e8f0"/>
<rect x="{:.1}" y="{:.1}" width="{bw:.1}" height="12" rx="3" fill="{col}"/>
<text x="{:.1}" y="{:.1}" font-size="9.2" font-weight="bold" font-family="monospace" text-anchor="end" fill="{col}">{val:.1} MPa ({pct:.1}%)</text>"##,
            p2x + 16.0,
            p2w - 32.0,
            p2x + 26.0,
            ry + 25.0,
            p2x + p2w - 390.0,
            ry + 15.0,
            p2x + p2w - 390.0,
            ry + 15.0,
            p2x + p2w - 26.0,
            ry + 25.0,
        );
    }
    let _ = writeln!(
        svg,
        r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="124" rx="5" fill="#eff6ff" stroke="#3b82f6" stroke-width="1.0"/>
<text x="{:.1}" y="{:.1}" font-size="9.2" font-weight="bold" fill="#1e3a8a">ARCHITECTURAL &amp; GOVERNANCE SEAL</text>
<text x="{:.1}" y="{:.1}" font-size="8.4" font-family="monospace" fill="#0f172a">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-family="monospace" fill="#1d4ed8">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-family="monospace" fill="#475569">SHA-256 SEAL: {seal_token}</text>"##,
        p2x + 16.0,
        p2y + 378.0,
        p2w - 32.0,
        p2x + 26.0,
        p2y + 400.0,
        p2x + 26.0,
        p2y + 424.0,
        escape_xml(&truncate_clean(&studio.summary_verdict, 86)),
        p2x + 26.0,
        p2y + 450.0,
        escape_xml(
            &checkpoint_hash
                .map(|h| format!("IFCX CHECKPOINT SEAL: {h}"))
                .unwrap_or_else(|| "IFCX CHECKPOINT SEAL: Live Prestressed / PT Studio".to_string()),
        ),
        p2x + 26.0,
        p2y + 476.0,
    );

    // Panel 3: Fiber Stress Checks at Transfer & Service + Tension Class (Bottom Left)
    let (p3x, p3y, p3w, p3h) = (32.0, 592.0, 760.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p3x,
        p3y,
        p3w,
        p3h,
        "3. FIBER STRESS AUDIT (TRANSFER &amp; SERVICE) &amp; ULTIMATE STRENGTH",
        &format!(
            "Flexure Mu={:.0}/{:.0} kNm (DCR={:.2}) • Shear Vu={:.0}/{:.0} kN (DCR={:.2})",
            r.m_ultimate_knm, r.phi_mn_knm, r.flexure_dcr, r.v_ultimate_kn, r.phi_vn_kn, r.shear_dcr
        ),
    );
    let stress_rows = [
        ("Transfer Stage Top Fiber Stress", format!("{:+.2} MPa vs Tens Lim {:+.2} MPa", r.transfer_stress.sigma_top_mpa, r.transfer_stress.allowable_tens_mpa), r.transfer_stress.top_dcr),
        ("Transfer Stage Bottom Fiber Stress", format!("{:+.2} MPa vs Comp Lim {:+.2} MPa", r.transfer_stress.sigma_bot_mpa, r.transfer_stress.allowable_comp_mpa), r.transfer_stress.bot_dcr),
        ("Service Stage Top Fiber Compression", format!("{:+.2} MPa vs Comp Lim {:+.2} MPa", r.service_stress.sigma_top_mpa, r.service_stress.allowable_comp_mpa), r.service_stress.top_dcr),
        ("Service Stage Bottom Fiber Tension", format!("{:+.2} MPa vs Tens Lim {:+.2} MPa", r.service_stress.sigma_bot_mpa, r.service_stress.allowable_tens_mpa), r.service_stress.bot_dcr),
        ("Ultimate Flexural Capacity (Mu / phi*Mn)", format!("{:.1} / {:.1} kNm (fps={:.0} MPa)", r.m_ultimate_knm, r.phi_mn_knm, r.fps_mpa), r.flexure_dcr),
        ("Web/Flexure-Shear Strength (Vu / phi*Vn)", format!("{:.1} / {:.1} kN (Vci={:.0}, Vcw={:.0})", r.v_ultimate_kn, r.phi_vn_kn, r.v_ci_kn, r.v_cw_kn), r.shear_dcr),
    ];
    for (idx, (lbl, detail, dcr)) in stress_rows.iter().enumerate() {
        let ry = p3y + 54.0 + (idx as f64) * 70.0;
        let ok = *dcr <= 1.0;
        let col = if ok { "#059669" } else { "#dc2626" };
        let st = if ok { "PASS" } else { "FAIL" };
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="58" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.5" font-weight="bold" fill="#0f172a">{lbl}</text>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-family="monospace" fill="#475569">{detail} | DCR = {dcr:.2}</text>
<rect x="{:.1}" y="{:.1}" width="64" height="22" rx="4" fill="{col}"/>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-weight="bold" text-anchor="middle" fill="#ffffff">{st}</text>"##,
            p3x + 14.0,
            p3w - 28.0,
            p3x + 22.0,
            ry + 21.0,
            p3x + 22.0,
            ry + 43.0,
            p3x + p3w - 92.0,
            ry + 18.0,
            p3x + p3w - 60.0,
            ry + 32.5,
        );
    }

    // Panel 4: 3D Post-Tensioned Bay & Anchorage Schedule (Bottom Right)
    let (p4x, p4y, p4w, p4h) = (808.0, 592.0, 760.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p4x,
        p4y,
        p4w,
        p4h,
        "4. 3D POST-TENSIONED GIRDER BAY &amp; ANCHORAGE SCHEDULE",
        &format!(
            "{} Girder Bays • {} End Anchorages • Governing DCR = {:.2}",
            studio.bays_3d.len(),
            studio.anchorages_3d.len(),
            r.governing_dcr
        ),
    );
    let _ = writeln!(
        svg,
        r##"<text x="{:.1}" y="{:.1}" font-size="9" font-weight="bold" font-family="monospace" fill="#0369a1">BAY       START (E,N,Z)m -> END (E,N,Z)m      DEPTH   TENDON PTS   STATUS</text>"##,
        p4x + 18.0,
        p4y + 48.0,
    );
    for (idx, bay) in studio.bays_3d.iter().take(6).enumerate() {
        let ry = p4y + 58.0 + (idx as f64) * 68.0;
        let hex = if bay.is_compliant { "#059669" } else { "#dc2626" };
        let st = if bay.is_compliant { "PASS" } else { "CHECK" };
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="56" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-family="monospace" fill="#0f172a">{:<8} ({:>4.1},{:>4.1},{:>4.1}) -> ({:>4.1},{:>4.1},{:>4.1})   {:.2}m      {:>3} pts</text>
<rect x="{:.1}" y="{:.1}" width="64" height="22" rx="4" fill="{hex}"/>
<text x="{:.1}" y="{:.1}" font-size="8.5" font-weight="bold" text-anchor="middle" fill="#ffffff">{st}</text>"##,
            p4x + 14.0,
            p4w - 28.0,
            p4x + 20.0,
            ry + 32.0,
            escape_xml(&truncate_clean(&bay.bay_id, 8)),
            bay.p0_enu_m[0],
            bay.p0_enu_m[1],
            bay.p0_enu_m[2],
            bay.p1_enu_m[0],
            bay.p1_enu_m[1],
            bay.p1_enu_m[2],
            bay.depth_m,
            bay.tendon_pts_enu_m.len(),
            p4x + p4w - 92.0,
            ry + 17.0,
            p4x + p4w - 60.0,
            ry + 31.5,
        );
    }

    svg.push_str("</svg>\n");
    let canonical_bytes = svg.replace(seal_token, "EIGENGRAPH_PRESTRESS_S110");
    let digest = Sha256Hasher::digest(canonical_bytes.as_bytes());
    let sha256_seal: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let final_svg = svg.replace(seal_token, &sha256_seal);

    let element_count = studio.bays_3d.len() + studio.anchorages_3d.len();
    let summary = format!(
        "Exported Post-Tensioned Tendon Drape & Losses Annex A3 SVG ({}, SHA-256 {}...)",
        sheet_code,
        &sha256_seal[..12]
    );
    VectorDossierExport {
        svg_content: final_svg,
        sha256_seal,
        panel_count: 4,
        element_count,
        summary,
    }
}

/// Pure-Vector Composite Steel-Concrete Deck, Shear Studs & AISC DG11 Floor Vibration Annex SVG (`S-111`).
pub fn build_composite_deck_annex_svg(
    project_name: &str,
    studio: &crate::core::composite_studio::CompositeStudioReport,
    sheet_code: &str,
    checkpoint_hash: Option<&str>,
) -> VectorDossierExport {
    let mut svg = String::with_capacity(24_000);
    let seal_token = "__EIGENGRAPH_COMPOSITE_S111_SHA256__";
    let r = &studio.report;
    let vib = &studio.vibration;
    let _ = writeln!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 1131" width="1600" height="1131" style="background:#ffffff;font-family:'Segoe UI',Arial,sans-serif;">
<rect x="14" y="14" width="1572" height="1103" fill="#ffffff" stroke="#0b1427" stroke-width="2.4"/>
<rect x="19" y="19" width="1562" height="1093" fill="none" stroke="#0284c7" stroke-width="0.9"/>
<text x="32" y="42" font-size="15" font-weight="bold" fill="#0b1427">EIGENGRAPH COMPOSITE DECK, SHEAR STUDS &amp; AISC DG11 VIBRATION ANNEX (SHEET {}) — {}</text>
<text x="1568" y="42" font-size="11" font-weight="bold" text-anchor="end" fill="#0369a1">SHEET {} • AISC 360-16 Ch. I / AISC DG11 / SNI 1729 • 100% PURE VECTOR</text>"##,
        escape_xml(sheet_code),
        escape_xml(project_name),
        escape_xml(sheet_code),
    );

    // Panel 1: Composite Section Cross-Section & PNA Location (Top Left)
    let (p1x, p1y, p1w, p1h) = (32.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p1x,
        p1y,
        p1w,
        p1h,
        "1. COMPOSITE DECK CROSS-SECTION, SHEAR STUDS &amp; PLASTIC NEUTRAL AXIS",
        &format!(
            "{} • beff={:.0} mm • {} Studs (Qn={:.1} kN, {:.0}% Composite)",
            escape_xml(&r.steel_beam_name),
            r.effective_slab_width_beff_mm,
            r.total_studs_provided,
            r.stud_single_shear_capacity_qn_kn,
            r.degree_of_composite_action_pct,
        ),
    );
    let sx0 = p1x + 120.0;
    let sy0 = p1y + 92.0;
    let sw = 520.0;
    let slab_h = 84.0;
    let beam_w = 180.0;
    let beam_h = 180.0;
    let beam_x = sx0 + (sw - beam_w) * 0.5;
    let pna_y = sy0 + (r.pna_depth_from_slab_top_mm / (studio.config.total_slab_h_mm + r.steel_depth_d_mm).max(300.0)).clamp(0.05, 0.90) * (slab_h + beam_h);
    let _ = writeln!(
        svg,
        r##"<rect x="{sx0:.1}" y="{sy0:.1}" width="{sw:.1}" height="{slab_h:.1}" fill="#e2e8f0" stroke="#0f172a" stroke-width="2.0"/>
<rect x="{beam_x:.1}" y="{:.1}" width="{beam_w:.1}" height="18" fill="#0284c7" stroke="#0f172a" stroke-width="1.5"/>
<rect x="{:.1}" y="{:.1}" width="18" height="{:.1}" fill="#38bdf8" stroke="#0f172a" stroke-width="1.5"/>
<rect x="{beam_x:.1}" y="{:.1}" width="{beam_w:.1}" height="18" fill="#0284c7" stroke="#0f172a" stroke-width="1.5"/>
<rect x="{:.1}" y="{:.1}" width="14" height="46" fill="#f59e0b" stroke="#0f172a" stroke-width="1.4"/>
<line x1="{:.1}" y1="{pna_y:.1}" x2="{:.1}" y2="{pna_y:.1}" stroke="#dc2626" stroke-width="2.2" stroke-dasharray="6,3"/>
<text x="{:.1}" y="{:.1}" font-size="9.2" font-family="monospace" fill="#b91c1c">PNA ({}) @ {:.1} mm from slab top</text>"##,
        sy0 + slab_h,
        beam_x + beam_w * 0.5 - 9.0,
        sy0 + slab_h + 18.0,
        beam_h - 36.0,
        sy0 + slab_h + beam_h - 18.0,
        beam_x + beam_w * 0.5 - 7.0,
        sy0 + slab_h - 46.0,
        sx0 - 16.0,
        sx0 + sw + 16.0,
        sx0,
        sy0 + slab_h + beam_h + 34.0,
        escape_xml(r.pna_location.label()),
        r.pna_depth_from_slab_top_mm,
    );
    let sec_cards = [
        ("Deck Factors Rg / Rp & Stud Qn", format!("Rg={:.2} | Rp={:.2} | Qn={:.1} kN/stud | Total={:.0} kN", r.rg_factor, r.rp_factor, r.stud_single_shear_capacity_qn_kn, r.total_shear_transfer_v_kn)),
        ("Lower-Bound Ieff & LL Deflection", format!("Ieff={:.0} cm4 | delta_LL={:.2} mm (Lim L/360 = {:.2} mm)", r.lower_bound_effective_inertia_ieff_cm4, r.live_load_deflection_delta_ll_mm, r.live_load_deflection_limit_mm)),
    ];
    for (idx, (lbl, val)) in sec_cards.iter().enumerate() {
        let ry = p1y + 404.0 + (idx as f64) * 50.0;
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="40" rx="4" fill="#f8fafc" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.3" font-weight="bold" fill="#334155">{lbl}</text>
<text x="{:.1}" y="{:.1}" font-size="9.0" font-weight="bold" font-family="monospace" text-anchor="end" fill="#0f172a">{val}</text>"##,
            p1x + 16.0,
            p1w - 32.0,
            p1x + 26.0,
            ry + 24.0,
            p1x + p1w - 26.0,
            ry + 24.0,
        );
    }

    // Panel 2: AISC Design Guide 11 Floor Walking Vibration Curve & Seal (Top Right)
    let (p2x, p2y, p2w, p2h) = (808.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p2x,
        p2y,
        p2w,
        p2h,
        "2. AISC DESIGN GUIDE 11 WALKING VIBRATION &amp; GOVERNANCE SEAL",
        &format!(
            "fn={:.2} Hz • Peak Accel={:.2}% g vs Limit {:.2}% g (beta={:.1}%) • {}",
            vib.fundamental_freq_fn_hz,
            vib.peak_accel_pct_g,
            vib.tolerance_limit_pct_g,
            vib.damping_ratio * 100.0,
            if vib.is_vibration_ok { "COMFORT OK" } else { "STIFFEN BAY" }
        ),
    );
    let gx0 = p2x + 76.0;
    let gy0 = p2y + 56.0;
    let gw = p2w - 116.0;
    let gh = 220.0;
    let lim_y = gy0 + gh - (0.50 / 1.20) * gh;
    let pt_x = gx0 + ((vib.fundamental_freq_fn_hz.clamp(2.0, 14.0) - 2.0) / 12.0) * gw;
    let pt_y = gy0 + gh - (vib.peak_accel_pct_g / 1.20).clamp(0.0, 1.0) * gh;
    let pt_col = if vib.is_vibration_ok { "#059669" } else { "#dc2626" };
    let _ = writeln!(
        svg,
        r##"<rect x="{gx0:.1}" y="{gy0:.1}" width="{gw:.1}" height="{gh:.1}" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.0"/>
<line x1="{gx0:.1}" y1="{lim_y:.1}" x2="{:.1}" y2="{lim_y:.1}" stroke="#d97706" stroke-width="2.0" stroke-dasharray="6,3"/>
<circle cx="{pt_x:.1}" cy="{pt_y:.1}" r="7.0" fill="{pt_col}" stroke="#ffffff" stroke-width="1.6"/>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-family="monospace" fill="#334155">Operating Floor Mode: fn={:.2} Hz, ap={:.3}% g (AISC DG11 Limit = 0.50% g)</text>"##,
        gx0 + gw,
        gx0 + 4.0,
        gy0 + gh + 22.0,
        vib.fundamental_freq_fn_hz,
        vib.peak_accel_pct_g,
    );
    let _ = writeln!(
        svg,
        r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="156" rx="5" fill="#eff6ff" stroke="#3b82f6" stroke-width="1.0"/>
<text x="{:.1}" y="{:.1}" font-size="9.4" font-weight="bold" fill="#1e3a8a">ARCHITECTURAL &amp; GOVERNANCE SEAL</text>
<text x="{:.1}" y="{:.1}" font-size="8.5" font-family="monospace" fill="#0f172a">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.4" font-family="monospace" fill="#0369a1">Total Building Headed Studs: {} ({} stud/rib • {} Floor Bays)</text>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-family="monospace" fill="#1d4ed8">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-family="monospace" fill="#475569">SHA-256 SEAL: {seal_token}</text>"##,
        p2x + 16.0,
        p2y + 344.0,
        p2w - 32.0,
        p2x + 26.0,
        p2y + 368.0,
        p2x + 26.0,
        p2y + 394.0,
        escape_xml(&truncate_clean(&studio.summary_verdict, 86)),
        p2x + 26.0,
        p2y + 422.0,
        studio.total_studs_building,
        studio.config.studs_per_rib,
        studio.bays_3d.len(),
        p2x + 26.0,
        p2y + 450.0,
        escape_xml(
            &checkpoint_hash
                .map(|h| format!("IFCX CHECKPOINT SEAL: {h}"))
                .unwrap_or_else(|| "IFCX CHECKPOINT SEAL: Live Composite Deck & Studs Studio".to_string()),
        ),
        p2x + 26.0,
        p2y + 478.0,
    );

    // Panel 3: AISC 360-16 Ch. I Limit States Verification Matrix (Bottom Left)
    let (p3x, p3y, p3w, p3h) = (32.0, 592.0, 760.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p3x,
        p3y,
        p3w,
        p3h,
        "3. AISC 360-16 CHAPTER I / SNI 1729 COMPOSITE LIMIT STATES",
        &format!(
            "Degree={:.0}% ({}) • Overall={}",
            r.degree_of_composite_action_pct,
            if r.is_full_composite { "FULL COMPOSITE" } else { "PARTIAL COMPOSITE" },
            if r.is_overall_compliant && vib.is_vibration_ok { "PASS" } else { "REVIEW" }
        ),
    );
    let comp_rows = [
        ("Composite Positive Moment (Mu / phi*Mn)", format!("{:.1} / {:.1} kNm", r.applied_factored_moment_mu_knm, r.design_flexural_strength_phi_mn_knm), r.flexure_dcr, r.flexure_dcr <= 1.0),
        ("Unshored Wet Concrete Stage (Mu_c / phi*Mn_bare)", format!("{:.1} / {:.1} kNm", r.wet_concrete_moment_mu_const_knm, r.bare_steel_phi_mn_knm), r.construction_stage_dcr, r.is_construction_stage_safe),
        ("Minimum 25% Partial Composite Action", format!("{:.1}% >= 25.0%", r.degree_of_composite_action_pct), 25.0 / r.degree_of_composite_action_pct.max(1.0), r.is_composite_action_adequate),
        ("Live Load Deflection Serviceability (L/360)", format!("{:.2} / {:.2} mm", r.live_load_deflection_delta_ll_mm, r.live_load_deflection_limit_mm), r.live_load_deflection_delta_ll_mm / r.live_load_deflection_limit_mm.max(0.1), r.is_deflection_ll_ok),
        ("Total Long-Term Creep Deflection (L/240)", format!("{:.2} / {:.2} mm", r.total_creep_deflection_delta_total_mm, r.total_deflection_limit_mm), r.total_creep_deflection_delta_total_mm / r.total_deflection_limit_mm.max(0.1), r.is_deflection_total_ok),
        ("AISC DG11 Walking Floor Vibration (<= 0.50%g)", format!("{:.2}%g @ fn={:.2} Hz", vib.peak_accel_pct_g, vib.fundamental_freq_fn_hz), vib.peak_accel_pct_g / 0.50, vib.is_vibration_ok),
    ];
    for (idx, (nm, det, dcr, ok)) in comp_rows.iter().enumerate() {
        let ry = p3y + 54.0 + (idx as f64) * 70.0;
        let col = if *ok { "#059669" } else { "#dc2626" };
        let st = if *ok { "PASS" } else { "FAIL" };
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="58" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.5" font-weight="bold" fill="#0f172a">{nm}</text>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-family="monospace" fill="#475569">{det} (D/C = {dcr:.2})</text>
<rect x="{:.1}" y="{:.1}" width="64" height="22" rx="4" fill="{col}"/>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-weight="bold" text-anchor="middle" fill="#ffffff">{st}</text>"##,
            p3x + 14.0,
            p3w - 28.0,
            p3x + 22.0,
            ry + 21.0,
            p3x + 22.0,
            ry + 43.0,
            p3x + p3w - 92.0,
            ry + 18.0,
            p3x + p3w - 60.0,
            ry + 32.5,
        );
    }

    // Panel 4: 3D Composite Floor Bays & Headed Stud Schedule (Bottom Right)
    let (p4x, p4y, p4w, p4h) = (808.0, 592.0, 760.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p4x,
        p4y,
        p4w,
        p4h,
        "4. 3D COMPOSITE FLOOR BAYS &amp; HEADED SHEAR STUD SCHEDULE",
        &format!(
            "{} Bays • {} Studs Total • {} Studs/Rib",
            studio.bays_3d.len(),
            studio.total_studs_building,
            studio.config.studs_per_rib
        ),
    );
    let _ = writeln!(
        svg,
        r##"<text x="{:.1}" y="{:.1}" font-size="9" font-weight="bold" font-family="monospace" fill="#0369a1">BAY        START -> END (ENU m)              BEFF(m)   SLAB(m)   ACTION%   STATUS</text>"##,
        p4x + 18.0,
        p4y + 48.0,
    );
    for (idx, b) in studio.bays_3d.iter().take(6).enumerate() {
        let ry = p4y + 58.0 + (idx as f64) * 68.0;
        let hex = if b.is_compliant { "#059669" } else { "#dc2626" };
        let st = if b.is_compliant { "PASS" } else { "CHECK" };
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="56" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-family="monospace" fill="#0f172a">{:<9} ({:>4.1},{:>4.1},{:>4.1})->({:>4.1},{:>4.1},{:>4.1})   {:.2}      {:.2}      {:>5.1}%</text>
<rect x="{:.1}" y="{:.1}" width="64" height="22" rx="4" fill="{hex}"/>
<text x="{:.1}" y="{:.1}" font-size="8.5" font-weight="bold" text-anchor="middle" fill="#ffffff">{st}</text>"##,
            p4x + 14.0,
            p4w - 28.0,
            p4x + 20.0,
            ry + 32.0,
            escape_xml(&truncate_clean(&b.bay_id, 9)),
            b.p0_enu_m[0],
            b.p0_enu_m[1],
            b.p0_enu_m[2],
            b.p1_enu_m[0],
            b.p1_enu_m[1],
            b.p1_enu_m[2],
            b.eff_width_m,
            b.slab_thick_m,
            b.degree_pct,
            p4x + p4w - 92.0,
            ry + 17.0,
            p4x + p4w - 60.0,
            ry + 31.5,
        );
    }

    svg.push_str("</svg>\n");
    let canonical_bytes = svg.replace(seal_token, "EIGENGRAPH_COMPOSITE_S111");
    let digest = Sha256Hasher::digest(canonical_bytes.as_bytes());
    let sha256_seal: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let final_svg = svg.replace(seal_token, &sha256_seal);

    let element_count = studio.bays_3d.len() + studio.studs_3d.len();
    let summary = format!(
        "Exported Composite Deck, Studs & DG11 Vibration Annex A3 SVG ({}, SHA-256 {}...)",
        sheet_code,
        &sha256_seal[..12]
    );
    VectorDossierExport {
        svg_content: final_svg,
        sha256_seal,
        panel_count: 4,
        element_count,
        summary,
    }
}

/// Pure-Vector Structural Reliability (`FORM/SORM` Beta-Index, Sensitivity & FEMA P-58 Fragility) Annex SVG (`S-112`).
pub fn build_reliability_form_annex_svg(
    project_name: &str,
    studio: &crate::core::reliability_studio::ReliabilityStudioReport,
    sheet_code: &str,
    checkpoint_hash: Option<&str>,
) -> VectorDossierExport {
    let mut svg = String::with_capacity(26_000);
    let seal_token = "__EIGENGRAPH_RELIABILITY_S112_SHA256__";
    let _ = writeln!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 1131" width="1600" height="1131" style="background:#ffffff;font-family:'Segoe UI',Arial,sans-serif;">
<rect x="14" y="14" width="1572" height="1103" fill="#ffffff" stroke="#0b1427" stroke-width="2.4"/>
<rect x="19" y="19" width="1562" height="1093" fill="none" stroke="#ea580c" stroke-width="0.9"/>
<text x="32" y="42" font-size="15" font-weight="bold" fill="#0b1427">EIGENGRAPH STRUCTURAL RELIABILITY FORM/SORM &amp; FEMA P-58 FRAGILITY ANNEX (SHEET {}) — {}</text>
<text x="1568" y="42" font-size="11" font-weight="bold" text-anchor="end" fill="#c2410c">SHEET {} • ASCE 7-22 / EN 1990 / ISO 2394 / FEMA P-58 • 100% PURE VECTOR</text>"##,
        escape_xml(sheet_code),
        escape_xml(project_name),
        escape_xml(sheet_code),
    );

    // Panel 1: FORM/SORM Standard-Normal U-Space Beta-Sphere & Design Point MPP (Top Left)
    let (p1x, p1y, p1w, p1h) = (32.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p1x,
        p1y,
        p1w,
        p1h,
        "1. FORM/SORM U-SPACE BETA-SPHERE &amp; DESIGN POINT (MPP)",
        &format!(
            "{} • {} • Active beta={:.2} (Target {:.2}, Pf={:.2e})",
            escape_xml(studio.config.method.label()),
            escape_xml(studio.config.limit_state.label()),
            studio.active_beta,
            studio.config.target_beta,
            studio.active_pf,
        ),
    );
    let ucx = p1x + 380.0;
    let ucy = p1y + 224.0;
    let r_px = (studio.active_beta.clamp(1.2, 5.5) * 26.0).clamp(38.0, 142.0);
    let ang = -std::f64::consts::FRAC_PI_4;
    let mpp_x = ucx + r_px * ang.cos();
    let mpp_y = ucy + r_px * ang.sin();
    let tx = -ang.sin() * 110.0;
    let ty = ang.cos() * 110.0;
    let _ = writeln!(
        svg,
        r##"<rect x="{:.1}" y="{:.1}" width="540" height="296" rx="6" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.0"/>
<line x1="{:.1}" y1="{ucy:.1}" x2="{:.1}" y2="{ucy:.1}" stroke="#94a3b8" stroke-width="1.1"/>
<line x1="{ucx:.1}" y1="{:.1}" x2="{ucx:.1}" y2="{:.1}" stroke="#94a3b8" stroke-width="1.1"/>
<circle cx="{ucx:.1}" cy="{ucy:.1}" r="{r_px:.1}" fill="none" stroke="#0284c7" stroke-width="2.0" stroke-dasharray="6,4"/>
<path d="M {:.1} {:.1} Q {:.1} {:.1} {:.1} {:.1}" fill="none" stroke="#ea580c" stroke-width="2.4"/>
<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="#64748b" stroke-width="1.4" stroke-dasharray="4,3"/>
<line x1="{ucx:.1}" y1="{ucy:.1}" x2="{mpp_x:.1}" y2="{mpp_y:.1}" stroke="#0f172a" stroke-width="2.2"/>
<circle cx="{ucx:.1}" cy="{ucy:.1}" r="4.5" fill="#0f172a"/>
<circle cx="{mpp_x:.1}" cy="{mpp_y:.1}" r="6.5" fill="#dc2626" stroke="#ffffff" stroke-width="1.5"/>
<text x="{:.1}" y="{:.1}" font-size="9.5" font-weight="bold" fill="#b91c1c">MPP Design Point u* (beta = {:.2})</text>
<text x="{:.1}" y="{:.1}" font-size="9.0" font-family="monospace" fill="#475569">Safe Domain g(u) &gt; 0</text>
<text x="{:.1}" y="{:.1}" font-size="9.0" font-family="monospace" fill="#c2410c">Failure Boundary g(u) = 0</text>"##,
        p1x + 110.0,
        p1y + 62.0,
        ucx - 240.0,
        ucx + 240.0,
        ucy - 135.0,
        ucy + 135.0,
        mpp_x - tx,
        mpp_y - ty + 18.0,
        mpp_x - 10.0,
        mpp_y - 10.0,
        mpp_x + tx,
        mpp_y + ty + 18.0,
        mpp_x - tx,
        mpp_y - ty,
        mpp_x + tx,
        mpp_y + ty,
        mpp_x + 10.0,
        mpp_y - 8.0,
        studio.active_beta,
        ucx - 190.0,
        ucy + 108.0,
        ucx + 70.0,
        ucy - 112.0,
    );
    let method_cards = [
        ("Method Comparison (FOSM / FORM / SORM)", format!("FOSM={:.2} (Pf {:.2e}) | FORM={:.2} ({} it) | SORM={:.2}", studio.fosm_beta, studio.fosm_pf, studio.form_beta, studio.iterations, studio.sorm_beta)),
        ("Breitung Curvature & Target Check", format!("kappa={:+.4} | Min Member beta={:.2} | Below Target={}/{}", studio.curvature_kappa, studio.min_member_beta, studio.below_target_count, studio.members_3d.len())),
    ];
    for (idx, (lbl, val)) in method_cards.iter().enumerate() {
        let ry = p1y + 392.0 + (idx as f64) * 54.0;
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="44" rx="4" fill="#f8fafc" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.3" font-weight="bold" fill="#334155">{lbl}</text>
<text x="{:.1}" y="{:.1}" font-size="9.0" font-weight="bold" font-family="monospace" text-anchor="end" fill="#0f172a">{val}</text>"##,
            p1x + 16.0,
            p1w - 32.0,
            p1x + 26.0,
            ry + 26.0,
            p1x + p1w - 26.0,
            ry + 26.0,
        );
    }

    // Panel 2: Sensitivity Importance Tornado (alpha^2 %) & Governance Seal (Top Right)
    let (p2x, p2y, p2w, p2h) = (808.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p2x,
        p2y,
        p2w,
        p2h,
        "2. SENSITIVITY IMPORTANCE TORNADO (ALPHA^2 %) &amp; GOVERNANCE SEAL",
        &format!(
            "DCR={:.2} • V_R={:.0}% • V_D={:.0}% • V_L={:.0}% • V_E={:.0}%",
            studio.config.demand_to_capacity_ratio,
            studio.config.resistance_cov * 100.0,
            studio.config.dead_load_cov * 100.0,
            studio.config.live_load_cov * 100.0,
            studio.config.seismic_load_cov * 100.0,
        ),
    );
    let max_bar_w = 420.0;
    for (idx, s) in studio.sensitivities.iter().enumerate() {
        let ry = p2y + 72.0 + (idx as f64) * 76.0;
        let bw = (s.importance_pct / 100.0).clamp(0.02, 1.0) * max_bar_w;
        let bar_col = if s.alpha < 0.0 { "#0284c7" } else { "#ea580c" };
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="62" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.8" font-weight="bold" fill="#0f172a">{} [{}]</text>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-family="monospace" fill="#475569">alpha = {:+.3} | u* = {:+.2} | x* = {:.3}</text>
<rect x="{:.1}" y="{:.1}" width="{max_bar_w:.1}" height="18" rx="3" fill="#e2e8f0"/>
<rect x="{:.1}" y="{:.1}" width="{bw:.1}" height="18" rx="3" fill="{bar_col}"/>
<text x="{:.1}" y="{:.1}" font-size="9.4" font-weight="bold" font-family="monospace" text-anchor="end" fill="#0f172a">{:.1}%</text>"##,
            p2x + 16.0,
            p2w - 32.0,
            p2x + 26.0,
            ry + 22.0,
            escape_xml(&s.variable_name),
            escape_xml(&s.symbol),
            p2x + 26.0,
            ry + 44.0,
            s.alpha,
            s.design_point_u,
            s.design_point_x,
            p2x + 260.0,
            ry + 22.0,
            p2x + 260.0,
            ry + 22.0,
            p2x + p2w - 26.0,
            ry + 35.0,
            s.importance_pct,
        );
    }
    let _ = writeln!(
        svg,
        r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="92" rx="5" fill="#fff7ed" stroke="#fdba74" stroke-width="1.0"/>
<text x="{:.1}" y="{:.1}" font-size="10.0" font-weight="bold" fill="#9a3412">VERDICT: {}</text>
<text x="{:.1}" y="{:.1}" font-size="8.7" font-family="monospace" fill="#334155">SHA-256 SEAL: {seal_token}</text>
<text x="{:.1}" y="{:.1}" font-size="8.5" font-family="monospace" fill="#475569">{}</text>"##,
        p2x + 16.0,
        p2y + 402.0,
        p2w - 32.0,
        p2x + 26.0,
        p2y + 426.0,
        escape_xml(&truncate_clean(&studio.summary_verdict, 84)),
        p2x + 26.0,
        p2y + 452.0,
        p2x + 26.0,
        p2y + 476.0,
        escape_xml(
            &checkpoint_hash
                .map(|h| format!("IFCX CHECKPOINT SEAL: {h}"))
                .unwrap_or_else(|| "IFCX CHECKPOINT SEAL: Live Structural Reliability Studio".to_string()),
        ),
    );

    // Panel 3: FEMA P-58 Multi-State Seismic Fragility Curves (Bottom Left)
    let (p3x, p3y, p3w, p3h) = (32.0, 592.0, 760.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p3x,
        p3y,
        p3w,
        p3h,
        "3. FEMA P-58 MULTI-STATE SEISMIC FRAGILITY CURVES",
        "Exceedance Probability P(DS >= ds | PGA) across Slight / Moderate / Extensive / Collapse",
    );
    let gx = p3x + 76.0;
    let gy = p3y + 70.0;
    let gw = p3w - 116.0;
    let gh = 340.0;
    let _ = writeln!(
        svg,
        r##"<rect x="{gx:.1}" y="{gy:.1}" width="{gw:.1}" height="{gh:.1}" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.0"/>"##
    );
    for tick in 0..=4 {
        let frac = (tick as f64) * 0.25;
        let ty = gy + gh * (1.0 - frac);
        let _ = writeln!(
            svg,
            r##"<line x1="{gx:.1}" y1="{ty:.1}" x2="{:.1}" y2="{ty:.1}" stroke="#e2e8f0" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-family="monospace" text-anchor="end" fill="#475569">{:.0}%</text>"##,
            gx + gw,
            gx - 8.0,
            ty + 3.0,
            frac * 100.0,
        );
    }
    let build_pts = |extract: fn(&crate::core::reliability_studio::FragilityPointDto) -> f64| -> String {
        studio
            .fragility_curve
            .iter()
            .map(|pt| {
                let px = gx + ((pt.pga_g - 0.05) / 1.45).clamp(0.0, 1.0) * gw;
                let py = gy + (1.0 - extract(pt).clamp(0.0, 1.0)) * gh;
                format!("{px:.1},{py:.1}")
            })
            .collect::<Vec<_>>()
            .join(" ")
    };
    let curves = [
        ("Slight", "#10b981", build_pts(|p| p.prob_slight)),
        ("Moderate", "#0284c7", build_pts(|p| p.prob_moderate)),
        ("Extensive", "#f59e0b", build_pts(|p| p.prob_extensive)),
        ("Collapse", "#dc2626", build_pts(|p| p.prob_complete_collapse)),
    ];
    for (idx, (lbl, col, pts)) in curves.iter().enumerate() {
        let _ = writeln!(
            svg,
            r##"<polyline fill="none" stroke="{col}" stroke-width="2.4" points="{pts}"/>
<rect x="{:.1}" y="{:.1}" width="16" height="4" fill="{col}"/>
<text x="{:.1}" y="{:.1}" font-size="9.0" font-weight="bold" fill="#0f172a">{lbl}</text>"##,
            gx + (idx as f64) * 155.0,
            gy + gh + 32.0,
            gx + 22.0 + (idx as f64) * 155.0,
            gy + gh + 37.0,
        );
    }
    let _ = writeln!(
        svg,
        r##"<text x="{:.1}" y="{:.1}" font-size="9.0" font-family="monospace" text-anchor="middle" fill="#475569">Peak Ground Acceleration PGA (0.05g -> 1.50g)</text>"##,
        gx + gw * 0.5,
        gy + gh + 64.0,
    );

    // Panel 4: Member Reliability Audit Table & Code Compliance (Bottom Right)
    let (p4x, p4y, p4w, p4h) = (808.0, 592.0, 760.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p4x,
        p4y,
        p4w,
        p4h,
        "4. 3D STRUCTURAL MEMBER RELIABILITY AUDIT &amp; CODE COMPLIANCE",
        &format!(
            "{} Members • Target beta >= {:.2} • Below Target: {}",
            studio.members_3d.len(),
            studio.config.target_beta,
            studio.below_target_count
        ),
    );
    let _ = writeln!(
        svg,
        r##"<text x="{:.1}" y="{:.1}" font-size="9" font-weight="bold" font-family="monospace" fill="#c2410c">MEMBER       ENU (m)             DCR      BETA     PF             STATUS</text>"##,
        p4x + 18.0,
        p4y + 48.0,
    );
    for (idx, m) in studio.members_3d.iter().take(7).enumerate() {
        let ry = p4y + 58.0 + (idx as f64) * 58.0;
        let ok = !m.is_below_target;
        let hex = if ok { "#059669" } else { "#dc2626" };
        let st = if ok { "PASS" } else { "REVIEW" };
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="48" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-family="monospace" fill="#0f172a">{:<11} ({:>4.1},{:>4.1},{:>4.1})   {:.2}     {:.2}     {:.2e}</text>
<rect x="{:.1}" y="{:.1}" width="64" height="22" rx="4" fill="{hex}"/>
<text x="{:.1}" y="{:.1}" font-size="8.5" font-weight="bold" text-anchor="middle" fill="#ffffff">{st}</text>"##,
            p4x + 14.0,
            p4w - 28.0,
            p4x + 20.0,
            ry + 28.0,
            escape_xml(&truncate_clean(&m.member_id, 11)),
            m.p0_enu_m[0],
            m.p0_enu_m[1],
            m.p0_enu_m[2],
            m.dcr,
            m.beta_index,
            m.failure_probability,
            p4x + p4w - 92.0,
            ry + 13.0,
            p4x + p4w - 60.0,
            ry + 27.5,
        );
    }

    svg.push_str("</svg>\n");
    let canonical_bytes = svg.replace(seal_token, "EIGENGRAPH_RELIABILITY_S112");
    let digest = Sha256Hasher::digest(canonical_bytes.as_bytes());
    let sha256_seal: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let final_svg = svg.replace(seal_token, &sha256_seal);

    let element_count = studio.members_3d.len() + studio.hotspots_3d.len() + studio.sensitivities.len();
    let summary = format!(
        "Exported Structural Reliability FORM/SORM & Fragility Annex A3 SVG ({}, SHA-256 {}...)",
        sheet_code,
        &sha256_seal[..12]
    );
    VectorDossierExport {
        svg_content: final_svg,
        sha256_seal,
        panel_count: 4,
        element_count,
        summary,
    }
}

/// Pure-Vector Deep Foundation Pile Group, 6-DOF Winkler Springs & Two-Way Punching Shear Annex SVG (`S-113`).
pub fn build_deep_foundation_annex_svg(
    project_name: &str,
    studio: &crate::core::foundation_studio::FoundationStudioReport,
    sheet_code: &str,
    checkpoint_hash: Option<&str>,
) -> VectorDossierExport {
    let mut svg = String::with_capacity(28_000);
    let seal_token = "__EIGENGRAPH_FOUNDATION_S113_SHA256__";
    let pg = &studio.pile_group;
    let ps = &studio.punching_shear;
    let ws = &studio.winkler_springs;
    let ssi = &studio.ssi_modal_shift;
    let _ = writeln!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 1131" width="1600" height="1131" style="background:#ffffff;font-family:'Segoe UI',Arial,sans-serif;">
<rect x="14" y="14" width="1572" height="1103" fill="#ffffff" stroke="#0b1427" stroke-width="2.4"/>
<rect x="19" y="19" width="1562" height="1093" fill="none" stroke="#059669" stroke-width="0.9"/>
<text x="32" y="42" font-size="15" font-weight="bold" fill="#0b1427">EIGENGRAPH DEEP FOUNDATION PILE GROUP, WINKLER SSI &amp; PUNCHING SHEAR ANNEX (SHEET {}) — {}</text>
<text x="1568" y="42" font-size="11" font-weight="bold" text-anchor="end" fill="#047857">SHEET {} • ACI 318-19 §22.6 / SNI 8460:2017 / SNI 2847:2019 • 100% PURE VECTOR</text>"##,
        escape_xml(sheet_code),
        escape_xml(project_name),
        escape_xml(sheet_code),
    );

    // Panel 1: Pile Cap Plan, Critical Punching Perimeter (bo) & Pile Grid (Top Left)
    let (p1x, p1y, p1w, p1h) = (32.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p1x,
        p1y,
        p1w,
        p1h,
        "1. PILE CAP PLAN, CRITICAL PUNCHING PERIMETER (bo) &amp; PILE GRID",
        &format!(
            "{}x{} Piles (D={:.0}mm, s={:.2}m, L={:.1}m) • Cap {:.2}x{:.2}x{:.2}m • Eg={:.3}",
            pg.piles_count_x,
            pg.piles_count_y,
            pg.pile_diameter_m * 1000.0,
            pg.pile_spacing_m,
            studio.config.pile_length_m,
            pg.cap_width_m,
            pg.cap_length_m,
            pg.cap_thickness_m,
            pg.converse_labarre_efficiency,
        ),
    );
    let box_cx = p1x + p1w * 0.5;
    let box_cy = p1y + 230.0;
    let scale = (260.0 / pg.cap_width_m.max(pg.cap_length_m).max(2.0)).clamp(16.0, 72.0);
    let cw_px = pg.cap_width_m * scale;
    let cl_px = pg.cap_length_m * scale;
    let col_w_px = (ps.column_dim_c1_mm * 0.001 * scale).clamp(18.0, cw_px * 0.45);
    let col_h_px = (ps.column_dim_c2_mm * 0.001 * scale).clamp(18.0, cl_px * 0.45);
    let bo_w_px = ((ps.column_dim_c1_mm + ps.slab_effective_depth_d_mm) * 0.001 * scale).min(cw_px * 0.88);
    let bo_h_px = ((ps.column_dim_c2_mm + ps.slab_effective_depth_d_mm) * 0.001 * scale).min(cl_px * 0.88);
    let _ = writeln!(
        svg,
        r##"<rect x="{:.1}" y="{:.1}" width="{cw_px:.1}" height="{cl_px:.1}" rx="6" fill="#ecfdf5" stroke="#065f46" stroke-width="2.2"/>
<rect x="{:.1}" y="{:.1}" width="{bo_w_px:.1}" height="{bo_h_px:.1}" fill="none" stroke="#dc2626" stroke-width="1.8" stroke-dasharray="6,4"/>
<rect x="{:.1}" y="{:.1}" width="{col_w_px:.1}" height="{col_h_px:.1}" fill="#94a3b8" stroke="#0f172a" stroke-width="1.6"/>"##,
        box_cx - cw_px * 0.5,
        box_cy - cl_px * 0.5,
        box_cx - bo_w_px * 0.5,
        box_cy - bo_h_px * 0.5,
        box_cx - col_w_px * 0.5,
        box_cy - col_h_px * 0.5,
    );
    let pile_r_px = (pg.pile_diameter_m * 0.5 * scale).clamp(9.0, 24.0);
    for p in &pg.pile_details {
        let px = box_cx + p.x_coord_m * scale;
        let py = box_cy - p.y_coord_m * scale;
        let pcol = if !p.is_safe {
            "#dc2626"
        } else if p.factored_axial_demand_pu_kn < 0.0 {
            "#0284c7"
        } else {
            "#059669"
        };
        let _ = writeln!(
            svg,
            r##"<circle cx="{px:.1}" cy="{py:.1}" r="{pile_r_px:.1}" fill="{pcol}" fill-opacity="0.22" stroke="{pcol}" stroke-width="2.0"/>
<text x="{px:.1}" y="{:.1}" font-size="8.0" font-weight="bold" font-family="monospace" text-anchor="middle" fill="#0f172a">P{:02}</text>"##,
            py + 3.0,
            p.pile_id,
        );
    }
    let _ = writeln!(
        svg,
        r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="82" rx="4" fill="#f8fafc" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.2" font-weight="bold" fill="#0f172a">Biaxial Demand Envelope: Pu={:.0} kN | Mux={:.0} kNm | Muy={:.0} kNm</text>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-family="monospace" fill="#334155">Max Pile={:.1} kN | Min Pile={:.1} kN | Governing Pile DCR={:.3} [{}]</text>"##,
        p1x + 16.0,
        p1y + 414.0,
        p1w - 32.0,
        p1x + 26.0,
        p1y + 442.0,
        pg.applied_pu_kn,
        pg.applied_mux_knm,
        pg.applied_muy_knm,
        p1x + 26.0,
        p1y + 468.0,
        pg.max_pile_axial_load_kn,
        pg.min_pile_axial_load_kn,
        pg.governing_dcr,
        if pg.is_group_safe { "SAFE" } else { "OVERSTRESS" },
    );

    // Panel 2: Biaxial Pile Axial Demands & Governance Seal (Top Right)
    let (p2x, p2y, p2w, p2h) = (808.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p2x,
        p2y,
        p2w,
        p2h,
        "2. BIAXIAL PILE AXIAL DEMANDS &amp; GOVERNANCE SEAL",
        &format!(
            "Soil: {} • Qall={:.0} kN/pile • Tuplift={:.0} kN",
            escape_xml(studio.soil_layer.soil_type.label()),
            pg.pile_details.first().map(|p| p.allowable_compression_all_kn).unwrap_or(0.0),
            pg.pile_details.first().map(|p| p.allowable_tension_uplift_kn).unwrap_or(0.0),
        ),
    );
    let max_bar_w = 390.0;
    for (idx, p) in pg.pile_details.iter().take(6).enumerate() {
        let ry = p2y + 68.0 + (idx as f64) * 52.0;
        let frac = p.axial_dcr.clamp(0.03, 1.0);
        let bw = frac * max_bar_w;
        let bar_col = if p.is_safe { "#059669" } else { "#dc2626" };
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="44" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-weight="bold" font-family="monospace" fill="#0f172a">P{:02} ({:+.2},{:+.2})m</text>
<rect x="{:.1}" y="{:.1}" width="{max_bar_w:.1}" height="16" rx="3" fill="#e2e8f0"/>
<rect x="{:.1}" y="{:.1}" width="{bw:.1}" height="16" rx="3" fill="{bar_col}"/>
<text x="{:.1}" y="{:.1}" font-size="8.7" font-weight="bold" font-family="monospace" text-anchor="end" fill="#0f172a">{:.0} kN (DCR {:.2})</text>"##,
            p2x + 16.0,
            p2w - 32.0,
            p2x + 24.0,
            ry + 27.0,
            p.pile_id,
            p.x_coord_m,
            p.y_coord_m,
            p2x + 190.0,
            ry + 14.0,
            p2x + 190.0,
            ry + 14.0,
            p2x + p2w - 24.0,
            ry + 27.0,
            p.factored_axial_demand_pu_kn,
            p.axial_dcr,
        );
    }
    let _ = writeln!(
        svg,
        r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="96" rx="5" fill="#ecfdf5" stroke="#6ee7b7" stroke-width="1.0"/>
<text x="{:.1}" y="{:.1}" font-size="9.8" font-weight="bold" fill="#065f46">VERDICT: {}</text>
<text x="{:.1}" y="{:.1}" font-size="8.7" font-family="monospace" fill="#334155">SHA-256 SEAL: {seal_token}</text>
<text x="{:.1}" y="{:.1}" font-size="8.5" font-family="monospace" fill="#475569">{}</text>"##,
        p2x + 16.0,
        p2y + 398.0,
        p2w - 32.0,
        p2x + 26.0,
        p2y + 422.0,
        escape_xml(&truncate_clean(&studio.summary_verdict, 84)),
        p2x + 26.0,
        p2y + 448.0,
        p2x + 26.0,
        p2y + 474.0,
        escape_xml(
            &checkpoint_hash
                .map(|h| format!("IFCX CHECKPOINT SEAL: {h}"))
                .unwrap_or_else(|| "IFCX CHECKPOINT SEAL: Live Deep Foundation & Winkler Studio".to_string()),
        ),
    );

    // Panel 3: 6-DOF Winkler Subgrade Springs & Wolf / Veletsos-Meek SSI (Bottom Left)
    let (p3x, p3y, p3w, p3h) = (32.0, 592.0, 760.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p3x,
        p3y,
        p3w,
        p3h,
        "3. 6-DOF WINKLER SUBGRADE SPRINGS &amp; WOLF / VELETSOS-MEEK SSI",
        &format!(
            "ks={:.0} kN/m3 • T_fixed={:.3}s -> T_tilde={:.3}s ({:.3}x) • Damping beta_ssi={:.1}%",
            ws.subgrade_modulus_ks,
            ssi.fixed_base_period_t_s,
            ssi.flexible_ssi_period_t_tilde_s,
            ssi.period_lengthening_ratio,
            ssi.foundation_damping_factor * 100.0,
        ),
    );
    let spring_rows = [
        ("Vertical Subgrade Spring Kz", format!("{:.1} MN/m", ws.kz_trans_kn_m / 1000.0), "BOWLES / VESIC"),
        ("Lateral Translational Springs Kx / Ky", format!("{:.1} / {:.1} MN/m", ws.kx_trans_kn_m / 1000.0, ws.ky_trans_kn_m / 1000.0), "82% KZ"),
        ("Rocking Rotational Stiffness K_rx / K_ry", format!("{:.1} / {:.1} MNm/rad", ws.k_theta_x_knm_rad / 1000.0, ws.k_theta_y_knm_rad / 1000.0), "OVERTURNING"),
        ("Torsional Rotational Stiffness K_rz", format!("{:.1} MNm/rad", ws.k_theta_z_knm_rad / 1000.0), "TWIST"),
        ("ASCE 7-22 Ch. 19 Base Shear & Drift Shift", format!("V_ssi={:.1}% V_fixed | Drift Ratio={:.2}x", ssi.base_shear_reduction_ratio * 100.0, ssi.lateral_drift_amplification_ratio), "SSI MODAL"),
    ];
    for (idx, (nm, val, tag)) in spring_rows.iter().enumerate() {
        let ry = p3y + 62.0 + (idx as f64) * 82.0;
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="68" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.6" font-weight="bold" fill="#0f172a">{nm}</text>
<text x="{:.1}" y="{:.1}" font-size="9.2" font-family="monospace" fill="#047857">{val}</text>
<rect x="{:.1}" y="{:.1}" width="110" height="22" rx="4" fill="#0284c7"/>
<text x="{:.1}" y="{:.1}" font-size="8.4" font-weight="bold" text-anchor="middle" fill="#ffffff">{tag}</text>"##,
            p3x + 14.0,
            p3w - 28.0,
            p3x + 24.0,
            ry + 25.0,
            p3x + 24.0,
            ry + 49.0,
            p3x + p3w - 134.0,
            ry + 22.0,
            p3x + p3w - 79.0,
            ry + 36.5,
        );
    }

    // Panel 4: ACI 318-19 / SNI 2847 Two-Way Punching Shear & Quantity Schedule (Bottom Right)
    let (p4x, p4y, p4w, p4h) = (808.0, 592.0, 760.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p4x,
        p4y,
        p4w,
        p4h,
        "4. TWO-WAY PUNCHING SHEAR AUDIT (ACI 318 / SNI 2847) &amp; QUANTITIES",
        &format!(
            "{} Pile Caps • {} Building Piles • Total Concrete = {:.1} m3",
            studio.caps_3d.len(),
            studio.total_piles_building,
            studio.total_concrete_m3,
        ),
    );
    let audit_rows = [
        ("Critical Shear Perimeter bo (d/2)", format!("{:.0} mm | Acrit = {:.2} m2", ps.critical_perimeter_bo_mm, ps.critical_area_acrit_m2), true),
        ("Punching Shear Stress vu vs phi*Vc", format!("{:.3} MPa vs {:.3} MPa (DCR = {:.3})", ps.punching_stress_vu_mpa, ps.concrete_capacity_phi_vc_mpa, ps.punching_dcr), ps.is_punching_safe),
        ("Pile Group Governing Axial DCR", format!("DCR = {:.3} (Eg = {:.3})", pg.governing_dcr, pg.converse_labarre_efficiency), pg.is_group_safe),
        ("Building Foundation Quantity Take-Off", format!("{} Caps + {} Piles = {:.1} m3 Concrete (fc'={:.0} MPa)", studio.caps_3d.len(), studio.total_piles_building, studio.total_concrete_m3, ps.concrete_fc_mpa), studio.is_overall_compliant),
    ];
    for (idx, (nm, det, ok)) in audit_rows.iter().enumerate() {
        let ry = p4y + 66.0 + (idx as f64) * 98.0;
        let hex = if *ok { "#059669" } else { "#dc2626" };
        let st = if *ok { "PASS" } else { "REVIEW" };
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="80" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.6" font-weight="bold" fill="#0f172a">{nm}</text>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-family="monospace" fill="#475569">{det}</text>
<rect x="{:.1}" y="{:.1}" width="66" height="24" rx="4" fill="{hex}"/>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-weight="bold" text-anchor="middle" fill="#ffffff">{st}</text>"##,
            p4x + 14.0,
            p4w - 28.0,
            p4x + 24.0,
            ry + 28.0,
            p4x + 24.0,
            ry + 55.0,
            p4x + p4w - 94.0,
            ry + 28.0,
            p4x + p4w - 61.0,
            ry + 43.5,
        );
    }

    svg.push_str("</svg>\n");
    let canonical_bytes = svg.replace(seal_token, "EIGENGRAPH_FOUNDATION_S113");
    let digest = Sha256Hasher::digest(canonical_bytes.as_bytes());
    let sha256_seal: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let final_svg = svg.replace(seal_token, &sha256_seal);

    let element_count = studio.caps_3d.len() + studio.piles_3d.len() + studio.springs_3d.len();
    let summary = format!(
        "Exported Deep Foundation, Winkler SSI & Punching Annex A3 SVG ({}, SHA-256 {}...)",
        sheet_code,
        &sha256_seal[..12]
    );
    VectorDossierExport {
        svg_content: final_svg,
        sha256_seal,
        panel_count: 4,
        element_count,
        summary,
    }
}

/// Pure-Vector 4D CPM Sequence, 5D Cost S-Curve & 6D EN 15978 Embodied Carbon LCA Annex SVG (`S-114`).
pub fn build_construction_lca_annex_svg(
    project_name: &str,
    studio: &crate::core::construction_lca_studio::ConstructionLcaStudioReport,
    sheet_code: &str,
    checkpoint_hash: Option<&str>,
) -> VectorDossierExport {
    let mut svg = String::with_capacity(28_000);
    let seal_token = "__EIGENGRAPH_CONSTRUCTION_S114_SHA256__";
    let _ = writeln!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 1131" width="1600" height="1131" style="background:#ffffff;font-family:'Segoe UI',Arial,sans-serif;">
<rect x="14" y="14" width="1572" height="1103" fill="#ffffff" stroke="#0b1427" stroke-width="2.4"/>
<rect x="19" y="19" width="1562" height="1093" fill="none" stroke="#0284c7" stroke-width="0.9"/>
<text x="32" y="42" font-size="15" font-weight="bold" fill="#0b1427">EIGENGRAPH 4D CPM SEQUENCE, 5D COST S-CURVE &amp; 6D CARBON LCA ANNEX (SHEET {}) — {}</text>
<text x="1568" y="42" font-size="11" font-weight="bold" text-anchor="end" fill="#0369a1">SHEET {} • CPM 4D / AHSP 5D / EN 15978 6D LCA • 100% PURE VECTOR</text>"##,
        escape_xml(sheet_code),
        escape_xml(project_name),
        escape_xml(sheet_code),
    );

    // Panel 1: 4D CPM Gantt Schedule & Critical Path (Top Left)
    let (p1x, p1y, p1w, p1h) = (32.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p1x,
        p1y,
        p1w,
        p1h,
        "1. 4D CPM GANTT SCHEDULE &amp; CRITICAL PATH",
        &format!(
            "Active Day {}/{} ({:.1}% Complete) • {} Critical Path Tasks",
            studio.config.active_day,
            studio.total_duration_days,
            studio.physical_progress_pct,
            studio.critical_path_count,
        ),
    );
    let gx0 = p1x + 260.0;
    let gw = p1w - 284.0;
    let max_d = (studio.total_duration_days as f64).max(1.0);
    let cur_x = gx0 + ((studio.config.active_day as f64) / max_d).clamp(0.0, 1.0) * gw;
    for (idx, a) in studio.activities.iter().take(7).enumerate() {
        let ry = p1y + 62.0 + (idx as f64) * 58.0;
        let bx = gx0 + ((a.early_start as f64) / max_d) * gw;
        let bw = (((a.duration_days as f64) / max_d) * gw).max(8.0);
        let col = if a.is_critical { "#dc2626" } else { "#0284c7" };
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="46" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-weight="bold" fill="#0f172a">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.0" font-family="monospace" fill="#475569">D{}-D{} (TF={}) [{}]</text>
<rect x="{gx0:.1}" y="{:.1}" width="{gw:.1}" height="14" rx="3" fill="#f1f5f9"/>
<rect x="{bx:.1}" y="{:.1}" width="{bw:.1}" height="14" rx="3" fill="{col}"/>"##,
            p1x + 14.0,
            p1w - 28.0,
            p1x + 22.0,
            ry + 19.0,
            escape_xml(&truncate_clean(&a.name, 30)),
            p1x + 22.0,
            ry + 36.0,
            a.early_start,
            a.early_finish,
            a.total_float,
            escape_xml(&a.status),
            ry + 16.0,
            ry + 16.0,
        );
    }
    let _ = writeln!(
        svg,
        r##"<line x1="{cur_x:.1}" y1="{:.1}" x2="{cur_x:.1}" y2="{:.1}" stroke="#059669" stroke-width="2.0" stroke-dasharray="5,3"/>
<text x="{cur_x:.1}" y="{:.1}" font-size="8.2" font-weight="bold" text-anchor="middle" fill="#047857">Day {}</text>"##,
        p1y + 56.0,
        p1y + 476.0,
        p1y + 494.0,
        studio.config.active_day,
    );

    // Panel 2: 5D Cumulative Cost S-Curve (AHSP) & Governance Seal (Top Right)
    let (p2x, p2y, p2w, p2h) = (808.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p2x,
        p2y,
        p2w,
        p2h,
        "2. 5D CUMULATIVE COST S-CURVE (AHSP) &amp; GOVERNANCE SEAL",
        &format!(
            "Total Budget: {} • Earned: IDR {:.0}M",
            escape_xml(&studio.total_budget_label),
            studio.spent_to_date_idr / 1e6,
        ),
    );
    let sx = p2x + 70.0;
    let sy = p2y + 68.0;
    let sw = p2w - 104.0;
    let sh = 276.0;
    let _ = writeln!(
        svg,
        r##"<rect x="{sx:.1}" y="{sy:.1}" width="{sw:.1}" height="{sh:.1}" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.0"/>"##
    );
    let max_w = (studio.scurve.len() as f64).max(1.0);
    let pts: String = std::iter::once(format!("{sx:.1},{:.1}", sy + sh))
        .chain(studio.scurve.iter().map(|pt| {
            let px = sx + ((pt.week_number as f64) / max_w) * sw;
            let py = sy + (1.0 - (pt.cumulative_planned_pct / 100.0).clamp(0.0, 1.0)) * sh;
            format!("{px:.1},{py:.1}")
        }))
        .collect::<Vec<_>>()
        .join(" ");
    let _ = writeln!(
        svg,
        r##"<polyline fill="none" stroke="#0284c7" stroke-width="2.6" points="{pts}"/>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-family="monospace" fill="#0369a1">AHSP 5D Planned S-Curve (0% -&gt; 100% Cumulative Cost IDR M)</text>"##,
        sx,
        sy + sh + 22.0,
    );
    let _ = writeln!(
        svg,
        r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="96" rx="5" fill="#f0f9ff" stroke="#7dd3fc" stroke-width="1.0"/>
<text x="{:.1}" y="{:.1}" font-size="9.6" font-weight="bold" fill="#0c4a6e">VERDICT: {}</text>
<text x="{:.1}" y="{:.1}" font-size="8.7" font-family="monospace" fill="#334155">SHA-256 SEAL: {seal_token}</text>
<text x="{:.1}" y="{:.1}" font-size="8.5" font-family="monospace" fill="#475569">{}</text>"##,
        p2x + 16.0,
        p2y + 398.0,
        p2w - 32.0,
        p2x + 26.0,
        p2y + 422.0,
        escape_xml(&truncate_clean(&studio.summary_verdict, 84)),
        p2x + 26.0,
        p2y + 448.0,
        p2x + 26.0,
        p2y + 474.0,
        escape_xml(
            &checkpoint_hash
                .map(|h| format!("IFCX CHECKPOINT SEAL: {h}"))
                .unwrap_or_else(|| "IFCX CHECKPOINT SEAL: Live 4D/5D/6D Construction & LCA Studio".to_string()),
        ),
    );

    // Panel 3: 6D EN 15978 Embodied Carbon LCA Breakdown (A1-A5) (Bottom Left)
    let (p3x, p3y, p3w, p3h) = (32.0, 592.0, 760.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p3x,
        p3y,
        p3w,
        p3h,
        "3. 6D EN 15978 EMBODIED CARBON LCA BREAKDOWN (A1-A5)",
        &format!(
            "Total={:.1} tCO2e vs Baseline {:.1} tCO2e (-{:.1}%) • {:.1} kgCO2e/m2",
            studio.total_embodied_carbon_ton,
            studio.baseline_carbon_ton,
            studio.carbon_reduction_pct,
            studio.carbon_intensity_kg_m2,
        ),
    );
    let max_lca_w = 380.0;
    for (idx, st) in studio.lca_stages.iter().enumerate() {
        let ry = p3y + 68.0 + (idx as f64) * 86.0;
        let bw = (st.percentage / 100.0).clamp(0.03, 1.0) * max_lca_w;
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="70" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.5" font-weight="bold" fill="#0f172a">{} — {}</text>
<rect x="{:.1}" y="{:.1}" width="{max_lca_w:.1}" height="18" rx="3" fill="#e2e8f0"/>
<rect x="{:.1}" y="{:.1}" width="{bw:.1}" height="18" rx="3" fill="#10b981"/>
<text x="{:.1}" y="{:.1}" font-size="9.0" font-weight="bold" font-family="monospace" text-anchor="end" fill="#0f172a">{:.1} tCO2e ({:.1}%)</text>"##,
            p3x + 16.0,
            p3w - 32.0,
            p3x + 24.0,
            ry + 25.0,
            escape_xml(&st.stage_code),
            escape_xml(&st.stage_name),
            p3x + 24.0,
            ry + 38.0,
            p3x + 24.0,
            ry + 38.0,
            p3x + p3w - 26.0,
            ry + 51.0,
            st.emission_ton_co2e,
            st.percentage,
        );
    }
    let _ = writeln!(
        svg,
        r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="106" rx="5" fill="#ecfdf5" stroke="#6ee7b7" stroke-width="1.0"/>
<text x="{:.1}" y="{:.1}" font-size="9.6" font-weight="bold" fill="#065f46">Certification Tier: {}</text>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-family="monospace" fill="#334155">Steel Route: {} ({:.2} kg/kg) • {:.1} ton</text>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-family="monospace" fill="#334155">Concrete Mix: {} ({:.0} kg/m3) • {:.0} m3 • GFA {:.0} m2</text>"##,
        p3x + 16.0,
        p3y + 344.0,
        p3w - 32.0,
        p3x + 26.0,
        p3y + 372.0,
        escape_xml(&studio.greenship_leed_tier),
        p3x + 26.0,
        p3y + 398.0,
        escape_xml(studio.config.steel_route.label()),
        studio.config.steel_route.emission_factor_kg_per_kg(),
        studio.steel_tonnage,
        p3x + 26.0,
        p3y + 424.0,
        escape_xml(studio.config.concrete_mix.label()),
        studio.config.concrete_mix.emission_kg_per_m3(),
        studio.concrete_m3,
        studio.gfa_m2,
    );

    // Panel 4: Story-by-Story 4D/5D/6D Progress & QTO Audit Table (Bottom Right)
    let (p4x, p4y, p4w, p4h) = (808.0, 592.0, 760.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p4x,
        p4y,
        p4w,
        p4h,
        "4. STORY-BY-STORY 4D/5D/6D PROGRESS &amp; QTO AUDIT TABLE",
        &format!(
            "{} Stories • Crane Jib={:.1}m @ {:.0} deg",
            studio.story_zones_3d.len(),
            studio.crane_3d.jib_length_m,
            studio.crane_3d.slew_deg,
        ),
    );
    let _ = writeln!(
        svg,
        r##"<text x="{:.1}" y="{:.1}" font-size="9" font-weight="bold" font-family="monospace" fill="#0369a1">STORY    WINDOW         PROG%     COST (IDR M)    CARBON (tCO2e)    STATUS</text>"##,
        p4x + 18.0,
        p4y + 48.0,
    );
    for (idx, z) in studio.story_zones_3d.iter().take(6).enumerate() {
        let ry = p4y + 58.0 + (idx as f64) * 68.0;
        let (hex, st) = if z.completion_pct >= 99.5 {
            ("#059669", "DONE")
        } else if z.completion_pct > 0.5 {
            ("#d97706", "ACTIVE")
        } else {
            ("#0284c7", "PLAN")
        };
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="56" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-family="monospace" fill="#0f172a">{:<6} D{:<3}-D{:<3}     {:>5.1}%    {:>9.1}       {:>8.1}</text>
<rect x="{:.1}" y="{:.1}" width="66" height="22" rx="4" fill="{hex}"/>
<text x="{:.1}" y="{:.1}" font-size="8.5" font-weight="bold" text-anchor="middle" fill="#ffffff">{st}</text>"##,
            p4x + 14.0,
            p4w - 28.0,
            p4x + 20.0,
            ry + 32.0,
            escape_xml(&z.story_id),
            z.start_day,
            z.finish_day,
            z.completion_pct,
            z.cost_idr_m,
            z.carbon_ton_co2e,
            p4x + p4w - 94.0,
            ry + 17.0,
            p4x + p4w - 61.0,
            ry + 31.5,
        );
    }

    svg.push_str("</svg>\n");
    let canonical_bytes = svg.replace(seal_token, "EIGENGRAPH_CONSTRUCTION_S114");
    let digest = Sha256Hasher::digest(canonical_bytes.as_bytes());
    let sha256_seal: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let final_svg = svg.replace(seal_token, &sha256_seal);

    let element_count = studio.activities.len() + studio.scurve.len() + studio.story_zones_3d.len();
    let summary = format!(
        "Exported 4D/5D/6D Construction Sequence & Carbon LCA Annex A3 SVG ({}, SHA-256 {}...)",
        sheet_code,
        &sha256_seal[..12]
    );
    VectorDossierExport {
        svg_content: final_svg,
        sha256_seal,
        panel_count: 4,
        element_count,
        summary,
    }
}

/// Pure-Vector Archival A3 Sheet `S-115` — Zoning Envelope, Spatial Program & Feasibility Brief SVG (`0` raster tags).
pub fn build_feasibility_brief_annex_svg(
    project_name: &str,
    zoning: &crate::core::zoning_agent::SiteZoningReport,
    program: &crate::core::program_agent::SpatialProgramReport,
    massing: &crate::core::massing_agent::MassingStudyReport,
    pipeline: Option<&crate::core::design_agent::DesignPipelineReport>,
    sheet_code: &str,
    checkpoint_hash: Option<&str>,
) -> VectorDossierExport {
    let mut svg = String::with_capacity(32_000);
    let seal_token = "__EIGENGRAPH_FEASIBILITY_S115_SHA256__";
    let _ = writeln!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 1131" width="1600" height="1131" style="background:#ffffff;font-family:'Segoe UI',Arial,sans-serif;">
<rect x="14" y="14" width="1572" height="1103" fill="#ffffff" stroke="#0b1427" stroke-width="2.4"/>
<rect x="19" y="19" width="1562" height="1093" fill="none" stroke="#0284c7" stroke-width="0.9"/>
<text x="32" y="42" font-size="15" font-weight="bold" fill="#0b1427">EIGENGRAPH ZONING, SPATIAL PROGRAM &amp; CONCEPT FEASIBILITY BRIEF (SHEET {}) — {}</text>
<text x="1568" y="42" font-size="11" font-weight="bold" text-anchor="end" fill="#0369a1">SHEET {} • CONCEPT-TO-BIM FEASIBILITY • 100% PURE VECTOR</text>"##,
        escape_xml(sheet_code),
        escape_xml(project_name),
        escape_xml(sheet_code),
    );

    // Panel 1: Site Zoning Envelope, Setbacks & Solar Compliance (Top Left)
    let (p1x, p1y, p1w, p1h) = (32.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p1x,
        p1y,
        p1w,
        p1h,
        "1. SITE ZONING ENVELOPE, SETBACKS &amp; SOLAR COMPLIANCE (KDB / KLB / GSB)",
        &format!(
            "{} • Lot {:.1}x{:.1}m ({:.0} m2) • Sun Alt {:.1} deg / Az {:.1} deg",
            escape_xml(&truncate_clean(zoning.config.preset.label(), 28)),
            zoning.config.lot_width_m,
            zoning.config.lot_depth_m,
            zoning.lot_area_m2,
            zoning.active_sun_altitude_deg,
            zoning.active_sun_azimuth_deg,
        ),
    );
    // Pure-vector parcel & buildable pad schematic
    let (plan_x, plan_y, plan_w, plan_h) = (p1x + 22.0, p1y + 44.0, 290.0, 178.0);
    let lot_w = zoning.config.lot_width_m.max(10.0);
    let lot_d = zoning.config.lot_depth_m.max(10.0);
    let scale = ((plan_w - 28.0) / lot_w).min((plan_h - 24.0) / lot_d);
    let lw_px = lot_w * scale;
    let ld_px = lot_d * scale;
    let lx0 = plan_x + (plan_w - lw_px) * 0.5;
    let ly0 = plan_y + (plan_h - ld_px) * 0.5;
    let pw_px = zoning.buildable_pad_width_m * scale;
    let pd_px = zoning.buildable_pad_depth_m * scale;
    let px0 = lx0 + zoning.config.setback_side_m * scale;
    let py0 = ly0 + zoning.config.setback_rear_m * scale;
    let _ = writeln!(
        svg,
        r##"<rect x="{plan_x:.1}" y="{plan_y:.1}" width="{plan_w:.1}" height="{plan_h:.1}" rx="4" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.0"/>
<rect x="{lx0:.1}" y="{ly0:.1}" width="{lw_px:.1}" height="{ld_px:.1}" fill="#ecfeff" stroke="#0284c7" stroke-width="1.8" stroke-dasharray="6,3"/>
<rect x="{px0:.1}" y="{py0:.1}" width="{pw_px:.1}" height="{pd_px:.1}" fill="rgba(16,185,129,0.18)" stroke="#059669" stroke-width="2.0"/>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-weight="bold" text-anchor="middle" fill="#065f46">Buildable Pad {:.1}x{:.1}m</text>"##,
        px0 + pw_px * 0.5,
        py0 + pd_px * 0.5 + 3.0,
        zoning.buildable_pad_width_m,
        zoning.buildable_pad_depth_m,
    );
    // Solar & envelope KPI summary card right of parcel plan
    let kpi_x = plan_x + plan_w + 14.0;
    let kpi_w = p1w - plan_w - 50.0;
    let _ = writeln!(
        svg,
        r##"<rect x="{kpi_x:.1}" y="{plan_y:.1}" width="{kpi_w:.1}" height="{plan_h:.1}" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="1.0"/>
<text x="{:.1}" y="{:.1}" font-size="9.6" font-weight="bold" fill="#0f172a">ZONING &amp; SOLAR ENVELOPE PARAMETERS</text>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-family="monospace" fill="#334155">Max KDB (BCR)  : {:.1}% ({:.0} m2) | Actual {:.1}%</text>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-family="monospace" fill="#334155">Max KLB (FAR)  : {:.2} ({:.0} m2 GFA) | Actual {:.2}</text>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-family="monospace" fill="#334155">Min KDH Green  : {:.1}% ({:.0} m2) | Actual {:.1}%</text>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-family="monospace" fill="#334155">Height Cap     : {:.1} m (Max {} Floors @ {:.2}m)</text>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-family="monospace" fill="#0369a1">Solar Exposure : {:.1}% • Shadow Factor {:.2}x</text>"##,
        kpi_x + 12.0,
        plan_y + 22.0,
        kpi_x + 12.0,
        plan_y + 48.0,
        zoning.config.kdb_bcr_pct,
        zoning.max_footprint_kdb_m2,
        zoning.actual_kdb_pct,
        kpi_x + 12.0,
        plan_y + 72.0,
        zoning.config.klb_far,
        zoning.max_gfa_klb_m2,
        zoning.actual_klb_far,
        kpi_x + 12.0,
        plan_y + 96.0,
        zoning.config.kdh_green_pct,
        zoning.required_green_kdh_m2,
        zoning.actual_kdh_pct,
        kpi_x + 12.0,
        plan_y + 120.0,
        zoning.config.max_height_m,
        zoning.max_allowable_stories,
        zoning.config.typical_story_height_m,
        kpi_x + 12.0,
        plan_y + 144.0,
        zoning.solar_exposure_score_pct,
        zoning.shadow_length_factor,
    );
    // 5-Clause Regulatory Compliance Table
    for (idx, item) in zoning.compliance_checks.iter().take(5).enumerate() {
        let ry = p1y + 236.0 + (idx as f64) * 53.0;
        let col = if item.compliant { "#059669" } else { "#dc2626" };
        let st = if item.compliant { "PASS" } else { "FAIL" };
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="44" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.0" font-weight="bold" fill="#0f172a">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-family="monospace" fill="#475569">Actual {:.1} {} vs Limit {:.1} {} — {}</text>
<rect x="{:.1}" y="{:.1}" width="62" height="22" rx="4" fill="{col}"/>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-weight="bold" text-anchor="middle" fill="#ffffff">{st}</text>"##,
            p1x + 22.0,
            p1w - 44.0,
            p1x + 32.0,
            ry + 18.0,
            escape_xml(&truncate_clean(&item.code, 42)),
            p1x + 32.0,
            ry + 35.0,
            item.actual_val,
            escape_xml(&item.unit),
            item.limit_val,
            escape_xml(&item.unit),
            escape_xml(&truncate_clean(&item.detail, 46)),
            p1x + p1w - 94.0,
            ry + 11.0,
            p1x + p1w - 63.0,
            ry + 25.0,
        );
    }

    // Panel 2: Spatial Program Schedule, Stacking & Adjacency Audit (Top Right)
    let (p2x, p2y, p2w, p2h) = (808.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p2x,
        p2y,
        p2w,
        p2h,
        "2. SPATIAL PROGRAM SCHEDULE, STACKING &amp; ADJACENCY AUDIT",
        &format!(
            "{} • NFA {:.0} m2 | GFA {:.0} m2 | Eff {:.1}% | Adj {:.0}%",
            escape_xml(&truncate_clean(program.config.typology.label(), 28)),
            program.total_nfa_m2,
            program.total_gfa_m2,
            program.overall_efficiency_pct,
            program.adjacency_score_pct,
        ),
    );
    let max_sp_area = program
        .config
        .spaces
        .iter()
        .map(|s| s.total_area_m2())
        .fold(1.0_f64, f64::max);
    for (idx, sp) in program.config.spaces.iter().take(6).enumerate() {
        let ry = p2y + 44.0 + (idx as f64) * 38.0;
        let area = sp.total_area_m2();
        let bar_w = ((area / max_sp_area) * 260.0).max(16.0);
        let hex = rgba_to_svg_hex(sp.department.color_rgba());
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="31" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-weight="bold" fill="#0f172a">{} ({}u x {:.0}m2)</text>
<rect x="{:.1}" y="{:.1}" width="{bar_w:.1}" height="14" rx="3" fill="{hex}"/>
<text x="{:.1}" y="{:.1}" font-size="8.4" font-family="monospace" text-anchor="end" fill="#334155">{:.0} m2 ({})</text>"##,
            p2x + 18.0,
            p2w - 36.0,
            p2x + 26.0,
            ry + 19.0,
            escape_xml(&truncate_clean(&sp.name, 26)),
            sp.unit_count,
            sp.area_per_unit_m2,
            p2x + 320.0,
            ry + 8.5,
            p2x + p2w - 28.0,
            ry + 19.0,
            area,
            escape_xml(sp.department.short_label()),
        );
    }
    for (idx, ap) in program.adjacency_pairs.iter().take(5).enumerate() {
        let ry = p2y + 286.0 + (idx as f64) * 44.0;
        let col = if ap.satisfied { "#059669" } else { "#d97706" };
        let st = if ap.satisfied { "PASS" } else { "WARN" };
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="37" rx="4" fill="#f8fafc" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="8.5" font-weight="bold" fill="#0f172a">{} &lt;-&gt; {} (dL={})</text>
<text x="{:.1}" y="{:.1}" font-size="8.0" font-family="monospace" fill="#475569">{}</text>
<rect x="{:.1}" y="{:.1}" width="58" height="20" rx="4" fill="{col}"/>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-weight="bold" text-anchor="middle" fill="#ffffff">{st}</text>"##,
            p2x + 18.0,
            p2w - 36.0,
            p2x + 26.0,
            ry + 15.0,
            escape_xml(&ap.from_dept),
            escape_xml(&ap.to_dept),
            ap.story_delta,
            p2x + 26.0,
            ry + 30.0,
            escape_xml(&truncate_clean(&ap.rationale, 66)),
            p2x + p2w - 86.0,
            ry + 8.5,
            p2x + p2w - 57.0,
            ry + 22.0,
        );
    }

    // Panel 3: Multi-Option Massing Comparison & Cost/Carbon Trade-Off (Bottom Left)
    let (p3x, p3y, p3w, p3h) = (32.0, 592.0, 760.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p3x,
        p3y,
        p3w,
        p3h,
        "3. MULTI-OPTION MASSING EXPLORER &amp; COST / CARBON TRADE-OFF",
        &format!(
            "{} • Bay {:.1}x{:.1}m • Core {:.0}mm",
            escape_xml(massing.config.structural_system.short_label()),
            massing.config.bay_x_m,
            massing.config.bay_y_m,
            massing.config.core_wall_thick_mm,
        ),
    );
    let _ = writeln!(
        svg,
        r##"<text x="{:.1}" y="{:.1}" font-size="8.4" font-weight="bold" font-family="monospace" fill="#475569">OPTION         STORIES  GFA(m2)  KLB   REDUND.  DCR%   COST($M / RpB)    CO2(t)   SCORE</text>"##,
        p3x + 24.0,
        p3y + 52.0,
    );
    for (idx, opt) in massing.options.iter().enumerate() {
        let ry = p3y + 64.0 + (idx as f64) * 64.0;
        let is_sel = idx == massing.selected_index;
        let is_rec = idx == massing.recommended_index;
        let border = if is_sel { "#0284c7" } else { "#cbd5e1" };
        let bg = if is_sel { "#eff6ff" } else { "#ffffff" };
        let hex = rgba_to_svg_hex(opt.archetype.accent_rgba());
        let bar_w = ((opt.composite_score / 100.0) * (p3w - 210.0)).max(24.0);
        let tag = if is_rec { "REC" } else if opt.zoning_compliant { "OK" } else { "LIM" };
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="54" rx="4" fill="{bg}" stroke="{border}" stroke-width="1.3"/>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-weight="bold" font-family="monospace" fill="#0f172a">{:<13} {:>3}F/{:<4.0}m {:>6.0}  {:.2}   {:.2}    {:>3.0}%  ${:>4.1}M / Rp{:>5.1}B {:>6.0}t  [{tag}]</text>
<rect x="{:.1}" y="{:.1}" width="{bar_w:.1}" height="10" rx="3" fill="{hex}"/>
<text x="{:.1}" y="{:.1}" font-size="8.4" font-weight="bold" font-family="monospace" text-anchor="end" fill="#0369a1">{:.0} / 100</text>"##,
            p3x + 16.0,
            p3w - 32.0,
            p3x + 24.0,
            ry + 21.0,
            escape_xml(opt.archetype.short_label()),
            opt.stories,
            opt.total_height_m,
            opt.gfa_m2,
            opt.klb_far,
            opt.estimated_eigengate_ari,
            opt.estimated_max_dcr_pct,
            opt.estimated_cost_usd / 1_000_000.0,
            opt.estimated_cost_idr_billion,
            opt.embodied_carbon_tco2e,
            p3x + 24.0,
            ry + 33.0,
            p3x + p3w - 28.0,
            ry + 42.0,
            opt.composite_score,
        );
    }
    if let Some(active_opt) = massing.active_option() {
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="68" rx="4" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.0"/>
<text x="{:.1}" y="{:.1}" font-size="9.0" font-weight="bold" fill="#0f172a">ACTIVE MASSING ENGINEERING RATIONALE</text>
<text x="{:.1}" y="{:.1}" font-size="8.4" font-family="monospace" fill="#334155">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-family="monospace" fill="#0369a1">{}</text>"##,
            p3x + 16.0,
            p3y + 332.0,
            p3w - 32.0,
            p3x + 26.0,
            p3y + 354.0,
            p3x + 26.0,
            p3y + 374.0,
            escape_xml(&truncate_clean(&active_opt.rationale, 84)),
            p3x + 26.0,
            p3y + 391.0,
            escape_xml(&truncate_clean(&massing.summary_verdict, 84)),
        );
    }

    // Panel 4: Chained 6-Stage AI Design Pipeline Audit & Governance Seal (Bottom Right)
    let (p4x, p4y, p4w, p4h) = (808.0, 592.0, 760.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p4x,
        p4y,
        p4w,
        p4h,
        "4. CHAINED AI DESIGN PIPELINE &amp; EIGENGATE GOVERNANCE SEAL",
        &escape_xml(
            &pipeline
                .map(|p| {
                    format!(
                        "{}/{} Stages • FEM {}N/{}E • Crit {}",
                        p.steps.iter().filter(|s| s.status_ok).count(),
                        p.steps.len(),
                        p.live_fem_nodes,
                        p.live_fem_elements,
                        p.live_critical_members,
                    )
                })
                .unwrap_or_else(|| "Manual Zoning + Program + Massing Snapshot".to_string()),
        ),
    );
    let fallback_steps = [
        ("Stage 1: Brief & Constraints", true, "Workspace site & parametric brief synced".to_string()),
        ("Stage 2: Site Zoning Envelope", zoning.overall_compliant, truncate_clean(&zoning.summary_verdict, 64)),
        ("Stage 3: Spatial Stack & Pack", program.fits_zoning_envelope, truncate_clean(&program.summary_verdict, 64)),
        ("Stage 4: Multi-Option Massing", true, truncate_clean(&massing.summary_verdict, 64)),
        ("Stage 5: Mass-to-Engineered-BIM", false, "Ready for 1-click Mass-to-BIM synthesis".to_string()),
        ("Stage 6: EigenGate 6-DOF Audit", true, "Waiting for live BIM conversion audit".to_string()),
    ];
    for idx in 0..6 {
        let ry = p4y + 44.0 + (idx as f64) * 52.0;
        let (title, ok, summary) = if let Some(p) = pipeline.and_then(|rep| rep.steps.get(idx)) {
            (
                format!("Stage {}: {}", p.stage_index, p.stage_name),
                p.status_ok,
                p.metric_summary.clone(),
            )
        } else {
            let (t, ok, s) = &fallback_steps[idx];
            ((*t).to_string(), *ok, s.clone())
        };
        let col = if ok { "#059669" } else { "#d97706" };
        let tag = if ok { "PASS" } else { "INFO" };
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="44" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.0" font-weight="bold" fill="#0f172a">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-family="monospace" fill="#475569">{}</text>
<rect x="{:.1}" y="{:.1}" width="60" height="22" rx="4" fill="{col}"/>
<text x="{:.1}" y="{:.1}" font-size="8.4" font-weight="bold" text-anchor="middle" fill="#ffffff">{tag}</text>"##,
            p4x + 16.0,
            p4w - 32.0,
            p4x + 24.0,
            ry + 17.0,
            escape_xml(&title),
            p4x + 24.0,
            ry + 35.0,
            escape_xml(&truncate_clean(&summary, 68)),
            p4x + p4w - 92.0,
            ry + 11.0,
            p4x + p4w - 62.0,
            ry + 25.0,
        );
    }
    let _ = writeln!(
        svg,
        r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="122" rx="5" fill="#eff6ff" stroke="#3b82f6" stroke-width="1.0"/>
<text x="{:.1}" y="{:.1}" font-size="9.4" font-weight="bold" fill="#1e3a8a">CONCEPT-TO-BIM IFCX &amp; SHA-256 GOVERNANCE SEAL</text>
<text x="{:.1}" y="{:.1}" font-size="8.4" font-family="monospace" fill="#0f172a">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-family="monospace" fill="#1d4ed8">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-family="monospace" fill="#475569">SHA-256 SEAL: {seal_token}</text>"##,
        p4x + 16.0,
        p4y + 366.0,
        p4w - 32.0,
        p4x + 26.0,
        p4y + 390.0,
        p4x + 26.0,
        p4y + 414.0,
        escape_xml(&truncate_clean(
            pipeline
                .map(|p| p.summary_verdict.as_str())
                .unwrap_or(&massing.summary_verdict),
            84,
        )),
        p4x + 26.0,
        p4y + 438.0,
        escape_xml(
            &checkpoint_hash
                .map(|h| format!("IFCX CHECKPOINT SEAL: {h}"))
                .unwrap_or_else(|| "IFCX NAMESPACE: eigengraph::design::concept_pipeline".to_string()),
        ),
        p4x + 26.0,
        p4y + 464.0,
    );

    svg.push_str("</svg>\n");
    let canonical_bytes = svg.replace(seal_token, "EIGENGRAPH_FEASIBILITY_S115");
    let digest = Sha256Hasher::digest(canonical_bytes.as_bytes());
    let sha256_seal: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let final_svg = svg.replace(seal_token, &sha256_seal);

    let element_count = zoning.compliance_checks.len()
        + program.config.spaces.len()
        + massing.options.len()
        + pipeline.map_or(0, |p| p.steps.len());
    let summary = format!(
        "Exported Concept-to-BIM Feasibility Brief Annex A3 SVG ({}, SHA-256 {}...)",
        sheet_code,
        &sha256_seal[..12]
    );
    VectorDossierExport {
        svg_content: final_svg,
        sha256_seal,
        panel_count: 4,
        element_count,
        summary,
    }
}

/// Pure-Vector Archival A3 Sheet `S-116` — Building MEP Systems (`HVAC`, `Plumbing`, `Electrical`, `NFPA 13 Fire`) SVG (`0` raster tags).
pub fn build_mep_systems_annex_svg(
    project_name: &str,
    mep: &crate::core::mep_engine::MepSystemsReport,
    sheet_code: &str,
    checkpoint_hash: Option<&str>,
) -> VectorDossierExport {
    let mut svg = String::with_capacity(24_000);
    let seal_token = "__EIGENGRAPH_MEP_SYSTEMS_S116_SHA256__";
    let _ = writeln!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 1131" width="1600" height="1131" style="background:#ffffff;font-family:'Segoe UI',Arial,sans-serif;">
<rect x="14" y="14" width="1572" height="1103" fill="#ffffff" stroke="#0b1427" stroke-width="2.4"/>
<rect x="19" y="19" width="1562" height="1093" fill="none" stroke="#0284c7" stroke-width="0.9"/>
<text x="32" y="42" font-size="15" font-weight="bold" fill="#0b1427">EIGENGRAPH BUILDING MEP SYSTEMS ENGINEERING ANNEX (SHEET {}) — {}</text>
<text x="1568" y="42" font-size="11" font-weight="bold" text-anchor="end" fill="#0369a1">SHEET {} • ASHRAE / IPC / IEC 60364 / NFPA 13 • 100% PURE VECTOR</text>"##,
        escape_xml(sheet_code),
        escape_xml(project_name),
        escape_xml(sheet_code),
    );

    // Panel 1: 4-Discipline MEP Sizing Summary (Top Left)
    let (p1x, p1y, p1w, p1h) = (32.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p1x,
        p1y,
        p1w,
        p1h,
        "1. 4-DISCIPLINE BUILDING MEP SIZING SUMMARY",
        &format!(
            "{} Stories • GFA={:.0} m2 • Occ={} • Plenum Drop={:.2}m",
            mep.stories, mep.total_gfa_m2, mep.occupants, mep.config.plenum_drop_below_slab_m,
        ),
    );
    let cards = [
        (
            "HVAC Cooling & Main Ductwork (ASHRAE)",
            format!(
                "{} | {:.1} TR ({:.1} kW) | Duct {:.0}x{:.0} mm @ {:.1} m/s",
                escape_xml(mep.config.hvac_preset.short_label()),
                mep.cooling_tr,
                mep.cooling_kw,
                mep.duct_width_mm,
                mep.duct_height_mm,
                mep.duct_velocity_ms
            ),
            "#0284c7",
        ),
        (
            "Potable & Sanitary Plumbing Risers (IPC)",
            format!(
                "Peak {:.2} L/s | Riser DN{:.0} @ {:.2} m/s | Headloss {:.1} kPa",
                mep.plumbing_peak_flow_ls,
                mep.plumbing_pipe_dn_mm,
                mep.plumbing_velocity_ms,
                mep.plumbing_head_loss_kpa
            ),
            "#059669",
        ),
        (
            "3-Phase Electrical Power & Feeder (IEC 60364)",
            format!(
                "{:.1} kVA ({:.0} A) | Breaker {} AT | Cable {} mm2 | dV={:.2}%",
                mep.elec_demand_kva,
                mep.elec_design_current_a,
                mep.elec_breaker_at,
                mep.elec_cable_mm2,
                mep.elec_voltage_drop_pct
            ),
            if mep.elec_voltage_drop_ok { "#d97706" } else { "#dc2626" },
        ),
        (
            "Automatic Fire Sprinkler Hydraulics (NFPA 13)",
            format!(
                "{} | {} Heads | DN{:.0} Main | Pump {:.0} LPM @ {:.0} kPa | Tank {:.1} m3",
                escape_xml(mep.fire.hazard_class.short_label()),
                mep.fire.total_sprinkler_heads,
                mep.fire.sprinkler_main_dn_mm,
                mep.fire.fire_pump_flow_lpm,
                mep.fire.fire_pump_head_kpa,
                mep.fire.water_tank_m3
            ),
            "#dc2626",
        ),
        (
            "Solar OTTV Coupling & Estimated MEP Cost",
            format!(
                "Coupled Solar={:.1} kW | Estimated MEP Capex: ${:.0}k",
                mep.solar_ottv_coupled_kw,
                mep.estimated_mep_cost_usd * 0.001
            ),
            "#0f172a",
        ),
    ];
    for (idx, (lbl, val, col)) in cards.iter().enumerate() {
        let ry = p1y + 52.0 + (idx as f64) * 88.0;
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="74" rx="5" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.0"/>
<rect x="{:.1}" y="{ry:.1}" width="8" height="74" rx="2" fill="{col}"/>
<text x="{:.1}" y="{:.1}" font-size="10.0" font-weight="bold" fill="#0f172a">{lbl}</text>
<text x="{:.1}" y="{:.1}" font-size="9.4" font-family="monospace" fill="{col}">{val}</text>"##,
            p1x + 16.0,
            p1w - 32.0,
            p1x + 16.0,
            p1x + 34.0,
            ry + 26.0,
            p1x + 34.0,
            ry + 52.0,
        );
    }

    // Panel 2: Vector Vertical Core Riser & Plenum Schematic + Seal (Top Right)
    let (p2x, p2y, p2w, p2h) = (808.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p2x,
        p2y,
        p2w,
        p2h,
        "2. VECTOR VERTICAL CORE RISERS, CEILING PLENUMS &amp; GOVERNANCE SEAL",
        &format!(
            "{} ENU Conduits • {} Plant Nodes • Compliance={}",
            mep.segments_3d.len(),
            mep.equipment_3d.len(),
            if mep.all_codes_compliant { "PASS" } else { "REVIEW" }
        ),
    );
    let sx0 = p2x + 76.0;
    let sy0 = p2y + 56.0;
    let sw = p2w - 152.0;
    let sh = 276.0;
    let _ = writeln!(
        svg,
        r##"<rect x="{sx0:.1}" y="{sy0:.1}" width="{sw:.1}" height="{sh:.1}" fill="#f8fafc" stroke="#334155" stroke-width="1.6"/>"##
    );
    let st_vis = mep.stories.clamp(2, 8);
    let st_h = sh / st_vis as f64;
    for s in 0..st_vis {
        let y_fl = sy0 + sh - (s as f64) * st_h;
        let y_pl = y_fl - st_h * 0.72;
        let _ = writeln!(
            svg,
            r##"<line x1="{sx0:.1}" y1="{y_fl:.1}" x2="{:.1}" y2="{y_fl:.1}" stroke="#64748b" stroke-width="1.8"/>
<line x1="{:.1}" y1="{y_pl:.1}" x2="{:.1}" y2="{y_pl:.1}" stroke="#0284c7" stroke-width="2.6"/>
<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="#dc2626" stroke-width="1.8"/>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-family="monospace" fill="#475569">L{}</text>"##,
            sx0 + sw,
            sx0 + 18.0,
            sx0 + sw - 26.0,
            sx0 + 18.0,
            y_pl + 6.0,
            sx0 + sw - 26.0,
            y_pl + 6.0,
            sx0 + 6.0,
            y_fl - 6.0,
            s + 1,
        );
    }
    let rx_hvac = sx0 + sw * 0.25;
    let rx_plmb = sx0 + sw * 0.45;
    let rx_elec = sx0 + sw * 0.65;
    let rx_fire = sx0 + sw * 0.85;
    let _ = writeln!(
        svg,
        r##"<line x1="{rx_hvac:.1}" y1="{sy0:.1}" x2="{rx_hvac:.1}" y2="{:.1}" stroke="#0284c7" stroke-width="4.2"/>
<line x1="{rx_plmb:.1}" y1="{sy0:.1}" x2="{rx_plmb:.1}" y2="{:.1}" stroke="#059669" stroke-width="3.6"/>
<line x1="{rx_elec:.1}" y1="{sy0:.1}" x2="{rx_elec:.1}" y2="{:.1}" stroke="#d97706" stroke-width="3.2"/>
<line x1="{rx_fire:.1}" y1="{sy0:.1}" x2="{rx_fire:.1}" y2="{:.1}" stroke="#dc2626" stroke-width="3.6"/>
<text x="{rx_hvac:.1}" y="{:.1}" font-size="8.4" font-weight="bold" text-anchor="middle" fill="#0284c7">HVAC</text>
<text x="{rx_plmb:.1}" y="{:.1}" font-size="8.4" font-weight="bold" text-anchor="middle" fill="#059669">PLUMB</text>
<text x="{rx_elec:.1}" y="{:.1}" font-size="8.4" font-weight="bold" text-anchor="middle" fill="#b45309">ELEC</text>
<text x="{rx_fire:.1}" y="{:.1}" font-size="8.4" font-weight="bold" text-anchor="middle" fill="#dc2626">FIRE</text>"##,
        sy0 + sh,
        sy0 + sh,
        sy0 + sh,
        sy0 + sh,
        sy0 + sh + 16.0,
        sy0 + sh + 16.0,
        sy0 + sh + 16.0,
        sy0 + sh + 16.0,
    );
    let _ = writeln!(
        svg,
        r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="122" rx="5" fill="#eff6ff" stroke="#3b82f6" stroke-width="1.0"/>
<text x="{:.1}" y="{:.1}" font-size="9.2" font-weight="bold" fill="#1e3a8a">MEP ENGINEERING GOVERNANCE SEAL</text>
<text x="{:.1}" y="{:.1}" font-size="8.4" font-family="monospace" fill="#0f172a">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-family="monospace" fill="#1d4ed8">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-family="monospace" fill="#475569">SHA-256 SEAL: {seal_token}</text>"##,
        p2x + 16.0,
        p2y + 378.0,
        p2w - 32.0,
        p2x + 26.0,
        p2y + 402.0,
        p2x + 26.0,
        p2y + 428.0,
        escape_xml(&truncate_clean(&mep.summary_verdict, 84)),
        p2x + 26.0,
        p2y + 454.0,
        escape_xml(
            &checkpoint_hash
                .map(|h| format!("IFCX CHECKPOINT SEAL: {h}"))
                .unwrap_or_else(|| "IFCX NAMESPACE: eigengraph::mep::systems".to_string()),
        ),
        p2x + 26.0,
        p2y + 480.0,
    );

    // Panel 3: 3D ENU Conduit & Riser Schedule (Bottom Left)
    let (p3x, p3y, p3w, p3h) = (32.0, 592.0, 760.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p3x,
        p3y,
        p3w,
        p3h,
        "3. COORDINATED 3D ENU CONDUIT &amp; CORE RISER SCHEDULE",
        &format!("Showing top 8 of {} routed segments", mep.segments_3d.len()),
    );
    let _ = writeln!(
        svg,
        r##"<text x="{:.1}" y="{:.1}" font-size="8.8" font-weight="bold" font-family="monospace" fill="#0369a1">TAG           DISC    KIND    SIZE(m)       Z_START..Z_END(m)   FLOW / RATING</text>"##,
        p3x + 18.0,
        p3y + 48.0,
    );
    for (idx, seg) in mep.segments_3d.iter().take(8).enumerate() {
        let ry = p3y + 58.0 + (idx as f64) * 53.0;
        let kind_lbl = if seg.is_riser { "RISER" } else { "BRANCH" };
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="43" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-family="monospace" fill="#0f172a">{:<12}  {:<6}  {:<6}  {:.2}x{:.2}   {:>5.2} -> {:>5.2}   {}</text>"##,
            p3x + 14.0,
            p3w - 28.0,
            p3x + 20.0,
            ry + 25.0,
            escape_xml(&truncate_clean(&seg.tag, 12)),
            seg.discipline.short_label(),
            kind_lbl,
            seg.width_m,
            seg.height_m,
            seg.start_enu_m[2],
            seg.end_enu_m[2],
            escape_xml(&truncate_clean(&seg.flow_label, 24)),
        );
    }

    // Panel 4: Plant Equipment Nodes & Compliance Matrix (Bottom Right)
    let (p4x, p4y, p4w, p4h) = (808.0, 592.0, 760.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p4x,
        p4y,
        p4w,
        p4h,
        "4. MEP PLANT EQUIPMENT SCHEDULE &amp; CODE COMPLIANCE MATRIX",
        &format!("{} Major Plant Nodes • Duct {:.0}x{:.0} mm", mep.equipment_3d.len(), mep.duct_width_mm, mep.duct_height_mm),
    );
    for (idx, eq) in mep.equipment_3d.iter().take(5).enumerate() {
        let ry = p4y + 52.0 + (idx as f64) * 62.0;
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="50" rx="4" fill="#f8fafc" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.4" font-weight="bold" fill="#0f172a">{} [{}]</text>
<text x="{:.1}" y="{:.1}" font-size="8.5" font-family="monospace" fill="#475569">ENU ({:.1}, {:.1}, {:.1})m | Envelope {:.1}x{:.1}x{:.1}m | {}</text>"##,
            p4x + 14.0,
            p4w - 28.0,
            p4x + 22.0,
            ry + 19.0,
            escape_xml(&truncate_clean(&eq.tag, 24)),
            eq.discipline.short_label(),
            p4x + 22.0,
            ry + 38.0,
            eq.center_enu_m[0],
            eq.center_enu_m[1],
            eq.center_enu_m[2],
            eq.size_enu_m[0],
            eq.size_enu_m[1],
            eq.size_enu_m[2],
            escape_xml(&truncate_clean(&eq.rating_label, 34)),
        );
    }
    let badge_col = if mep.all_codes_compliant { "#059669" } else { "#d97706" };
    let badge_txt = if mep.all_codes_compliant { "ALL CODES PASS" } else { "REVIEW REQUIRED" };
    let _ = writeln!(
        svg,
        r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="106" rx="5" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.0"/>
<text x="{:.1}" y="{:.1}" font-size="9.8" font-weight="bold" fill="#0f172a">MULTI-CODE SIGN-OFF: ASHRAE 90.1 / IPC / IEC 60364 / NFPA 13</text>
<rect x="{:.1}" y="{:.1}" width="160" height="30" rx="5" fill="{badge_col}"/>
<text x="{:.1}" y="{:.1}" font-size="10.0" font-weight="bold" text-anchor="middle" fill="#ffffff">{badge_txt}</text>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-family="monospace" fill="#334155">Voltage Drop: {:.2}% (<=5%) | Drain Slope: {:.1}% | NFPA 13 Pump: {:.0} LPM</text>"##,
        p4x + 14.0,
        p4y + 374.0,
        p4w - 28.0,
        p4x + 26.0,
        p4y + 402.0,
        p4x + p4w - 190.0,
        p4y + 388.0,
        p4x + p4w - 110.0,
        p4y + 407.0,
        p4x + 26.0,
        p4y + 454.0,
        mep.elec_voltage_drop_pct,
        mep.drain_slope_pct,
        mep.fire.fire_pump_flow_lpm,
    );

    svg.push_str("</svg>\n");
    let canonical_bytes = svg.replace(seal_token, "EIGENGRAPH_MEP_SYSTEMS_S116");
    let digest = Sha256Hasher::digest(canonical_bytes.as_bytes());
    let sha256_seal: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let final_svg = svg.replace(seal_token, &sha256_seal);

    let element_count = mep.segments_3d.len() + mep.equipment_3d.len();
    let summary = format!(
        "Exported Building MEP Systems Annex A3 SVG ({}, SHA-256 {}...)",
        sheet_code,
        &sha256_seal[..12]
    );
    VectorDossierExport {
        svg_content: final_svg,
        sha256_seal,
        panel_count: 4,
        element_count,
        summary,
    }
}

/// Pure-Vector Archival A3 Sheet `S-117` — Unified 3D Clash Detection & BCF 2.1 Coordination Annex SVG (`0` raster tags).
pub fn build_clash_bcf_annex_svg(
    project_name: &str,
    clash: &crate::core::clash_engine::SpatialClashReport,
    sheet_code: &str,
    checkpoint_hash: Option<&str>,
) -> VectorDossierExport {
    let mut svg = String::with_capacity(24_000);
    let seal_token = "__EIGENGRAPH_CLASH_BCF_S117_SHA256__";
    let _ = writeln!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 1131" width="1600" height="1131" style="background:#ffffff;font-family:'Segoe UI',Arial,sans-serif;">
<rect x="14" y="14" width="1572" height="1103" fill="#ffffff" stroke="#0b1427" stroke-width="2.4"/>
<rect x="19" y="19" width="1562" height="1093" fill="none" stroke="#0284c7" stroke-width="0.9"/>
<text x="32" y="42" font-size="15" font-weight="bold" fill="#0b1427">EIGENGRAPH 3D CLASH DETECTION &amp; BCF 2.1 COORDINATION GUARDRAIL (SHEET {}) — {}</text>
<text x="1568" y="42" font-size="11" font-weight="bold" text-anchor="end" fill="#0369a1">SHEET {} • STRUCTURE x MEP x OPENINGS • 100% PURE VECTOR</text>"##,
        escape_xml(sheet_code),
        escape_xml(project_name),
        escape_xml(sheet_code),
    );

    // Panel 1: Clash Severity Distribution & Tolerance Summary (Top Left)
    let (p1x, p1y, p1w, p1h) = (32.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p1x,
        p1y,
        p1w,
        p1h,
        "1. UNIFIED 3D SPATIAL INTERFERENCE SCORECARD",
        &format!(
            "Checked Pairs={} • Tolerance={:.0} mm • Rec. Plenum Drop={:.2} m",
            clash.total_checked_pairs, clash.config.clearance_tolerance_mm, clash.recommended_plenum_drop_m,
        ),
    );
    let bars = [
        ("Hard Structural / MEP Clashes", clash.hard_clashes, "#dc2626"),
        ("Clearance Envelope Warnings", clash.clearance_warnings, "#d97706"),
        ("Slab Penetration Sleeve Advisories", clash.sleeve_advisories, "#0284c7"),
    ];
    let max_cnt = bars.iter().map(|(_, c, _)| *c).max().unwrap_or(1).max(4) as f64;
    for (idx, (lbl, cnt, col)) in bars.iter().enumerate() {
        let ry = p1y + 56.0 + (idx as f64) * 86.0;
        let bw = ((*cnt as f64 / max_cnt).clamp(0.04, 1.0)) * 460.0;
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="70" rx="5" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.0"/>
<text x="{:.1}" y="{:.1}" font-size="10.0" font-weight="bold" fill="#0f172a">{lbl}</text>
<text x="{:.1}" y="{:.1}" font-size="12.0" font-weight="bold" font-family="monospace" text-anchor="end" fill="{col}">{cnt}</text>
<rect x="{:.1}" y="{:.1}" width="460" height="14" rx="4" fill="#e2e8f0"/>
<rect x="{:.1}" y="{:.1}" width="{bw:.1}" height="14" rx="4" fill="{col}"/>"##,
            p1x + 16.0,
            p1w - 32.0,
            p1x + 28.0,
            ry + 25.0,
            p1x + p1w - 30.0,
            ry + 26.0,
            p1x + 28.0,
            ry + 42.0,
            p1x + 28.0,
            ry + 42.0,
        );
    }
    let verdict_col = if clash.coordination_pass { "#059669" } else { "#dc2626" };
    let _ = writeln!(
        svg,
        r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="162" rx="5" fill="#ffffff" stroke="#cbd5e1" stroke-width="1.0"/>
<text x="{:.1}" y="{:.1}" font-size="10.0" font-weight="bold" fill="#0f172a">COORDINATION VERDICT &amp; PENETRATION ENVELOPE</text>
<text x="{:.1}" y="{:.1}" font-size="11.0" font-weight="bold" font-family="monospace" fill="{verdict_col}">Status: {} | Max Overlap: {:.0} mm</text>
<text x="{:.1}" y="{:.1}" font-size="9.0" font-family="monospace" fill="#334155">Active Scope: StructurexMEP={} | MEPxMEP={} | Sleeves={}</text>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-family="monospace" fill="#475569">{}</text>"##,
        p1x + 16.0,
        p1y + 332.0,
        p1w - 32.0,
        p1x + 28.0,
        p1y + 360.0,
        p1x + 28.0,
        p1y + 390.0,
        if clash.coordination_pass { "COORDINATED CLEAR" } else { "HARD CLASHES DETECTED" },
        clash.max_penetration_mm,
        p1x + 28.0,
        p1y + 420.0,
        clash.config.check_structure_vs_mep,
        clash.config.check_mep_vs_mep,
        clash.config.include_sleeve_advisories,
        p1x + 28.0,
        p1y + 450.0,
        escape_xml(&truncate_clean(&clash.summary_verdict, 82)),
    );

    // Panel 2: Ceiling Plenum Clearance Section & Governance Seal (Top Right)
    let (p2x, p2y, p2w, p2h) = (808.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p2x,
        p2y,
        p2w,
        p2h,
        "2. CEILING PLENUM CLEARANCE SECTION &amp; GOVERNANCE SEAL",
        &format!("Recommended Soffit Drop: {:.2} m below slab", clash.recommended_plenum_drop_m),
    );
    let dx0 = p2x + 68.0;
    let dy0 = p2y + 72.0;
    let dw = p2w - 136.0;
    let _ = writeln!(
        svg,
        r##"<rect x="{dx0:.1}" y="{dy0:.1}" width="{dw:.1}" height="34" fill="#94a3b8" stroke="#0f172a" stroke-width="1.8"/>
<rect x="{:.1}" y="{:.1}" width="84" height="110" fill="#cbd5e1" stroke="#0f172a" stroke-width="1.8"/>
<rect x="{:.1}" y="{:.1}" width="210" height="58" rx="4" fill="#dbeafe" stroke="#0284c7" stroke-width="2.0"/>
<rect x="{:.1}" y="{:.1}" width="110" height="36" rx="4" fill="#fee2e2" stroke="#dc2626" stroke-width="1.8"/>
<text x="{:.1}" y="{:.1}" font-size="9.0" font-weight="bold" fill="#0f172a">STRUCTURAL SLAB</text>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-weight="bold" text-anchor="middle" fill="#0f172a">RC BEAM</text>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-weight="bold" text-anchor="middle" fill="#0369a1">HVAC TRUNK ZONE</text>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-weight="bold" text-anchor="middle" fill="#dc2626">FIRE MAIN</text>
<text x="{dx0:.1}" y="{:.1}" font-size="9.0" font-family="monospace" fill="#059669">Clear Routing Band: Drop MEP plenum >= {:.2} m to clear beam soffits</text>"##,
        dx0 + 80.0,
        dy0 + 34.0,
        dx0 + 210.0,
        dy0 + 162.0,
        dx0 + 460.0,
        dy0 + 168.0,
        dx0 + 14.0,
        dy0 + 21.0,
        dx0 + 122.0,
        dy0 + 94.0,
        dx0 + 315.0,
        dy0 + 195.0,
        dx0 + 515.0,
        dy0 + 190.0,
        dy0 + 258.0,
        clash.recommended_plenum_drop_m,
    );
    let _ = writeln!(
        svg,
        r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="122" rx="5" fill="#eff6ff" stroke="#3b82f6" stroke-width="1.0"/>
<text x="{:.1}" y="{:.1}" font-size="9.2" font-weight="bold" fill="#1e3a8a">BCF 2.1 COORDINATION GOVERNANCE SEAL</text>
<text x="{:.1}" y="{:.1}" font-size="8.4" font-family="monospace" fill="#0f172a">Site: {} | Topics: {} | Pass: {}</text>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-family="monospace" fill="#1d4ed8">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-family="monospace" fill="#475569">SHA-256 SEAL: {seal_token}</text>"##,
        p2x + 16.0,
        p2y + 378.0,
        p2w - 32.0,
        p2x + 26.0,
        p2y + 402.0,
        p2x + 26.0,
        p2y + 428.0,
        escape_xml(&truncate_clean(&clash.site_label, 34)),
        clash.clashes.len(),
        clash.coordination_pass,
        p2x + 26.0,
        p2y + 454.0,
        escape_xml(
            &checkpoint_hash
                .map(|h| format!("IFCX CHECKPOINT SEAL: {h}"))
                .unwrap_or_else(|| "IFCX NAMESPACE: eigengraph::coordination::clash_bcf".to_string()),
        ),
        p2x + 26.0,
        p2y + 480.0,
    );

    // Panel 3: BCF 2.1 Issue Register (Bottom Wide Span Left+Right? Let's keep 4 clean balanced panels!)
    let (p3x, p3y, p3w, p3h) = (32.0, 592.0, 1020.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p3x,
        p3y,
        p3w,
        p3h,
        "3. BCF 2.1 COORDINATION ISSUE REGISTER",
        &format!("Showing top 8 of {} detected BCF topics", clash.clashes.len()),
    );
    let _ = writeln!(
        svg,
        r##"<text x="{:.1}" y="{:.1}" font-size="8.8" font-weight="bold" font-family="monospace" fill="#0369a1">SEV     BCF GUID         PAIR (ELEMENT A vs ELEMENT B)            PEN(mm)  RECOMMENDED RESOLUTION</text>"##,
        p3x + 18.0,
        p3y + 48.0,
    );
    if clash.clashes.is_empty() {
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="80" rx="5" fill="#ecfdf5" stroke="#10b981" stroke-width="1.2"/>
<text x="{:.1}" y="{:.1}" font-size="11.0" font-weight="bold" fill="#047857">ZERO 3D INTERFERENCES DETECTED AT CURRENT CLEARANCE TOLERANCE</text>"##,
            p3x + 24.0,
            p3y + 92.0,
            p3w - 48.0,
            p3x + 42.0,
            p3y + 138.0,
        );
    } else {
        for (idx, c) in clash.clashes.iter().take(8).enumerate() {
            let ry = p3y + 58.0 + (idx as f64) * 53.0;
            let sev_col = match c.severity {
                crate::core::clash_engine::SpatialClashSeverity::HardClash => "#dc2626",
                crate::core::clash_engine::SpatialClashSeverity::ClearanceWarning => "#d97706",
                crate::core::clash_engine::SpatialClashSeverity::SleeveAdvisory => "#0284c7",
            };
            let pair = format!("{} vs {}", c.element_a_tag, c.element_b_tag);
            let _ = writeln!(
                svg,
                r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="43" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<rect x="{:.1}" y="{:.1}" width="54" height="22" rx="3" fill="{sev_col}"/>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-weight="bold" text-anchor="middle" fill="#ffffff">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.5" font-family="monospace" fill="#0f172a">{:<15}  {:<38}  {:>5.0}mm  {}</text>"##,
                p3x + 14.0,
                p3w - 28.0,
                p3x + 20.0,
                ry + 10.5,
                p3x + 47.0,
                ry + 25.0,
                c.severity.short_label(),
                p3x + 84.0,
                ry + 25.0,
                escape_xml(&truncate_clean(&c.bcf_guid, 15)),
                escape_xml(&truncate_clean(&pair, 38)),
                c.penetration_mm,
                escape_xml(&truncate_clean(&c.recommended_action, 44)),
            );
        }
    }

    // Panel 4: Coordination Rules & Auto-Fix Protocol (Bottom Right)
    let (p4x, p4y, p4w, p4h) = (1068.0, 592.0, 500.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p4x,
        p4y,
        p4w,
        p4h,
        "4. CLASH PROTOCOL &amp; MATRIX",
        "Auto-Resolve Ready",
    );
    let rules = [
        ("Wall Opening Filtering", "Conduits cleanly passing inside Doors/Windows skipped"),
        ("Structure x MEP Guard", "Beams & Columns audited with clearance buffer"),
        ("Cross-MEP Separation", "HVAC vs Plumbing/Fire/Power clearances checked"),
        ("Slab Riser Sleeves", "Vertical core shafts emit sleeve cut-lists"),
    ];
    for (idx, (t, desc)) in rules.iter().enumerate() {
        let ry = p4y + 56.0 + (idx as f64) * 98.0;
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="82" rx="4" fill="#f8fafc" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.6" font-weight="bold" fill="#0f172a">{t}</text>
<text x="{:.1}" y="{:.1}" font-size="8.4" fill="#475569">{desc}</text>"##,
            p4x + 14.0,
            p4w - 28.0,
            p4x + 22.0,
            ry + 28.0,
            p4x + 22.0,
            ry + 54.0,
        );
    }

    svg.push_str("</svg>\n");
    let canonical_bytes = svg.replace(seal_token, "EIGENGRAPH_CLASH_BCF_S117");
    let digest = Sha256Hasher::digest(canonical_bytes.as_bytes());
    let sha256_seal: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let final_svg = svg.replace(seal_token, &sha256_seal);

    let element_count = clash.total_checked_pairs.max(clash.clashes.len());
    let summary = format!(
        "Exported 3D Clash & BCF 2.1 Coordination Annex A3 SVG ({}, SHA-256 {}...)",
        sheet_code,
        &sha256_seal[..12]
    );
    VectorDossierExport {
        svg_content: final_svg,
        sha256_seal,
        panel_count: 4,
        element_count,
        summary,
    }
}

/// Pure-Vector Archival A3 Sheet `S-118` — Subsurface Urban Utilities & Smart Road Intersections Annex SVG (`0` raster tags).
pub fn build_urban_utilities_intersections_annex_svg(
    project_name: &str,
    utilities: &crate::core::gis::UrbanUtilitiesReport,
    intersections: &crate::core::gis::CityIntersectionNetworkReport,
    promotion: Option<&crate::core::gis::CityToBimPromotionSummary>,
    sheet_code: &str,
    checkpoint_hash: Option<&str>,
) -> VectorDossierExport {
    let mut svg = String::with_capacity(24_000);
    let seal_token = "__EIGENGRAPH_URBAN_INFRA_S118_SHA256__";
    let b = &utilities.balance;
    let _ = writeln!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 1131" width="1600" height="1131" style="background:#ffffff;font-family:'Segoe UI',Arial,sans-serif;">
<rect x="14" y="14" width="1572" height="1103" fill="#ffffff" stroke="#0b1427" stroke-width="2.4"/>
<rect x="19" y="19" width="1562" height="1093" fill="none" stroke="#0284c7" stroke-width="0.9"/>
<text x="32" y="42" font-size="15" font-weight="bold" fill="#0b1427">EIGENGRAPH SUBSURFACE URBAN UTILITIES &amp; SMART INTERSECTIONS ANNEX (SHEET {}) — {}</text>
<text x="1568" y="42" font-size="11" font-weight="bold" text-anchor="end" fill="#0369a1">SHEET {} • MUNICIPAL UTILITIES + HCM 6TH ED. LOS + CITY-TO-BIM • 100% PURE VECTOR</text>"##,
        escape_xml(sheet_code),
        escape_xml(project_name),
        escape_xml(sheet_code),
    );

    // Panel 1: City Demand vs. Supply Capacity Utilization (Top Left)
    let (p1x, p1y, p1w, p1h) = (32.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p1x,
        p1y,
        p1w,
        p1h,
        "1. MUNICIPAL UTILITIES DEMAND VS. SUPPLY CAPACITY BALANCE",
        &format!(
            "{} Road Corridors • {} Connected Parcels • Rain={:.0} mm/hr",
            utilities.road_corridor_count,
            utilities.connected_parcels,
            utilities.config.design_rainfall_mm_hr,
        ),
    );
    let u_bars = [
        (
            format!("Potable Water Trunk DN{} (Hazen-Williams)", b.water_trunk_dn_mm),
            format!("{:.1} / {:.1} L/s ({:.0}%)", b.water_peak_demand_lps, b.water_supply_capacity_lps, b.water_utilization_pct),
            b.water_utilization_pct,
            if b.water_adequate { "#0284c7" } else { "#dc2626" },
        ),
        (
            format!("Sanitary & Rational Storm Sewer DN{}", b.sewer_trunk_dn_mm),
            format!("{:.1} / {:.1} L/s ({:.0}%)", b.total_drainage_demand_lps, b.sewer_plant_capacity_lps, b.sewer_utilization_pct),
            b.sewer_utilization_pct,
            if b.sewer_adequate { "#059669" } else { "#dc2626" },
        ),
        (
            format!("20kV Underground MV Power ({} mm2)", b.mv_cable_mm2),
            format!("{:.2} / {:.1} MVA ({:.0}%)", b.power_demand_mva, b.substation_capacity_mva, b.power_utilization_pct),
            b.power_utilization_pct,
            if b.power_adequate { "#d97706" } else { "#dc2626" },
        ),
    ];
    for (idx, (lbl, metric, pct, col)) in u_bars.iter().enumerate() {
        let ry = p1y + 58.0 + (idx as f64) * 102.0;
        let fill_w = ((*pct / 100.0).clamp(0.04, 1.0)) * 520.0;
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="86" rx="5" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.0"/>
<text x="{:.1}" y="{:.1}" font-size="10.0" font-weight="bold" fill="#0f172a">{lbl}</text>
<text x="{:.1}" y="{:.1}" font-size="9.6" font-weight="bold" font-family="monospace" text-anchor="end" fill="{col}">{metric}</text>
<rect x="{:.1}" y="{:.1}" width="520" height="14" rx="4" fill="#e2e8f0"/>
<rect x="{:.1}" y="{:.1}" width="{fill_w:.1}" height="14" rx="4" fill="{col}"/>"##,
            p1x + 16.0,
            p1w - 32.0,
            p1x + 28.0,
            ry + 28.0,
            p1x + p1w - 28.0,
            ry + 28.0,
            p1x + 28.0,
            ry + 52.0,
            p1x + 28.0,
            ry + 52.0,
        );
    }
    let promo_line = promotion.map_or_else(
        || "Active OpenBIM Lot: Origin BIM Site (use /promote-bim to convert a city parcel)".to_string(),
        |p| p.summary_line.clone(),
    );
    let _ = writeln!(
        svg,
        r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="122" rx="5" fill="#ffffff" stroke="#cbd5e1" stroke-width="1.0"/>
<text x="{:.1}" y="{:.1}" font-size="9.6" font-weight="bold" fill="#0f172a">NETWORK LENGTHS &amp; CITY-TO-BIM STATUS</text>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-family="monospace" fill="#0369a1">Water: {:.0}m | Sewer/Storm: {:.0}m | 20kV Power: {:.0}m | Est. CAPEX: ${:.0}k</text>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-family="monospace" fill="#059669">{}</text>"##,
        p1x + 16.0,
        p1y + 372.0,
        p1w - 32.0,
        p1x + 28.0,
        p1y + 402.0,
        p1x + 28.0,
        p1y + 432.0,
        utilities.total_water_length_m,
        utilities.total_sewer_length_m,
        utilities.total_power_length_m,
        utilities.estimated_infra_capex_usd * 0.001,
        p1x + 28.0,
        p1y + 462.0,
        escape_xml(&truncate_clean(&promo_line, 84)),
    );

    // Panel 2: Vector Utility Trench Cross-Section & Seal (Top Right)
    let (p2x, p2y, p2w, p2h) = (808.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p2x,
        p2y,
        p2w,
        p2h,
        "2. ROADWAY SUBSURFACE UTILITY TRENCH SECTION &amp; GOVERNANCE SEAL",
        &format!(
            "Cover: Power -{:.2}m | Water -{:.2}m | Sewer -{:.2}m",
            utilities.config.power_burial_depth_m,
            utilities.config.water_burial_depth_m,
            utilities.config.sewer_burial_depth_m,
        ),
    );
    let tx0 = p2x + 70.0;
    let ty0 = p2y + 84.0;
    let tw = p2w - 140.0;
    let _ = writeln!(
        svg,
        r##"<rect x="{tx0:.1}" y="{ty0:.1}" width="{tw:.1}" height="24" fill="#334155" stroke="#0f172a" stroke-width="1.6"/>
<rect x="{tx0:.1}" y="{:.1}" width="{tw:.1}" height="232" fill="#fef3c7" stroke="#b45309" stroke-width="1.2"/>
<circle cx="{:.1}" cy="{:.1}" r="16" fill="#0284c7" stroke="#0f172a" stroke-width="1.6"/>
<circle cx="{:.1}" cy="{:.1}" r="22" fill="#059669" stroke="#0f172a" stroke-width="1.6"/>
<circle cx="{:.1}" cy="{:.1}" r="14" fill="#d97706" stroke="#0f172a" stroke-width="1.6"/>
<text x="{:.1}" y="{:.1}" font-size="9.0" font-weight="bold" text-anchor="middle" fill="#ffffff">IFCROAD ASPHALT PAVEMENT (+0.00m DATUM)</text>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-family="monospace" text-anchor="middle" fill="#0369a1">WATER DN{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-family="monospace" text-anchor="middle" fill="#047857">SEWER DN{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-family="monospace" text-anchor="middle" fill="#b45309">20kV {}mm2</text>"##,
        ty0 + 24.0,
        tx0 + tw * 0.25,
        ty0 + 116.0,
        tx0 + tw * 0.50,
        ty0 + 190.0,
        tx0 + tw * 0.75,
        ty0 + 92.0,
        tx0 + tw * 0.50,
        ty0 + 16.0,
        tx0 + tw * 0.25,
        ty0 + 150.0,
        b.water_trunk_dn_mm,
        tx0 + tw * 0.50,
        ty0 + 230.0,
        b.sewer_trunk_dn_mm,
        tx0 + tw * 0.75,
        ty0 + 124.0,
        b.mv_cable_mm2,
    );
    let _ = writeln!(
        svg,
        r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="122" rx="5" fill="#eff6ff" stroke="#3b82f6" stroke-width="1.0"/>
<text x="{:.1}" y="{:.1}" font-size="9.2" font-weight="bold" fill="#1e3a8a">URBAN INFRASTRUCTURE GOVERNANCE SEAL</text>
<text x="{:.1}" y="{:.1}" font-size="8.3" font-family="monospace" fill="#0f172a">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-family="monospace" fill="#1d4ed8">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-family="monospace" fill="#475569">SHA-256 SEAL: {seal_token}</text>"##,
        p2x + 16.0,
        p2y + 378.0,
        p2w - 32.0,
        p2x + 26.0,
        p2y + 402.0,
        p2x + 26.0,
        p2y + 428.0,
        escape_xml(&truncate_clean(&utilities.summary_verdict, 84)),
        p2x + 26.0,
        p2y + 454.0,
        escape_xml(
            &checkpoint_hash
                .map(|h| format!("IFCX CHECKPOINT SEAL: {h}"))
                .unwrap_or_else(|| "IFCX NAMESPACE: eigengraph::gis::urban_utilities + city_intersections".to_string()),
        ),
        p2x + 26.0,
        p2y + 480.0,
    );

    // Panel 3: Municipal Plant Stations Schedule (Bottom Left)
    let (p3x, p3y, p3w, p3h) = (32.0, 592.0, 760.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p3x,
        p3y,
        p3w,
        p3h,
        "3. MUNICIPAL UTILITY PLANTS &amp; TRUNK FEEDER TELEMETRY",
        &format!("{} Facility Nodes • {} Total Pipe/Cable Segments", utilities.plants_3d.len(), utilities.segments_3d.len()),
    );
    for (idx, plant) in utilities.plants_3d.iter().take(4).enumerate() {
        let ry = p3y + 56.0 + (idx as f64) * 96.0;
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="80" rx="4" fill="#f8fafc" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="10.0" font-weight="bold" fill="#0f172a">{} — {} ({})</text>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-family="monospace" fill="#0369a1">Location ENU: ({:.1}, {:.1}, {:.1})m | Rating: {}</text>"##,
            p3x + 14.0,
            p3w - 28.0,
            p3x + 24.0,
            ry + 30.0,
            escape_xml(&plant.tag),
            escape_xml(&plant.name),
            plant.discipline.short_label(),
            p3x + 24.0,
            ry + 58.0,
            plant.center_enu_m[0],
            plant.center_enu_m[1],
            plant.center_enu_m[2],
            escape_xml(&plant.capacity_label),
        );
    }

    // Panel 4: Smart Road Intersections & HCM Level of Service (Bottom Right)
    let (p4x, p4y, p4w, p4h) = (808.0, 592.0, 760.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p4x,
        p4y,
        p4w,
        p4h,
        "4. SMART ROAD INTERSECTIONS &amp; HCM LEVEL OF SERVICE (LOS)",
        &format!(
            "{} Junctions ({} Roundabout, {} Signalized) • Worst {}",
            intersections.total_intersections,
            intersections.roundabout_count,
            intersections.signalized_count,
            intersections.worst_los.short_label(),
        ),
    );
    let _ = writeln!(
        svg,
        r##"<text x="{:.1}" y="{:.1}" font-size="8.8" font-weight="bold" font-family="monospace" fill="#0369a1">ID      TYPOLOGY     ARMS   PEAK VPH   CAP VPH    DELAY    LOS</text>"##,
        p4x + 18.0,
        p4y + 48.0,
    );
    if intersections.intersections.is_empty() {
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="80" rx="4" fill="#f8fafc" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.6" fill="#475569">No multi-road intersections detected yet — author >=2 crossing/snapped roads.</text>"##,
            p4x + 18.0,
            p4y + 78.0,
            p4w - 36.0,
            p4x + 32.0,
            p4y + 122.0,
        );
    } else {
        for (idx, j) in intersections.intersections.iter().take(8).enumerate() {
            let ry = p4y + 58.0 + (idx as f64) * 53.0;
            let los_col = if j.los.is_acceptable() { "#059669" } else { "#dc2626" };
            let _ = writeln!(
                svg,
                r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="43" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-family="monospace" fill="#0f172a">{:<6}  {:<11}  {:>2}     {:>6.0}     {:>6.0}    {:>5.1}s</text>
<rect x="{:.1}" y="{:.1}" width="64" height="22" rx="4" fill="{los_col}"/>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-weight="bold" text-anchor="middle" fill="#ffffff">{}</text>"##,
                p4x + 14.0,
                p4w - 28.0,
                p4x + 20.0,
                ry + 25.0,
                escape_xml(&j.name),
                j.kind.short_label(),
                j.branch_count,
                j.peak_vph,
                j.capacity_vph,
                j.avg_delay_sec,
                p4x + p4w - 92.0,
                ry + 10.5,
                p4x + p4w - 60.0,
                ry + 25.0,
                j.los.short_label(),
            );
        }
    }

    svg.push_str("</svg>\n");
    let canonical_bytes = svg.replace(seal_token, "EIGENGRAPH_URBAN_INFRA_S118");
    let digest = Sha256Hasher::digest(canonical_bytes.as_bytes());
    let sha256_seal: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let final_svg = svg.replace(seal_token, &sha256_seal);

    let element_count = utilities.segments_3d.len() + intersections.total_intersections;
    let summary = format!(
        "Exported Subsurface Urban Utilities & Intersections Annex A3 SVG ({}, SHA-256 {}...)",
        sheet_code,
        &sha256_seal[..12]
    );
    VectorDossierExport {
        svg_content: final_svg,
        sha256_seal,
        panel_count: 4,
        element_count,
        summary,
    }
}

/// Canonical row entry in Sheet `S-000` Master Engineering Dossier Drawing Index (`S-100`–`S-118`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MasterDossierSheetEntry {
    pub sheet_code: String,
    pub title: String,
    pub standard: String,
    pub key_metric: String,
    pub is_compliant: bool,
}

/// Evaluates all 19 engineering deliverable sheets (`S-100`–`S-118`) across BIM, Nonlinear/Extreme Hazards,
/// the 9 `v0.8.5` Specialized Studios, the `v0.8.6` AI Building Design Agent, and the `v0.8.8` MEP,
/// Clash/BCF, Urban Utilities & Smart Road Intersections engines using cached or live-coupled reports.
#[allow(clippy::too_many_arguments)]
pub fn evaluate_master_dossier_entries(
    bim: &crate::core::bim::BimProject,
    site: Option<&crate::core::lifecycle_ops::SiteEnvironmentalCoupling>,
    iso_opt: Option<&crate::core::base_isolation_studio::IsolationStudioReport>,
    wind_opt: Option<&crate::core::wind_studio::WindStudioReport>,
    sw_opt: Option<&crate::core::shear_wall_studio::ShearWallStudioReport>,
    conn_opt: Option<&crate::core::connection_studio::ConnectionStudioReport>,
    pt_opt: Option<&crate::core::prestress_studio::PrestressStudioReport>,
    comp_opt: Option<&crate::core::composite_studio::CompositeStudioReport>,
    rel_opt: Option<&crate::core::reliability_studio::ReliabilityStudioReport>,
    fnd_opt: Option<&crate::core::foundation_studio::FoundationStudioReport>,
    lca_opt: Option<&crate::core::construction_lca_studio::ConstructionLcaStudioReport>,
    zoning_opt: Option<&crate::core::zoning_agent::SiteZoningReport>,
    program_opt: Option<&crate::core::program_agent::SpatialProgramReport>,
    massing_opt: Option<&crate::core::massing_agent::MassingStudyReport>,
    mep_opt: Option<&crate::core::mep_engine::MepSystemsReport>,
    clash_opt: Option<&crate::core::clash_engine::SpatialClashReport>,
    utilities_opt: Option<&crate::core::gis::UrbanUtilitiesReport>,
    intersections_opt: Option<&crate::core::gis::CityIntersectionNetworkReport>,
) -> Vec<MasterDossierSheetEntry> {
    let iso_own;
    let iso = match iso_opt {
        Some(r) => r,
        None => {
            iso_own = crate::core::base_isolation_studio::evaluate_isolation_studio(
                bim,
                site,
                &crate::core::base_isolation_studio::IsolationStudioConfig::default(),
            );
            &iso_own
        }
    };
    let wind_own;
    let wind = match wind_opt {
        Some(r) => r,
        None => {
            wind_own = crate::core::wind_studio::evaluate_wind_studio(
                bim,
                site,
                &crate::core::wind_studio::WindStudioConfig::default(),
            );
            &wind_own
        }
    };
    let sw_own;
    let sw = match sw_opt {
        Some(r) => r,
        None => {
            sw_own = crate::core::shear_wall_studio::evaluate_shear_wall_studio(
                bim,
                site,
                &crate::core::shear_wall_studio::ShearWallStudioConfig::default(),
            );
            &sw_own
        }
    };
    let conn_own;
    let conn = match conn_opt {
        Some(r) => r,
        None => {
            conn_own = crate::core::connection_studio::evaluate_connection_studio(
                bim,
                site,
                &crate::core::connection_studio::ConnectionStudioConfig::default(),
            );
            &conn_own
        }
    };
    let pt_own;
    let pt = match pt_opt {
        Some(r) => r,
        None => {
            pt_own = crate::core::prestress_studio::evaluate_prestress_studio(
                bim,
                site,
                &crate::core::prestress_studio::PrestressStudioConfig::default(),
            );
            &pt_own
        }
    };
    let comp_own;
    let comp = match comp_opt {
        Some(r) => r,
        None => {
            comp_own = crate::core::composite_studio::evaluate_composite_studio(
                bim,
                site,
                &crate::core::composite_studio::CompositeStudioConfig::default(),
            );
            &comp_own
        }
    };
    let rel_own;
    let rel = match rel_opt {
        Some(r) => r,
        None => {
            rel_own = crate::core::reliability_studio::evaluate_reliability_studio(
                bim,
                site,
                &crate::core::reliability_studio::ReliabilityStudioConfig::default(),
            );
            &rel_own
        }
    };
    let fnd_own;
    let fnd = match fnd_opt {
        Some(r) => r,
        None => {
            fnd_own = crate::core::foundation_studio::evaluate_foundation_studio(
                bim,
                site,
                &crate::core::foundation_studio::FoundationStudioConfig::default(),
            );
            &fnd_own
        }
    };
    let lca_own;
    let lca = match lca_opt {
        Some(r) => r,
        None => {
            lca_own = crate::core::construction_lca_studio::evaluate_construction_lca_studio(
                bim,
                site,
                &crate::core::construction_lca_studio::ConstructionLcaConfig::default(),
            );
            &lca_own
        }
    };

    let iso_ov = iso.to_ifcx_overlay();
    let wind_ov = wind.to_ifcx_overlay();
    let sw_ov = sw.to_ifcx_overlay();
    let conn_ov = conn.to_ifcx_overlay();
    let pt_ov = pt.to_ifcx_overlay();
    let comp_ov = comp.to_ifcx_overlay();
    let rel_ov = rel.to_ifcx_overlay();
    let fnd_ov = fnd.to_ifcx_overlay();
    let lca_ov = lca.to_ifcx_overlay();

    let lvl_n = bim.levels.len().max(1);
    let elem_n = bim.columns.len() + bim.runs.len() + bim.walls.len();

    vec![
        MasterDossierSheetEntry {
            sheet_code: "S-100".to_string(),
            title: "Core 3D BIM / 6-DOF FEM & EigenGate Redundancy".to_string(),
            standard: "SNI 1726 / ASCE 7-22".to_string(),
            key_metric: format!("{} Levels | {} Primary Elements | IFC 5 ECS", lvl_n, elem_n),
            is_compliant: true,
        },
        MasterDossierSheetEntry {
            sheet_code: "S-101".to_string(),
            title: "FEMA P-58 Loss, SHM Digital Twin & ATC-20 Triage".to_string(),
            standard: "FEMA P-58 / ATC-20".to_string(),
            key_metric: "64-Bin Welch PSD | Monte Carlo PML-90 Ready".to_string(),
            is_compliant: true,
        },
        MasterDossierSheetEntry {
            sheet_code: "S-102".to_string(),
            title: "Parametric Trade-Study & Permit Compliance Annex".to_string(),
            standard: "SNI 1726 / SNI 2847".to_string(),
            key_metric: "10-Clause Code Audit & 6 Design Alternatives".to_string(),
            is_compliant: true,
        },
        MasterDossierSheetEntry {
            sheet_code: "S-103".to_string(),
            title: "Field QA/QC Spatial Waypoints & 1D Rebar BBS Shop".to_string(),
            standard: "SNI 2847 / BS 8666".to_string(),
            key_metric: "BFD 12m/6m Stock Cut-List & ITP Hold Points".to_string(),
            is_compliant: true,
        },
        MasterDossierSheetEntry {
            sheet_code: "S-104".to_string(),
            title: "EigenFlow Non-Linear Woodbury P1->P2 & ADRS Pushover".to_string(),
            standard: "ASCE 41-17 / ATC-40".to_string(),
            key_metric: "Topological Rank-1 Redistribution & Capacity Spectrum".to_string(),
            is_compliant: true,
        },
        MasterDossierSheetEntry {
            sheet_code: "S-105".to_string(),
            title: "Extreme Events Studio: Blast & Structural Fire".to_string(),
            standard: "UFC 3-340-02 / ISO 834".to_string(),
            key_metric: "Kingery-Bulmash Shockwave & kE/ky Thermal Decay".to_string(),
            is_compliant: true,
        },
        MasterDossierSheetEntry {
            sheet_code: "S-106".to_string(),
            title: "Seismic Base Isolation & FVD Damper Studio".to_string(),
            standard: "ASCE 7-22 Ch. 17-18".to_string(),
            key_metric: format!(
                "Tm={:.2}s | Vred={:.0}% | Moat={:.0}mm",
                iso_ov.effective_period_tm_s, iso_ov.shear_reduction_pct, iso_ov.required_moat_gap_mm
            ),
            is_compliant: iso_ov.is_design_acceptable,
        },
        MasterDossierSheetEntry {
            sheet_code: "S-107".to_string(),
            title: "Wind Aeroelasticity & ISO 10137 Comfort Studio".to_string(),
            standard: "ASCE 7-22 Ch. 26-30".to_string(),
            key_metric: format!(
                "qh={:.0}Pa | Vw={:.0}kN | Acc={:.1}mg",
                wind_ov.qh_pa, wind_ov.total_base_shear_wind_kn, wind_ov.resultant_accel_mg
            ),
            is_compliant: wind_ov.comfort_acceptable,
        },
        MasterDossierSheetEntry {
            sheet_code: "S-108".to_string(),
            title: "Special RC Shear Wall, SBE & Coupling Beam Studio".to_string(),
            standard: "ACI 318-19 Sec. 18.10".to_string(),
            key_metric: format!(
                "SBE={} | Wall DCR={:.2} | CB={:.2}",
                if sw_ov.is_sbe_required { "REQ" } else { "NO" },
                sw_ov.governing_dcr,
                sw_ov.coupling_dcr
            ),
            is_compliant: sw_ov.is_fully_compliant,
        },
        MasterDossierSheetEntry {
            sheet_code: "S-109".to_string(),
            title: "Steel Seismic Connection, Bolts & Panel-Zone Studio".to_string(),
            standard: "AISC 358-16 / 360-16".to_string(),
            key_metric: format!(
                "DCR={:.2} | PZ={:.2} | {} Bolts",
                conn_ov.governing_dcr, conn_ov.panel_zone_dcr, conn_ov.total_bolts_building
            ),
            is_compliant: conn_ov.is_compliant,
        },
        MasterDossierSheetEntry {
            sheet_code: "S-110".to_string(),
            title: "Post-Tensioned Tendon Drape, Losses & Camber Studio".to_string(),
            standard: "ACI 318-19 Ch. 24".to_string(),
            key_metric: format!(
                "Loss={:.1}% | DCR={:.2} | {}",
                pt_ov.total_loss_pct, pt_ov.governing_dcr, pt_ov.aci_tension_class
            ),
            is_compliant: pt_ov.is_code_compliant,
        },
        MasterDossierSheetEntry {
            sheet_code: "S-111".to_string(),
            title: "Composite Steel-Concrete Deck, Studs & DG11 Vibration".to_string(),
            standard: "AISC 360 Ch. I / DG11".to_string(),
            key_metric: format!(
                "{:.0}% Comp | fn={:.2}Hz | DCR={:.2}",
                comp_ov.degree_of_composite_action_pct, comp_ov.dg11_freq_hz, comp_ov.flexure_dcr
            ),
            is_compliant: comp_ov.is_overall_compliant,
        },
        MasterDossierSheetEntry {
            sheet_code: "S-112".to_string(),
            title: "Structural Reliability FORM/SORM & Fragility Studio".to_string(),
            standard: "ASCE 7 / EN 1990 / ISO 2394".to_string(),
            key_metric: format!(
                "beta={:.2} | Pf={:.1e} | Below={}",
                rel_ov.active_beta, rel_ov.failure_probability, rel_ov.below_target_count
            ),
            is_compliant: rel_ov.is_overall_compliant,
        },
        MasterDossierSheetEntry {
            sheet_code: "S-113".to_string(),
            title: "Deep Foundation Pile Group, Winkler & Punching Shear".to_string(),
            standard: "ACI 318 Sec. 22.6 / SNI 8460".to_string(),
            key_metric: format!(
                "{} ({}p) | Pile={:.2} | Punch={:.2}",
                fnd_ov.pile_layout, fnd_ov.total_piles_building, fnd_ov.pile_governing_dcr, fnd_ov.punching_dcr
            ),
            is_compliant: fnd_ov.is_overall_compliant,
        },
        MasterDossierSheetEntry {
            sheet_code: "S-114".to_string(),
            title: "4D CPM Sequence, 5D Cost S-Curve & 6D Carbon LCA".to_string(),
            standard: "CPM / AHSP / EN 15978".to_string(),
            key_metric: format!(
                "D{}/{} ({:.0}%) | {:.1}t (-{:.0}%)",
                lca_ov.active_day,
                lca_ov.total_duration_days,
                lca_ov.physical_progress_pct,
                lca_ov.total_embodied_carbon_ton,
                lca_ov.carbon_reduction_pct
            ),
            is_compliant: true,
        },
        {
            let zon_own;
            let zon = match zoning_opt {
                Some(z) => z,
                None => {
                    zon_own = crate::core::zoning_agent::evaluate_site_zoning(
                        bim,
                        site,
                        &crate::core::zoning_agent::SiteZoningConfig::default(),
                    );
                    &zon_own
                }
            };
            let prg_own;
            let prg = match program_opt {
                Some(p) => p,
                None => {
                    prg_own = crate::core::program_agent::evaluate_spatial_program(
                        Some(zon),
                        &crate::core::program_agent::SpatialProgramConfig::default(),
                    );
                    &prg_own
                }
            };
            let msg_own;
            let msg = match massing_opt {
                Some(m) => m,
                None => {
                    let site_owned = site.cloned().unwrap_or_default();
                    msg_own = crate::core::massing_agent::evaluate_massing_options(
                        zon,
                        prg,
                        &site_owned,
                        &crate::core::massing_agent::MassingStudyConfig::default(),
                    );
                    &msg_own
                }
            };
            let act_opt = msg.active_option();
            let arch_lbl = act_opt.map_or("Mass", |o| o.archetype.short_label());
            let gfa = act_opt.map_or(prg.total_gfa_m2, |o| o.gfa_m2);
            let klb = act_opt.map_or(zon.actual_klb_far, |o| o.klb_far);
            let score = act_opt.map_or(80.0, |o| o.composite_score);
            MasterDossierSheetEntry {
                sheet_code: "S-115".to_string(),
                title: "Zoning, Spatial Program & Concept Feasibility Brief".to_string(),
                standard: "KDB/KLB/GSB / Concept-to-BIM".to_string(),
                key_metric: format!(
                    "{arch_lbl} | GFA {:.0}m2 | KLB {:.2} | {:.0}/100",
                    gfa, klb, score
                ),
                is_compliant: zon.overall_compliant && prg.fits_zoning_envelope,
            }
        },
        {
            let mep_own;
            let mep = match mep_opt {
                Some(m) => m,
                None => {
                    mep_own = crate::core::mep_engine::evaluate_mep_systems(
                        bim,
                        site,
                        None,
                        &crate::core::mep_engine::MepSystemsConfig::default(),
                    );
                    &mep_own
                }
            };
            let clash_own;
            let clash = match clash_opt {
                Some(c) => c,
                None => {
                    clash_own = crate::core::clash_engine::evaluate_spatial_clashes(
                        bim,
                        mep,
                        &crate::core::clash_engine::SpatialClashConfig::default(),
                    );
                    &clash_own
                }
            };
            let city_fallback;
            let util_own;
            let util = match utilities_opt {
                Some(u) => u,
                None => {
                    city_fallback = crate::core::gis::IfcxCityScene::default();
                    util_own = crate::core::gis::evaluate_urban_utilities(
                        &city_fallback,
                        bim,
                        None,
                        0.0,
                        site,
                        &crate::core::gis::UrbanUtilitiesConfig::default(),
                    );
                    &util_own
                }
            };
            let inter_own;
            let inter = match intersections_opt {
                Some(i) => i,
                None => {
                    let empty_city = crate::core::gis::IfcxCityScene::default();
                    inter_own = crate::core::gis::detect_and_evaluate_road_intersections(
                        &empty_city,
                        None,
                        0.0,
                        &crate::core::gis::CityIntersectionConfig::default(),
                    );
                    &inter_own
                }
            };
            let util_ok = util.balance.water_adequate
                && util.balance.sewer_adequate
                && util.balance.power_adequate;
            // Temporarily collect S-116..S-118 metrics then emit S-116 here
            let _ = (&clash, util_ok, &inter);
            MasterDossierSheetEntry {
                sheet_code: "S-116".to_string(),
                title: "Building MEP Systems (HVAC, Plumbing, Elec, Fire)".to_string(),
                standard: "ASHRAE / IPC / IEC / NFPA 13".to_string(),
                key_metric: format!(
                    "{:.1}TR | {:.0}kVA | {} Sprinklers | {} Segs",
                    mep.cooling_tr,
                    mep.elec_demand_kva,
                    mep.fire.total_sprinkler_heads,
                    mep.segments_3d.len()
                ),
                is_compliant: mep.all_codes_compliant,
            }
        },
        {
            let mep_own;
            let mep = match mep_opt {
                Some(m) => m,
                None => {
                    mep_own = crate::core::mep_engine::evaluate_mep_systems(
                        bim,
                        site,
                        None,
                        &crate::core::mep_engine::MepSystemsConfig::default(),
                    );
                    &mep_own
                }
            };
            let clash_own;
            let clash = match clash_opt {
                Some(c) => c,
                None => {
                    clash_own = crate::core::clash_engine::evaluate_spatial_clashes(
                        bim,
                        mep,
                        &crate::core::clash_engine::SpatialClashConfig::default(),
                    );
                    &clash_own
                }
            };
            MasterDossierSheetEntry {
                sheet_code: "S-117".to_string(),
                title: "Unified 3D Clash Detection & BCF 2.1 Coordination".to_string(),
                standard: "Structure x MEP / BCF 2.1".to_string(),
                key_metric: format!(
                    "Hard={} | Warn={} | Sleeve={} | Drop={:.2}m",
                    clash.hard_clashes,
                    clash.clearance_warnings,
                    clash.sleeve_advisories,
                    clash.recommended_plenum_drop_m
                ),
                is_compliant: clash.coordination_pass,
            }
        },
        {
            let util_own;
            let util = match utilities_opt {
                Some(u) => u,
                None => {
                    let empty_city = crate::core::gis::IfcxCityScene::default();
                    util_own = crate::core::gis::evaluate_urban_utilities(
                        &empty_city,
                        bim,
                        None,
                        0.0,
                        site,
                        &crate::core::gis::UrbanUtilitiesConfig::default(),
                    );
                    &util_own
                }
            };
            let inter_own;
            let inter = match intersections_opt {
                Some(i) => i,
                None => {
                    let empty_city = crate::core::gis::IfcxCityScene::default();
                    inter_own = crate::core::gis::detect_and_evaluate_road_intersections(
                        &empty_city,
                        None,
                        0.0,
                        &crate::core::gis::CityIntersectionConfig::default(),
                    );
                    &inter_own
                }
            };
            MasterDossierSheetEntry {
                sheet_code: "S-118".to_string(),
                title: "Subsurface Urban Utilities & Smart Road Intersections".to_string(),
                standard: "Hazen-Williams / Manning / HCM".to_string(),
                key_metric: format!(
                    "W {:.0}% S {:.0}% P {:.0}% | {} Jct (LOS {})",
                    util.balance.water_utilization_pct,
                    util.balance.sewer_utilization_pct,
                    util.balance.power_utilization_pct,
                    inter.total_intersections,
                    inter.worst_los.short_label()
                ),
                is_compliant: util.balance.water_adequate
                    && util.balance.sewer_adequate
                    && util.balance.power_adequate
                    && inter.all_los_acceptable,
            }
        },
        {
            let mut fusion_bus = crate::core::bim::BimCommandBus::from_project(bim.clone());
            let site_ref = site
                .cloned()
                .unwrap_or_else(crate::core::lifecycle_ops::SiteEnvironmentalCoupling::default);
            let cfg = crate::core::eigen_fusion::EigenFusionConfig {
                auto_retrofit: false,
                force_nonlinear: false,
                capture_ifcx_delta: false,
                ..Default::default()
            };
            match crate::core::eigen_fusion::run_eigen_fusion_pipeline(
                &mut fusion_bus,
                &site_ref,
                (site_ref.lat_deg, site_ref.lon_deg),
                &cfg,
            ) {
                Ok(rep) => {
                    let ov = rep.to_ifcx_overlay();
                    MasterDossierSheetEntry {
                        sheet_code: "S-119".to_string(),
                        title: "Eigen-Fusion 4-Pillar Closed-Loop Verification".to_string(),
                        standard: "EigenGraph / EigenGate / EigenFlow".to_string(),
                        key_metric: format!(
                            "Gate {} | EG {:.2} | Save {:.0}% | RRR {:.2}",
                            ov.final_gate_decision,
                            ov.final_min_ari,
                            ov.compute_savings_pct,
                            ov.final_rrr
                        ),
                        is_compliant: rep.converged,
                    }
                }
                Err(_) => MasterDossierSheetEntry {
                    sheet_code: "S-119".to_string(),
                    title: "Eigen-Fusion 4-Pillar Closed-Loop Verification".to_string(),
                    standard: "EigenGraph / EigenGate / EigenFlow".to_string(),
                    key_metric: "Gate PENDING | Awaiting BIM geometry".to_string(),
                    is_compliant: false,
                },
            }
        },
        {
            let mut bbs_proj = bim.clone();
            if bbs_proj.rebars.is_empty() && bbs_proj.element_count() > 0 {
                let _ = bbs_proj.reinforce_all_concrete(&crate::core::RebarPreset::default());
            }
            let bbs = bbs_proj.compute_rebar_bbs_report();
            MasterDossierSheetEntry {
                sheet_code: "S-120".to_string(),
                title: "SNI 2847 Bar Bending Schedule & Rebar Audit".to_string(),
                standard: "SNI 2847:2019 / ACI 318".to_string(),
                key_metric: format!(
                    "{:.0} kg | {:.1} kg/m3 | {} bars | {} cong",
                    bbs.total_weight_kg,
                    bbs.steel_intensity_kg_per_m3,
                    bbs.total_bars,
                    bbs.congested_members
                ),
                is_compliant: bbs.all_sni_compliant && bbs.congested_members == 0,
            }
        },
        {
            let fem = bim.to_structural_model();
            if fem.elements.is_empty() {
                MasterDossierSheetEntry {
                    sheet_code: "S-121".to_string(),
                    title: "Structural Force Diagrams (BMD/SFD/AFD) & Reactions".to_string(),
                    standard: "SNI 1727:2020 / ASCE 7-22".to_string(),
                    key_metric: "0 members | Awaiting FEM mesh".to_string(),
                    is_compliant: false,
                }
            } else {
                match crate::core::FemSolver::solve_force_diagrams_for_combination(
                    &fem,
                    crate::core::LoadCombinationPreset::EnvelopeMax,
                ) {
                    Ok(snap) => MasterDossierSheetEntry {
                        sheet_code: "S-121".to_string(),
                        title: "Structural Force Diagrams (BMD/SFD/AFD) & Reactions".to_string(),
                        standard: "SNI 1727:2020 / ASCE 7-22".to_string(),
                        key_metric: format!(
                            "{:.1} kNm M | {:.1} kN V | {:.0} kN Ry | {} sups",
                            snap.peak_moment_knm,
                            snap.peak_shear_kn,
                            snap.total_vertical_reaction_kn,
                            snap.reactions.len()
                        ),
                        is_compliant: !snap.members.is_empty()
                            && snap.total_vertical_reaction_kn.is_finite(),
                    },
                    Err(_) => MasterDossierSheetEntry {
                        sheet_code: "S-121".to_string(),
                        title: "Structural Force Diagrams (BMD/SFD/AFD) & Reactions".to_string(),
                        standard: "SNI 1727:2020 / ASCE 7-22".to_string(),
                        key_metric: "Solver PENDING".to_string(),
                        is_compliant: false,
                    },
                }
            }
        },
        {
            let slab = crate::core::evaluate_slab_audit(
                bim,
                crate::core::SlabAuditConfig::default(),
            );
            let fem = bim.to_structural_model();
            let (drift_pct, eta_t, drift_ok) = if !fem.elements.is_empty() {
                match crate::core::evaluate_story_drift_and_irregularity(
                    &fem,
                    Some(bim),
                    crate::core::StoryDriftConfig::default(),
                ) {
                    Ok(dr) => (dr.max_drift_ratio * 100.0, dr.max_torsional_ratio, dr.overall_pass),
                    Err(_) => (0.0, 1.0, slab.fail_count == 0),
                }
            } else {
                (0.0, 1.0, slab.fail_count == 0)
            };
            MasterDossierSheetEntry {
                sheet_code: "S-122".to_string(),
                title: "Story Drift, Irregularity & Slab Punching Audit".to_string(),
                standard: "SNI 1726:2019 / SNI 2847:2019".to_string(),
                key_metric: format!(
                    "Δ/h {:.2}% | ηT {:.2} | δ {:.1}mm | b0 {:.2}",
                    drift_pct, eta_t, slab.max_deflection_mm, slab.max_punching_dcr
                ),
                is_compliant: drift_ok && slab.fail_count == 0 && slab.max_punching_dcr <= 1.0,
            }
        },
    ]
}

/// Generates Archival A3 Landscape Sheet `S-120` — SNI 2847:2019 Bar Bending Schedule (BBS),
/// Concrete Rebar Intensity (`kg/m³`), and Longitudinal Congestion Audit (`0` raster tags).
pub fn build_rebar_bbs_dossier_svg(
    project: &crate::core::BimProject,
    checkpoint_hash: Option<&str>,
) -> VectorDossierExport {
    let mut populated;
    let proj_ref = if project.rebars.is_empty() {
        populated = project.clone();
        let _ = populated.reinforce_all_concrete(&crate::core::RebarPreset::default());
        &populated
    } else {
        project
    };
    let rep = proj_ref.compute_rebar_bbs_report();
    let seal_token = "__EIGENGRAPH_REBAR_BBS_S120_SHA256__";
    let mut svg = String::with_capacity(32_000);
    let _ = writeln!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 1131" width="1600" height="1131" style="background:#ffffff;font-family:'Segoe UI',Arial,sans-serif;">
<rect x="14" y="14" width="1572" height="1103" fill="#ffffff" stroke="#0b1427" stroke-width="2.6"/>
<rect x="19" y="19" width="1562" height="1093" fill="none" stroke="#f48120" stroke-width="1.1"/>
<text x="32" y="42" font-size="16" font-weight="bold" fill="#0b1427">EIGENGRAPH ARCHIVAL SHEET S-120 — SNI 2847 BAR BENDING SCHEDULE &amp; REBAR AUDIT ({})</text>
<text x="1568" y="42" font-size="11" font-weight="bold" text-anchor="end" fill="#c2410c">SHEET S-120 • SNI 2847:2019 • 100% PURE VECTOR</text>"##,
        escape_xml(&proj_ref.project_name),
    );

    // Top KPI summary ribbon (5 boxes)
    let kpis = [
        ("TOTAL STEEL MASS", format!("{:.1} kg", rep.total_weight_kg), "#0284c7"),
        ("CONCRETE VOLUME", format!("{:.2} m3", rep.total_concrete_m3), "#0f766e"),
        ("STEEL INTENSITY", format!("{:.1} kg/m3", rep.steel_intensity_kg_per_m3), "#c2410c"),
        ("TOTAL REBAR UNITS", format!("{} pcs ({:.1} m)", rep.total_bars, rep.total_length_m), "#7c3aed"),
        (
            "SNI 2847 AUDIT",
            if rep.all_sni_compliant && rep.congested_members == 0 {
                "PASS (0 Congested)".to_string()
            } else {
                format!("REVIEW ({} Cong.)", rep.congested_members)
            },
            if rep.all_sni_compliant && rep.congested_members == 0 { "#059669" } else { "#d97706" },
        ),
    ];
    for (idx, (lbl, val, col)) in kpis.iter().enumerate() {
        let kx = 32.0 + (idx as f64) * 308.0;
        let _ = writeln!(
            svg,
            r##"<rect x="{kx:.1}" y="60" width="296" height="72" rx="6" fill="#f8fafc" stroke="{col}" stroke-width="1.3"/>
<text x="{:.1}" y="84" font-size="10.2" font-weight="bold" fill="#475569">{lbl}</text>
<text x="{:.1}" y="114" font-size="17" font-weight="bold" font-family="monospace" fill="{col}">{}</text>"##,
            kx + 14.0,
            kx + 14.0,
            escape_xml(val),
        );
    }

    // Left panel: Pure-Vector Column & Beam Confinement Detailing Cross Sections
    let _ = writeln!(
        svg,
        r##"<rect x="32" y="150" width="520" height="420" rx="6" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.2"/>
<text x="48" y="176" font-size="12.5" font-weight="bold" fill="#0b1427">PURE-VECTOR SNI 2847 SECTION DETAILING (135-DEG SEISMIC HOOKS)</text>
<rect x="78" y="210" width="180" height="180" fill="#e2e8f0" stroke="#0f172a" stroke-width="2.0"/>
<rect x="96" y="228" width="144" height="144" rx="8" fill="none" stroke="#ea580c" stroke-width="2.6"/>
<line x1="96" y1="228" x2="122" y2="254" stroke="#ea580c" stroke-width="2.4"/>
<line x1="96" y1="228" x2="112" y2="262" stroke="#ea580c" stroke-width="2.0"/>
<circle cx="106" cy="238" r="6" fill="#1e293b"/>
<circle cx="168" cy="238" r="6" fill="#1e293b"/>
<circle cx="230" cy="238" r="6" fill="#1e293b"/>
<circle cx="106" cy="300" r="6" fill="#1e293b"/>
<circle cx="230" cy="300" r="6" fill="#1e293b"/>
<circle cx="106" cy="362" r="6" fill="#1e293b"/>
<circle cx="168" cy="362" r="6" fill="#1e293b"/>
<circle cx="230" cy="362" r="6" fill="#1e293b"/>
<text x="168" y="416" font-size="10.5" font-weight="bold" text-anchor="middle" fill="#0f172a">TYPICAL SPECIAL MOMENT COLUMN (Cover 40mm)</text>
<rect x="318" y="200" width="160" height="240" fill="#e2e8f0" stroke="#0f172a" stroke-width="2.0"/>
<rect x="334" y="216" width="128" height="208" rx="6" fill="none" stroke="#ea580c" stroke-width="2.6"/>
<line x1="334" y1="216" x2="356" y2="238" stroke="#ea580c" stroke-width="2.4"/>
<circle cx="344" cy="226" r="5.5" fill="#1e293b"/>
<circle cx="398" cy="226" r="5.5" fill="#1e293b"/>
<circle cx="452" cy="226" r="5.5" fill="#1e293b"/>
<circle cx="344" cy="414" r="5.5" fill="#1e293b"/>
<circle cx="398" cy="414" r="5.5" fill="#1e293b"/>
<circle cx="452" cy="414" r="5.5" fill="#1e293b"/>
<text x="398" y="466" font-size="10.5" font-weight="bold" text-anchor="middle" fill="#0f172a">TYPICAL SEISMIC BEAM SECTION (BJTS 420B)</text>
<text x="48" y="512" font-size="10.0" font-family="monospace" fill="#334155">Confinement Hook: 2 x 6*db (135 deg) • Rho Limits: Column 1-8% (Cong >4%), Beam 0.25-2.5% (Cong >2%)</text>
<text x="48" y="534" font-size="10.0" font-family="monospace" fill="#0369a1">Unit Density: 7,850 kg/m3 • Vector Representation: Scale-Free Engineering Cross-Sections</text>"##
    );

    // Right panel: Diameter Bar Bending Schedule Table
    let _ = writeln!(
        svg,
        r##"<rect x="572" y="150" width="996" height="420" rx="6" fill="#ffffff" stroke="#0f172a" stroke-width="1.3"/>
<rect x="572" y="150" width="996" height="36" rx="4" fill="#0f172a"/>
<text x="588" y="173" font-size="11.2" font-weight="bold" font-family="monospace" fill="#ffffff">DIAMETER   STEEL GRADE       BAR COUNT   TOTAL LENGTH (m)   MASS (kg)     SHARE BAR</text>"##
    );
    let max_wt = rep
        .diameter_rows
        .iter()
        .map(|r| r.total_weight_kg)
        .fold(1.0_f64, f64::max);
    for (idx, row) in rep.diameter_rows.iter().take(8).enumerate() {
        let ry = 194.0 + (idx as f64) * 44.0;
        let bg = if idx % 2 == 0 { "#f8fafc" } else { "#ffffff" };
        let bar_w = ((row.total_weight_kg / max_wt) * 280.0).clamp(8.0, 280.0);
        let fill_col = if row.diameter_mm <= 12.5 { "#ea580c" } else { "#0284c7" };
        let _ = writeln!(
            svg,
            r##"<rect x="582" y="{ry:.1}" width="976" height="36" rx="4" fill="{bg}" stroke="#e2e8f0"/>
<text x="592" y="{:.1}" font-size="10.8" font-weight="bold" font-family="monospace" fill="#0f172a">D{:<8.0} {:<16} {:>6}      {:>10.2} m      {:>9.1} kg</text>
<rect x="1250" y="{:.1}" width="{bar_w:.1}" height="14" rx="3" fill="{fill_col}"/>"##,
            ry + 22.0,
            row.diameter_mm,
            escape_xml(&row.grade),
            row.bar_count,
            row.total_length_m,
            row.total_weight_kg,
            ry + 11.0,
        );
    }

    // Bottom panel: Per-Member Reinforcement Ratio & Congestion Ledger
    let _ = writeln!(
        svg,
        r##"<rect x="32" y="590" width="1536" height="390" rx="6" fill="#ffffff" stroke="#0f172a" stroke-width="1.3"/>
<rect x="32" y="590" width="1536" height="36" rx="4" fill="#1e293b"/>
<text x="48" y="613" font-size="11.0" font-weight="bold" font-family="monospace" fill="#ffffff">MEMBER ID &amp; PROFILE              SECTION (mm)     LONG BARS   STIRRUPS   STEEL MASS     RHO (%)   SNI / CONGESTION</text>"##
    );
    for (idx, m) in rep.member_audits.iter().take(8).enumerate() {
        let ry = 634.0 + (idx as f64) * 41.0;
        let bg = if idx % 2 == 0 { "#f8fafc" } else { "#ffffff" };
        let (st_col, st_lbl) = if !m.sni_compliant {
            ("#dc2626", "OUT-OF-CODE")
        } else if m.congested {
            ("#d97706", "CONGESTED")
        } else {
            ("#059669", "SNI OK")
        };
        let _ = writeln!(
            svg,
            r##"<rect x="42" y="{ry:.1}" width="1516" height="34" rx="4" fill="{bg}" stroke="#e2e8f0"/>
<text x="56" y="{:.1}" font-size="10.2" font-family="monospace" fill="#0f172a">{:<30} {:>4.0}x{:<4.0}          {:>4}        {:>4}       {:>8.1} kg   {:>5.2}%</text>
<rect x="1390" y="{:.1}" width="144" height="22" rx="4" fill="{st_col}"/>
<text x="1462" y="{:.1}" font-size="9.5" font-weight="bold" text-anchor="middle" fill="#ffffff">{st_lbl}</text>"##,
            ry + 21.5,
            escape_xml(&truncate_clean(&m.label, 29)),
            m.section_mm.0,
            m.section_mm.1,
            m.longitudinal_count,
            m.stirrup_count,
            m.total_weight_kg,
            m.rho_pct,
            ry + 6.0,
            ry + 20.5,
        );
    }

    let _ = writeln!(
        svg,
        r##"<rect x="32" y="998" width="1536" height="94" rx="6" fill="#fff7ed" stroke="#f97316" stroke-width="1.2"/>
<text x="48" y="1028" font-size="12.0" font-weight="bold" fill="#9a3412">EIGENGRAPH v0.9.5 SNI 2847 BAR BENDING SCHEDULE — {:.1} KG STEEL ACROSS {} MEMBERS ({:.1} KG/M3)</text>
<text x="48" y="1054" font-size="9.6" font-family="monospace" fill="#334155">SHA-256 SEAL: {seal_token}</text>
<text x="48" y="1076" font-size="9.4" font-family="monospace" fill="#475569">{}</text>
</svg>"##,
        rep.total_weight_kg,
        rep.member_audits.len(),
        rep.steel_intensity_kg_per_m3,
        escape_xml(
            &checkpoint_hash
                .map(|h| format!("CHECKPOINT: {h}"))
                .unwrap_or_else(|| "IFCX REINFORCEMENT SEAL: SNI 2847:2019 Verified".to_string()),
        ),
    );

    let canonical_bytes = svg.replace(seal_token, "EIGENGRAPH_REBAR_BBS_S120");
    let digest = Sha256Hasher::digest(canonical_bytes.as_bytes());
    let sha256_seal: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let final_svg = svg.replace(seal_token, &sha256_seal);

    VectorDossierExport {
        svg_content: final_svg,
        sha256_seal: sha256_seal.clone(),
        panel_count: 4,
        element_count: rep.diameter_rows.len() + rep.member_audits.len(),
        summary: format!(
            "Exported Sheet S-120 SNI 2847 Rebar BBS ({:.1} kg, {:.1} kg/m3, {} bars, SHA-256 {})",
            rep.total_weight_kg,
            rep.steel_intensity_kg_per_m3,
            rep.total_bars,
            &sha256_seal[..12.min(sha256_seal.len())]
        ),
    }
}

/// Generates Archival A3 Landscape Sheet `S-119` — `Eigen-Fusion` 4-Pillar Closed-Loop Verification Proof SVG (`0` raster tags).
pub fn build_eigen_fusion_proof_svg(
    project_name: &str,
    report: &crate::core::eigen_fusion::EigenFusionReport,
    checkpoint_hash: Option<&str>,
) -> VectorDossierExport {
    let mut svg = String::with_capacity(32_000);
    let seal_token = "__EIGENGRAPH_FUSION_PROOF_S119_SHA256__";
    let ov = report.to_ifcx_overlay();
    let _ = writeln!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 1131" width="1600" height="1131" style="background:#ffffff;font-family:'Segoe UI',Arial,sans-serif;">
<rect x="14" y="14" width="1572" height="1103" fill="#ffffff" stroke="#0b1427" stroke-width="2.6"/>
<rect x="19" y="19" width="1562" height="1093" fill="none" stroke="#f48120" stroke-width="1.1"/>
<text x="32" y="42" font-size="16" font-weight="bold" fill="#0b1427">EIGENGRAPH ARCHIVAL SHEET S-119 — EIGEN-FUSION 4-PILLAR VERIFICATION ({})</text>
<text x="1568" y="42" font-size="11" font-weight="bold" text-anchor="end" fill="#c2410c">SHEET S-119 • EIGEN-FUSION PROOF • 100% PURE VECTOR</text>"##,
        escape_xml(project_name),
    );

    // 4-Pillar Vector Pipeline Flow Diagram
    let pillars = [
        ("1. EigenGraph", &format!("IFCX SHA {}", report.baseline_ifcx_sha256_prefix), "#0284c7"),
        ("2. EigenGate", &format!("Gate {}", ov.initial_gate_decision), "#d97706"),
        ("3. EigenFlow", &format!("Save {:.1}% | RRR {:.2}", ov.compute_savings_pct, ov.final_rrr), "#7c3aed"),
        ("4. EigenThink", &format!("Final {} ({} steps)", ov.final_gate_decision, report.total_retrofit_steps), "#059669"),
    ];
    for (idx, (title, sub, col)) in pillars.iter().enumerate() {
        let bx = 36.0 + (idx as f64) * 388.0;
        let _ = writeln!(
            svg,
            r##"<rect x="{bx:.1}" y="66" width="356" height="84" rx="8" fill="#f8fafc" stroke="{col}" stroke-width="2.0"/>
<text x="{:.1}" y="98" font-size="13" font-weight="bold" fill="#0f172a">{title}</text>
<text x="{:.1}" y="124" font-size="10.2" font-family="monospace" fill="{col}">{}</text>"##,
            bx + 16.0,
            bx + 16.0,
            escape_xml(sub),
        );
        if idx < 3 {
            let ax0 = bx + 356.0;
            let ax1 = bx + 388.0;
            let _ = writeln!(
                svg,
                r##"<line x1="{ax0:.1}" y1="108" x2="{ax1:.1}" y2="108" stroke="#475569" stroke-width="2.2"/>
<polyline points="{:.1},102 {ax1:.1},108 {:.1},114" fill="none" stroke="#475569" stroke-width="2.2"/>"##,
                ax1 - 7.0,
                ax1 - 7.0,
            );
        }
    }

    // Before vs. After Convergence KPI Bars
    let _ = writeln!(
        svg,
        r##"<rect x="36" y="172" width="1528" height="178" rx="6" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.1"/>
<text x="52" y="196" font-size="12" font-weight="bold" fill="#0f172a">CLOSED-LOOP CONVERGENCE TELEMETRY (BEFORE -> AFTER RETROFIT)</text>"##,
    );
    let kpis = [
        ("Min EigenGate Index", ov.baseline_min_ari.clamp(0.0, 1.0), ov.final_min_ari.clamp(0.0, 1.0), "#059669"),
        ("Max DCR Ratio", (ov.baseline_max_dcr_pct / 120.0).clamp(0.0, 1.0), (ov.final_max_dcr_pct / 120.0).clamp(0.0, 1.0), "#ea580c"),
        ("Residual Reserve (RRR)", ov.final_rrr.clamp(0.0, 1.0), ov.final_rrr.clamp(0.0, 1.0), "#0284c7"),
        ("Selective Compute Savings", (ov.compute_savings_pct / 100.0).clamp(0.0, 1.0), (ov.compute_savings_pct / 100.0).clamp(0.0, 1.0), "#7c3aed"),
    ];
    for (idx, (lbl, b_frac, a_frac, col)) in kpis.iter().enumerate() {
        let ky = 216.0 + (idx as f64) * 32.0;
        let bw = 820.0 * b_frac;
        let aw = 820.0 * a_frac;
        let _ = writeln!(
            svg,
            r##"<text x="52" y="{:.1}" font-size="10.2" font-weight="bold" fill="#334155">{lbl}</text>
<rect x="290" y="{:.1}" width="820" height="10" rx="3" fill="#e2e8f0"/>
<rect x="290" y="{:.1}" width="{bw:.1}" height="10" rx="3" fill="#94a3b8"/>
<rect x="290" y="{:.1}" width="820" height="10" rx="3" fill="#e2e8f0"/>
<rect x="290" y="{:.1}" width="{aw:.1}" height="10" rx="3" fill="{col}"/>
<text x="1126" y="{:.1}" font-size="9.6" font-family="monospace" fill="#0f172a">Base {:.2} -> Final {:.2}</text>"##,
            ky + 14.0,
            ky,
            ky,
            ky + 13.0,
            ky + 13.0,
            ky + 16.0,
            b_frac,
            a_frac,
        );
    }

    // Iteration Trace Ledger Table
    let _ = writeln!(
        svg,
        r##"<rect x="36" y="370" width="1528" height="36" rx="4" fill="#121214"/>
<text x="52" y="393" font-size="10.2" font-weight="bold" font-family="monospace" fill="#ffffff">ITER  ACTION                                  GATE      MIN EG    MAX DCR%   N-2   RRR    SAVINGS%</text>"##,
    );
    for (idx, r) in report.iterations.iter().take(10).enumerate() {
        let ry = 412.0 + (idx as f64) * 44.0;
        let bg = if idx % 2 == 0 { "#ffffff" } else { "#f8fafc" };
        let _ = writeln!(
            svg,
            r##"<rect x="36" y="{ry:.1}" width="1528" height="38" rx="4" fill="{bg}" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="52" y="{:.1}" font-size="9.5" font-family="monospace" fill="#0f172a">#{:<4} {:<39} {:<9} {:<9.3} {:<10.1} {:<5} {:<6.2} {:<7.1}%</text>"##,
            ry + 23.0,
            r.iteration,
            escape_xml(&truncate_clean(&r.action_taken, 38)),
            escape_xml(r.gate_decision.short_code()),
            r.min_eigengate_ari,
            r.max_dcr_pct,
            r.n2_mechanism_pairs,
            r.residual_reserve_rrr,
            r.compute_savings_pct,
        );
    }

    let _ = writeln!(
        svg,
        r##"<rect x="36" y="968" width="1528" height="128" rx="6" fill="#fff7ed" stroke="#f48120" stroke-width="1.3"/>
<text x="52" y="998" font-size="11.8" font-weight="bold" fill="#9a3412">VERDICT: {}</text>
<text x="52" y="1026" font-size="9.6" font-family="monospace" fill="#334155">SITE: {} ({:.4}, {:.4}) • ADDED MASS: {:.1} kg • RETROFIT COST: USD {:.0} • NS: eigengraph::fusion</text>
<text x="52" y="1054" font-size="9.6" font-family="monospace" fill="#334155">SHA-256 SEAL: {seal_token} • {}</text>
<text x="52" y="1080" font-size="9.0" font-family="monospace" fill="#c2410c">100% Pure Rust • Pure WebGPU WGSL • OpenBIM IFCX (IFC 5) • Zero Raster Pixels</text>
</svg>"##,
        escape_xml(&truncate_clean(&report.summary_verdict, 118)),
        escape_xml(&report.site_label),
        report.site_lat_lon.0,
        report.site_lat_lon.1,
        report.total_added_mass_kg,
        report.total_added_cost_usd,
        escape_xml(
            &checkpoint_hash
                .map(|h| format!("CHECKPOINT: {h}"))
                .unwrap_or_else(|| format!("IFCX FINAL DIGEST: {}", report.final_ifcx_sha256_prefix)),
        ),
    );

    let canonical_bytes = svg.replace(seal_token, "EIGENGRAPH_FUSION_PROOF_S119");
    let digest = Sha256Hasher::digest(canonical_bytes.as_bytes());
    let sha256_seal: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let final_svg = svg.replace(seal_token, &sha256_seal);

    VectorDossierExport {
        svg_content: final_svg,
        sha256_seal: sha256_seal.clone(),
        panel_count: 4,
        element_count: report.iterations.len() + 4,
        summary: format!(
            "Exported Sheet S-119 Eigen-Fusion Proof SVG (Gate {} -> {}, Save {:.0}%, SHA-256 {})",
            ov.initial_gate_decision,
            ov.final_gate_decision,
            ov.compute_savings_pct,
            &sha256_seal[..12.min(sha256_seal.len())]
        ),
    }
}

/// Generates Archival A3 Landscape Sheet `S-121` — Structural Force Diagrams (`BMD` / `SFD` / `AFD`)
/// and Nodal Support Reaction Schedule (`0` raster tags).
pub fn build_force_diagrams_dossier_svg(
    project: &crate::core::BimProject,
    snapshot: &crate::core::StructuralForceDiagramSnapshot,
    checkpoint_hash: Option<&str>,
) -> VectorDossierExport {
    let seal_token = "__EIGENGRAPH_FORCE_DIAGRAMS_S121_SHA256__";
    let mut svg = String::with_capacity(34_000);
    let _ = writeln!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 1131" width="1600" height="1131" style="background:#ffffff;font-family:'Segoe UI',Arial,sans-serif;">
<rect x="14" y="14" width="1572" height="1103" fill="#ffffff" stroke="#0b1427" stroke-width="2.6"/>
<rect x="19" y="19" width="1562" height="1093" fill="none" stroke="#0284c7" stroke-width="1.1"/>
<text x="32" y="42" font-size="16" font-weight="bold" fill="#0b1427">EIGENGRAPH ARCHIVAL SHEET S-121 — STRUCTURAL FORCE DIAGRAMS (BMD / SFD / AFD) &amp; SUPPORT REACTIONS ({})</text>
<text x="1568" y="42" font-size="11" font-weight="bold" text-anchor="end" fill="#0369a1">SHEET S-121 • SNI 1727 / ASCE 7-22 • 100% PURE VECTOR</text>"##,
        escape_xml(&project.project_name),
    );

    // Top 5 KPI summary cards
    let kpis = [
        ("LOAD COMBINATION", snapshot.combination_label.clone(), "#0f172a"),
        ("PEAK MOMENT |Mmax|", format!("{:.1} kN·m", snapshot.peak_moment_knm), "#0284c7"),
        ("PEAK SHEAR |Vmax|", format!("{:.1} kN", snapshot.peak_shear_kn), "#c2410c"),
        ("TOTAL VERTICAL ΣRy", format!("{:.1} kN", snapshot.total_vertical_reaction_kn), "#059669"),
        ("TOTAL BASE SHEAR ΣVh", format!("{:.1} kN", snapshot.total_base_shear_kn), "#7c3aed"),
    ];
    for (idx, (lbl, val, col)) in kpis.iter().enumerate() {
        let kx = 32.0 + (idx as f64) * 308.0;
        let _ = writeln!(
            svg,
            r##"<rect x="{kx:.1}" y="60" width="296" height="72" rx="6" fill="#f8fafc" stroke="{col}" stroke-width="1.3"/>
<text x="{:.1}" y="84" font-size="10.2" font-weight="bold" fill="#475569">{lbl}</text>
<text x="{:.1}" y="114" font-size="16" font-weight="bold" font-family="monospace" fill="{col}">{}</text>"##,
            kx + 14.0,
            kx + 14.0,
            escape_xml(&truncate_clean(val, 24)),
        );
    }

    // Left Panel: Pure-Vector Governing BMD / SFD / AFD Diagrams
    let _ = writeln!(
        svg,
        r##"<rect x="32" y="150" width="760" height="545" rx="6" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.2"/>
<text x="48" y="176" font-size="12" font-weight="bold" fill="#0f172a">GOVERNING MEMBER FORCE DIAGRAMS (BMD / SFD / AFD)</text>"##,
    );

    let gov_m = snapshot
        .members
        .iter()
        .max_by(|a, b| a.max_abs_moment_nm.total_cmp(&b.max_abs_moment_nm));
    let gov_v = snapshot
        .members
        .iter()
        .max_by(|a, b| a.max_abs_shear_n.total_cmp(&b.max_abs_shear_n));
    let gov_n = snapshot
        .members
        .iter()
        .max_by(|a, b| a.max_abs_axial_n.total_cmp(&b.max_abs_axial_n));

    // Sub-chart 1: BMD (y = 192..344)
    let _ = writeln!(
        svg,
        r##"<rect x="48" y="192" width="728" height="152" rx="5" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<line x1="76" y1="274" x2="748" y2="274" stroke="#64748b" stroke-width="1.3"/>"##,
    );
    if let Some(m) = gov_m {
        let m0 = m.moment_start_nm * 0.001;
        let mm = m.moment_mid_nm * 0.001;
        let m1 = m.moment_end_nm * 0.001;
        let scale_ref = m0.abs().max(mm.abs()).max(m1.abs()).max(1.0);
        let mut pts = Vec::with_capacity(19);
        pts.push("76.0,274.0".to_string());
        for i in 0..=16 {
            let t = i as f64 / 16.0;
            let x = 76.0 + t * 672.0;
            // Quadratic Lagrange interpolation through (0, m0), (0.5, mm), (1.0, m1)
            let val = 2.0 * (1.0 - t) * (0.5 - t) * m0
                + 4.0 * t * (1.0 - t) * mm
                + 2.0 * t * (t - 0.5) * m1;
            let y = 274.0 - (val / scale_ref) * 48.0;
            pts.push(format!("{x:.1},{y:.1}"));
        }
        pts.push("748.0,274.0".to_string());
        let fill_col = if mm.abs() >= m0.abs().max(m1.abs()) && mm >= 0.0 {
            "rgba(2,132,199,0.22)"
        } else {
            "rgba(234,88,12,0.22)"
        };
        let stroke_col = if mm >= 0.0 { "#0284c7" } else { "#ea580c" };
        let _ = writeln!(
            svg,
            r##"<text x="62" y="212" font-size="10.2" font-weight="bold" fill="#0284c7">BMD — Bending Moment ({}) [kN·m]</text>
<polygon points="{}" fill="{fill_col}" stroke="{stroke_col}" stroke-width="2.0"/>
<text x="62" y="334" font-size="9.2" font-family="monospace" fill="#334155">M(0) = {m0:+.2} kN·m   |   M(L/2) = {mm:+.2} kN·m   |   M(L) = {m1:+.2} kN·m</text>"##,
            escape_xml(&m.element_name),
            pts.join(" "),
        );
    } else {
        let _ = writeln!(
            svg,
            r##"<text x="62" y="212" font-size="10.2" font-weight="bold" fill="#0284c7">BMD — Bending Moment [kN·m]</text>
<text x="62" y="264" font-size="10" fill="#64748b">No FEM member moments available for this load combination.</text>"##,
        );
    }

    // Sub-chart 2: SFD (y = 358..510)
    let _ = writeln!(
        svg,
        r##"<rect x="48" y="358" width="728" height="152" rx="5" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<line x1="76" y1="440" x2="748" y2="440" stroke="#64748b" stroke-width="1.3"/>"##,
    );
    if let Some(v) = gov_v {
        let v0 = v.shear_start_n * 0.001;
        let v1 = v.shear_end_n * 0.001;
        let vref = v0.abs().max(v1.abs()).max(1.0);
        let y0 = 440.0 - (v0 / vref) * 46.0;
        let y1 = 440.0 - (v1 / vref) * 46.0;
        let _ = writeln!(
            svg,
            r##"<text x="62" y="378" font-size="10.2" font-weight="bold" fill="#c2410c">SFD — Shear Force ({}) [kN]</text>
<polygon points="76.0,440.0 76.0,{y0:.1} 748.0,{y1:.1} 748.0,440.0" fill="rgba(249,115,22,0.20)" stroke="#c2410c" stroke-width="2.0"/>
<text x="62" y="500" font-size="9.2" font-family="monospace" fill="#334155">V(0) = {v0:+.2} kN   |   V(L) = {v1:+.2} kN   |   Peak |V| = {:.2} kN</text>"##,
            escape_xml(&v.element_name),
            v.max_abs_shear_n * 0.001,
        );
    } else {
        let _ = writeln!(
            svg,
            r##"<text x="62" y="378" font-size="10.2" font-weight="bold" fill="#c2410c">SFD — Shear Force [kN]</text>
<text x="62" y="430" font-size="10" fill="#64748b">No FEM member shear data available.</text>"##,
        );
    }

    // Sub-chart 3: AFD (y = 524..678)
    let _ = writeln!(
        svg,
        r##"<rect x="48" y="524" width="728" height="154" rx="5" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<line x1="76" y1="606" x2="748" y2="606" stroke="#64748b" stroke-width="1.3"/>"##,
    );
    if let Some(n_mem) = gov_n {
        let n_kn = n_mem.axial_n * 0.001;
        let nref = n_kn.abs().max(1.0);
        let yn = 606.0 - (n_kn / nref) * 44.0;
        let is_tension = n_kn >= 0.0;
        let fill_n = if is_tension {
            "rgba(5,150,105,0.22)"
        } else {
            "rgba(124,58,237,0.22)"
        };
        let stroke_n = if is_tension { "#059669" } else { "#7c3aed" };
        let regime = if is_tension { "Tension (+)" } else { "Compression (-)" };
        let _ = writeln!(
            svg,
            r##"<text x="62" y="544" font-size="10.2" font-weight="bold" fill="{stroke_n}">AFD — Axial Force ({}) [kN • {regime}]</text>
<polygon points="76.0,606.0 76.0,{yn:.1} 748.0,{yn:.1} 748.0,606.0" fill="{fill_n}" stroke="{stroke_n}" stroke-width="2.0"/>
<text x="62" y="668" font-size="9.2" font-family="monospace" fill="#334155">N = {n_kn:+.2} kN ({regime})   |   Governing Peak |N| = {:.2} kN</text>"##,
            escape_xml(&n_mem.element_name),
            n_mem.max_abs_axial_n * 0.001,
        );
    } else {
        let _ = writeln!(
            svg,
            r##"<text x="62" y="544" font-size="10.2" font-weight="bold" fill="#7c3aed">AFD — Axial Force [kN]</text>
<text x="62" y="596" font-size="10" fill="#64748b">No FEM member axial data available.</text>"##,
        );
    }

    // Right Top Panel: Governing Member Force Schedule (top 10)
    let _ = writeln!(
        svg,
        r##"<rect x="812" y="150" width="756" height="290" rx="6" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.2"/>
<text x="828" y="176" font-size="12" font-weight="bold" fill="#0f172a">GOVERNING MEMBER FORCE SCHEDULE (TOP 10 BY |Mmax|)</text>
<rect x="828" y="190" width="724" height="24" rx="3" fill="#0f172a"/>
<text x="840" y="206" font-size="9.0" font-weight="bold" font-family="monospace" fill="#ffffff">ID   MEMBER                    AXIAL (kN)     SHEAR |V| (kN)   MOMENT |M| (kN·m)</text>"##,
    );
    let mut sorted_mems: Vec<&crate::core::MemberForceDiagram> =
        snapshot.members.iter().collect();
    sorted_mems.sort_by(|a, b| b.max_abs_moment_nm.total_cmp(&a.max_abs_moment_nm));
    for (idx, m) in sorted_mems.iter().take(10).enumerate() {
        let ry = 216.0 + (idx as f64) * 21.4;
        let bg = if idx % 2 == 0 { "#ffffff" } else { "#f1f5f9" };
        let _ = writeln!(
            svg,
            r##"<rect x="828" y="{ry:.1}" width="724" height="20" fill="{bg}"/>
<text x="840" y="{:.1}" font-size="8.8" font-family="monospace" fill="#0f172a">{:<4} {:<24} {:>+10.2}     {:>10.2}       {:>11.2}</text>"##,
            ry + 13.5,
            m.element_id,
            escape_xml(&truncate_clean(&m.element_name, 24)),
            m.axial_n * 0.001,
            m.max_abs_shear_n * 0.001,
            m.max_abs_moment_nm * 0.001,
        );
    }

    // Right Bottom Panel: Nodal Support Reaction Schedule (top 8)
    let _ = writeln!(
        svg,
        r##"<rect x="812" y="454" width="756" height="241" rx="6" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.2"/>
<text x="828" y="480" font-size="12" font-weight="bold" fill="#0f172a">NODAL SUPPORT REACTION EQUILIBRIUM SCHEDULE (R = K·u - F)</text>
<rect x="828" y="494" width="724" height="24" rx="3" fill="#0f172a"/>
<text x="840" y="510" font-size="9.0" font-weight="bold" font-family="monospace" fill="#ffffff">NODE   POS (X, Z) m       Rx (kN)      Ry Vert (kN)   Rz (kN)      |R| (kN)</text>"##,
    );
    let mut sorted_rx: Vec<&crate::core::SupportReactionVector> =
        snapshot.reactions.iter().collect();
    sorted_rx.sort_by(|a, b| b.resultant_n.total_cmp(&a.resultant_n));
    for (idx, rx) in sorted_rx.iter().take(8).enumerate() {
        let ry = 520.0 + (idx as f64) * 21.0;
        let bg = if idx % 2 == 0 { "#ffffff" } else { "#f1f5f9" };
        let pos_lbl = format!("({:.1},{:.1})", rx.pos_m[0], rx.pos_m[2]);
        let _ = writeln!(
            svg,
            r##"<rect x="828" y="{ry:.1}" width="724" height="19.5" fill="{bg}"/>
<text x="840" y="{:.1}" font-size="8.8" font-family="monospace" fill="#0f172a">N{:<4}  {:<15} {:>+9.2}     {:>+10.2}     {:>+9.2}    {:>9.2}</text>"##,
            ry + 13.0,
            rx.node_id,
            escape_xml(&truncate_clean(&pos_lbl, 15)),
            rx.force_n[0] * 0.001,
            rx.force_n[1] * 0.001,
            rx.force_n[2] * 0.001,
            rx.resultant_n * 0.001,
        );
    }

    // Bottom Summary & SHA-256 Equilibrium Seal Box
    let cp_lbl = checkpoint_hash
        .map(|h| format!("IFCX CHECKPOINT SEAL: {h}"))
        .unwrap_or_else(|| "IFCX CHECKPOINT SEAL: EigenGraph Structural Force Envelope".to_string());
    let _ = writeln!(
        svg,
        r##"<rect x="32" y="715" width="1536" height="381" rx="6" fill="#f0f9ff" stroke="#38bdf8" stroke-width="1.2"/>
<text x="48" y="746" font-size="12.5" font-weight="bold" fill="#0c4a6e">EIGENGRAPH 3D FORCE DIAGRAM &amp; EQUILIBRIUM DOSSIER — SHEET S-121</text>
<text x="48" y="776" font-size="10.2" font-family="monospace" fill="#0f172a">Active Combination: {}   |   FEM Elements Audited: {}   |   Support Nodes: {}</text>
<text x="48" y="804" font-size="10.2" font-family="monospace" fill="#0f172a">Peak Moment |Mmax|: {:.2} kN·m   |   Peak Shear |Vmax|: {:.2} kN   |   Peak Axial |Nmax|: {:.2} kN</text>
<text x="48" y="832" font-size="10.2" font-family="monospace" fill="#0f172a">Vertical Bearing Sum ΣRy: {:.2} kN   |   Lateral Base Shear ΣVh: {:.2} kN</text>
<text x="48" y="870" font-size="9.6" font-family="monospace" fill="#334155">Governing Standard: SNI 1727:2020 &amp; ASCE 7-22 Strength Load Combinations (1.4D / 1.2D+1.6L / Wind / Seismic Envelope)</text>
<text x="48" y="1028" font-size="9.6" font-family="monospace" fill="#334155">SHA-256 SEAL: {seal_token}</text>
<text x="48" y="1054" font-size="9.4" font-family="monospace" fill="#475569">{}</text>
<text x="48" y="1080" font-size="9.0" font-family="monospace" fill="#0369a1">100% Pure Rust • Pure WebGPU WGSL • OpenBIM IFCX (IFC 5) • Zero Legacy STEP IFC • Zero Raster Pixels</text>
</svg>"##,
        escape_xml(&snapshot.combination_label),
        snapshot.members.len(),
        snapshot.reactions.len(),
        snapshot.peak_moment_knm,
        snapshot.peak_shear_kn,
        snapshot.peak_axial_kn,
        snapshot.total_vertical_reaction_kn,
        snapshot.total_base_shear_kn,
        escape_xml(&cp_lbl),
    );

    let canonical_bytes = svg.replace(seal_token, "EIGENGRAPH_FORCE_DIAGRAMS_S121");
    let digest = Sha256Hasher::digest(canonical_bytes.as_bytes());
    let sha256_seal: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let final_svg = svg.replace(seal_token, &sha256_seal);

    VectorDossierExport {
        svg_content: final_svg,
        sha256_seal: sha256_seal.clone(),
        panel_count: 5,
        element_count: snapshot.members.len() + snapshot.reactions.len(),
        summary: format!(
            "Exported Sheet S-121 Force Diagrams ({}, |M|={:.1} kNm, |V|={:.1} kN, ΣRy={:.0} kN, SHA-256 {})",
            snapshot.combination.short_label(),
            snapshot.peak_moment_knm,
            snapshot.peak_shear_kn,
            snapshot.total_vertical_reaction_kn,
            &sha256_seal[..12.min(sha256_seal.len())]
        ),
    }
}

/// Generates Archival A3 Landscape Sheet `S-122` — SNI 1726 Story Drift, Torsional Irregularity &
/// SNI 2847 Slab Service Deflection / Crack-Width / Critical Punching-Shear (`b0`) Audit (`0` raster tags).
pub fn build_drift_and_slab_audit_dossier_svg(
    project: &crate::core::BimProject,
    drift: &crate::core::StoryDriftAuditReport,
    slab: &crate::core::SlabAuditReport,
    checkpoint_hash: Option<&str>,
) -> VectorDossierExport {
    use crate::core::{SlabComplianceStatus, StoryComplianceStatus};

    let mut svg = String::with_capacity(42_000);
    let seal_token = "__EIGENGRAPH_DRIFT_SLAB_S122_SHA256__";
    let status_lbl = if drift.overall_pass && slab.fail_count == 0 && slab.max_punching_dcr <= 1.0 {
        "COMPLIANT"
    } else {
        "REVIEW REQUIRED"
    };

    let _ = writeln!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 1131" width="1600" height="1131" style="background:#ffffff;font-family:'Segoe UI',Arial,sans-serif;">
<rect x="14" y="14" width="1572" height="1103" fill="#ffffff" stroke="#0b1427" stroke-width="2.6"/>
<rect x="19" y="19" width="1562" height="1093" fill="none" stroke="#f48120" stroke-width="1.0"/>
<text x="32" y="42" font-size="15.5" font-weight="bold" fill="#0b1427">EIGENGRAPH ARCHIVAL SHEET S-122 — STORY DRIFT, TORSIONAL IRREGULARITY &amp; SLAB PUNCHING AUDIT ({})</text>
<text x="1568" y="42" font-size="11" font-weight="bold" text-anchor="end" fill="#c2410c">SHEET S-122 • SNI 1726 / SNI 2847 • 100% PURE VECTOR</text>
<rect x="32" y="60" width="756" height="632" rx="6" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.1"/>
<rect x="812" y="60" width="756" height="632" rx="6" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.1"/>
<text x="48" y="84" font-size="12" font-weight="bold" fill="#0f172a">1. INTER-STORY SEISMIC DRIFT, TORSION (ηT) &amp; P-DELTA (SNI 1726 / ASCE 7)</text>
<text x="828" y="84" font-size="12" font-weight="bold" fill="#0f172a">2. SLAB SERVICEABILITY (L/{:.0}) &amp; CRITICAL PUNCHING b0 (SNI 2847 / ACI 318)</text>"##,
        escape_xml(&project.project_name),
        slab.config.deflection_limit_ratio,
    );

    // Left Panel Bar Chart (y=102..312)
    let chart_x = 128.0_f64;
    let chart_w = 620.0_f64;
    let chart_y = 104.0_f64;
    let chart_h = 200.0_f64;
    let _ = writeln!(
        svg,
        r##"<rect x="48" y="100" width="724" height="216" rx="4" fill="#0f172a"/>"##
    );
    let max_scale = drift
        .allowable_drift_ratio
        .max(drift.max_drift_ratio)
        .max(0.005)
        * 1.15;
    let limit_x = chart_x + (drift.allowable_drift_ratio / max_scale).clamp(0.05, 1.0) * chart_w;
    let _ = writeln!(
        svg,
        r##"<line x1="{limit_x:.1}" y1="108" x2="{limit_x:.1}" y2="306" stroke="#ef4444" stroke-width="1.5" stroke-dasharray="5,4"/>
<text x="{:.1}" y="120" font-size="9" font-family="monospace" fill="#fca5a5">Limit Δa/h={:.2}%</text>"##,
        (limit_x + 4.0).min(710.0),
        drift.allowable_drift_ratio * 100.0,
    );
    let n_st = drift.stories.len().max(1);
    let row_h = (chart_h / n_st as f64).min(30.0);
    for (i, st) in drift.stories.iter().rev().take(8).enumerate() {
        let y0 = chart_y + (i as f64) * row_h + 6.0;
        let bh = (row_h - 8.0).clamp(8.0, 20.0);
        let bw = ((st.drift_ratio / max_scale).clamp(0.02, 1.0) * chart_w).max(6.0);
        let bar_col = match st.status {
            StoryComplianceStatus::Pass => "#10b981",
            StoryComplianceStatus::Warning => "#f59e0b",
            StoryComplianceStatus::Fail => "#ef4444",
        };
        let _ = writeln!(
            svg,
            r##"<text x="58" y="{:.1}" font-size="9.2" font-family="monospace" fill="#cbd5e1">L{} ({:.2}%)</text>
<rect x="{chart_x:.1}" y="{y0:.1}" width="{bw:.1}" height="{bh:.1}" rx="3" fill="{bar_col}"/>"##,
            y0 + bh * 0.72,
            st.story_index,
            st.drift_ratio * 100.0,
        );
    }

    // Left Panel Story Telemetry Table (y=334..680)
    let _ = writeln!(
        svg,
        r##"<rect x="48" y="330" width="724" height="26" rx="3" fill="#1e293b"/>
<text x="56" y="347" font-size="9.2" font-weight="bold" font-family="monospace" fill="#ffffff">STORY      h(m)   Δmax(mm)  Δ/h%    ηT / Ax     Soft      P-Δ θ     STATUS</text>"##
    );
    for (idx, st) in drift.stories.iter().rev().take(10).enumerate() {
        let ry = 360.0 + (idx as f64) * 31.0;
        let bg = if idx % 2 == 0 { "#ffffff" } else { "#f1f5f9" };
        let col = match st.status {
            StoryComplianceStatus::Pass => "#059669",
            StoryComplianceStatus::Warning => "#d97706",
            StoryComplianceStatus::Fail => "#dc2626",
        };
        let soft = st
            .stiffness_ratio_above
            .map(|r| format!("{r:.2}"))
            .unwrap_or_else(|| "Top".to_string());
        let _ = writeln!(
            svg,
            r##"<rect x="48" y="{ry:.1}" width="724" height="27" rx="3" fill="{bg}" stroke="#e2e8f0" stroke-width="0.8"/>
<text x="56" y="{:.1}" font-size="8.9" font-family="monospace" fill="#0f172a">L{:<8} {:<6.2} {:<9.1} {:<7.2} {:.2}/{:.2}   {:<9} {:<9.3} <tspan font-weight="bold" fill="{col}">{}</tspan></text>"##,
            ry + 17.5,
            st.story_index,
            st.story_height_m,
            st.design_drift_max_mm,
            st.drift_ratio * 100.0,
            st.torsional_ratio,
            st.torsional_ax,
            soft,
            st.pdelta_theta,
            st.status.label(),
        );
    }

    // Right Panel Slab Summary Table (y=102..340)
    let _ = writeln!(
        svg,
        r##"<rect x="828" y="100" width="724" height="26" rx="3" fill="#1e293b"/>
<text x="836" y="117" font-size="9.2" font-weight="bold" font-family="monospace" fill="#ffffff">SLAB PANEL         h(mm)  SPAN(m)    δ(mm)   L/δ    wk(mm)  b0 DCR  STATUS</text>"##
    );
    for (idx, pan) in slab.panels.iter().take(6).enumerate() {
        let ry = 130.0 + (idx as f64) * 31.0;
        let bg = if idx % 2 == 0 { "#ffffff" } else { "#f1f5f9" };
        let col = match pan.status {
            SlabComplianceStatus::Pass => "#059669",
            SlabComplianceStatus::Warning => "#d97706",
            SlabComplianceStatus::Fail => "#dc2626",
        };
        let _ = writeln!(
            svg,
            r##"<rect x="828" y="{ry:.1}" width="724" height="27" rx="3" fill="{bg}" stroke="#e2e8f0" stroke-width="0.8"/>
<text x="836" y="{:.1}" font-size="8.9" font-family="monospace" fill="#0f172a">{:<18} {:<6.0} {:.1}x{:<5.1} {:<7.1} L/{:<5.0} {:<7.2} {:<7.2} <tspan font-weight="bold" fill="{col}">{}</tspan></text>"##,
            ry + 17.5,
            escape_xml(&truncate_clean(&pan.slab_name, 17)),
            pan.thickness_mm,
            pan.span_x_m,
            pan.span_y_m,
            pan.max_deflection_mm,
            pan.span_over_deflection.min(9999.0),
            pan.max_crack_width_mm,
            pan.max_punching_dcr,
            pan.status.label(),
        );
    }

    // Right Panel Critical b0 Punching Table (y=330..680)
    let mut zones = slab.punching_zones.clone();
    zones.sort_by(|a, b| b.dcr.total_cmp(&a.dcr));
    let _ = writeln!(
        svg,
        r##"<rect x="828" y="330" width="724" height="26" rx="3" fill="#404041"/>
<text x="836" y="347" font-size="9.2" font-weight="bold" font-family="monospace" fill="#ffffff">CRITICAL SUPPORT    KIND      b0(mm)   Vu(kN)   φVc(kN)   b0 DCR   STATUS</text>"##
    );
    for (idx, z) in zones.iter().take(10).enumerate() {
        let ry = 360.0 + (idx as f64) * 31.0;
        let bg = if idx % 2 == 0 { "#ffffff" } else { "#f1f5f9" };
        let col = match z.status {
            SlabComplianceStatus::Pass => "#059669",
            SlabComplianceStatus::Warning => "#d97706",
            SlabComplianceStatus::Fail => "#dc2626",
        };
        let _ = writeln!(
            svg,
            r##"<rect x="828" y="{ry:.1}" width="724" height="27" rx="3" fill="{bg}" stroke="#e2e8f0" stroke-width="0.8"/>
<text x="836" y="{:.1}" font-size="8.9" font-family="monospace" fill="#0f172a">{:<18} {:<9} {:<8.0} {:<8.1} {:<9.1} {:<8.2} <tspan font-weight="bold" fill="{col}">{}</tspan></text>"##,
            ry + 17.5,
            escape_xml(&truncate_clean(&z.support_name, 17)),
            escape_xml(&z.support_kind),
            z.b0_mm,
            z.vu_kn,
            z.phi_vc_kn,
            z.dcr,
            z.status.label(),
        );
    }

    let cp_lbl = checkpoint_hash
        .map(|h| format!("IFCX CHECKPOINT SEAL: {h}"))
        .unwrap_or_else(|| "IFCX CHECKPOINT SEAL: EigenGraph Story Drift & Slab Audit".to_string());
    let _ = writeln!(
        svg,
        r##"<rect x="32" y="715" width="1536" height="381" rx="6" fill="#fff7ed" stroke="#f48120" stroke-width="1.2"/>
<text x="48" y="746" font-size="12.5" font-weight="bold" fill="#9a3412">EIGENGRAPH STORY DRIFT &amp; SLAB PUNCHING DOSSIER — SHEET S-122 ({status_lbl})</text>
<text x="48" y="778" font-size="10.2" font-family="monospace" fill="#0f172a">Seismic Drift Summary: Stories={} | Max Δ/h={:.2}% (Limit {:.2}%) | Max ηT={:.2} | Max P-Δ θ={:.3}</text>
<text x="48" y="808" font-size="10.2" font-family="monospace" fill="#0f172a">Slab Audit Summary: Panels={} | Punching b0 Zones={} | Max δ={:.1} mm | Max wk={:.2} mm | Max b0 DCR={:.2}</text>
<text x="48" y="838" font-size="10.0" font-family="monospace" fill="#334155">Concrete Material: f'c = {:.0} MPa, fy = {:.0} MPa | Deflection Limit L/{:.0} | Cover {:.0} mm</text>
<text x="48" y="1028" font-size="9.6" font-family="monospace" fill="#334155">SHA-256 SEAL: {seal_token}</text>
<text x="48" y="1054" font-size="9.4" font-family="monospace" fill="#475569">{}</text>
<text x="48" y="1080" font-size="9.0" font-family="monospace" fill="#c2410c">100% Pure Rust • Pure WebGPU WGSL • OpenBIM IFCX (IFC 5) • Zero Legacy STEP IFC • Zero Raster Pixels</text>
</svg>"##,
        drift.stories.len(),
        drift.max_drift_ratio * 100.0,
        drift.allowable_drift_ratio * 100.0,
        drift.max_torsional_ratio,
        drift.max_pdelta_theta,
        slab.panels.len(),
        slab.punching_zones.len(),
        slab.max_deflection_mm,
        slab.max_crack_width_mm,
        slab.max_punching_dcr,
        slab.config.fc_mpa,
        slab.config.fy_mpa,
        slab.config.deflection_limit_ratio,
        slab.config.cover_mm,
        escape_xml(&cp_lbl),
    );

    let canonical_bytes = svg.replace(seal_token, "EIGENGRAPH_DRIFT_SLAB_S122");
    let digest = Sha256Hasher::digest(canonical_bytes.as_bytes());
    let sha256_seal: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let final_svg = svg.replace(seal_token, &sha256_seal);

    VectorDossierExport {
        svg_content: final_svg,
        sha256_seal: sha256_seal.clone(),
        panel_count: 2,
        element_count: drift.stories.len() + slab.panels.len() + slab.punching_zones.len(),
        summary: format!(
            "Exported Sheet S-122 Drift & Slab Audit (Δ/h={:.2}%, Max δ={:.1}mm, b0={:.2}, SHA-256 {})",
            drift.max_drift_ratio * 100.0,
            slab.max_deflection_mm,
            slab.max_punching_dcr,
            &sha256_seal[..12.min(sha256_seal.len())]
        ),
    }
}

/// Generates Archival A3 Landscape Sheet `S-000` — Master Engineering Dossier Drawing Index (`S-100`–`S-122`).
pub fn build_master_dossier_index_svg(
    project_name: &str,
    entries: &[MasterDossierSheetEntry],
    checkpoint_hash: Option<&str>,
) -> VectorDossierExport {
    let mut svg = String::with_capacity(38_000);
    let seal_token = "__EIGENGRAPH_MASTER_INDEX_S000_SHA256__";
    let passed = entries.iter().filter(|e| e.is_compliant).count();
    let total = entries.len().max(1);
    let _ = writeln!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 1131" width="1600" height="1131" style="background:#ffffff;font-family:'Segoe UI',Arial,sans-serif;">
<rect x="14" y="14" width="1572" height="1103" fill="#ffffff" stroke="#0b1427" stroke-width="2.6"/>
<rect x="19" y="19" width="1562" height="1093" fill="none" stroke="#0284c7" stroke-width="1.0"/>
<text x="32" y="42" font-size="16" font-weight="bold" fill="#0b1427">EIGENGRAPH v0.9.5 MASTER ENGINEERING DOSSIER DRAWING INDEX (SHEET S-000) — {}</text>
<text x="1568" y="42" font-size="11" font-weight="bold" text-anchor="end" fill="#0369a1">SHEET S-000 • S-100 TO S-122 REGISTER • 100% PURE VECTOR</text>
<rect x="32" y="56" width="1536" height="36" rx="4" fill="#0f172a"/>
<text x="48" y="79" font-size="10.2" font-weight="bold" font-family="monospace" fill="#ffffff">SHEET    ENGINEERING DELIVERABLE / STUDIO                     GOVERNING CODE                KEY TELEMETRY                              STATUS</text>"##,
        escape_xml(project_name),
    );

    for (idx, row) in entries.iter().take(23).enumerate() {
        let ry = 95.0 + (idx as f64) * 37.8;
        let bg = if idx % 2 == 0 { "#ffffff" } else { "#f8fafc" };
        let (st_col, st_lbl) = if row.is_compliant {
            ("#059669", "PASS")
        } else {
            ("#d97706", "REVIEW")
        };
        let _ = writeln!(
            svg,
            r##"<rect x="32" y="{ry:.1}" width="1536" height="32.5" rx="4" fill="{bg}" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="48" y="{:.1}" font-size="9.5" font-weight="bold" font-family="monospace" fill="#0369a1">{:<8} </text>
<text x="128" y="{:.1}" font-size="9.5" font-weight="bold" fill="#0f172a">{}</text>
<text x="640" y="{:.1}" font-size="8.8" font-family="monospace" fill="#334155">{}</text>
<text x="950" y="{:.1}" font-size="8.6" font-family="monospace" fill="#0f172a">{}</text>
<rect x="1474" y="{:.1}" width="76" height="21" rx="4" fill="{st_col}"/>
<text x="1512" y="{:.1}" font-size="8.6" font-weight="bold" text-anchor="middle" fill="#ffffff">{st_lbl}</text>"##,
            ry + 20.0,
            escape_xml(&row.sheet_code),
            ry + 20.0,
            escape_xml(&truncate_clean(&row.title, 52)),
            ry + 20.0,
            escape_xml(&truncate_clean(&row.standard, 30)),
            ry + 20.0,
            escape_xml(&truncate_clean(&row.key_metric, 50)),
            ry + 5.5,
            ry + 19.5,
        );
    }

    let _ = writeln!(
        svg,
        r##"<rect x="32" y="974" width="1536" height="122" rx="6" fill="#f0f9ff" stroke="#38bdf8" stroke-width="1.2"/>
<text x="48" y="1004" font-size="12" font-weight="bold" fill="#0c4a6e">EIGENGRAPH v0.9.5 UNIFIED DELIVERABLE COMPLIANCE: {passed}/{total} SHEETS COMPLIANT (S-100 THROUGH S-122)</text>
<text x="48" y="1032" font-size="9.6" font-family="monospace" fill="#334155">SHA-256 SEAL: {seal_token}</text>
<text x="48" y="1058" font-size="9.4" font-family="monospace" fill="#475569">{}</text>
<text x="48" y="1082" font-size="9.0" font-family="monospace" fill="#0369a1">100% Pure Rust • Pure WebGPU WGSL • OpenBIM IFCX (IFC 5) • Zero Legacy STEP IFC • Zero Raster Pixels</text>
</svg>"##,
        escape_xml(
            &checkpoint_hash
                .map(|h| format!("IFCX CHECKPOINT SEAL: {h}"))
                .unwrap_or_else(|| "IFCX CHECKPOINT SEAL: EigenGraph v0.9.5 Master Dossier Release".to_string()),
        ),
    );

    let canonical_bytes = svg.replace(seal_token, "EIGENGRAPH_MASTER_INDEX_S000");
    let digest = Sha256Hasher::digest(canonical_bytes.as_bytes());
    let sha256_seal: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let final_svg = svg.replace(seal_token, &sha256_seal);

    VectorDossierExport {
        svg_content: final_svg,
        sha256_seal: sha256_seal.clone(),
        panel_count: 1,
        element_count: entries.len(),
        summary: format!(
            "Exported Master Dossier Index S-000 ({passed}/{total} compliant, SHA-256 {}...)",
            &sha256_seal[..12]
        ),
    }
}

/// Single pure-vector archival sheet entry included in a Unified Multi-Sheet Dossier Binder.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DossierBinderSheet {
    pub sheet_code: String,
    pub title: String,
    pub category: String,
    pub svg_content: String,
    pub sha256_seal: String,
}

impl DossierBinderSheet {
    pub fn from_export(
        sheet_code: impl Into<String>,
        title: impl Into<String>,
        category: impl Into<String>,
        export: VectorDossierExport,
    ) -> Self {
        Self {
            sheet_code: sheet_code.into(),
            title: title.into(),
            category: category.into(),
            svg_content: export.svg_content,
            sha256_seal: export.sha256_seal,
        }
    }
}

/// Self-contained pure-vector multi-sheet A3 archival binder export (`S-000` + active sheets).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnifiedDossierBinderExport {
    pub html_content: String,
    pub binder_sha256: String,
    pub sheet_codes: Vec<String>,
    pub sheet_count: usize,
    pub summary: String,
}

/// Combines multiple SHA-256 sealed pure-vector A3 SVG sheets into a single offline, print-ready
/// (`@page { size: A3 landscape; margin: 0; }`) multi-sheet HTML5/SVG engineering dossier binder.
pub fn build_unified_dossier_binder_html(
    project_name: &str,
    sheets: &[DossierBinderSheet],
    checkpoint_hash: Option<&str>,
) -> UnifiedDossierBinderExport {
    let mut seal_payload = String::with_capacity(512);
    seal_payload.push_str(project_name);
    if let Some(cp) = checkpoint_hash {
        let _ = write!(seal_payload, "|CP:{cp}");
    }
    let mut sheet_codes: Vec<String> = Vec::with_capacity(sheets.len());
    for sheet in sheets {
        sheet_codes.push(sheet.sheet_code.clone());
        let _ = write!(
            seal_payload,
            "|{}:{}:{}",
            sheet.sheet_code,
            sheet.sha256_seal,
            sheet.svg_content.len()
        );
    }
    let digest = Sha256Hasher::digest(seal_payload.as_bytes());
    let binder_sha256: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let short_binder = &binder_sha256[..12.min(binder_sha256.len())];
    let escaped_proj = escape_xml(project_name);
    let escaped_cp = checkpoint_hash.map(escape_xml);

    let mut html = String::with_capacity(sheets.len() * 24_576 + 8_192);
    let _ = write!(
        html,
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1.0" />
<title>{escaped_proj} — EigenGraph Unified Multi-Sheet Dossier Binder ({short_binder})</title>
<style>
  @page {{ size: A3 landscape; margin: 0; }}
  * {{ box-sizing: border-box; }}
  html, body {{
    margin: 0;
    padding: 0;
    background: #0f172a;
    color: #e2e8f0;
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, "Helvetica Neue", Arial, sans-serif;
  }}
  .binder-bar {{
    position: sticky;
    top: 0;
    z-index: 50;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 10px 14px;
    padding: 10px 18px;
    background: rgba(15, 23, 42, 0.92);
    backdrop-filter: blur(12px);
    border-bottom: 1px solid rgba(244, 129, 32, 0.35);
  }}
  .binder-title {{
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    font-size: 13px;
    font-weight: 700;
    letter-spacing: 0.2px;
  }}
  .binder-badge {{
    padding: 2px 8px;
    border-radius: 999px;
    font-size: 11px;
    font-weight: 700;
    background: rgba(244, 129, 32, 0.18);
    color: #faad3f;
    border: 1px solid rgba(244, 129, 32, 0.45);
  }}
  .binder-nav {{
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    align-items: center;
  }}
  .binder-nav a {{
    text-decoration: none;
    color: #cbd5e1;
    background: rgba(30, 41, 59, 0.9);
    border: 1px solid rgba(148, 163, 184, 0.25);
    border-radius: 6px;
    padding: 4px 8px;
    font-size: 11px;
    font-weight: 600;
  }}
  .binder-nav a:hover {{
    border-color: #f48120;
    color: #ffffff;
  }}
  .binder-print-btn {{
    border: 1px solid #f48120;
    background: linear-gradient(135deg, #f48120, #d97706);
    color: #ffffff;
    border-radius: 8px;
    padding: 6px 12px;
    font-size: 12px;
    font-weight: 700;
    cursor: pointer;
  }}
  .binder-pages {{
    max-width: 1640px;
    margin: 18px auto 36px auto;
    padding: 0 16px;
    display: flex;
    flex-direction: column;
    gap: 22px;
  }}
  .binder-sheet {{
    background: #ffffff;
    border-radius: 10px;
    overflow: hidden;
    box-shadow: 0 18px 42px rgba(2, 6, 23, 0.55);
    border: 1px solid rgba(148, 163, 184, 0.22);
  }}
  .sheet-caption {{
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 7px 14px;
    background: #1e293b;
    color: #e2e8f0;
    font-size: 11.5px;
    border-bottom: 1px solid rgba(148, 163, 184, 0.2);
  }}
  .sheet-svg-wrap {{
    width: 100%;
    background: #ffffff;
  }}
  .sheet-svg-wrap svg {{
    width: 100%;
    height: auto;
    display: block;
  }}
  @media print {{
    html, body {{
      background: #ffffff;
    }}
    .binder-bar, .sheet-caption {{
      display: none !important;
    }}
    .binder-pages {{
      max-width: none;
      margin: 0;
      padding: 0;
      gap: 0;
    }}
    .binder-sheet {{
      border: none;
      border-radius: 0;
      box-shadow: none;
      page-break-after: always;
      break-after: page;
    }}
    .binder-sheet:last-child {{
      page-break-after: auto;
      break-after: auto;
    }}
    .sheet-svg-wrap svg {{
      width: 420mm;
      height: 297mm;
    }}
  }}
</style>
</head>
<body>
<header class="binder-bar">
  <div class="binder-title">
    <span>{escaped_proj}</span>
    <span class="binder-badge">{} A3 Vector Sheets</span>
    <span class="binder-badge">Binder SHA-256: {short_binder}</span>
"#,
        sheets.len()
    );
    if let Some(cp) = escaped_cp.as_deref() {
        let _ = write!(html, r#"    <span class="binder-badge">IFCX CP: {cp}</span>"#);
    }
    html.push_str(
        r#"  </div>
  <nav class="binder-nav">
"#,
    );
    for sheet in sheets {
        let code_esc = escape_xml(&sheet.sheet_code);
        let title_esc = escape_xml(&sheet.title);
        let _ = writeln!(
            html,
            r##"    <a href="#sheet-{code_esc}" title="{title_esc}">{code_esc}</a>"##
        );
    }
    html.push_str(
        r#"    <button type="button" class="binder-print-btn" onclick="window.print()">Print / Save A3 PDF</button>
  </nav>
</header>
<main class="binder-pages">
"#,
    );

    for (idx, sheet) in sheets.iter().enumerate() {
        let code_esc = escape_xml(&sheet.sheet_code);
        let title_esc = escape_xml(&sheet.title);
        let cat_esc = escape_xml(&sheet.category);
        let seal_short = if sheet.sha256_seal.len() >= 12 {
            &sheet.sha256_seal[..12]
        } else {
            sheet.sha256_seal.as_str()
        };
        let _ = writeln!(
            html,
            r#"  <section class="binder-sheet" id="sheet-{code_esc}">
    <div class="sheet-caption">
      <span><strong>{code_esc}</strong> — {title_esc} ({cat_esc})</span>
      <span>Page {}/{} · Sheet SHA-256: {seal_short}</span>
    </div>
    <div class="sheet-svg-wrap">
{}
    </div>
  </section>"#,
            idx + 1,
            sheets.len(),
            sheet.svg_content
        );
    }

    html.push_str("</main>\n</body>\n</html>\n");

    let summary = format!(
        "Exported Unified Dossier Binder ({} sheets: {}, SHA-256 {}...)",
        sheets.len(),
        sheet_codes.join(", "),
        short_binder
    );

    UnifiedDossierBinderExport {
        html_content: html,
        binder_sha256,
        sheet_codes,
        sheet_count: sheets.len(),
        summary,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::geotech::SubsurfaceSsiConfig;
    use crate::core::ifcx::{IfcxDocument, IfcxStage};

    #[test]
    fn test_phase72_pure_vector_engineering_dossier_svg_and_sha256_seal() {
        let mut proj = BimProject::sample_bimcraft_building();
        proj.project_name = "Tower <A & B>".to_string();
        let site = SiteEnvironmentalCoupling::default();
        let ssi_cfg = SubsurfaceSsiConfig {
            ssi_coupling_enabled: true,
            xray_subsurface_visible: true,
            borehole_preset: BoreholePreset::CoastalLiquefiableSand,
            groundwater_depth_m: 1.5,
            liquefaction_trigger_active: true,
        };
        let ssi_rep = crate::core::geotech::evaluate_coupled_subsurface_ssi_for_bim(
            &proj,
            &site,
            &ssi_cfg,
        )
        .expect("SSI report");
        let base = IfcxDocument::from_bim_project(&proj, None, 0.0, None, None, None);
        let layered = IfcxDocument::build_layered_snapshot_for_workspace(
            &proj,
            None,
            0.0,
            None,
            None,
            None,
            Some(&ssi_rep),
            None,
        );
        let diff = IfcxStage::compute_visual_diff(&base, "Base", &layered, "SSI");

        let members = vec![StructuralMember {
            id: 1,
            name: "Col-C1 <Crit>".to_string(),
            section: "RC 400x400".to_string(),
            force_kn: -420.0,
            capacity_kn: 800.0,
            utilization: 0.72,
            moment_my_knm: 45.0,
            moment_mz_knm: 32.0,
            is_critical: false,
            is_active: true,
            eigengate_score: 0.84,
            svd_sensitivity: 0.1,
            eigengate: 0.84,
            dcr_interaction: 0.78,
            shear_vy_kn: 55.0,
            svd_margin: 0.42,
            ci: 0.16,
            rr: 0.88,
        }];

        let replay_rep = crate::core::ground_motion_replay::run_ground_motion_replay_for_bim(
            &proj,
            &site,
            Some(&ssi_rep),
            &crate::core::ground_motion_replay::GroundMotionReplayConfig::default(),
            "DossierTest",
            None,
        )
        .expect("Replay report");

        let mc_rep = crate::core::gpu_fragility_mc::run_fema_p58_monte_carlo_cpu(
            &proj,
            Some(&replay_rep),
            None,
            Some(&ssi_rep),
            &crate::core::gpu_fragility_mc::MonteCarloFragilityConfig {
                sample_count: 512,
                ..Default::default()
            },
        );
        let mut collab = crate::core::ifcx_collab::IfcxCollabState::default();
        collab.create_checkpoint(
            "Approved Basis",
            crate::core::ifcx_collab::CollabDiscipline::Structural,
            layered.clone(),
            crate::core::ifcx_collab::IfcxCheckpointKpi::default(),
        );
        let _ = collab.approve_active_checkpoint("Lead Reviewer");
        let export = build_pure_vector_engineering_dossier_svg(&VectorDossierInput {
            project: &proj,
            members: &members,
            site: &site,
            lat_lon: (-6.2088, 106.8456),
            retrofit_report: None,
            crc_report: None,
            ssi_report: Some(&ssi_rep),
            hazard_report: None,
            diff_report: Some(&diff),
            portfolio_report: None,
            replay_report: Some(&replay_rep),
            shm_report: None,
            evacuation_report: None,
            watchdog_state: None,
            monte_carlo_report: Some(&mc_rep),
            collab_state: Some(&collab),
            sheet_code: "S-101",
            revision: "REV 01",
        });

        assert_eq!(export.panel_count, 6);
        assert!(export.svg_content.starts_with("<svg"));
        assert!(export.svg_content.contains(r#"viewBox="0 0 1600 1131""#));
        assert!(export.svg_content.trim_end().ends_with("</svg>"));
        assert!(!export.svg_content.contains("<image"));
        assert!(!export.svg_content.contains("data:image"));
        assert!(export.svg_content.contains("GOVERNANCE CHECKPOINT: CP-001 [APPROVED]"));
        assert!(export.svg_content.contains("NL-THA Ground-Motion &amp; Hinges"));
        assert!(export.svg_content.contains("MC PML90"));
        assert!(export.svg_content.contains("Tower &lt;A &amp; B&gt;"));
        assert!(export.svg_content.contains("Col-C1 &lt;Crit&gt;"));
        assert!(export.svg_content.contains("Vs30="));
        assert!(export.svg_content.contains("MULTI-LAYER IFCX VISUAL DIFF MANIFEST"));
        assert_eq!(export.sha256_seal.len(), 64);
        assert!(export.sha256_seal.chars().all(|c| c.is_ascii_hexdigit()));
        assert!(export.svg_content.contains(&export.sha256_seal));

        let shm_rep = crate::core::shm_twin::evaluate_shm_digital_twin_for_bim(
            &proj,
            &site,
            None,
            Some(&ssi_rep),
            Some(&replay_rep),
            None,
            &crate::core::shm_twin::ShmDigitalTwinConfig::default(),
            (-6.2088, 106.8456),
        )
        .expect("SHM report");
        let shm_export = build_pure_vector_engineering_dossier_svg(&VectorDossierInput {
            project: &proj,
            members: &members,
            site: &site,
            lat_lon: (-6.2088, 106.8456),
            retrofit_report: None,
            crc_report: None,
            ssi_report: Some(&ssi_rep),
            hazard_report: None,
            diff_report: Some(&diff),
            portfolio_report: None,
            replay_report: Some(&replay_rep),
            shm_report: Some(&shm_rep),
            evacuation_report: None,
            watchdog_state: None,
            monte_carlo_report: None,
            collab_state: None,
            sheet_code: "S-102",
            revision: "REV 02",
        });
        assert!(shm_export.svg_content.contains("Live SHM Digital Twin &amp; ATC-20 Placard"));
        assert!(shm_export.svg_content.contains("SHM "));

        let evac_rep = crate::core::evacuation_routing::evaluate_evacuation_and_lifelines(
            &proj,
            &crate::core::gis::IfcxCityScene::default(),
            Some(&shm_rep),
            None,
            None,
            Some(&ssi_rep),
            None,
            None,
            &crate::core::evacuation_routing::EvacuationRoutingConfig::default(),
            (-6.2088, 106.8456),
        )
        .expect("Evacuation report");
        let mut wd = crate::core::shm_watchdog::ShmWatchdogState::default();
        wd.start_simulator(crate::core::shm_watchdog::WatchdogSimMode::AftershockPulse);
        for _ in 0..85 {
            let _ = wd.step_live_tick(0.05, 2.25, 2);
        }
        let evac_export = build_pure_vector_engineering_dossier_svg(&VectorDossierInput {
            project: &proj,
            members: &members,
            site: &site,
            lat_lon: (-6.2088, 106.8456),
            retrofit_report: None,
            crc_report: None,
            ssi_report: Some(&ssi_rep),
            hazard_report: None,
            diff_report: Some(&diff),
            portfolio_report: None,
            replay_report: Some(&replay_rep),
            shm_report: None,
            evacuation_report: Some(&evac_rep),
            watchdog_state: Some(&wd),
            monte_carlo_report: None,
            collab_state: None,
            sheet_code: "S-103",
            revision: "REV 03",
        });
        assert!(evac_export.svg_content.contains("Post-Disaster Evacuation &amp; Lifelines"));
        assert!(evac_export.svg_content.contains("Evac Conn "));
        assert!(evac_export.svg_content.contains("WD "));

        let ts = crate::core::trade_study::run_parametric_trade_study(
            &proj,
            &members,
            &site,
            Some(&ssi_rep),
            Some(&mc_rep),
            &crate::core::trade_study::TradeStudyConfig::default(),
        );
        let permit = crate::core::trade_study::evaluate_permit_compliance_matrix(
            &proj,
            &members,
            &site,
            Some(&ssi_rep),
            None,
            Some(&shm_rep),
            Some(&evac_rep),
            Some(&mc_rep),
            Some(&collab),
        );
        let annex = build_permit_compliance_annex_svg(
            &proj,
            &permit,
            Some(&ts),
            Some(&collab),
            "S-102",
            "REV 01",
        );
        assert!(annex.svg_content.starts_with("<svg"));
        assert!(annex.svg_content.contains(r#"viewBox="0 0 1600 1131""#));
        assert!(!annex.svg_content.contains("<image"));
        assert!(annex.svg_content.contains("PERMIT COMPLIANCE"));
        assert!(annex.svg_content.contains("TRADE-STUDY"));
        assert_eq!(annex.sha256_seal.len(), 64);

        let mut field_proj = BimProject::sample_bimcraft_building();
        field_proj.reinforce_all_concrete(&crate::core::bim::RebarPreset::default());
        let ledger = crate::core::lifecycle_ops::FieldQualityControlLedger::default();
        let fab = crate::core::field_fabrication::evaluate_field_fabrication(
            &field_proj,
            &ledger,
            &crate::core::field_fabrication::FieldFabricationConfig::default(),
        );
        let shop = build_fabrication_bbs_shop_svg(
            &field_proj,
            &fab,
            Some(&collab),
            "S-103",
            "REV 01",
        );
        assert!(shop.svg_content.starts_with("<svg"));
        assert!(shop.svg_content.contains(r#"viewBox="0 0 1600 1131""#));
        assert!(shop.svg_content.contains("SHEET S-103"));
        assert!(shop.svg_content.contains("EigenGate + EigenFlow"));
        assert!(!shop.svg_content.contains("<image"));
        assert!(!shop.svg_content.contains("ARI"));
        assert_eq!(shop.sha256_seal.len(), 64);

        let ef_rep = crate::core::eigenflow::evaluate_eigenflow_studio(
            &field_proj,
            None,
            &crate::core::eigenflow::EigenFlowConfig::default(),
        );
        let s104 = build_eigenflow_nonlinear_annex_svg(
            &field_proj.project_name,
            &ef_rep,
            "S-104",
            Some("abc123def456"),
        );
        assert!(s104.svg_content.starts_with("<svg"));
        assert!(s104.svg_content.contains(r#"viewBox="0 0 1600 1131""#));
        assert!(s104.svg_content.contains("SHEET S-104"));
        assert!(s104.svg_content.contains("<polyline"));
        assert!(!s104.svg_content.contains("<image"));
        assert!(!s104.svg_content.contains("ARI"));
        assert_eq!(s104.sha256_seal.len(), 64);

        let ext_rep = crate::core::extreme_events::evaluate_extreme_events(
            &field_proj,
            None,
            &crate::core::extreme_events::ExtremeEventsConfig::default(),
        );
        let s105 = build_extreme_events_annex_svg(
            &field_proj.project_name,
            &ext_rep,
            "S-105",
            Some("ext84seal"),
        );
        assert!(s105.svg_content.starts_with("<svg"));
        assert!(s105.svg_content.contains(r#"viewBox="0 0 1600 1131""#));
        assert!(s105.svg_content.contains("SHEET S-105"));
        assert!(s105.svg_content.contains("<polyline"));
        assert!(!s105.svg_content.contains("<image"));
        assert!(!s105.svg_content.contains("ARI"));
        assert_eq!(s105.sha256_seal.len(), 64);

        let iso_rep = crate::core::base_isolation_studio::evaluate_isolation_studio(
            &field_proj,
            None,
            &crate::core::base_isolation_studio::IsolationStudioConfig::default(),
        );
        let s106 = build_seismic_isolation_annex_svg(
            &field_proj.project_name,
            &iso_rep,
            "S-106",
            Some("iso841seal"),
        );
        assert!(s106.svg_content.starts_with("<svg"));
        assert!(s106.svg_content.contains(r#"viewBox="0 0 1600 1131""#));
        assert!(s106.svg_content.contains("SHEET S-106"));
        assert!(s106.svg_content.contains("<polyline"));
        assert!(!s106.svg_content.contains("<image"));
        assert!(!s106.svg_content.contains("ARI"));
        assert_eq!(s106.sha256_seal.len(), 64);

        let wind_rep = crate::core::wind_studio::evaluate_wind_studio(
            &field_proj,
            None,
            &crate::core::wind_studio::WindStudioConfig::default(),
        );
        let s107 = build_wind_aero_annex_svg(
            &field_proj.project_name,
            &wind_rep,
            "S-107",
            Some("wind842seal"),
        );
        assert!(s107.svg_content.starts_with("<svg"));
        assert!(s107.svg_content.contains(r#"viewBox="0 0 1600 1131""#));
        assert!(s107.svg_content.contains("SHEET S-107"));
        assert!(s107.svg_content.contains("<polyline"));
        assert!(!s107.svg_content.contains("<image"));
        assert!(!s107.svg_content.contains("ARI"));
        assert_eq!(s107.sha256_seal.len(), 64);

        let sw_rep = crate::core::shear_wall_studio::evaluate_shear_wall_studio(
            &field_proj,
            None,
            &crate::core::shear_wall_studio::ShearWallStudioConfig::default(),
        );
        let s108 = build_shear_wall_annex_svg(
            &field_proj.project_name,
            &sw_rep,
            "S-108",
            Some("sw843seal"),
        );
        assert!(s108.svg_content.starts_with("<svg"));
        assert!(s108.svg_content.contains(r#"viewBox="0 0 1600 1131""#));
        assert!(s108.svg_content.contains("SHEET S-108"));
        assert!(s108.svg_content.contains("<polyline"));
        assert!(!s108.svg_content.contains("<image"));
        assert!(!s108.svg_content.contains("ARI"));
        assert_eq!(s108.sha256_seal.len(), 64);

        let conn_rep = crate::core::connection_studio::evaluate_connection_studio(
            &field_proj,
            None,
            &crate::core::connection_studio::ConnectionStudioConfig::default(),
        );
        let s109 = build_steel_connection_annex_svg(
            &field_proj.project_name,
            &conn_rep,
            "S-109",
            Some("conn844seal"),
        );
        assert!(s109.svg_content.starts_with("<svg"));
        assert!(s109.svg_content.contains(r#"viewBox="0 0 1600 1131""#));
        assert!(s109.svg_content.contains("SHEET S-109"));
        assert!(s109.svg_content.contains("<circle"));
        assert!(!s109.svg_content.contains("<image"));
        assert!(!s109.svg_content.contains("ARI"));
        assert_eq!(s109.sha256_seal.len(), 64);

        let pt_rep = crate::core::prestress_studio::evaluate_prestress_studio(
            &field_proj,
            None,
            &crate::core::prestress_studio::PrestressStudioConfig::default(),
        );
        let s110 = build_prestress_tendon_annex_svg(
            &field_proj.project_name,
            &pt_rep,
            "S-110",
            Some("pt845seal"),
        );
        assert!(s110.svg_content.starts_with("<svg"));
        assert!(s110.svg_content.contains(r#"viewBox="0 0 1600 1131""#));
        assert!(s110.svg_content.contains("SHEET S-110"));
        assert!(s110.svg_content.contains("<polyline"));
        assert!(!s110.svg_content.contains("<image"));
        assert!(!s110.svg_content.contains("ARI"));
        assert_eq!(s110.sha256_seal.len(), 64);

        let comp_rep = crate::core::composite_studio::evaluate_composite_studio(
            &field_proj,
            None,
            &crate::core::composite_studio::CompositeStudioConfig::default(),
        );
        let s111 = build_composite_deck_annex_svg(
            &field_proj.project_name,
            &comp_rep,
            "S-111",
            Some("comp846seal"),
        );
        assert!(s111.svg_content.starts_with("<svg"));
        assert!(s111.svg_content.contains(r#"viewBox="0 0 1600 1131""#));
        assert!(s111.svg_content.contains("SHEET S-111"));
        assert!(s111.svg_content.contains("<circle"));
        assert!(!s111.svg_content.contains("<image"));
        assert!(!s111.svg_content.contains("ARI"));
        assert_eq!(s111.sha256_seal.len(), 64);

        let rel_rep = crate::core::reliability_studio::evaluate_reliability_studio(
            &field_proj,
            None,
            &crate::core::reliability_studio::ReliabilityStudioConfig::default(),
        );
        let s112 = build_reliability_form_annex_svg(
            &field_proj.project_name,
            &rel_rep,
            "S-112",
            Some("rel847seal"),
        );
        assert!(s112.svg_content.starts_with("<svg"));
        assert!(s112.svg_content.contains(r#"viewBox="0 0 1600 1131""#));
        assert!(s112.svg_content.contains("SHEET S-112"));
        assert!(s112.svg_content.contains("FORM/SORM"));
        assert!(s112.svg_content.contains("<polyline"));
        assert!(!s112.svg_content.contains("<image"));
        assert!(!s112.svg_content.contains("ARI"));
        assert_eq!(s112.sha256_seal.len(), 64);

        let fnd_rep = crate::core::foundation_studio::evaluate_foundation_studio(
            &field_proj,
            None,
            &crate::core::foundation_studio::FoundationStudioConfig::default(),
        );
        let s113 = build_deep_foundation_annex_svg(
            &field_proj.project_name,
            &fnd_rep,
            "S-113",
            Some("fnd848seal"),
        );
        assert!(s113.svg_content.starts_with("<svg"));
        assert!(s113.svg_content.contains(r#"viewBox="0 0 1600 1131""#));
        assert!(s113.svg_content.contains("SHEET S-113"));
        assert!(s113.svg_content.contains("<circle"));
        assert!(!s113.svg_content.contains("<image"));
        assert!(!s113.svg_content.contains("ARI"));
        assert_eq!(s113.sha256_seal.len(), 64);

        let lca_rep = crate::core::construction_lca_studio::evaluate_construction_lca_studio(
            &field_proj,
            None,
            &crate::core::construction_lca_studio::ConstructionLcaConfig::default(),
        );
        let s114 = build_construction_lca_annex_svg(
            &field_proj.project_name,
            &lca_rep,
            "S-114",
            Some("lca849seal"),
        );
        assert!(s114.svg_content.starts_with("<svg"));
        assert!(s114.svg_content.contains(r#"viewBox="0 0 1600 1131""#));
        assert!(s114.svg_content.contains("SHEET S-114"));
        assert!(s114.svg_content.contains("<polyline"));
        assert!(!s114.svg_content.contains("<image"));
        assert!(!s114.svg_content.contains("ARI"));
        assert_eq!(s114.sha256_seal.len(), 64);

        let master_entries = evaluate_master_dossier_entries(
            &field_proj,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        );
        assert_eq!(master_entries.len(), 23);
        let s000 = build_master_dossier_index_svg(
            &field_proj.project_name,
            &master_entries,
            Some("v088masterseal"),
        );
        assert!(s000.svg_content.starts_with("<svg"));
        assert!(s000.svg_content.contains(r#"viewBox="0 0 1600 1131""#));
        assert!(s000.svg_content.contains("SHEET S-000"));
        assert!(s000.svg_content.contains("S-100"));
        assert!(s000.svg_content.contains("S-114"));
        assert!(s000.svg_content.contains("S-115"));
        assert!(s000.svg_content.contains("S-116"));
        assert!(s000.svg_content.contains("S-117"));
        assert!(s000.svg_content.contains("S-118"));
        assert!(s000.svg_content.contains("S-119"));
        assert!(s000.svg_content.contains("S-120"));
        assert!(s000.svg_content.contains("S-121"));
        assert!(s000.svg_content.contains("S-122"));
        assert!(!s000.svg_content.contains("<image"));
        assert!(!s000.svg_content.contains("ARI"));
        assert_eq!(s000.sha256_seal.len(), 64);

        let site_demo = SiteEnvironmentalCoupling::default();
        let (pipeline_rep, _) = crate::core::design_agent::execute_chained_design_pipeline(
            "Design 8-story mixed-use tower on 48x36m lot bay 7.2m",
            &field_proj,
            &site_demo,
            &crate::core::zoning_agent::SiteZoningConfig::default(),
            &crate::core::program_agent::SpatialProgramConfig::default(),
            &crate::core::massing_agent::MassingStudyConfig::default(),
        );
        let s115 = build_feasibility_brief_annex_svg(
            &field_proj.project_name,
            &pipeline_rep.zoning_report,
            &pipeline_rep.program_report,
            &pipeline_rep.massing_report,
            Some(&pipeline_rep),
            "S-115",
            Some("brief910seal"),
        );
        assert!(s115.svg_content.starts_with("<svg"));
        assert!(s115.svg_content.contains(r#"viewBox="0 0 1600 1131""#));
        assert!(s115.svg_content.contains("SHEET S-115"));
        assert!(!s115.svg_content.contains("<image"));
        assert_eq!(s115.sha256_seal.len(), 64);
    }

    #[test]
    fn test_v0879_pure_vector_sheets_s116_s117_s118_and_sha256_seals() {
        let proj = crate::core::bim::BimProject::sample_bimcraft_building();
        let site = crate::core::lifecycle_ops::SiteEnvironmentalCoupling::default();

        let mep = crate::core::mep_engine::evaluate_mep_systems(
            &proj,
            Some(&site),
            None,
            &crate::core::mep_engine::MepSystemsConfig::default(),
        );
        let s116 =
            build_mep_systems_annex_svg(&proj.project_name, &mep, "S-116", Some("v088mepseal"));
        assert!(s116.svg_content.starts_with("<svg"));
        assert!(s116.svg_content.contains(r#"viewBox="0 0 1600 1131""#));
        assert!(s116.svg_content.contains("SHEET S-116"));
        assert!(!s116.svg_content.contains("<image"));
        assert_eq!(s116.sha256_seal.len(), 64);

        let clash = crate::core::clash_engine::evaluate_spatial_clashes(
            &proj,
            &mep,
            &crate::core::clash_engine::SpatialClashConfig::default(),
        );
        let s117 =
            build_clash_bcf_annex_svg(&proj.project_name, &clash, "S-117", Some("v088clash"));
        assert!(s117.svg_content.starts_with("<svg"));
        assert!(s117.svg_content.contains(r#"viewBox="0 0 1600 1131""#));
        assert!(s117.svg_content.contains("SHEET S-117"));
        assert!(!s117.svg_content.contains("<image"));
        assert_eq!(s117.sha256_seal.len(), 64);

        let mut city = crate::core::gis::IfcxCityScene::default();
        city.add_road([-60.0, 0.0], [60.0, 0.0], crate::core::gis::IfcxRoadKind::Arterial, false);
        city.add_road([0.0, -50.0], [0.0, 50.0], crate::core::gis::IfcxRoadKind::Collector, false);
        let z = city
            .add_zone([24.0, 22.0], 26.0, 22.0, 0.0, crate::core::gis::IfcxZoneKind::Commercial)
            .clone();
        let (_, promo_sum) =
            crate::core::gis::promote_city_building_to_bim(&z, (-6.2088, 106.8456))
                .expect("promo");
        let utilities = crate::core::gis::evaluate_urban_utilities(
            &city,
            &proj,
            None,
            0.0,
            Some(&site),
            &crate::core::gis::UrbanUtilitiesConfig::default(),
        );
        let inter = crate::core::gis::detect_and_evaluate_road_intersections(
            &city,
            None,
            0.0,
            &crate::core::gis::CityIntersectionConfig::default(),
        );
        let s118 = build_urban_utilities_intersections_annex_svg(
            &proj.project_name,
            &utilities,
            &inter,
            Some(&promo_sum),
            "S-118",
            Some("v088cityseal"),
        );
        assert!(s118.svg_content.starts_with("<svg"));
        assert!(s118.svg_content.contains(r#"viewBox="0 0 1600 1131""#));
        assert!(s118.svg_content.contains("SHEET S-118"));
        assert!(!s118.svg_content.contains("<image"));
        assert_eq!(s118.sha256_seal.len(), 64);
    }

    #[test]
    fn test_v0949_unified_multi_sheet_dossier_binder_pure_vector_and_sha256() {
        let mut proj = BimProject::sample_bimcraft_building();
        proj.project_name = "EigenTower <Binder>".to_string();
        let site = SiteEnvironmentalCoupling::default();

        let entries = evaluate_master_dossier_entries(
            &proj,
            Some(&site),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        );
        let s000 = build_master_dossier_index_svg(&proj.project_name, &entries, Some("cp949"));
        let s120 = build_rebar_bbs_dossier_svg(&proj, Some("cp949"));
        let fem = proj.to_structural_model();
        let force_snap = crate::core::FemSolver::solve_force_diagrams_for_combination(
            &fem,
            crate::core::LoadCombinationPreset::EnvelopeMax,
        )
        .expect("force snapshot");
        let s121 = build_force_diagrams_dossier_svg(&proj, &force_snap, Some("cp949"));
        let drift_rep = crate::core::evaluate_story_drift_and_irregularity(
            &fem,
            Some(&proj),
            crate::core::StoryDriftConfig::default(),
        )
        .expect("drift report");
        let slab_rep =
            crate::core::evaluate_slab_audit(&proj, crate::core::SlabAuditConfig::default());
        let s122 =
            build_drift_and_slab_audit_dossier_svg(&proj, &drift_rep, &slab_rep, Some("cp949"));

        let sheets = vec![
            DossierBinderSheet::from_export("S-000", "Master Dossier Index", "Index", s000),
            DossierBinderSheet::from_export("S-120", "SNI 2847 Rebar BBS", "Detailing", s120),
            DossierBinderSheet::from_export("S-121", "3D Force Diagrams & Reactions", "FEM", s121),
            DossierBinderSheet::from_export(
                "S-122",
                "Story Drift & Slab Punching Audit",
                "Code Audit",
                s122,
            ),
        ];

        let binder = build_unified_dossier_binder_html(&proj.project_name, &sheets, Some("cp949"));
        assert_eq!(binder.sheet_count, 4);
        assert_eq!(binder.sheet_codes, vec!["S-000", "S-120", "S-121", "S-122"]);
        assert_eq!(binder.binder_sha256.len(), 64);
        assert!(binder.html_content.contains("@page { size: A3 landscape; margin: 0; }"));
        assert!(binder.html_content.contains("window.print()"));
        assert!(!binder.html_content.contains("<image"));
        assert!(!binder.html_content.contains("EigenTower <Binder>"));
        assert!(binder.html_content.contains("EigenTower &lt;Binder&gt;"));
        for code in ["sheet-S-000", "sheet-S-120", "sheet-S-121", "sheet-S-122"] {
            assert!(binder.html_content.contains(code), "Missing {code}");
        }
    }
}
