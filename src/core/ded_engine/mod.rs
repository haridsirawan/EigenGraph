//! core/ded_engine — Auto DED 2D Parametric Vector Drawing Engine (v0.9.9 Pillar 2).
//!
//! Generates true-scale, 100% pure-vector A3 landscape (`420mm x 297mm`) construction drawings
//! (`S-200`–`S-205`) directly from `BimProject` / IFCX geometry using ISO 128 line-weight
//! hierarchy (`0.50mm` cut, `0.25mm` projection, `0.18mm` hidden, `0.13mm` dimension),
//! deterministic anti-collision tagging, chained auto-dimensions, and SHA-256 provenance seals.

pub mod diff_cloud;
pub mod layout_2d;
pub mod projection;
pub mod rebar_detail;
pub mod sheets_ded_details;
pub mod sheets_ded_plans;

use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

use crate::core::interop::Sha256Hasher;

pub use diff_cloud::{
    build_all_ded_sheets, build_ded_drawing_set_html, draw_revision_cloud_svg,
    extract_revision_clouds_from_diff, DedDrawingSetExport, RevisionCloudMarker,
};

pub use layout_2d::{
    draw_chained_dimensions, draw_grid_axes_and_bubbles, AntiCollisionPlacer, LabelRect,
};
pub use projection::{
    project_point_to_2d, CutPlaneKind, DedScale, Iso128LineWeight, OrthogonalViewport2D,
    PAPER_A3_HEIGHT_MM, PAPER_A3_WIDTH_MM,
};
pub use rebar_detail::{
    draw_footing_section_detail_1_20, draw_rc_section_detail_1_20, RcSectionDetailSpec,
};
pub use sheets_ded_details::{
    build_ded_sheet_s202_column_details, build_ded_sheet_s203_foundation_plan,
    build_ded_sheet_s204_sections, build_ded_sheet_s205_schedules_and_bbs,
};
pub use sheets_ded_plans::{
    build_ded_sheet_s200_floor_plan, build_ded_sheet_s201_framing_plan,
};

/// Neighboring real-world OSM building footprint rendered strictly as pure-vector context
/// on A3 construction sheets (`S-200`, 0% raster).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DedNeighborFootprint {
    pub name: String,
    pub polygon_enu_m: Vec<[f64; 2]>,
    pub height_m: f32,
}

/// Real-world site provenance, parcel boundary, GSB setback, SNI 1726 spectrum, and nearby
/// OSM building context stamped directly onto pure-vector A3 sheets (`S-200`–`S-205`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DedSiteContext {
    pub site_label: String,
    pub origin_lat_lon: (f64, f64),
    pub pad_elevation_m: f32,
    pub true_north_deg: f64,
    pub parcel_enu_m: Vec<[f64; 2]>,
    pub buildable_enu_m: Vec<[f64; 2]>,
    pub parcel_area_m2: f64,
    pub neighbor_footprints: Vec<DedNeighborFootprint>,
    pub sds_g: f32,
    pub sd1_g: f32,
    pub sdc: String,
    pub site_class: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audit_verdict: Option<String>,
}

/// Configuration options for generating a DED 2D construction sheet.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DedPlanConfig {
    pub scale: DedScale,
    pub revision: String,
    pub drawn_by: String,
    pub show_dimensions: bool,
    pub show_grid_bubbles: bool,
    pub show_member_tags: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title_block: Option<crate::core::TitleBlockProfile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub site_context: Option<DedSiteContext>,
}

impl Default for DedPlanConfig {
    fn default() -> Self {
        Self {
            scale: DedScale::Auto,
            revision: "Rev A".to_string(),
            drawn_by: "EigenGraph Auto-DED".to_string(),
            show_dimensions: true,
            show_grid_bubbles: true,
            show_member_tags: true,
            title_block: None,
            site_context: None,
        }
    }
}

