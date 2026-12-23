//! bim_topology.rs — Fluid BIM Stage 1: Unified `AlignmentCurve` & Topological Node-Edge Graph Kernel.
//!
//! Provides exact analytical curve alignments shared across walls, beams, slab edges, and civil
//! corridors, alongside a lightweight topological junction graph that enables:
//! - Automatic endpoint welding into shared corner/junction nodes
//! - L-corner mitre and T-junction classification
//! - Elastic node drag preview & atomic project commit (rubber-banding connected elements)
//! - Structural dependency lookup for Smart Bulldoze safety highlighting
//! - Pure native IFCX (IFC 5 JSON ECS) attribute round-trip serialization.

use crate::core::bim::{BimElementKind, BimProject};
use crate::core::geom::P2;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

/// Native IFCX namespace for analytical fluid BIM alignment curves.
pub const NS_EG_ALIGNMENT_CURVE: &str = "eigengraph::bim::alignmentCurve";

/// Native IFCX namespace for curved slab/roof boundary edge loops.
pub const NS_EG_SLAB_BOUNDARY_CURVES: &str = "eigengraph::bim::slabBoundaryCurves";

/// Wall location-line justification matching Revit / CS2 reference-line flipping (`Space`/`Tab`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum WallJustify {
    #[default]
    Center,
    ExteriorFace,
    InteriorFace,
}

impl WallJustify {
    /// Converts a drawn reference curve into the wall centerline curve.
    pub fn to_centerline(self, reference: &AlignmentCurve, thickness_mm: f64) -> AlignmentCurve {
        match self {
            Self::Center => reference.clone(),
            Self::ExteriorFace => reference.offset_parallel(-thickness_mm * 0.5),
            Self::InteriorFace => reference.offset_parallel(thickness_mm * 0.5),
        }
    }
}

/// Clean mitered corner geometry between two meeting walls.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CornerMitreResult {
    pub wall_a_id: usize,
    pub wall_b_id: usize,
    pub centerline_corner: P2,
    pub left_corner: P2,
    pub right_corner: P2,
    pub turn_angle_deg: f64,
}

/// Default welding tolerance (mm) when merging nearly coincident endpoints into one junction.
pub const DEFAULT_JUNCTION_WELD_TOL_MM: f64 = 150.0;

/// Strongly typed topological junction node identifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct TopologyNodeId(pub usize);

/// Strongly typed reference to one linear or point BIM entity attached to a junction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct TopologyElementRef {
    pub kind: BimElementKind,
    pub id: usize,
}

/// Which geometric handle of an element attaches to a topological junction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum TopologyAttachmentRole {
    Start,
    End,
    ControlPoint,
    Center,
    SlabVertex(usize),
}

/// One attachment binding a BIM element handle to a logical junction node.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TopologyAttachment {
    pub element: TopologyElementRef,
    pub role: TopologyAttachmentRole,
    pub level_id: usize,
}

/// Junction classification used for auto-mitre, T-split, and drag UX badges.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum JunctionKind {
    /// Free terminal endpoint (degree 1).
    FreeEnd,
    /// Two elements meeting at a corner or continuous bend (degree 2).
    CornerL,
    /// Three elements meeting at a T-junction or supported wall-beam intersection.
    TeeJunction,
    /// Four or more elements meeting at a cross or column hub.
    HubCross,
    /// Point support anchor (e.g., isolated column or footing) with no attached linear edges.
    IsolatedPoint,
}

/// Analytical plan-view alignment curve shared across walls, beams, slab edges, and civil spans.
///
/// All coordinates are stored in millimetres (`x` east, `y` north). Analytical definitions are
/// kept exact in IFCX, while WebGPU meshes, DED 2D projections, and `FemSolver` consume
/// chord-bounded tessellations via [`AlignmentCurve::adaptive_tessellate`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AlignmentCurve {
    /// Straight segment from `start` to `end`.
    Line { start: P2, end: P2 },
    /// Circular arc passing through `start`, interior `mid`, and `end`.
    /// Falls back cleanly to a straight chord if the three points are collinear.
    Arc3Pt { start: P2, mid: P2, end: P2 },
    /// Quadratic Bézier curve matching the *Cities: Skylines 2* simple/complex spline feel.
    QuadBezier { start: P2, control: P2, end: P2 },
    /// Continuous multi-vertex polyline chain.
    PolylineChain { points: Vec<P2> },
}

impl AlignmentCurve {
    /// Constructs a straight-line alignment curve.
    pub fn from_line(start: P2, end: P2) -> Self {
        Self::Line { start, end }
    }

    /// Returns true if the curve is analytically straight (line or 2-point polyline).
    pub fn is_straight(&self) -> bool {
        match self {
            Self::Line { .. } => true,
            Self::Arc3Pt { start, mid, end } => circumcircle(*start, *mid, *end).is_none(),
            Self::QuadBezier { start, control, end } => {
                let chord = *end - *start;
                let len = chord.length();
                if len <= 1e-9 {
                    return true;
                }
                let cross = chord.cross(*control - *start).abs() / len;
                cross <= 1e-3
            }
            Self::PolylineChain { points } => points.len() <= 2,
        }
    }

    /// Returns the starting endpoint in mm.
    pub fn start(&self) -> P2 {
        match self {
            Self::Line { start, .. }
            | Self::Arc3Pt { start, .. }
            | Self::QuadBezier { start, .. } => *start,
            Self::PolylineChain { points } => points.first().copied().unwrap_or_default(),
        }
    }

    /// Returns the ending endpoint in mm.
    pub fn end(&self) -> P2 {
        match self {
            Self::Line { end, .. } | Self::Arc3Pt { end, .. } | Self::QuadBezier { end, .. } => {
                *end
            }
            Self::PolylineChain { points } => points.last().copied().unwrap_or_default(),
        }
    }

    /// Updates the start point in-place (elastic node drag).
    pub fn set_start(&mut self, new_start: P2) {
        match self {
            Self::Line { start, .. }
            | Self::Arc3Pt { start, .. }
            | Self::QuadBezier { start, .. } => *start = new_start,
            Self::PolylineChain { points } => {
                if let Some(first) = points.first_mut() {
                    *first = new_start;
                }
            }
        }
    }

    /// Updates the end point in-place (elastic node drag).
    pub fn set_end(&mut self, new_end: P2) {
        match self {
            Self::Line { end, .. } | Self::Arc3Pt { end, .. } | Self::QuadBezier { end, .. } => {
                *end = new_end
            }
            Self::PolylineChain { points } => {
                if let Some(last) = points.last_mut() {
                    *last = new_end;
                }
            }
        }
    }

