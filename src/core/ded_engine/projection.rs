//! Orthogonal 2D Cut-Plane Projection, True Engineering Scales & ISO 128 Stroke Hierarchy.
//!
//! Maps world BIM coordinates (mm) directly onto physical A3 landscape paper coordinates
//! (`420mm x 297mm`) with exact scale denominators (`1:100`, `1:50`, `1:20`, or standard auto-fit).

use serde::{Deserialize, Serialize};

use crate::core::csg::P3;
use crate::core::geom::P2;

/// ISO 216 A3 landscape width in millimeters.
pub const PAPER_A3_WIDTH_MM: f64 = 420.0;
/// ISO 216 A3 landscape height in millimeters.
pub const PAPER_A3_HEIGHT_MM: f64 = 297.0;

/// Standard architectural/structural drawing scale options.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum DedScale {
    #[default]
    Auto,
    S1_20,
    S1_25,
    S1_50,
    S1_75,
    S1_100,
    S1_150,
    S1_200,
}

impl DedScale {
    pub fn explicit_denom(self) -> Option<f64> {
        match self {
            Self::Auto => None,
            Self::S1_20 => Some(20.0),
            Self::S1_25 => Some(25.0),
            Self::S1_50 => Some(50.0),
            Self::S1_75 => Some(75.0),
            Self::S1_100 => Some(100.0),
            Self::S1_150 => Some(150.0),
            Self::S1_200 => Some(200.0),
        }
    }

    pub fn format_label(denom: f64) -> String {
        format!("1:{denom:.0}")
    }
}

/// ISO 128 line-weight hierarchy (stroke widths in true SVG paper millimeters).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Iso128LineWeight {
    /// Sectioned/cut structural elements (`0.50 mm`).
    Cut,
    /// Visible edges beyond the cut plane (`0.25 mm`).
    Projection,
    /// Hidden/below-slab beam or foundation edges (`0.18 mm` dashed).
    Hidden,
    /// Structural grid centerlines (`0.15 mm` dash-dot).
    GridCenter,
    /// Dimension lines, ticks, leaders, and callouts (`0.13 mm`).
    Dimension,
    /// Fine section hatching (`0.10 mm`).
    Hatch,
}

impl Iso128LineWeight {
    #[inline]
    pub fn stroke_mm(self) -> f64 {
        match self {
            Self::Cut => 0.50,
            Self::Projection => 0.25,
            Self::Hidden => 0.18,
            Self::GridCenter => 0.15,
            Self::Dimension => 0.13,
            Self::Hatch => 0.10,
        }
    }

    #[inline]
    pub fn dash_array(self) -> Option<&'static str> {
        match self {
            Self::Hidden => Some("1.8,1.0"),
            Self::GridCenter => Some("3.2,0.8,0.5,0.8"),
            _ => None,
        }
    }
}

/// Orthogonal cut-plane definition for projecting 3D BIM coordinates into 2D sheet space.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum CutPlaneKind {
    /// Horizontal plan cut at elevation `z_mm`.
    PlanZ(f64),
    /// Vertical north-south section cut at `x_mm` (viewing `(y, z)`).
    SectionX(f64),
    /// Vertical east-west section cut at `y_mm` (viewing `(x, z)`).
    SectionY(f64),
}

/// Projects a 3D world point (mm) orthogonally onto the 2D drawing plane (`P2` in mm).
#[inline]
pub fn project_point_to_2d(p: P3, plane: CutPlaneKind) -> P2 {
    match plane {
        CutPlaneKind::PlanZ(_) => P2(p[0], p[1]),
        CutPlaneKind::SectionX(_) => P2(p[1], p[2]),
        CutPlaneKind::SectionY(_) => P2(p[0], p[2]),
    }
}

/// True-scale mapping between world coordinates (mm) and A3 paper viewport coordinates (mm).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OrthogonalViewport2D {
    pub paper_x: f64,
    pub paper_y: f64,
    pub paper_w: f64,
    pub paper_h: f64,
    pub world_min: P2,
    pub world_max: P2,
    pub scale_denom: f64,
    offset_x: f64,
    offset_y: f64,
}

const STANDARD_SCALE_LADDER: &[f64] = &[20.0, 25.0, 50.0, 75.0, 100.0, 125.0, 150.0, 200.0, 250.0, 500.0];

impl OrthogonalViewport2D {
    /// Fits a world bounding box (mm) into a paper rectangle (mm) using `requested` scale
    /// (selecting the tightest standard ISO scale when `DedScale::Auto` is requested).
    pub fn fit(
        paper_x: f64,
        paper_y: f64,
        paper_w: f64,
        paper_h: f64,
        world_min: P2,
        world_max: P2,
        requested: DedScale,
        margin_mm: f64,
    ) -> Self {
        let span_x = (world_max.0 - world_min.0).abs().max(1_000.0);
        let span_y = (world_max.1 - world_min.1).abs().max(1_000.0);
        let usable_w = (paper_w - 2.0 * margin_mm).max(20.0);
        let usable_h = (paper_h - 2.0 * margin_mm).max(20.0);

        let scale_denom = if let Some(explicit) = requested.explicit_denom() {
            let needed = (span_x / usable_w).max(span_y / usable_h);
            if needed > explicit {
                // Step up smoothly to the smallest standard scale that avoids clipping the sheet.
                STANDARD_SCALE_LADDER
                    .iter()
                    .copied()
                    .find(|&s| s >= needed)
                    .unwrap_or(needed.ceil())
            } else {
                explicit
            }
        } else {
            let needed = (span_x / usable_w).max(span_y / usable_h);
            STANDARD_SCALE_LADDER
                .iter()
                .copied()
                .find(|&s| s >= needed)
                .unwrap_or(needed.ceil())
        };

        let draw_w = span_x / scale_denom;
        let draw_h = span_y / scale_denom;
        let offset_x = paper_x + (paper_w - draw_w) * 0.5;
        let offset_y = paper_y + (paper_h - draw_h) * 0.5;

        Self {
            paper_x,
            paper_y,
            paper_w,
            paper_h,
            world_min,
            world_max,
            scale_denom,
            offset_x,
            offset_y,
        }
    }

    /// Transforms a world coordinate (mm, Y-up) into SVG paper space (mm, Y-down).
    #[inline]
    pub fn world_to_paper(&self, p: P2) -> P2 {
        let px = self.offset_x + (p.0 - self.world_min.0) / self.scale_denom;
        let py = self.offset_y + (self.world_max.1 - p.1) / self.scale_denom;
        P2(px, py)
    }

    /// Converts a world length (mm) into paper millimeters at the active scale.
    #[inline]
    pub fn len_to_paper(&self, world_mm: f64) -> f64 {
        world_mm / self.scale_denom
    }
}