/// Renders a crisp pure-vector architectural True North compass arrow rotated by `north_deg`.
pub(super) fn draw_true_north_arrow_svg(
    svg: &mut String,
    cx: f64,
    cy: f64,
    r: f64,
    north_deg: f64,
) {
    let nr = r.max(4.0);
    let _ = writeln!(
        svg,
        r##"  <g transform="translate({cx:.2},{cy:.2}) rotate({north_deg:.1})">
    <circle cx="0" cy="0" r="{nr:.2}" fill="#ffffff" fill-opacity="0.92" stroke="#0f172a" stroke-width="0.28"/>
    <polygon points="0,{:.2} {:.2},0 0,{:.2}" fill="#0f172a"/>
    <polygon points="0,{:.2} {:.2},0 0,{:.2}" fill="#ffffff" stroke="#0f172a" stroke-width="0.18"/>
    <text x="0" y="{:.2}" font-size="2.3" font-weight="bold" text-anchor="middle" fill="#b91c1c">N</text>
  </g>"##,
        -nr * 0.72,
        nr * 0.28,
        nr * 0.56,
        -nr * 0.72,
        -nr * 0.28,
        nr * 0.56,
        -nr - 1.2,
    );
}

/// Renders pure-vector site parcel boundary (ISO 128 property line), GSB setback ring, and
/// optional neighboring real-world OSM footprints (`0%` raster).
pub(super) fn draw_site_context_overlay_svg(
    svg: &mut String,
    vp: &OrthogonalViewport2D,
    ctx: &DedSiteContext,
    draw_neighbors: bool,
) {
    if draw_neighbors {
        for nb in &ctx.neighbor_footprints {
            if nb.polygon_enu_m.len() < 3 {
                continue;
            }
            let mut pts = String::new();
            let mut sx = 0.0;
            let mut sy = 0.0;
            let mut in_bounds = false;
            for (i, &[ex, ey]) in nb.polygon_enu_m.iter().enumerate() {
                let pp = vp.world_to_paper(crate::core::P2(ex * 1000.0, ey * 1000.0));
                if pp.0 >= 14.0 && pp.0 <= 324.0 && pp.1 >= 22.0 && pp.1 <= 278.0 {
                    in_bounds = true;
                }
                sx += pp.0;
                sy += pp.1;
                if i > 0 {
                    pts.push(' ');
                }
                let _ = write!(pts, "{:.2},{:.2}", pp.0, pp.1);
            }
            if !in_bounds {
                continue;
            }
            let cx = sx / nb.polygon_enu_m.len() as f64;
            let cy = sy / nb.polygon_enu_m.len() as f64;
            let _ = writeln!(
                svg,
                r##"  <polygon points="{pts}" fill="#f1f5f9" stroke="#94a3b8" stroke-width="0.14" stroke-dasharray="1.8,1.0"/>"##,
            );
            if cx >= 20.0 && cx <= 316.0 && cy >= 28.0 && cy <= 270.0 {
                let tag = if nb.name.trim().is_empty() {
                    format!("OSM {:.0}m", nb.height_m)
                } else {
                    format!("{} ({:.0}m)", nb.name.trim(), nb.height_m)
                };
                let _ = writeln!(
                    svg,
                    r##"  <text x="{cx:.2}" y="{cy:.2}" font-size="1.45" text-anchor="middle" fill="#64748b">{}</text>"##,
                    escape_xml(&tag),
                );
            }
        }
    }

    if ctx.parcel_enu_m.len() >= 3 {
        let mut pts = String::new();
        for (i, &[ex, ey]) in ctx.parcel_enu_m.iter().enumerate() {
            let pp = vp.world_to_paper(crate::core::P2(ex * 1000.0, ey * 1000.0));
            if i > 0 {
                pts.push(' ');
            }
            let _ = write!(pts, "{:.2},{:.2}", pp.0, pp.1);
        }
        let _ = writeln!(
            svg,
            r##"  <polygon points="{pts}" fill="none" stroke="#047857" stroke-width="0.35" stroke-dasharray="4.2,1.2,0.8,1.2"/>"##,
        );
    }

    if ctx.buildable_enu_m.len() >= 3 {
        let mut pts = String::new();
        for (i, &[ex, ey]) in ctx.buildable_enu_m.iter().enumerate() {
            let pp = vp.world_to_paper(crate::core::P2(ex * 1000.0, ey * 1000.0));
            if i > 0 {
                pts.push(' ');
            }
            let _ = write!(pts, "{:.2},{:.2}", pp.0, pp.1);
        }
        let _ = writeln!(
            svg,
            r##"  <polygon points="{pts}" fill="none" stroke="#d97706" stroke-width="0.22" stroke-dasharray="2.2,1.4"/>"##,
        );
    }
}