    /// Evaluates the exact analytical point at normalized parameter `t ∈ [0, 1]`.
    pub fn point_at(&self, t: f64) -> P2 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Self::Line { start, end } => *start + (*end - *start) * t,
            Self::Arc3Pt { start, mid, end } => {
                if let Some((center, radius, a0, sweep)) = arc_parameters(*start, *mid, *end) {
                    let ang = a0 + sweep * t;
                    P2(center.0 + radius * ang.cos(), center.1 + radius * ang.sin())
                } else {
                    *start + (*end - *start) * t
                }
            }
            Self::QuadBezier {
                start,
                control,
                end,
            } => {
                let u = 1.0 - t;
                *start * (u * u) + *control * (2.0 * u * t) + *end * (t * t)
            }
            Self::PolylineChain { points } => {
                if points.is_empty() {
                    return P2::default();
                }
                if points.len() == 1 {
                    return points[0];
                }
                let total = self.length_mm();
                if total <= 1e-9 {
                    return points[0];
                }
                let target_s = t * total;
                let mut accum = 0.0;
                for w in points.windows(2) {
                    let seg = w[0].dist(w[1]);
                    if accum + seg >= target_s || seg <= 1e-12 {
                        let local_t = if seg <= 1e-12 {
                            0.0
                        } else {
                            ((target_s - accum) / seg).clamp(0.0, 1.0)
                        };
                        return w[0] + (w[1] - w[0]) * local_t;
                    }
                    accum += seg;
                }
                *points.last().unwrap_or(&points[0])
            }
        }
    }

    /// Evaluates the unit forward tangent vector at normalized parameter `t ∈ [0, 1]`.
    pub fn tangent_at(&self, t: f64) -> P2 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Self::Line { start, end } => (*end - *start).unit(),
            Self::Arc3Pt { start, mid, end } => {
                if let Some((_, _, a0, sweep)) = arc_parameters(*start, *mid, *end) {
                    let ang = a0 + sweep * t;
                    let sign = if sweep >= 0.0 { 1.0 } else { -1.0 };
                    P2(-ang.sin() * sign, ang.cos() * sign).unit()
                } else {
                    (*end - *start).unit()
                }
            }
            Self::QuadBezier {
                start,
                control,
                end,
            } => {
                let d1 = (*control - *start) * (2.0 * (1.0 - t));
                let d2 = (*end - *control) * (2.0 * t);
                let deriv = d1 + d2;
                if deriv.length() > 1e-9 {
                    deriv.unit()
                } else {
                    (*end - *start).unit()
                }
            }
            Self::PolylineChain { .. } => {
                let eps = 1e-3;
                let a = self.point_at((t - eps).max(0.0));
                let b = self.point_at((t + eps).min(1.0));
                (b - a).unit()
            }
        }
    }

    /// Evaluates the unit outward left-hand normal at parameter `t ∈ [0, 1]`.
    pub fn normal_at(&self, t: f64) -> P2 {
        self.tangent_at(t).perp()
    }

    /// Returns the total arc length of the curve in millimetres.
    pub fn length_mm(&self) -> f64 {
        match self {
            Self::Line { start, end } => start.dist(*end),
            Self::Arc3Pt { start, mid, end } => {
                if let Some((_, radius, _, sweep)) = arc_parameters(*start, *mid, *end) {
                    radius * sweep.abs()
                } else {
                    start.dist(*end)
                }
            }
            Self::QuadBezier { .. } => {
                let pts = self.adaptive_tessellate(4.0, 64);
                pts.windows(2).map(|w| w[0].dist(w[1])).sum()
            }
            Self::PolylineChain { points } => points.windows(2).map(|w| w[0].dist(w[1])).sum(),
        }
    }

    /// Returns the signed radius (mm) for circular arcs, or `None` for non-circular curves.
    pub fn radius_mm(&self) -> Option<f64> {
        match self {
            Self::Arc3Pt { start, mid, end } => {
                arc_parameters(*start, *mid, *end).map(|(_, r, _, _)| r)
            }
            _ => None,
        }
    }

    /// Adaptively tessellates the curve into straight polyline chords bounded by `max_angle_deg`.
    ///
    /// Suitable for WebGPU mesh extrusion, DED 2D vector output, and discrete FEM frame segments.
    pub fn adaptive_tessellate(&self, max_angle_deg: f64, max_segments: usize) -> Vec<P2> {
        let max_seg = max_segments.clamp(1, 512);
        let max_ang = max_angle_deg.clamp(1.0, 45.0);
        match self {
            Self::Line { start, end } => vec![*start, *end],
            Self::PolylineChain { points } => points.clone(),
            Self::Arc3Pt { start, mid, end } => {
                let Some((center, radius, a0, sweep)) = arc_parameters(*start, *mid, *end) else {
                    return vec![*start, *end];
                };
                let sweep_deg = sweep.abs().to_degrees();
                let n = ((sweep_deg / max_ang).ceil() as usize).clamp(2, max_seg);
                (0..=n)
                    .map(|i| {
                        let t = i as f64 / n as f64;
                        let ang = a0 + sweep * t;
                        P2(center.0 + radius * ang.cos(), center.1 + radius * ang.sin())
                    })
                    .collect()
            }
            Self::QuadBezier {
                start,
                control,
                end,
            } => {
                let t0 = (*control - *start).unit();
                let t1 = (*end - *control).unit();
                let turn_deg = t0.dot(t1).clamp(-1.0, 1.0).acos().to_degrees();
                if turn_deg < 0.25 {
                    return vec![*start, *end];
                }
                let n = ((turn_deg / max_ang).ceil() as usize).clamp(4, max_seg);
                (0..=n).map(|i| self.point_at(i as f64 / n as f64)).collect()
            }
        }
    }

    /// Computes axis-aligned 2D bounding box `(min_pt, max_pt)` in mm.
    pub fn bounding_box(&self) -> (P2, P2) {
        let pts = self.adaptive_tessellate(7.5, 64);
        let mut min_x = f64::INFINITY;
        let mut min_y = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut max_y = f64::NEG_INFINITY;
        for p in pts {
            min_x = min_x.min(p.0);
            min_y = min_y.min(p.1);
            max_x = max_x.max(p.0);
            max_y = max_y.max(p.1);
        }
        if !min_x.is_finite() {
            return (P2::default(), P2::default());
        }
        (P2(min_x, min_y), P2(max_x, max_y))
    }

    /// Splits the curve cleanly into two contiguous sub-curves at parameter `t ∈ (0, 1)`.
    pub fn split_at_t(&self, t: f64) -> (Self, Self) {
        let t = t.clamp(1e-4, 1.0 - 1e-4);
        match self {
            Self::Line { start, end } => {
                let p = *start + (*end - *start) * t;
                (
                    Self::Line { start: *start, end: p },
                    Self::Line { start: p, end: *end },
                )
            }
            Self::Arc3Pt { .. } => {
                let p_mid = self.point_at(t);
                let p_a = self.point_at(t * 0.5);
                let p_b = self.point_at(t + (1.0 - t) * 0.5);
                (
                    Self::Arc3Pt {
                        start: self.start(),
                        mid: p_a,
                        end: p_mid,
                    },
                    Self::Arc3Pt {
                        start: p_mid,
                        mid: p_b,
                        end: self.end(),
                    },
                )
            }
            Self::QuadBezier {
                start,
                control,
                end,
            } => {
                // Exact De Casteljau subdivision for quadratic Bézier curves.
                let q0 = *start + (*control - *start) * t;
                let q1 = *control + (*end - *control) * t;
                let r = q0 + (q1 - q0) * t;
                (
                    Self::QuadBezier {
                        start: *start,
                        control: q0,
                        end: r,
                    },
                    Self::QuadBezier {
                        start: r,
                        control: q1,
                        end: *end,
                    },
                )
            }
            Self::PolylineChain { points } => {
                if points.len() < 2 {
                    return (self.clone(), self.clone());
                }
                let mid = self.point_at(t);
                let target_s = t * self.length_mm();
                let mut accum = 0.0;
                let mut left = vec![points[0]];
                let mut right = vec![mid];
                let mut crossed = false;
                for w in points.windows(2) {
                    let seg = w[0].dist(w[1]);
                    if !crossed && accum + seg >= target_s {
                        left.push(mid);
                        right.push(w[1]);
                        crossed = true;
                    } else if !crossed {
                        left.push(w[1]);
                    } else {
                        right.push(w[1]);
                    }
                    accum += seg;
                }
                (
                    Self::PolylineChain { points: left },
                    Self::PolylineChain { points: right },
                )
            }
        }
    }

    /// Finds the parameter `t ∈ [0, 1]` and distance (mm) of the closest point on the curve.
    pub fn closest_t_to_point(&self, query: P2) -> (f64, f64) {
        let samples = 48usize;
        let mut best_t = 0.0;
        let mut best_d = f64::INFINITY;
        for i in 0..=samples {
            let t = i as f64 / samples as f64;
            let d = self.point_at(t).dist(query);
            if d < best_d {
                best_d = d;
                best_t = t;
            }
        }
        // Local golden-section refinement around the coarse minimum.
        let mut lo = (best_t - 1.0 / samples as f64).max(0.0);
        let mut hi = (best_t + 1.0 / samples as f64).min(1.0);
        let phi = 0.618_033_988_749_894_9;
        for _ in 0..16 {
            let c = hi - phi * (hi - lo);
            let d = lo + phi * (hi - lo);
            let dc = self.point_at(c).dist(query);
            let dd = self.point_at(d).dist(query);
            if dc < dd {
                hi = d;
                if dc < best_d {
                    best_d = dc;
                    best_t = c;
                }
            } else {
                lo = c;
                if dd < best_d {
                    best_d = dd;
                    best_t = d;
                }
            }
        }
        (best_t, best_d)
    }

    /// Returns a parallel-offset copy of the curve along its outward left-hand normal (`+offset_mm`).
    pub fn offset_parallel(&self, offset_mm: f64) -> Self {
        match self {
            Self::Line { start, end } => {
                let n = (*end - *start).unit().perp() * offset_mm;
                Self::Line {
                    start: *start + n,
                    end: *end + n,
                }
            }
            Self::Arc3Pt { start, mid, end } => {
                if let Some((center, radius, a0, sweep)) = arc_parameters(*start, *mid, *end) {
                    let sign = if sweep >= 0.0 { -1.0 } else { 1.0 };
                    let new_r = (radius + sign * offset_mm).max(50.0);
                    let pt = |t: f64| {
                        let ang = a0 + sweep * t;
                        P2(center.0 + new_r * ang.cos(), center.1 + new_r * ang.sin())
                    };
                    Self::Arc3Pt {
                        start: pt(0.0),
                        mid: pt(0.5),
                        end: pt(1.0),
                    }
                } else {
                    let n = (*end - *start).unit().perp() * offset_mm;
                    Self::Line {
                        start: *start + n,
                        end: *end + n,
                    }
                }
            }
            Self::QuadBezier { .. } => {
                let pts = self.adaptive_tessellate(7.5, 48);
                let mut shifted = Vec::with_capacity(pts.len());
                for (i, p) in pts.iter().enumerate() {
                    let n = self.normal_at(i as f64 / (pts.len().saturating_sub(1).max(1) as f64));
                    shifted.push(*p + n * offset_mm);
                }
                Self::PolylineChain { points: shifted }
            }
            Self::PolylineChain { points } => {
                let mut shifted = Vec::with_capacity(points.len());
                for (i, p) in points.iter().enumerate() {
                    let prev = if i > 0 { points[i - 1] } else { *p };
                    let next = if i + 1 < points.len() {
                        points[i + 1]
                    } else {
                        *p
                    };
                    let n = (next - prev).unit().perp();
                    shifted.push(*p + n * offset_mm);
                }
                Self::PolylineChain { points: shifted }
            }
        }
    }

    /// Serializes this curve into a native IFCX JSON ECS attribute value (`eigengraph::bim::alignmentCurve`).
    pub fn to_ifcx_attr(&self) -> Value {
        json!({
            "schema": NS_EG_ALIGNMENT_CURVE,
            "units": "mm",
            "curve": self,
            "length_mm": self.length_mm(),
            "is_straight": self.is_straight(),
        })
    }

    /// Parses an `AlignmentCurve` back from its native IFCX JSON ECS attribute value.
    pub fn from_ifcx_attr(value: &Value) -> Result<Self, String> {
        let curve_val = value.get("curve").unwrap_or(value);
        serde_json::from_value(curve_val.clone())
            .map_err(|e| format!("Failed to parse IFCX AlignmentCurve: {e}"))
    }
}

