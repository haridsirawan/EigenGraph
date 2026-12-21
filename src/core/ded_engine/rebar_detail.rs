//! Parametric True-Scale `1:20` RC Cross-Section & Footing Rebar Detailing Primitives (SNI 2847:2019).

use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

use crate::core::ded_engine::escape_xml;
use crate::core::ded_engine::projection::Iso128LineWeight;

/// Parametric reinforced concrete cross-section detailing specification.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RcSectionDetailSpec {
    pub mark: String,
    pub width_mm: f64,
    pub depth_mm: f64,
    pub cover_mm: f64,
    pub main_bar_dia_mm: f64,
    /// Number of longitudinal bars across the top face (beams) or perimeter face (columns).
    pub top_bars: usize,
    /// Number of longitudinal bars across the bottom face (beams) or perimeter face (columns).
    pub bot_bars: usize,
    pub stirrup_dia_mm: f64,
    pub stirrup_spacing_mm: f64,
    pub is_column: bool,
}

impl RcSectionDetailSpec {
    pub fn column_default(mark: impl Into<String>, width_mm: f64, depth_mm: f64) -> Self {
        let side = width_mm.max(depth_mm);
        let dia = if side >= 600.0 { 22.0 } else if side >= 450.0 { 19.0 } else { 16.0 };
        let bars_per_face = if side >= 550.0 { 4 } else { 3 };
        Self {
            mark: mark.into(),
            width_mm,
            depth_mm,
            cover_mm: 40.0,
            main_bar_dia_mm: dia,
            top_bars: bars_per_face,
            bot_bars: bars_per_face,
            stirrup_dia_mm: 10.0,
            stirrup_spacing_mm: 100.0,
            is_column: true,
        }
    }

    pub fn beam_default(mark: impl Into<String>, width_mm: f64, depth_mm: f64) -> Self {
        let dia = if depth_mm >= 600.0 { 19.0 } else { 16.0 };
        let top = if width_mm >= 350.0 { 4 } else { 3 };
        let bot = if width_mm >= 350.0 { 3 } else { 2 };
        Self {
            mark: mark.into(),
            width_mm,
            depth_mm,
            cover_mm: 40.0,
            main_bar_dia_mm: dia,
            top_bars: top,
            bot_bars: bot,
            stirrup_dia_mm: 10.0,
            stirrup_spacing_mm: 125.0,
            is_column: false,
        }
    }
}

