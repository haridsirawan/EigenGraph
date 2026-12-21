//! 2D Drafting Annotation Helpers: Grid Bubbles, Chained Auto-Dimensions & Anti-Collision Tagging.

use std::fmt::Write as _;

use crate::core::bim::BimGrid;
use crate::core::ded_engine::escape_xml;
use crate::core::ded_engine::projection::{Iso128LineWeight, OrthogonalViewport2D};
use crate::core::geom::P2;

/// Axis-aligned label bounding box in SVG paper millimeters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LabelRect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl LabelRect {
    pub fn intersects(&self, other: &Self, pad: f64) -> bool {
        self.x - pad < other.x + other.w
            && self.x + self.w + pad > other.x
            && self.y - pad < other.y + other.h
            && self.y + self.h + pad > other.y
    }
}

/// Deterministic greedy anti-collision placer for member/room tags on DED sheets.
#[derive(Debug, Default)]
pub struct AntiCollisionPlacer {
    placed: Vec<LabelRect>,
}

impl AntiCollisionPlacer {
    pub fn new() -> Self {
        Self { placed: Vec::new() }
    }

    pub fn reserve(&mut self, rect: LabelRect) {
        self.placed.push(rect);
    }

    /// Attempts to place a centered text box `(cx, cy, w, h)` near its ideal anchor using
    /// deterministic spiral offsets, guaranteeing zero overlap against previously placed tags.
    pub fn place_centered(&mut self, cx: f64, cy: f64, w: f64, h: f64, pad: f64) -> Option<LabelRect> {
        let candidates: &[(f64, f64)] = &[
            (0.0, 0.0),
            (0.0, -3.5),
            (0.0, 3.5),
            (6.0, 0.0),
            (-6.0, 0.0),
            (6.0, -4.0),
            (-6.0, -4.0),
            (6.0, 4.0),
            (-6.0, 4.0),
            (0.0, -7.5),
            (0.0, 7.5),
            (11.0, -3.0),
            (-11.0, -3.0),
            (11.0, 3.0),
            (-11.0, 3.0),
        ];

        for &(dx, dy) in candidates {
            let rect = LabelRect {
                x: cx + dx - w * 0.5,
                y: cy + dy - h * 0.5,
                w,
                h,
            };
            if self.placed.iter().all(|p| !p.intersects(&rect, pad)) {
                self.placed.push(rect);
                return Some(rect);
            }
        }
        None
    }

    pub fn placed_count(&self) -> usize {
        self.placed.len()
    }
}

/// Draws structural grid centerlines (ISO 128 dash-dot) and circular bubbles on sheet edges.
pub fn draw_grid_axes_and_bubbles(
    svg: &mut String,
    vp: &OrthogonalViewport2D,
    grids: &[BimGrid],
    placer: &mut AntiCollisionPlacer,
) {
    let sw = Iso128LineWeight::GridCenter.stroke_mm();
    let dash = Iso128LineWeight::GridCenter.dash_array().unwrap_or("");
    let r = 3.2_f64;

    for g in grids {
        let a = vp.world_to_paper(g.start);
        let b = vp.world_to_paper(g.end);
        let dir_x = b.0 - a.0;
        let dir_y = b.1 - a.1;
        let len = dir_x.hypot(dir_y).max(1e-6);
        let ux = dir_x / len;
        let uy = dir_y / len;

        // Extend grid axis lines cleanly outside structural footprint to reach bubble ring.
        let ext = 8.5_f64;
        let a_ext = P2(a.0 - ux * ext, a.1 - uy * ext);
        let b_ext = P2(b.0 + ux * ext, b.1 + uy * ext);

        let _ = writeln!(
            svg,
            r##"  <line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="#64748b" stroke-width="{sw:.2}" stroke-dasharray="{dash}"/>"##,
            a_ext.0, a_ext.1, b_ext.0, b_ext.1,
        );

        let bubble_center = P2(a_ext.0 - ux * r, a_ext.1 - uy * r);
        let _ = writeln!(
            svg,
            r##"  <circle cx="{:.2}" cy="{:.2}" r="{r:.2}" fill="#ffffff" stroke="#0f172a" stroke-width="0.26"/>
  <text x="{:.2}" y="{:.2}" font-size="2.6" font-weight="bold" text-anchor="middle" fill="#0f172a">{}</text>"##,
            bubble_center.0,
            bubble_center.1,
            bubble_center.0,
            bubble_center.1 + 0.9,
            escape_xml(&g.label),
        );
        placer.reserve(LabelRect {
            x: bubble_center.0 - r,
            y: bubble_center.1 - r,
            w: 2.0 * r,
            h: 2.0 * r,
        });
    }
}