/// Shared logical junction node inside [`BimTopologyGraph`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TopologyJunction {
    pub id: TopologyNodeId,
    pub pos: P2,
    pub level_id: usize,
    pub kind: JunctionKind,
    pub attachments: Vec<TopologyAttachment>,
    pub locked: bool,
}

/// Preview entry produced during live elastic drag of a topological junction.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ElasticPreviewSegment {
    pub element: TopologyElementRef,
    pub start: P2,
    pub end: P2,
}

/// Result of dragging a junction node: preview geometry without mutating the BIM model yet.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NodeDragPreview {
    pub node_id: TopologyNodeId,
    pub old_pos: P2,
    pub new_pos: P2,
    pub moved_segments: Vec<ElasticPreviewSegment>,
    pub moved_points: Vec<(TopologyElementRef, P2)>,
}

/// Report returned by [`BimTopologyGraph::dependent_elements_if_removed`] for Smart Bulldoze UX.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BulldozeDependencyReport {
    pub target: Option<TopologyElementRef>,
    /// Elements directly sharing a junction with the target that may lose continuity/support.
    pub dependent_elements: Vec<TopologyElementRef>,
    /// Human-readable engineering safety warning (English).
    pub safety_warning: Option<String>,
}

/// Lightweight node-edge topological graph derived from a [`BimProject`].
///
/// Supports O(degree) elastic corner dragging, L/T junction classification, and dependency
/// queries for Smart Bulldoze safety previews without duplicating heavy mesh data.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct BimTopologyGraph {
    pub weld_tol_mm: f64,
    pub junctions: BTreeMap<TopologyNodeId, TopologyJunction>,
    pub element_nodes: BTreeMap<TopologyElementRef, Vec<TopologyNodeId>>,
    next_node_id: usize,
}

impl BimTopologyGraph {
    /// Builds a topological graph from all walls, runs, columns, footings, and slab vertices.
    pub fn from_bim_project(project: &BimProject, weld_tol_mm: f64) -> Self {
        let mut graph = Self {
            weld_tol_mm: weld_tol_mm.max(1.0),
            junctions: BTreeMap::new(),
            element_nodes: BTreeMap::new(),
            next_node_id: 1,
        };

        for wall in &project.walls {
            let eref = TopologyElementRef {
                kind: BimElementKind::Wall,
                id: wall.id,
            };
            graph.bind_point(wall.start, wall.base_level_id, eref, TopologyAttachmentRole::Start);
            graph.bind_point(wall.end, wall.base_level_id, eref, TopologyAttachmentRole::End);
        }

        for run in &project.runs {
            let eref = TopologyElementRef {
                kind: BimElementKind::Run,
                id: run.id,
            };
            graph.bind_point(run.start, run.level_id, eref, TopologyAttachmentRole::Start);
            graph.bind_point(run.end, run.level_id, eref, TopologyAttachmentRole::End);
        }

        for col in &project.columns {
            let eref = TopologyElementRef {
                kind: BimElementKind::Column,
                id: col.id,
            };
            graph.bind_point(col.pos, col.base_level_id, eref, TopologyAttachmentRole::Center);
            if col.top_level_id != col.base_level_id {
                graph.bind_point(col.pos, col.top_level_id, eref, TopologyAttachmentRole::Center);
            }
        }

        for fdn in &project.footings {
            let eref = TopologyElementRef {
                kind: BimElementKind::Footing,
                id: fdn.id,
            };
            graph.bind_point(fdn.pos, fdn.level_id, eref, TopologyAttachmentRole::Center);
        }

        for slab in &project.slabs {
            let eref = TopologyElementRef {
                kind: BimElementKind::Slab,
                id: slab.id,
            };
            for (idx, pt) in slab.boundary.iter().copied().enumerate() {
                graph.bind_point(
                    pt,
                    slab.level_id,
                    eref,
                    TopologyAttachmentRole::SlabVertex(idx),
                );
            }
        }

        graph.reclassify_junctions();
        graph
    }

    /// Finds the nearest welded junction on the same level within `radius_mm`.
    pub fn find_nearest_junction(&self, pos: P2, level_id: usize, radius_mm: f64) -> Option<TopologyNodeId> {
        let mut best: Option<(TopologyNodeId, f64)> = None;
        for (id, j) in &self.junctions {
            if j.level_id != level_id {
                continue;
            }
            let d = j.pos.dist(pos);
            if d <= radius_mm && best.is_none_or(|(_, bd)| d < bd) {
                best = Some((*id, d));
            }
        }
        best.map(|(id, _)| id)
    }