/// Renders a true-scale RC section detail (`1:20` default) centered at `(cx, cy)` in paper mm,
/// including ISO 128 concrete outline, closed seismic hoop with 135° hooks, longitudinal bars,
/// overall dimensions, and SNI 2847 reinforcement callouts.
pub fn draw_rc_section_detail_1_20(
    svg: &mut String,
    cx: f64,
    cy: f64,
    scale_denom: f64,
    spec: &RcSectionDetailSpec,
) {
    let s = 1.0 / scale_denom.max(1.0);
    let bw = (spec.width_mm * s).clamp(14.0, 56.0);
    let bh = (spec.depth_mm * s).clamp(14.0, 56.0);
    let x0 = cx - bw * 0.5;
    let y0 = cy - bh * 0.5;
    let cov = (spec.cover_mm * s).clamp(1.2, 4.0);
    let sx0 = x0 + cov;
    let sy0 = y0 + cov;
    let sw = (bw - 2.0 * cov).max(4.0);
    let sh = (bh - 2.0 * cov).max(4.0);
    let bar_r = (spec.main_bar_dia_mm * 0.5 * s).clamp(0.65, 1.8);

    // Concrete section outline (ISO 128 0.50mm cut)
    let _ = writeln!(
        svg,
        r##"  <rect x="{x0:.2}" y="{y0:.2}" width="{bw:.2}" height="{bh:.2}" fill="#f8fafc" stroke="#0f172a" stroke-width="{:.2}"/>
  <rect x="{sx0:.2}" y="{sy0:.2}" width="{sw:.2}" height="{sh:.2}" rx="0.9" fill="none" stroke="#b91c1c" stroke-width="0.34"/>"##,
        Iso128LineWeight::Cut.stroke_mm(),
    );

    // 135-degree seismic stirrup hooks (top-right corner per SNI 2847 §25.3.2)
    let hk = 2.6_f64;
    let hx = sx0 + sw;
    let hy = sy0;
    let _ = writeln!(
        svg,
        r##"  <line x1="{hx:.2}" y1="{hy:.2}" x2="{:.2}" y2="{:.2}" stroke="#b91c1c" stroke-width="0.30"/>
  <line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="#b91c1c" stroke-width="0.30"/>"##,
        hx - hk * 0.707,
        hy + hk * 0.707,
        hx - 0.6,
        hy + 0.6,
        hx - 0.6 - hk * 0.707,
        hy + 0.6 + hk * 0.707,
    );

    // Longitudinal top & bottom bars
    let mut draw_bar_row = |count: usize, y_pos: f64| {
        let n = count.max(2);
        let inset = bar_r + 0.35;
        for i in 0..n {
            let t = i as f64 / (n - 1) as f64;
            let bx = sx0 + inset + t * (sw - 2.0 * inset).max(0.0);
            let _ = writeln!(
                svg,
                r##"  <circle cx="{bx:.2}" cy="{y_pos:.2}" r="{bar_r:.2}" fill="#0f172a" stroke="#1e293b" stroke-width="0.15"/>"##,
            );
        }
    };
    let top_y = sy0 + bar_r + 0.35;
    let bot_y = sy0 + sh - bar_r - 0.35;
    draw_bar_row(spec.top_bars, top_y);
    draw_bar_row(spec.bot_bars, bot_y);

    // Column intermediate side bars
    if spec.is_column && spec.top_bars >= 3 {
        let side_n = spec.top_bars - 2;
        for i in 1..=side_n {
            let t = i as f64 / (side_n + 1) as f64;
            let by = top_y + t * (bot_y - top_y);
            let _ = writeln!(
                svg,
                r##"  <circle cx="{:.2}" cy="{by:.2}" r="{bar_r:.2}" fill="#0f172a"/>
  <circle cx="{:.2}" cy="{by:.2}" r="{bar_r:.2}" fill="#0f172a"/>"##,
                sx0 + bar_r + 0.35,
                sx0 + sw - bar_r - 0.35,
            );
        }
    }

    // Overall width (bottom) and depth (right) dimension lines
    let dim_sw = Iso128LineWeight::Dimension.stroke_mm();
    let dy = y0 + bh + 4.8;
    let dx = x0 + bw + 4.8;
    let _ = writeln!(
        svg,
        r##"  <line x1="{x0:.2}" y1="{dy:.2}" x2="{:.2}" y2="{dy:.2}" stroke="#0f172a" stroke-width="{dim_sw:.2}"/>
  <text x="{cx:.2}" y="{:.2}" font-size="2.1" text-anchor="middle" fill="#0f172a">{:.0} mm</text>
  <line x1="{dx:.2}" y1="{y0:.2}" x2="{dx:.2}" y2="{:.2}" stroke="#0f172a" stroke-width="{dim_sw:.2}"/>
  <text x="{:.2}" y="{cy:.2}" font-size="2.1" text-anchor="middle" fill="#0f172a" transform="rotate(-90 {:.2} {cy:.2})">{:.0} mm</text>"##,
        x0 + bw,
        dy + 2.6,
        spec.width_mm,
        y0 + bh,
        dx + 2.6,
        dx + 2.6,
        spec.depth_mm,
    );

    // Title & reinforcement callout below section
    let total_bars = if spec.is_column {
        spec.top_bars * 2 + spec.top_bars.saturating_sub(2) * 2
    } else {
        spec.top_bars + spec.bot_bars
    };
    let _ = writeln!(
        svg,
        r##"  <text x="{cx:.2}" y="{:.2}" font-size="2.8" font-weight="bold" text-anchor="middle" fill="#0b1427">{} ({:.0}x{:.0})</text>
  <text x="{cx:.2}" y="{:.2}" font-size="2.0" text-anchor="middle" fill="#b91c1c">{}D{:.0} • D{:.0}-{:.0} (cov {:.0}mm)</text>
  <text x="{cx:.2}" y="{:.2}" font-size="1.8" text-anchor="middle" fill="#64748b">SCALE 1:{:.0}</text>"##,
        y0 - 4.2,
        escape_xml(&spec.mark),
        spec.width_mm,
        spec.depth_mm,
        dy + 6.4,
        total_bars,
        spec.main_bar_dia_mm,
        spec.stirrup_dia_mm,
        spec.stirrup_spacing_mm,
        spec.cover_mm,
        dy + 9.2,
        scale_denom,
    );
}