/// Stamps the pure-vector WGS84 Site Geodetic & SNI 1726 Provenance box on A3 sheets (`x=196..320mm`).
pub(super) fn draw_site_geodetic_stamp_svg(svg: &mut String, ctx: &DedSiteContext) {
    let line1 = format!(
        "SITE: {} | WGS84 {:.5}°, {:.5}° | EL {:+.1}m",
        ctx.site_label, ctx.origin_lat_lon.0, ctx.origin_lat_lon.1, ctx.pad_elevation_m
    );
    let line2 = format!(
        "LOT {:.0}m² | SNI 1726 {} Sds {:.2}g / SDC {} | {} OSM NEIGHBORS",
        ctx.parcel_area_m2,
        ctx.site_class,
        ctx.sds_g,
        ctx.sdc,
        ctx.neighbor_footprints.len()
    );
    let _ = writeln!(
        svg,
        r##"  <rect x="196.0" y="13.5" width="124.0" height="10.5" rx="0.8" fill="#f0fdf4" stroke="#047857" stroke-width="0.22"/>
  <text x="198.5" y="17.8" font-size="1.65" font-weight="bold" fill="#065f46">{}</text>
  <text x="198.5" y="21.9" font-size="1.55" fill="#334155">{}</text>"##,
        escape_xml(&line1),
        escape_xml(&line2),
    );
}

/// Verified pure-vector DED 2D construction drawing payload (0% raster, 0 `<image>` tags).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DedSheetExport {
    pub sheet_code: String,
    pub title: String,
    pub scale_label: String,
    pub scale_denom: f64,
    pub svg_content: String,
    pub sha256_seal: String,
    pub element_count: usize,
    pub summary: String,
}