    /// Computes a non-mutating elastic drag preview when moving `node_id` to `new_pos`.
    pub fn preview_node_drag(
        &self,
        project: &BimProject,
        node_id: TopologyNodeId,
        new_pos: P2,
    ) -> Option<NodeDragPreview> {
        let junction = self.junctions.get(&node_id)?;
        let mut moved_segments = Vec::new();
        let mut moved_points = Vec::new();

        for att in &junction.attachments {
            match att.element.kind {
                BimElementKind::Wall => {
                    if let Some(w) = project.walls.iter().find(|w| w.id == att.element.id) {
                        let (s, e) = match att.role {
                            TopologyAttachmentRole::Start => (new_pos, w.end),
                            TopologyAttachmentRole::End => (w.start, new_pos),
                            _ => (w.start, w.end),
                        };
                        moved_segments.push(ElasticPreviewSegment {
                            element: att.element,
                            start: s,
                            end: e,
                        });
                    }
                }
                BimElementKind::Run => {
                    if let Some(r) = project.runs.iter().find(|r| r.id == att.element.id) {
                        let (s, e) = match att.role {
                            TopologyAttachmentRole::Start => (new_pos, r.end),
                            TopologyAttachmentRole::End => (r.start, new_pos),
                            _ => (r.start, r.end),
                        };
                        moved_segments.push(ElasticPreviewSegment {
                            element: att.element,
                            start: s,
                            end: e,
                        });
                    }
                }
                BimElementKind::Column | BimElementKind::Footing | BimElementKind::Slab => {
                    moved_points.push((att.element, new_pos));
                }
            }
        }

        Some(NodeDragPreview {
            node_id,
            old_pos: junction.pos,
            new_pos,
            moved_segments,
            moved_points,
        })
    }

    /// Commits an elastic junction drag directly onto a [`BimProject`] and updates the node coordinates.
    ///
    /// Returns the number of element handles updated.
    pub fn apply_node_drag_to_project(
        &mut self,
        project: &mut BimProject,
        node_id: TopologyNodeId,
        new_pos: P2,
    ) -> usize {
        let Some(junction) = self.junctions.get(&node_id).cloned() else {
            return 0;
        };
        if junction.locked {
            return 0;
        }
        let mut updated = 0usize;
        for att in &junction.attachments {
            match (att.element.kind, att.role) {
                (BimElementKind::Wall, TopologyAttachmentRole::Start) => {
                    if let Some(w) = project.walls.iter_mut().find(|w| w.id == att.element.id) {
                        w.start = new_pos;
                        if let Some(curve) = w.alignment.as_mut() {
                            curve.set_start(new_pos);
                        }
                        updated += 1;
                    }
                }
                (BimElementKind::Wall, TopologyAttachmentRole::End) => {
                    if let Some(w) = project.walls.iter_mut().find(|w| w.id == att.element.id) {
                        w.end = new_pos;
                        if let Some(curve) = w.alignment.as_mut() {
                            curve.set_end(new_pos);
                        }
                        updated += 1;
                    }
                }
                (BimElementKind::Run, TopologyAttachmentRole::Start) => {
                    if let Some(r) = project.runs.iter_mut().find(|r| r.id == att.element.id) {
                        r.start = new_pos;
                        if let Some(curve) = r.alignment.as_mut() {
                            curve.set_start(new_pos);
                        }
                        updated += 1;
                    }
                }
                (BimElementKind::Run, TopologyAttachmentRole::End) => {
                    if let Some(r) = project.runs.iter_mut().find(|r| r.id == att.element.id) {
                        r.end = new_pos;
                        if let Some(curve) = r.alignment.as_mut() {
                            curve.set_end(new_pos);
                        }
                        updated += 1;
                    }
                }
                (BimElementKind::Column, TopologyAttachmentRole::Center) => {
                    if let Some(c) = project.columns.iter_mut().find(|c| c.id == att.element.id) {
                        c.pos = new_pos;
                        updated += 1;
                    }
                }
                (BimElementKind::Footing, TopologyAttachmentRole::Center) => {
                    if let Some(f) = project.footings.iter_mut().find(|f| f.id == att.element.id) {
                        f.pos = new_pos;
                        updated += 1;
                    }
                }
                (BimElementKind::Slab, TopologyAttachmentRole::SlabVertex(idx)) => {
                    if let Some(s) = project.slabs.iter_mut().find(|s| s.id == att.element.id) {
                        if let Some(v) = s.boundary.get_mut(idx) {
                            *v = new_pos;
                            updated += 1;
                        }
                    }
                }
                _ => {}
            }
        }
        if let Some(j) = self.junctions.get_mut(&node_id) {
            j.pos = new_pos;
        }
        updated
    }

    /// Computes upstream/downstream elements affected when removing `target` (Smart Bulldoze preview).
    pub fn dependent_elements_if_removed(
        &self,
        target: TopologyElementRef,
    ) -> BulldozeDependencyReport {
        let Some(nodes) = self.element_nodes.get(&target) else {
            return BulldozeDependencyReport {
                target: Some(target),
                dependent_elements: Vec::new(),
                safety_warning: None,
            };
        };

        let mut deps = BTreeSet::new();
        for nid in nodes {
            if let Some(j) = self.junctions.get(nid) {
                for att in &j.attachments {
                    if att.element == target {
                        continue;
                    }
                    // Removing a primary vertical support (Column/Footing/Wall) warns about
                    // beams, walls, and slabs sharing that junction.
                    let impact = match target.kind {
                        BimElementKind::Column | BimElementKind::Footing => true,
                        BimElementKind::Wall => matches!(
                            att.element.kind,
                            BimElementKind::Run | BimElementKind::Slab | BimElementKind::Wall
                        ),
                        BimElementKind::Run => matches!(att.element.kind, BimElementKind::Slab),
                        BimElementKind::Slab => false,
                    };
                    if impact {
                        deps.insert(att.element);
                    }
                }
            }
        }

        let dependent_elements: Vec<TopologyElementRef> = deps.into_iter().collect();
        let safety_warning = if dependent_elements.is_empty() {
            None
        } else {
            Some(format!(
                "Removing {:?} #{} affects {} connected element(s) along the load path.",
                target.kind,
                target.id,
                dependent_elements.len()
            ))
        };

        BulldozeDependencyReport {
            target: Some(target),
            dependent_elements,
            safety_warning,
        }
    }

    /// Counts junctions grouped by classification (`(free_ends, l_corners, tee, hub, isolated)`).
    pub fn junction_stats(&self) -> (usize, usize, usize, usize, usize) {
        let mut counts = (0usize, 0usize, 0usize, 0usize, 0usize);
        for j in self.junctions.values() {
            match j.kind {
                JunctionKind::FreeEnd => counts.0 += 1,
                JunctionKind::CornerL => counts.1 += 1,
                JunctionKind::TeeJunction => counts.2 += 1,
                JunctionKind::HubCross => counts.3 += 1,
                JunctionKind::IsolatedPoint => counts.4 += 1,
            }
        }
        counts
    }

    fn bind_point(
        &mut self,
        pos: P2,
        level_id: usize,
        element: TopologyElementRef,
        role: TopologyAttachmentRole,
    ) {
        let node_id = if let Some(existing) =
            self.find_nearest_junction(pos, level_id, self.weld_tol_mm)
        {
            existing
        } else {
            let nid = TopologyNodeId(self.next_node_id);
            self.next_node_id += 1;
            self.junctions.insert(
                nid,
                TopologyJunction {
                    id: nid,
                    pos,
                    level_id,
                    kind: JunctionKind::IsolatedPoint,
                    attachments: Vec::new(),
                    locked: false,
                },
            );
            nid
        };

        if let Some(j) = self.junctions.get_mut(&node_id) {
            j.attachments.push(TopologyAttachment {
                element,
                role,
                level_id,
            });
        }
        let nodes = self.element_nodes.entry(element).or_default();
        if !nodes.contains(&node_id) {
            nodes.push(node_id);
        }
    }

    fn reclassify_junctions(&mut self) {
        for j in self.junctions.values_mut() {
            let linear_deg = j
                .attachments
                .iter()
                .filter(|a| matches!(a.element.kind, BimElementKind::Wall | BimElementKind::Run))
                .count();
            j.kind = match linear_deg {
                0 => JunctionKind::IsolatedPoint,
                1 => JunctionKind::FreeEnd,
                2 => JunctionKind::CornerL,
                3 => JunctionKind::TeeJunction,
                _ => JunctionKind::HubCross,
            };
        }
    }
}