/// Renders a true-scale `1:20` isolated pad footing section detail with pedestal, bottom mat hooks & blinding.
pub fn draw_footing_section_detail_1_20(
    svg: &mut String,
    cx: f64,
    cy: f64,
    scale_denom: f64,
    mark: &str,
    width_mm: f64,
    thick_mm: f64,
    col_w_mm: f64,
) {
    let s = 1.0 / scale_denom.max(1.0);
    let fw = (width_mm * s).clamp(32.0, 96.0);
    let ft = (thick_mm * s).clamp(10.0, 32.0);
    let cw = (col_w_mm * s).clamp(10.0, 26.0);
    let x0 = cx - fw * 0.5;
    let y0 = cy - ft * 0.5;
    let ped_h = 16.0_f64;

    // Lean concrete blinding (50mm)
    let _ = writeln!(
        svg,
        r##"  <rect x="{:.2}" y="{:.2}" width="{:.2}" height="2.2" fill="#e2e8f0" stroke="#64748b" stroke-width="0.20"/>
  <rect x="{x0:.2}" y="{y0:.2}" width="{fw:.2}" height="{ft:.2}" fill="url(#iso_cut_hatch)" stroke="#0f172a" stroke-width="{:.2}"/>
  <rect x="{:.2}" y="{:.2}" width="{cw:.2}" height="{ped_h:.2}" fill="#f8fafc" stroke="#0f172a" stroke-width="{:.2}"/>"##,
        x0 - 2.0,
        y0 + ft,
        fw + 4.0,
        Iso128LineWeight::Cut.stroke_mm(),
        cx - cw * 0.5,
        y0 - ped_h,
        Iso128LineWeight::Cut.stroke_mm(),
    );

    // Bottom flexural mat with 90-degree upward hooks + column starter dowels
    let mat_y = y0 + ft - 2.8;
    let _ = writeln!(
        svg,
        r##"  <polyline points="{:.2},{:.2} {:.2},{mat_y:.2} {:.2},{mat_y:.2} {:.2},{:.2}" fill="none" stroke="#b91c1c" stroke-width="0.40"/>
  <polyline points="{:.2},{:.2} {:.2},{:.2} {:.2},{:.2}" fill="none" stroke="#1d4ed8" stroke-width="0.34"/>
  <polyline points="{:.2},{:.2} {:.2},{:.2} {:.2},{:.2}" fill="none" stroke="#1d4ed8" stroke-width="0.34"/>
  <text x="{cx:.2}" y="{:.2}" font-size="2.7" font-weight="bold" text-anchor="middle" fill="#0b1427">{} SECTION ({:.0} x {:.0} mm)</text>
  <text x="{cx:.2}" y="{:.2}" font-size="2.0" text-anchor="middle" fill="#b91c1c">BOT MAT: D16-150 E.W. • 50mm BLINDING • 75mm COVER</text>
  <text x="{cx:.2}" y="{:.2}" font-size="1.8" text-anchor="middle" fill="#64748b">SCALE 1:{:.0}</text>"##,
        x0 + 2.5,
        y0 + 3.0,
        x0 + 2.5,
        x0 + fw - 2.5,
        x0 + fw - 2.5,
        y0 + 3.0,
        cx - cw * 0.35,
        y0 - ped_h + 1.0,
        cx - cw * 0.35,
        mat_y - 0.8,
        cx - cw * 0.35 - 5.5,
        mat_y - 0.8,
        cx + cw * 0.35,
        y0 - ped_h + 1.0,
        cx + cw * 0.35,
        mat_y - 0.8,
        cx + cw * 0.35 + 5.5,
        mat_y - 0.8,
        y0 - ped_h - 3.5,
        escape_xml(mark),
        width_mm,
        thick_mm,
        y0 + ft + 6.4,
        y0 + ft + 9.2,
        scale_denom,
    );
}