pub(super) fn escape_xml(raw: &str) -> String {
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

pub(crate) fn compute_sha256_hex(content: &str) -> String {
    Sha256Hasher::digest_hex(content.as_bytes())
}

/// Opens a pure-vector A3 landscape (`420mm x 297mm`) SVG document with ISO 128 border,
/// reusable hatch patterns, and standard architectural/structural marker definitions.
pub(super) fn begin_a3_ded_svg(svg: &mut String, title: &str) {
    let w = PAPER_A3_WIDTH_MM;
    let h = PAPER_A3_HEIGHT_MM;
    let _ = writeln!(
        svg,
        r##"<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w:.1} {h:.1}" width="{w:.1}mm" height="{h:.1}mm" font-family="Helvetica, Arial, sans-serif">
  <title>{}</title>
  <defs>
    <pattern id="iso_cut_hatch" width="2.4" height="2.4" patternUnits="userSpaceOnUse" patternTransform="rotate(45)">
      <line x1="0" y1="0" x2="0" y2="2.4" stroke="#334155" stroke-width="0.14"/>
    </pattern>
    <pattern id="iso_col_hatch" width="1.6" height="1.6" patternUnits="userSpaceOnUse" patternTransform="rotate(-45)">
      <line x1="0" y1="0" x2="0" y2="1.6" stroke="#1e293b" stroke-width="0.16"/>
    </pattern>
  </defs>
  <rect x="0" y="0" width="{w:.1}" height="{h:.1}" fill="#ffffff"/>
  <rect x="10.0" y="10.0" width="400.0" height="277.0" fill="none" stroke="#0f172a" stroke-width="0.60"/>
  <rect x="12.0" y="12.0" width="396.0" height="273.0" fill="none" stroke="#334155" stroke-width="0.22"/>"##,
        escape_xml(title),
    );
}

/// Draws the right-hand ISO A3 consultant title block (`x = 330..408`, `y = 12..285`),
/// north arrow, graphic scale bar, ISO 128 line-weight legend, and SHA-256 provenance seal.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_a3_title_block(
    svg: &mut String,
    project_name: &str,
    sheet_code: &str,
    sheet_title: &str,
    level_label: &str,
    scale_denom: f64,
    revision: &str,
    drawn_by: &str,
    notes: &[String],
    seal_preview: &str,
) {
    draw_a3_title_block_with_profile(
        svg,
        project_name,
        sheet_code,
        sheet_title,
        level_label,
        scale_denom,
        revision,
        drawn_by,
        notes,
        seal_preview,
        None,
    );
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_a3_title_block_with_profile(
    svg: &mut String,
    project_name: &str,
    sheet_code: &str,
    sheet_title: &str,
    level_label: &str,
    scale_denom: f64,
    revision: &str,
    drawn_by: &str,
    notes: &[String],
    seal_preview: &str,
    profile: Option<&crate::core::TitleBlockProfile>,
) {
    let bx = 330.0_f64;
    let bw = 78.0_f64;
    let firm_title = profile
        .map(|p| p.firm_name.as_str())
        .unwrap_or("EIGENGRAPH AUTO-DED");
    let firm_tagline = profile
        .map(|p| p.firm_tagline.as_str())
        .unwrap_or("100% PURE-VECTOR • IFCX • ISO 128");
    let logo_svg = profile
        .map(|p| p.render_logo_badge_svg(bx + 2.5, 14.5, 11.0))
        .unwrap_or_default();
    let title_x = if profile.is_some() { bx + 15.5 } else { bx + 3.0 };
    let firm_short: String = firm_title.chars().take(26).collect();
    let tag_short: String = firm_tagline.chars().take(34).collect();
    let _ = writeln!(
        svg,
        r##"  <line x1="{bx:.1}" y1="12.0" x2="{bx:.1}" y2="285.0" stroke="#0f172a" stroke-width="0.45"/>
  <rect x="{bx:.1}" y="12.0" width="{bw:.1}" height="16.0" fill="#0b1427"/>
  {logo_svg}
  <text x="{title_x:.1}" y="19.0" font-size="3.1" font-weight="bold" fill="#d0ebe1">{}</text>
  <text x="{title_x:.1}" y="24.2" font-size="2.0" fill="#93c5fd">{}</text>"##,
        escape_xml(&firm_short.to_ascii_uppercase()),
        escape_xml(&tag_short),
    );

    // North arrow (top of title block info zone)
    let nx = bx + 14.0;
    let ny = 42.0;
    let _ = writeln!(
        svg,
        r##"  <circle cx="{nx:.1}" cy="{ny:.1}" r="6.8" fill="none" stroke="#0f172a" stroke-width="0.25"/>
  <polygon points="{nx:.1},{:.1} {:.1},{:.1} {nx:.1},{:.1}" fill="#0f172a"/>
  <polygon points="{nx:.1},{:.1} {:.1},{:.1} {nx:.1},{:.1}" fill="#ffffff" stroke="#0f172a" stroke-width="0.20"/>
  <text x="{nx:.1}" y="{:.1}" font-size="2.8" font-weight="bold" text-anchor="middle" fill="#0f172a">N</text>"##,
        ny - 6.0,
        nx - 2.3,
        ny + 1.5,
        ny + 0.0,
        ny - 6.0,
        nx + 2.3,
        ny + 1.5,
        ny + 0.0,
        ny - 8.2,
    );

    // Graphic scale bar (true physical length in paper mm!)
    let bar_world_m = if scale_denom >= 90.0 {
        4.0
    } else if scale_denom >= 40.0 {
        2.0
    } else {
        1.0
    };
    let bar_paper_mm = (bar_world_m * 1000.0 / scale_denom).clamp(12.0, 44.0);
    let sx = bx + 28.0;
    let sy = 43.0;
    let half = bar_paper_mm * 0.5;
    let _ = writeln!(
        svg,
        r##"  <text x="{sx:.1}" y="{:.1}" font-size="2.5" font-weight="bold" fill="#0f172a">SCALE 1:{:.0}</text>
  <rect x="{sx:.1}" y="{sy:.1}" width="{half:.2}" height="2.0" fill="#0f172a" stroke="#0f172a" stroke-width="0.18"/>
  <rect x="{:.2}" y="{sy:.1}" width="{half:.2}" height="2.0" fill="#ffffff" stroke="#0f172a" stroke-width="0.18"/>
  <text x="{sx:.1}" y="{:.1}" font-size="2.0" fill="#334155">0</text>
  <text x="{:.2}" y="{:.1}" font-size="2.0" text-anchor="middle" fill="#334155">{:.1}m</text>
  <text x="{:.2}" y="{:.1}" font-size="2.0" text-anchor="end" fill="#334155">{:.1}m</text>
  <line x1="{bx:.1}" y1="53.0" x2="408.0" y2="53.0" stroke="#334155" stroke-width="0.25"/>"##,
        sy - 2.0,
        scale_denom,
        sx + half,
        sy + 4.4,
        sx + half,
        sy + 4.4,
        bar_world_m * 0.5,
        sx + bar_paper_mm,
        sy + 4.4,
        bar_world_m,
    );

    // ISO 128 Line Weight Legend
    let mut ly = 60.0;
    let _ = writeln!(
        svg,
        r##"  <text x="{:.1}" y="{ly:.1}" font-size="2.6" font-weight="bold" fill="#0f172a">ISO 128 LINE WEIGHTS</text>"##,
        bx + 3.0,
    );
    ly += 4.5;
    for (label, sw, dash) in [
        ("Cut Element (0.50mm)", 0.50, ""),
        ("Projection (0.25mm)", 0.25, ""),
        ("Hidden / Soffit (0.18mm)", 0.18, r#" stroke-dasharray="1.8,1.0""#),
        ("Grid Centerline (0.15mm)", 0.15, r#" stroke-dasharray="3.2,0.8,0.5,0.8""#),
        ("Dimension / Tag (0.13mm)", 0.13, ""),
    ] {
        let _ = writeln!(
            svg,
            r##"  <line x1="{:.1}" y1="{ly:.1}" x2="{:.1}" y2="{ly:.1}" stroke="#0f172a" stroke-width="{sw:.2}"{dash}/>
  <text x="{:.1}" y="{:.1}" font-size="2.1" fill="#334155">{label}</text>"##,
            bx + 3.5,
            bx + 18.0,
            bx + 20.5,
            ly + 0.7,
        );
        ly += 4.4;
    }

    // Engineering Notes
    let _ = writeln!(
        svg,
        r##"  <line x1="{bx:.1}" y1="86.0" x2="408.0" y2="86.0" stroke="#334155" stroke-width="0.25"/>
  <text x="{:.1}" y="92.0" font-size="2.6" font-weight="bold" fill="#0f172a">GENERAL NOTES</text>"##,
        bx + 3.0,
    );
    let mut ny_line = 97.0;
    for note in notes.iter().take(10) {
        let _ = writeln!(
            svg,
            r##"  <text x="{:.1}" y="{ny_line:.1}" font-size="2.0" fill="#334155">• {}</text>"##,
            bx + 3.2,
            escape_xml(note),
        );
        ny_line += 4.2;
    }

    // Custom firm revision log & PE/SKA/IPTB authorization block (`y = 148..208`)
    if let Some(p) = profile {
        crate::core::title_block::append_revision_log_rows_svg(svg, bx, 148.0, &p.revisions);
        let _ = writeln!(
            svg,
            r##"  <line x1="{bx:.1}" y1="178.0" x2="408.0" y2="178.0" stroke="#334155" stroke-width="0.22"/>
  <text x="{:.1}" y="183.0" font-size="1.9" fill="#64748b">PROJECT NO. / CLIENT</text>
  <text x="{:.1}" y="187.4" font-size="2.2" font-weight="bold" fill="#0f172a">{} · {}</text>
  <text x="{:.1}" y="192.8" font-size="1.9" fill="#64748b">ENGINEER OF RECORD (EOR)</text>
  <text x="{:.1}" y="197.2" font-size="2.2" font-weight="bold" fill="#0f172a">{}</text>
  <text x="{:.1}" y="201.4" font-size="1.9" fill="#0284c7">License: {}</text>
  <text x="{:.1}" y="206.0" font-size="1.9" fill="#334155">Checked By: {}</text>"##,
            bx + 3.0,
            bx + 3.0,
            escape_xml(&p.project_number),
            escape_xml(&p.client_name.chars().take(20).collect::<String>()),
            bx + 3.0,
            bx + 3.0,
            escape_xml(&p.engineer_of_record),
            bx + 3.0,
            escape_xml(&p.license_number),
            bx + 3.0,
            escape_xml(&p.checked_by),
        );
    }

    let eff_drawn_by = profile.map(|p| p.drawn_by.as_str()).unwrap_or(drawn_by);
    let eff_rev = profile.map(|p| p.current_revision.as_str()).unwrap_or(revision);

    // Bottom Drawing Metadata Block
    let _ = writeln!(
        svg,
        r##"  <line x1="{bx:.1}" y1="210.0" x2="408.0" y2="210.0" stroke="#0f172a" stroke-width="0.40"/>
  <text x="{:.1}" y="216.0" font-size="2.0" fill="#64748b">PROJECT</text>
  <text x="{:.1}" y="221.2" font-size="3.1" font-weight="bold" fill="#0f172a">{}</text>
  <line x1="{bx:.1}" y1="226.0" x2="408.0" y2="226.0" stroke="#94a3b8" stroke-width="0.20"/>
  <text x="{:.1}" y="231.0" font-size="2.0" fill="#64748b">DRAWING TITLE</text>
  <text x="{:.1}" y="236.2" font-size="3.0" font-weight="bold" fill="#0f172a">{}</text>
  <text x="{:.1}" y="241.0" font-size="2.3" fill="#334155">{}</text>
  <line x1="{bx:.1}" y1="246.0" x2="408.0" y2="246.0" stroke="#94a3b8" stroke-width="0.20"/>
  <text x="{:.1}" y="251.0" font-size="2.0" fill="#64748b">DRAWN BY</text>
  <text x="{:.1}" y="255.6" font-size="2.4" fill="#0f172a">{}</text>
  <text x="{:.1}" y="251.0" font-size="2.0" fill="#64748b">REVISION</text>
  <text x="{:.1}" y="255.6" font-size="2.4" font-weight="bold" fill="#0f172a">{}</text>
  <line x1="{bx:.1}" y1="260.0" x2="408.0" y2="260.0" stroke="#0f172a" stroke-width="0.35"/>
  <text x="{:.1}" y="265.0" font-size="2.0" fill="#64748b">SHEET NO.</text>
  <text x="{:.1}" y="274.2" font-size="7.6" font-weight="bold" fill="#0b1427">{}</text>
  <text x="{:.1}" y="274.2" font-size="3.2" font-weight="bold" text-anchor="end" fill="#0284c7">1:{:.0}</text>
  <line x1="{bx:.1}" y1="278.0" x2="408.0" y2="278.0" stroke="#94a3b8" stroke-width="0.18"/>
  <text x="{:.1}" y="282.4" font-size="1.7" fill="#64748b">SHA-256: {}</text>
</svg>"##,
        bx + 3.0,
        bx + 3.0,
        escape_xml(project_name),
        bx + 3.0,
        bx + 3.0,
        escape_xml(sheet_title),
        bx + 3.0,
        escape_xml(level_label),
        bx + 3.0,
        bx + 3.0,
        escape_xml(eff_drawn_by),
        bx + 52.0,
        bx + 52.0,
        escape_xml(eff_rev),
        bx + 3.0,
        bx + 3.0,
        escape_xml(sheet_code),
        bx + 75.0,
        scale_denom,
        bx + 3.0,
        escape_xml(seal_preview),
    );
}