/// Computes an L-corner mitered intersection between two straight/curved walls meeting near an endpoint.
pub fn compute_l_corner_mitre(
    wall_a: &crate::core::bim::BimWall,
    wall_b: &crate::core::bim::BimWall,
    weld_tol_mm: f64,
) -> Option<CornerMitreResult> {
    let corners = [
        (wall_a.start, wall_b.start, wall_a.direction(), wall_b.direction()),
        (wall_a.start, wall_b.end, wall_a.direction(), wall_b.direction() * -1.0),
        (wall_a.end, wall_b.start, wall_a.direction() * -1.0, wall_b.direction()),
        (wall_a.end, wall_b.end, wall_a.direction() * -1.0, wall_b.direction() * -1.0),
    ];
    let (pa, pb, da, db) = corners
        .into_iter()
        .find(|(a, b, _, _)| a.dist(*b) <= weld_tol_mm.max(1.0))?;
    let center = (pa + pb) * 0.5;
    let turn_angle_deg = da.dot(db).clamp(-1.0, 1.0).acos().to_degrees();
    if turn_angle_deg < 2.0 || turn_angle_deg > 178.0 {
        return None;
    }
    let na = da.perp() * (wall_a.thickness_mm * 0.5);
    let nb = db.perp() * (wall_b.thickness_mm * 0.5);
    let left_corner = intersect_infinite_lines(center + na, da, center - nb, db)
        .unwrap_or(center + na);
    let right_corner = intersect_infinite_lines(center - na, da, center + nb, db)
        .unwrap_or(center - na);
    Some(CornerMitreResult {
        wall_a_id: wall_a.id,
        wall_b_id: wall_b.id,
        centerline_corner: center,
        left_corner,
        right_corner,
        turn_angle_deg,
    })
}

/// Splits an existing wall cleanly at any interior T-junction where `point` lies within `tol_mm`.
///
/// Supports both straight and curved walls via [`AlignmentCurve::split_at_t`]. Returns the newly
/// allocated wall ID if split occurred.
pub fn auto_split_wall_at_t_junctions(
    project: &mut BimProject,
    wall_id: usize,
    point: P2,
    tol_mm: f64,
) -> Option<usize> {
    let idx = project.walls.iter().position(|w| w.id == wall_id)?;
    let curve = project.walls[idx].effective_alignment();
    let (t, dist) = curve.closest_t_to_point(point);
    if dist > tol_mm.max(1.0) || t <= 0.03 || t >= 0.97 {
        return None;
    }
    let (left, right) = curve.split_at_t(t);
    let new_id = project.next_id;
    project.next_id += 1;

    let mut new_wall = project.walls[idx].clone();
    new_wall.id = new_id;
    new_wall.name = format!("{}-B", new_wall.name);
    new_wall.set_alignment(right);
    new_wall.openings.clear();

    project.walls[idx].set_alignment(left);
    project.walls.push(new_wall);
    Some(new_id)
}

/// Splits an existing beam/run cleanly at an interior T-junction `point` within `tol_mm`.
///
/// Supports both straight and curved runs via [`AlignmentCurve::split_at_t`], linearly interpolating
/// `start_offset_mm`/`end_offset_mm`. Returns the new run ID if split occurred.
pub fn auto_split_beam_at_t_junctions(
    project: &mut BimProject,
    run_id: usize,
    point: P2,
    tol_mm: f64,
) -> Option<usize> {
    let idx = project.runs.iter().position(|r| r.id == run_id)?;
    let curve = project.runs[idx].effective_alignment();
    let (t, dist) = curve.closest_t_to_point(point);
    if dist > tol_mm.max(1.0) || t <= 0.03 || t >= 0.97 {
        return None;
    }
    let (left, right) = curve.split_at_t(t);
    let z0 = project.runs[idx].start_offset_mm;
    let z1 = project.runs[idx].end_offset_mm;
    let z_mid = z0 + (z1 - z0) * t;
    let new_id = project.next_id;
    project.next_id += 1;

    let mut new_run = project.runs[idx].clone();
    new_run.id = new_id;
    new_run.name = format!("{}-B", new_run.name);
    new_run.start_offset_mm = z_mid;
    new_run.end_offset_mm = z1;
    new_run.set_alignment(right);

    project.runs[idx].end_offset_mm = z_mid;
    project.runs[idx].set_alignment(left);
    project.runs.push(new_run);
    Some(new_id)
}

/// Summary metrics for curved BIM-to-FEM chord discretization (`Update 5/10`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CurvedFemDiscretizationReport {
    pub curved_runs: usize,
    pub total_chords: usize,
    pub total_nodes: usize,
    pub max_angle_deg: f64,
}

/// Discretizes a single `BimRun` (straight or curved) into connected 3D chord segments `(a_m, b_m)`.
pub fn discretize_curved_run_to_fem_chords(
    run: &crate::core::bim::BimRun,
    level_elev_mm: f64,
    max_angle_deg: f64,
    max_segments: usize,
) -> Vec<([f64; 3], [f64; 3])> {
    let pts = run.centerline_chords(max_angle_deg, max_segments);
    if pts.len() < 2 {
        return Vec::new();
    }
    let total_len = pts.windows(2).map(|w| w[0].dist(w[1])).sum::<f64>().max(1.0);
    let z0 = level_elev_mm + run.start_offset_mm;
    let z1 = level_elev_mm + run.end_offset_mm;
    let mut accum = 0.0;
    let mut out = Vec::with_capacity(pts.len() - 1);
    for w in pts.windows(2) {
        let seg = w[0].dist(w[1]);
        if seg <= 1e-3 {
            continue;
        }
        let t0 = accum / total_len;
        accum += seg;
        let t1 = (accum / total_len).min(1.0);
        let za = z0 + (z1 - z0) * t0;
        let zb = z0 + (z1 - z0) * t1;
        out.push((
            [w[0].0 * 1e-3, w[0].1 * 1e-3, za * 1e-3],
            [w[1].0 * 1e-3, w[1].1 * 1e-3, zb * 1e-3],
        ));
    }
    out
}

/// Builds a 3D analytical `StructuralModel` from `BimProject` columns and straight/curved beams,
/// welding intermediate chord nodes so curved spans couple directly into `FemSolver::solve_sparse`.
pub fn build_curved_frame_fem_model(
    project: &BimProject,
    max_angle_deg: f64,
    max_segments_per_curve: usize,
) -> (crate::core::model::StructuralModel, CurvedFemDiscretizationReport) {
    use crate::core::model::{
        BoundaryFixity, CrossSection, Element3D, ElementType, Material, Node3D, StructuralModel,
    };

    let mut model = StructuralModel::new(format!("{} (Curved BIM Frame)", project.project_name));
    let mut report = CurvedFemDiscretizationReport {
        max_angle_deg,
        ..Default::default()
    };
    let level_elev = |id: usize| -> f64 {
        project
            .levels
            .iter()
            .find(|l| l.id == id)
            .map(|l| l.elevation_mm)
            .unwrap_or(0.0)
    };
    let min_elev_m = project
        .levels
        .iter()
        .map(|l| l.elevation_mm * 1e-3)
        .fold(f64::INFINITY, f64::min);

    let mut node_coords: Vec<[f64; 3]> = Vec::new();
    let get_or_add_node = |coords: [f64; 3],
                           model: &mut StructuralModel,
                           node_coords: &mut Vec<[f64; 3]>|
     -> usize {
        for (idx, p) in node_coords.iter().enumerate() {
            let d = ((p[0] - coords[0]).powi(2)
                + (p[1] - coords[1]).powi(2)
                + (p[2] - coords[2]).powi(2))
            .sqrt();
            if d <= 0.15 {
                return idx;
            }
        }
        let id = node_coords.len();
        let mut node = Node3D::new(id, coords[0], coords[1], coords[2]);
        if min_elev_m.is_finite() && (coords[2] - min_elev_m).abs() <= 0.15 {
            node.fixity = BoundaryFixity::fixed();
        }
        model.add_node(node);
        node_coords.push(coords);
        id
    };

    let mut next_elem_id = 0usize;
    let mat_rc = Material::reinforced_concrete_fc30();
    let mat_steel = Material::steel_q355();

    for col in &project.columns {
        let z0 = level_elev(col.base_level_id) * 1e-3;
        let z1 = level_elev(col.top_level_id) * 1e-3;
        if (z1 - z0).abs() <= 0.05 {
            continue;
        }
        let n0 = get_or_add_node([col.pos.0 * 1e-3, col.pos.1 * 1e-3, z0], &mut model, &mut node_coords);
        let n1 = get_or_add_node([col.pos.0 * 1e-3, col.pos.1 * 1e-3, z1], &mut model, &mut node_coords);
        let mut el = Element3D::new(next_elem_id, col.name.clone(), n0, n1);
        next_elem_id += 1;
        el.element_type = ElementType::Frame3D;
        el.material = if Material::is_steel_profile(&col.profile_name) {
            mat_steel.clone()
        } else {
            mat_rc.clone()
        };
        el.section = CrossSection::rectangular_rc(
            &col.profile_name,
            col.width_mm * 1e-3,
            col.depth_mm * 1e-3,
            0.70,
        );
        model.add_element(el);
    }

    for run in &project.runs {
        if run.is_curved() {
            report.curved_runs += 1;
        }
        let chords = discretize_curved_run_to_fem_chords(
            run,
            level_elev(run.level_id),
            max_angle_deg,
            max_segments_per_curve,
        );
        let mat = if Material::is_steel_profile(&run.profile_name) {
            mat_steel.clone()
        } else {
            mat_rc.clone()
        };
        let section = CrossSection::rectangular_rc(
            &run.profile_name,
            run.width_mm * 1e-3,
            run.depth_mm * 1e-3,
            0.35,
        );
        for (idx, (a, b)) in chords.into_iter().enumerate() {
            let n0 = get_or_add_node(a, &mut model, &mut node_coords);
            let n1 = get_or_add_node(b, &mut model, &mut node_coords);
            if n0 == n1 {
                continue;
            }
            let mut el = Element3D::new(next_elem_id, format!("{}-{}", run.name, idx + 1), n0, n1);
            next_elem_id += 1;
            el.element_type = ElementType::Frame3D;
            el.material = mat.clone();
            el.section = section.clone();
            model.add_element(el);
            report.total_chords += 1;
        }
    }

    report.total_nodes = model.nodes.len();
    (model, report)
}