/// Renders two-tier chained dimension lines (bay spacings + total overall) along top (X) and left (Y).
pub fn draw_chained_dimensions(
    svg: &mut String,
    vp: &OrthogonalViewport2D,
    x_coords_mm: &[f64],
    y_coords_mm: &[f64],
) {
    let sw = Iso128LineWeight::Dimension.stroke_mm();
    let tick = 1.1_f64;

    // Helper: deduplicate & sort coordinates (tolerance 5 mm).
    let dedup = |raw: &[f64]| -> Vec<f64> {
        let mut sorted = raw.to_vec();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let mut out: Vec<f64> = Vec::new();
        for v in sorted {
            if out.last().map(|&p| (v - p).abs() > 5.0).unwrap_or(true) {
                out.push(v);
            }
        }
        out
    };

    let xs = dedup(x_coords_mm);
    let ys = dedup(y_coords_mm);

    // Top horizontal dimension chains (X axis)
    if xs.len() >= 2 {
        let top_y = vp.world_to_paper(P2(xs[0], vp.world_max.1)).1;
        let y1 = (top_y - 16.0).max(20.0);
        let y2 = (y1 - 5.8).max(15.0);

        for pair in xs.windows(2) {
            let p0 = vp.world_to_paper(P2(pair[0], vp.world_max.1)).0;
            let p1 = vp.world_to_paper(P2(pair[1], vp.world_max.1)).0;
            let span_mm = (pair[1] - pair[0]).abs();
            let mid = 0.5 * (p0 + p1);
            let _ = writeln!(
                svg,
                r##"  <line x1="{p0:.2}" y1="{y1:.2}" x2="{p1:.2}" y2="{y1:.2}" stroke="#0f172a" stroke-width="{sw:.2}"/>
  <line x1="{p0:.2}" y1="{:.2}" x2="{p0:.2}" y2="{:.2}" stroke="#94a3b8" stroke-width="0.10"/>
  <line x1="{p1:.2}" y1="{:.2}" x2="{p1:.2}" y2="{:.2}" stroke="#94a3b8" stroke-width="0.10"/>
  <line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="#0f172a" stroke-width="0.24"/>
  <line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="#0f172a" stroke-width="0.24"/>
  <text x="{mid:.2}" y="{:.2}" font-size="2.2" text-anchor="middle" fill="#0f172a">{span_mm:.0}</text>"##,
                y1 - 1.5,
                top_y - 2.0,
                y1 - 1.5,
                top_y - 2.0,
                p0 - tick,
                y1 + tick,
                p0 + tick,
                y1 - tick,
                p1 - tick,
                y1 + tick,
                p1 + tick,
                y1 - tick,
                y1 - 0.8,
            );
        }

        if xs.len() > 2 {
            let p0 = vp.world_to_paper(P2(xs[0], vp.world_max.1)).0;
            let p1 = vp.world_to_paper(P2(*xs.last().unwrap(), vp.world_max.1)).0;
            let total_mm = (xs.last().unwrap() - xs[0]).abs();
            let mid = 0.5 * (p0 + p1);
            let _ = writeln!(
                svg,
                r##"  <line x1="{p0:.2}" y1="{y2:.2}" x2="{p1:.2}" y2="{y2:.2}" stroke="#0f172a" stroke-width="{sw:.2}"/>
  <line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="#0f172a" stroke-width="0.24"/>
  <line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="#0f172a" stroke-width="0.24"/>
  <text x="{mid:.2}" y="{:.2}" font-size="2.3" font-weight="bold" text-anchor="middle" fill="#0f172a">{total_mm:.0}</text>"##,
                p0 - tick,
                y2 + tick,
                p0 + tick,
                y2 - tick,
                p1 - tick,
                y2 + tick,
                p1 + tick,
                y2 - tick,
                y2 - 0.8,
            );
        }
    }

    // Left vertical dimension chains (Y axis)
    if ys.len() >= 2 {
        let left_x = vp.world_to_paper(P2(vp.world_min.0, ys[0])).0;
        let x1 = (left_x - 16.0).max(21.0);
        let x2 = (x1 - 5.8).max(16.0);

        for pair in ys.windows(2) {
            let p0 = vp.world_to_paper(P2(vp.world_min.0, pair[0])).1;
            let p1 = vp.world_to_paper(P2(vp.world_min.0, pair[1])).1;
            let span_mm = (pair[1] - pair[0]).abs();
            let mid = 0.5 * (p0 + p1);
            let _ = writeln!(
                svg,
                r##"  <line x1="{x1:.2}" y1="{p0:.2}" x2="{x1:.2}" y2="{p1:.2}" stroke="#0f172a" stroke-width="{sw:.2}"/>
  <line x1="{:.2}" y1="{p0:.2}" x2="{:.2}" y2="{p0:.2}" stroke="#94a3b8" stroke-width="0.10"/>
  <line x1="{:.2}" y1="{p1:.2}" x2="{:.2}" y2="{p1:.2}" stroke="#94a3b8" stroke-width="0.10"/>
  <line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="#0f172a" stroke-width="0.24"/>
  <line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="#0f172a" stroke-width="0.24"/>
  <text x="{:.2}" y="{mid:.2}" font-size="2.2" text-anchor="middle" fill="#0f172a" transform="rotate(-90 {:.2} {mid:.2})">{span_mm:.0}</text>"##,
                x1 - 1.5,
                left_x - 2.0,
                x1 - 1.5,
                left_x - 2.0,
                x1 - tick,
                p0 + tick,
                x1 + tick,
                p0 - tick,
                x1 - tick,
                p1 + tick,
                x1 + tick,
                p1 - tick,
                x1 - 0.8,
                x1 - 0.8,
            );
        }

        if ys.len() > 2 {
            let p0 = vp.world_to_paper(P2(vp.world_min.0, ys[0])).1;
            let p1 = vp.world_to_paper(P2(vp.world_min.0, *ys.last().unwrap())).1;
            let total_mm = (ys.last().unwrap() - ys[0]).abs();
            let mid = 0.5 * (p0 + p1);
            let _ = writeln!(
                svg,
                r##"  <line x1="{x2:.2}" y1="{p0:.2}" x2="{x2:.2}" y2="{p1:.2}" stroke="#0f172a" stroke-width="{sw:.2}"/>
  <line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="#0f172a" stroke-width="0.24"/>
  <line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="#0f172a" stroke-width="0.24"/>
  <text x="{:.2}" y="{mid:.2}" font-size="2.3" font-weight="bold" text-anchor="middle" fill="#0f172a" transform="rotate(-90 {:.2} {mid:.2})">{total_mm:.0}</text>"##,
                x2 - tick,
                p0 + tick,
                x2 + tick,
                p0 - tick,
                x2 - tick,
                p1 + tick,
                x2 + tick,
                p1 - tick,
                x2 - 0.8,
                x2 - 0.8,
            );
        }
    }
}