fn intersect_infinite_lines(p1: P2, d1: P2, p2: P2, d2: P2) -> Option<P2> {
    let denom = d1.cross(d2);
    if denom.abs() < 1e-6 {
        return None;
    }
    let t = (p2 - p1).cross(d2) / denom;
    Some(p1 + d1 * t)
}

/// Computes the circumcircle `(center, radius)` of three 2D points, or `None` if collinear.
fn circumcircle(a: P2, b: P2, c: P2) -> Option<(P2, f64)> {
    let d = 2.0 * (a.0 * (b.1 - c.1) + b.0 * (c.1 - a.1) + c.0 * (a.1 - b.1));
    if d.abs() < 1e-6 {
        return None;
    }
    let a2 = a.0 * a.0 + a.1 * a.1;
    let b2 = b.0 * b.0 + b.1 * b.1;
    let c2 = c.0 * c.0 + c.1 * c.1;
    let ux = (a2 * (b.1 - c.1) + b2 * (c.1 - a.1) + c2 * (a.1 - b.1)) / d;
    let uy = (a2 * (c.0 - b.0) + b2 * (a.0 - c.0) + c2 * (b.0 - a.0)) / d;
    let center = P2(ux, uy);
    let radius = center.dist(a);
    if !radius.is_finite() || radius <= 1e-3 || radius > 1e9 {
        return None;
    }
    Some((center, radius))
}

/// Returns `(center, radius, start_angle_rad, signed_sweep_rad)` passing through `a -> b -> c`.
fn arc_parameters(a: P2, b: P2, c: P2) -> Option<(P2, f64, f64, f64)> {
    let (center, radius) = circumcircle(a, b, c)?;
    let ang_a = (a.1 - center.1).atan2(a.0 - center.0);
    let ang_b = (b.1 - center.1).atan2(b.0 - center.0);
    let ang_c = (c.1 - center.1).atan2(c.0 - center.0);
    let tau = std::f64::consts::TAU;
    let norm = |x: f64| ((x % tau) + tau) % tau;
    let ccw_ab = norm(ang_b - ang_a);
    let ccw_ac = norm(ang_c - ang_a);
    let sweep = if ccw_ab <= ccw_ac {
        ccw_ac
    } else {
        ccw_ac - tau
    };
    Some((center, radius, ang_a, sweep))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::bim::{BimColumn, BimProject, BimRun, BimSlab, BimWall, RunCategory, RunJustify};

    fn sample_project() -> BimProject {
        let mut p = BimProject::empty();
        let lvl = p.levels[0].id;
        p.walls.push(BimWall {
            id: 10,
            name: "W1".into(),
            base_level_id: lvl,
            top_level_id: None,
            unconnected_height_mm: 3000.0,
            start: P2(0.0, 0.0),
            end: P2(6000.0, 0.0),
            thickness_mm: 200.0,
            is_structural: true,
            layers: BimWall::default_compound_layers(200.0),
            openings: Vec::new(),
            alignment: None,
        });
        p.walls.push(BimWall {
            id: 11,
            name: "W2".into(),
            base_level_id: lvl,
            top_level_id: None,
            unconnected_height_mm: 3000.0,
            start: P2(6000.0, 0.0),
            end: P2(6000.0, 4000.0),
            thickness_mm: 200.0,
            is_structural: true,
            layers: BimWall::default_compound_layers(200.0),
            openings: Vec::new(),
            alignment: None,
        });
        p.runs.push(BimRun {
            id: 20,
            name: "B1".into(),
            category: RunCategory::StructuralBeam,
            level_id: lvl,
            start: P2(6000.0, 0.0),
            end: P2(12000.0, 0.0),
            start_offset_mm: 0.0,
            end_offset_mm: 0.0,
            justify: RunJustify::Top,
            profile_name: "B300x500".into(),
            width_mm: 300.0,
            depth_mm: 500.0,
            is_round: false,
            is_wf_profile: false,
            system_name: "Gravity".into(),
            alignment: None,
        });
        p.columns.push(BimColumn {
            id: 30,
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
        p.slabs.push(BimSlab {
            id: 40,
            name: "S1".into(),
            level_id: lvl,
            boundary: vec![
                P2(0.0, 0.0),
                P2(6000.0, 0.0),
                P2(6000.0, 4000.0),
                P2(0.0, 4000.0),
            ],
            openings: Vec::new(),
            thickness_mm: 150.0,
            is_roof: false,
            roof_slope_deg: 0.0,
            boundary_curves: Vec::new(),
        });
        p
    }

    #[test]
    fn alignment_curve_arc_length_radius_and_ifcx_roundtrip() {
        // Semicircle of radius 5000 mm from (0,0) -> (5000,5000) -> (10000,0)
        let arc = AlignmentCurve::Arc3Pt {
            start: P2(0.0, 0.0),
            mid: P2(5000.0, 5000.0),
            end: P2(10000.0, 0.0),
        };
        assert!(!arc.is_straight());
        let r = arc.radius_mm().expect("arc radius");
        assert!((r - 5000.0).abs() < 1e-6);
        let expected_len = std::f64::consts::PI * 5000.0;
        assert!((arc.length_mm() - expected_len).abs() < 1e-3);
        let mid_pt = arc.point_at(0.5);
        assert!(mid_pt.dist(P2(5000.0, 5000.0)) < 1e-3);

        let attr = arc.to_ifcx_attr();
        let decoded = AlignmentCurve::from_ifcx_attr(&attr).expect("IFCX decode");
        assert_eq!(decoded, arc);

        let pts = arc.adaptive_tessellate(10.0, 64);
        assert!(pts.len() >= 18);
        assert!(pts.first().unwrap().dist(arc.start()) < 1e-6);
        assert!(pts.last().unwrap().dist(arc.end()) < 1e-6);
    }

    #[test]
    fn alignment_curve_quad_bezier_split_and_closest_point() {
        let bez = AlignmentCurve::QuadBezier {
            start: P2(0.0, 0.0),
            control: P2(3000.0, 4000.0),
            end: P2(6000.0, 0.0),
        };
        let (left, right) = bez.split_at_t(0.5);
        assert!(left.end().dist(right.start()) < 1e-6);
        assert!(((left.length_mm() + right.length_mm()) - bez.length_mm()).abs() < 5.0);

        let mid = bez.point_at(0.35);
        let (t, dist) = bez.closest_t_to_point(mid + P2(0.0, 50.0));
        assert!((t - 0.35).abs() < 0.05);
        assert!(dist <= 51.0);

        let offset = AlignmentCurve::from_line(P2(0.0, 0.0), P2(5000.0, 0.0)).offset_parallel(250.0);
        assert!((offset.start().1 - 250.0).abs() < 1e-6);
        assert!((offset.end().1 - 250.0).abs() < 1e-6);
    }

    #[test]
    fn topology_graph_welds_junctions_and_elastically_drags_connected_elements() {
        let mut project = sample_project();
        let mut graph = BimTopologyGraph::from_bim_project(&project, DEFAULT_JUNCTION_WELD_TOL_MM);

        // Corner (6000, 0) connects W1 end, W2 start, B1 start -> TeeJunction (degree 3 linear)
        let corner = graph
            .find_nearest_junction(P2(6020.0, -10.0), project.levels[0].id, 150.0)
            .expect("welded corner node");
        assert_eq!(graph.junctions[&corner].kind, JunctionKind::TeeJunction);

        let preview = graph
            .preview_node_drag(&project, corner, P2(6500.0, 500.0))
            .expect("drag preview");
        assert_eq!(preview.moved_segments.len(), 3);
        assert_eq!(preview.moved_points.len(), 2); // column + slab vertex

        let updated = graph.apply_node_drag_to_project(&mut project, corner, P2(6500.0, 500.0));
        assert_eq!(updated, 5);
        assert_eq!(project.walls[0].end, P2(6500.0, 500.0));
        assert_eq!(project.walls[1].start, P2(6500.0, 500.0));
        assert_eq!(project.runs[0].start, P2(6500.0, 500.0));
        assert_eq!(project.columns[0].pos, P2(6500.0, 500.0));
        assert_eq!(project.slabs[0].boundary[1], P2(6500.0, 500.0));
    }

    #[test]
    fn topology_smart_bulldoze_reports_load_path_dependents() {
        let project = sample_project();
        let graph = BimTopologyGraph::from_bim_project(&project, DEFAULT_JUNCTION_WELD_TOL_MM);
        let col_ref = TopologyElementRef {
            kind: BimElementKind::Column,
            id: 30,
        };
        let report = graph.dependent_elements_if_removed(col_ref);
        assert_eq!(report.dependent_elements.len(), 4); // W1, W2, B1, S1
        assert!(report.safety_warning.as_deref().unwrap().contains("4 connected"));
    }

    #[test]
    fn curved_wall_and_run_mesh_ifcx_roundtrip_and_drag_sync() {
        let mut project = sample_project();
        let lvl = project.levels[0].id;

        // Upgrade W1 to a circular arc wall
        let arc = AlignmentCurve::Arc3Pt {
            start: P2(0.0, 0.0),
            mid: P2(3000.0, 1500.0),
            end: P2(6000.0, 0.0),
        };
        project.walls[0].set_alignment(arc.clone());
        assert!(project.walls[0].is_curved());
        assert!(project.walls[0].length_mm() > 6000.0);
        assert!(project.walls[0].footprint_ring().len() >= 8);
        assert!(project.walls[0].mesh_3d(0.0, 3000.0).len() > 24);

        // Upgrade B1 to a quadratic Bézier beam
        let bez = AlignmentCurve::QuadBezier {
            start: P2(6000.0, 0.0),
            control: P2(9000.0, 2200.0),
            end: P2(12000.0, 0.0),
        };
        project.runs[0].set_alignment(bez.clone());
        assert!(project.runs[0].is_curved());
        assert!(project.runs[0].length_mm(0.0) > 6000.0);
        assert!(project.runs[0].mesh_3d(0.0).len() > 24);

        // Elastic drag of shared junction updates analytical curve endpoints on BOTH wall and run
        let mut graph = BimTopologyGraph::from_bim_project(&project, DEFAULT_JUNCTION_WELD_TOL_MM);
        let corner = graph
            .find_nearest_junction(P2(6000.0, 0.0), lvl, 50.0)
            .expect("shared corner");
        let _ = graph.apply_node_drag_to_project(&mut project, corner, P2(6200.0, 300.0));
        assert_eq!(project.walls[0].alignment.as_ref().unwrap().end(), P2(6200.0, 300.0));
        assert_eq!(project.runs[0].alignment.as_ref().unwrap().start(), P2(6200.0, 300.0));

        // Backward-compatible serde: straight wall without "alignment" key still parses cleanly
        let json_str = serde_json::to_string(&project).expect("serialize project");
        let restored: BimProject = serde_json::from_str(&json_str).expect("deserialize project");
        assert!(restored.walls[0].is_curved());
        assert!(restored.walls[1].alignment.is_none());
        assert!(restored.runs[0].is_curved());

        // Native IFCX export -> import round-trip preserves curved alignment attributes
        let ifcx_doc = crate::core::ifcx::IfcxDocument::from_bim_project(
            &project,
            None,
            0.0,
            None,
            None,
            None,
        );
        let (imported, _) = ifcx_doc
            .to_bim_project("Curved BIM Roundtrip")
            .expect("IFCX import");
        let imp_wall = imported.walls.iter().find(|w| w.is_curved()).expect("imported curved wall");
        let imp_run = imported.runs.iter().find(|r| r.is_curved()).expect("imported curved run");
        assert_eq!(imp_wall.alignment.as_ref().unwrap().end(), P2(6200.0, 300.0));
        assert_eq!(imp_run.alignment.as_ref().unwrap().start(), P2(6200.0, 300.0));
    }

    #[test]
    fn curved_slab_area_parity_and_ifcx_roundtrip() {
        let mut project = sample_project();
        let lvl = project.levels[0].id;
        // D-shaped slab: straight bottom 10m + semicircular top arc of radius 5m
        let base_line = AlignmentCurve::from_line(P2(10000.0, 0.0), P2(0.0, 0.0));
        let semi_arc = AlignmentCurve::Arc3Pt {
            start: P2(0.0, 0.0),
            mid: P2(5000.0, 5000.0),
            end: P2(10000.0, 0.0),
        };
        project.slabs[0].level_id = lvl;
        project.slabs[0].set_boundary_curves(vec![base_line, semi_arc]);
        assert!(project.slabs[0].is_curved());
        let expected_m2 = 0.5 * std::f64::consts::PI * 25.0; // ~39.27 m2
        assert!((project.slabs[0].net_area_m2() - expected_m2).abs() < 0.35);
        assert!(project.slabs[0].mesh_3d(0.0).len() > 20);

        let ifcx_doc = crate::core::ifcx::IfcxDocument::from_bim_project(
            &project, None, 0.0, None, None, None,
        );
        let (imported, _) = ifcx_doc.to_bim_project("Curved Slab Test").expect("IFCX import");
        let imp_slab = imported.slabs.iter().find(|s| s.is_curved()).expect("curved slab");
        assert!((imp_slab.net_area_m2() - expected_m2).abs() < 0.5);
    }

    #[test]
    fn mitre_t_split_and_curved_beam_sparse_fem_equilibrium() {
        let mut project = sample_project();
        let mitre = compute_l_corner_mitre(&project.walls[0], &project.walls[1], 150.0)
            .expect("90-deg corner mitre");
        assert!((mitre.turn_angle_deg - 90.0).abs() < 1e-3);

        // Wall justify shifts reference curve outward by half wall thickness
        let ref_line = AlignmentCurve::from_line(P2(0.0, 0.0), P2(5000.0, 0.0));
        let ext_center = WallJustify::ExteriorFace.to_centerline(&ref_line, 200.0);
        assert!((ext_center.start().1 - (-100.0)).abs() < 1e-6);

        // T-split straight wall at mid-span (3000, 0)
        let new_wall_id = auto_split_wall_at_t_junctions(&mut project, 10, P2(3000.0, 10.0), 50.0)
            .expect("wall split");
        assert_eq!(project.walls.len(), 3);
        assert!(project.walls.iter().any(|w| w.id == new_wall_id));

        // T-split curved beam at midpoint
        project.runs[0].set_alignment(AlignmentCurve::QuadBezier {
            start: P2(6000.0, 0.0),
            control: P2(9000.0, 2000.0),
            end: P2(12000.0, 0.0),
        });
        let mid_pt = project.runs[0].effective_alignment().point_at(0.5);
        let new_run_id = auto_split_beam_at_t_junctions(&mut project, 20, mid_pt, 50.0)
            .expect("curved beam split");
        assert!(project.runs.iter().any(|r| r.id == new_run_id));

        // Build curved frame portal model with two columns and solve via sparse FEM
        let mut portal = BimProject::empty();
        let l0 = portal.levels[0].id;
        portal.levels.push(crate::core::bim::BimLevel {
            id: 2,
            name: "Roof (+4.0m)".into(),
            elevation_mm: 4000.0,
        });
        portal.columns.push(BimColumn {
            id: 1, name: "C1".into(), base_level_id: l0, top_level_id: 2,
            pos: P2(0.0, 0.0), width_mm: 400.0, depth_mm: 400.0, rotation_deg: 0.0,
            is_round: false, is_wf_profile: false, profile_name: "K400x400".into(),
        });
        portal.columns.push(BimColumn {
            id: 2, name: "C2".into(), base_level_id: l0, top_level_id: 2,
            pos: P2(8000.0, 0.0), width_mm: 400.0, depth_mm: 400.0, rotation_deg: 0.0,
            is_round: false, is_wf_profile: false, profile_name: "K400x400".into(),
        });
        let mut curved_beam = BimRun {
            id: 3, name: "CB1".into(), category: RunCategory::StructuralBeam, level_id: 2,
            start: P2(0.0, 0.0), end: P2(8000.0, 0.0), start_offset_mm: 0.0, end_offset_mm: 0.0,
            justify: RunJustify::Top, profile_name: "B300x500".into(), width_mm: 300.0, depth_mm: 500.0,
            is_round: false, is_wf_profile: false, system_name: "Arch".into(), alignment: None,
        };
        curved_beam.set_alignment(AlignmentCurve::Arc3Pt {
            start: P2(0.0, 0.0),
            mid: P2(4000.0, 2000.0),
            end: P2(8000.0, 0.0),
        });
        portal.runs.push(curved_beam);

        let (mut fem, rep) = build_curved_frame_fem_model(&portal, 15.0, 24);
        assert_eq!(rep.curved_runs, 1);
        assert!(rep.total_chords >= 4);
        // Apply downward gravity load at mid-span node of curved beam
        let mid_node = fem.nodes.iter().find(|n| n.z > 3.5 && (n.x - 4.0).abs() < 1.0).expect("mid node").id;
        fem.loads.push(crate::core::model::NodalLoad::new(mid_node, 0.0, 0.0, -50_000.0, 0.0, 0.0, 0.0));
        let sol = crate::core::solver::FemSolver::solve_sparse_default(&fem).expect("sparse FEM solve");
        assert!(sol.nodal_displacements.iter().any(|d| d[2].abs() > 1e-6));
    }

    #[test]
    fn high_rise_15_and_30_story_topology_ded_and_ifcx_merge() {
        let build_tower = |stories: usize| -> BimProject {
            let mut p = BimProject::empty();
            p.project_name = format!("Fluid Tower {stories}F");
            let mut next_id = 10usize;
            p.levels.clear();
            for s in 0..=stories {
                p.levels.push(crate::core::bim::BimLevel {
                    id: s + 1,
                    name: format!("L{s}"),
                    elevation_mm: s as f64 * 3500.0,
                });
            }
            for s in 0..stories {
                let l_base = s + 1;
                let l_top = s + 2;
                for &x in &[0.0, 6000.0, 12000.0] {
                    for &y in &[0.0, 6000.0] {
                        p.columns.push(BimColumn {
                            id: next_id,
                            name: format!("C{s}-{next_id}"),
                            base_level_id: l_base,
                            top_level_id: l_top,
                            pos: P2(x, y),
                            width_mm: 500.0,
                            depth_mm: 500.0,
                            rotation_deg: 0.0,
                            is_round: false,
                            is_wf_profile: false,
                            profile_name: "K500x500".into(),
                        });
                        next_id += 1;
                    }
                }
                let mut front_beam = BimRun {
                    id: next_id,
                    name: format!("B{s}-A"),
                    category: RunCategory::StructuralBeam,
                    level_id: l_top,
                    start: P2(0.0, 0.0),
                    end: P2(12000.0, 0.0),
                    start_offset_mm: 0.0,
                    end_offset_mm: 0.0,
                    justify: RunJustify::Top,
                    profile_name: "B300x550".into(),
                    width_mm: 300.0,
                    depth_mm: 550.0,
                    is_round: false,
                    is_wf_profile: false,
                    system_name: "Perimeter".into(),
                    alignment: None,
                };
                front_beam.set_alignment(AlignmentCurve::QuadBezier {
                    start: P2(0.0, 0.0),
                    control: P2(6000.0, -1200.0),
                    end: P2(12000.0, 0.0),
                });
                p.runs.push(front_beam);
                next_id += 1;

                let mut slab = BimSlab {
                    id: next_id,
                    name: format!("S{s}"),
                    level_id: l_top,
                    boundary: vec![
                        P2(0.0, 0.0),
                        P2(12000.0, 0.0),
                        P2(12000.0, 6000.0),
                        P2(0.0, 6000.0),
                    ],
                    openings: Vec::new(),
                    thickness_mm: 160.0,
                    is_roof: s + 1 == stories,
                    roof_slope_deg: 0.0,
                    boundary_curves: Vec::new(),
                };
                slab.set_boundary_curves(vec![
                    AlignmentCurve::QuadBezier {
                        start: P2(0.0, 0.0),
                        control: P2(6000.0, -1200.0),
                        end: P2(12000.0, 0.0),
                    },
                    AlignmentCurve::from_line(P2(12000.0, 0.0), P2(12000.0, 6000.0)),
                    AlignmentCurve::from_line(P2(12000.0, 6000.0), P2(0.0, 6000.0)),
                    AlignmentCurve::from_line(P2(0.0, 6000.0), P2(0.0, 0.0)),
                ]);
                p.slabs.push(slab);
                next_id += 1;
            }
            p.next_id = next_id;
            p
        };

        let t15 = build_tower(15);
        let g15 = BimTopologyGraph::from_bim_project(&t15, DEFAULT_JUNCTION_WELD_TOL_MM);
        assert!(g15.junctions.len() >= 90);

        let t30 = build_tower(30);
        let g30 = BimTopologyGraph::from_bim_project(&t30, DEFAULT_JUNCTION_WELD_TOL_MM);
        assert!(g30.junctions.len() >= 180);

        // Verify DED 2D Sheets S-200 / S-201 emit curved polyline chords with zero raster pixels
        let cfg = crate::core::ded_engine::DedPlanConfig::default();
        let s201 = crate::core::ded_engine::build_ded_sheet_s201_framing_plan(&t15, Some(2), &cfg);
        assert!(s201.svg_content.contains("<polyline"));
        assert!(!s201.svg_content.contains("<image"));

        // Verify 3-way IFCX merge preserves curved geometry cleanly across branches
        let base_doc = crate::core::ifcx::IfcxDocument::from_bim_project(&t15, None, 0.0, None, None, None);
        let mut local_t15 = t15.clone();
        local_t15.runs[0].width_mm = 350.0;
        let local_doc = crate::core::ifcx::IfcxDocument::from_bim_project(&local_t15, None, 0.0, None, None, None);
        let merge = crate::core::ifcx_collab::three_way_merge_ifcx(
            &base_doc, &local_doc, &base_doc, "base", "local", "peer",
        );
        assert!(merge.conflicts.is_empty());
        assert!(merge
            .merged_doc
            .data
            .iter()
            .any(|n| n.attributes.contains_key(NS_EG_ALIGNMENT_CURVE)));
    }
}
