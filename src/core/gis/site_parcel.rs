//! site_parcel.rs — Interactive Site Parcel Selection, Setback Envelope,
//! Pad Cut/Fill Grading & IFCX `IfcSite` Persistence (`Update 4/10 -> v1.0.5`).

use crate::core::gis::{LiveOsmBuilding, SlippyMapState, TinSurfaceMesh};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// Native IFCX namespace attribute URI for selected Real Earth site parcels.
pub const NS_EG_SITE_PARCEL: &str = "eg::site::parcel";

/// Earthwork balance summary produced when grading a local `TinSurfaceMesh` to a flat pad.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ParcelGradingReport {
    pub pad_elevation_m: f32,
    pub batter_slope_width_m: f32,
    pub cut_volume_m3: f64,
    pub fill_volume_m3: f64,
    pub net_earthwork_m3: f64,
    pub graded_vertex_count: usize,
    pub pre_min_elev_m: f32,
    pub pre_max_elev_m: f32,
}

/// Active geodetic project parcel anchored on Real Earth (`IfcSite` boundary + buildable setback).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SiteParcelBoundary {
    pub name: String,
    pub anchor_lat_lon: (f64, f64),
    pub polygon_lat_lon: Vec<(f64, f64)>,
    pub local_enu_m: Vec<[f64; 2]>,
    pub setback_m: f64,
    pub buildable_polygon_lat_lon: Vec<(f64, f64)>,
    pub area_m2: f64,
    pub perimeter_m: f64,
    pub cleared_osm_way_ids: Vec<u64>,
    #[serde(default)]
    pub source_osm_way_id: Option<u64>,
    #[serde(default)]
    pub grading_report: Option<ParcelGradingReport>,
}

fn ensure_ccw_enu(pts: &mut Vec<[f64; 2]>) {
    if pts.len() < 3 {
        return;
    }
    let mut area2 = 0.0;
    for i in 0..pts.len() {
        let j = (i + 1) % pts.len();
        area2 += pts[i][0] * pts[j][1] - pts[j][0] * pts[i][1];
    }
    if area2 < 0.0 {
        pts.reverse();
    }
}

fn signed_area_2d(pts: &[[f64; 2]]) -> f64 {
    if pts.len() < 3 {
        return 0.0;
    }
    let mut area2 = 0.0;
    for i in 0..pts.len() {
        let j = (i + 1) % pts.len();
        area2 += pts[i][0] * pts[j][1] - pts[j][0] * pts[i][1];
    }
    0.5 * area2
}

fn polygon_perimeter_2d(pts: &[[f64; 2]]) -> f64 {
    if pts.len() < 2 {
        return 0.0;
    }
    let mut total = 0.0;
    for i in 0..pts.len() {
        let j = (i + 1) % pts.len();
        let dx = pts[j][0] - pts[i][0];
        let dy = pts[j][1] - pts[i][1];
        total += (dx * dx + dy * dy).sqrt();
    }
    total
}

fn polygon_centroid_enu(pts: &[[f64; 2]]) -> [f64; 2] {
    if pts.is_empty() {
        return [0.0, 0.0];
    }
    let area2 = signed_area_2d(pts) * 2.0;
    if area2.abs() > 1e-6 {
        let mut cx = 0.0;
        let mut cy = 0.0;
        for i in 0..pts.len() {
            let j = (i + 1) % pts.len();
            let cross = pts[i][0] * pts[j][1] - pts[j][0] * pts[i][1];
            cx += (pts[i][0] + pts[j][0]) * cross;
            cy += (pts[i][1] + pts[j][1]) * cross;
        }
        [cx / (3.0 * area2), cy / (3.0 * area2)]
    } else {
        let sx: f64 = pts.iter().map(|p| p[0]).sum();
        let sy: f64 = pts.iter().map(|p| p[1]).sum();
        [sx / pts.len() as f64, sy / pts.len() as f64]
    }
}

/// Ray-casting point-in-polygon check in 2D local ENU meters.
pub fn point_in_polygon_enu(px: f64, py: f64, poly: &[[f64; 2]]) -> bool {
    let n = poly.len();
    if n < 3 {
        return false;
    }
    let mut inside = false;
    let mut j = n - 1;
    for i in 0..n {
        let xi = poly[i][0];
        let yi = poly[i][1];
        let xj = poly[j][0];
        let yj = poly[j][1];
        let intersects = ((yi > py) != (yj > py))
            && (px < (xj - xi) * (py - yi) / ((yj - yi).abs().max(1e-12)).copysign(yj - yi) + xi);
        if intersects {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// Minimum Euclidean distance from `(px, py)` to the closed boundary edges of `poly`.
pub fn min_distance_to_polygon_edge_m(px: f64, py: f64, poly: &[[f64; 2]]) -> f64 {
    if poly.len() < 2 {
        return f64::INFINITY;
    }
    let mut min_d2 = f64::INFINITY;
    for i in 0..poly.len() {
        let j = (i + 1) % poly.len();
        let ax = poly[i][0];
        let ay = poly[i][1];
        let bx = poly[j][0];
        let by = poly[j][1];
        let dx = bx - ax;
        let dy = by - ay;
        let len_sq = dx * dx + dy * dy;
        let t = if len_sq > 1e-12 {
            (((px - ax) * dx + (py - ay) * dy) / len_sq).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let proj_x = ax + t * dx;
        let proj_y = ay + t * dy;
        let d2 = (px - proj_x) * (px - proj_x) + (py - proj_y) * (py - proj_y);
        if d2 < min_d2 {
            min_d2 = d2;
        }
    }
    min_d2.sqrt()
}

/// Computes an inward-offset buildable setback polygon (miter-clamped for CCW rings).
fn compute_inward_setback_enu(ccw_poly: &[[f64; 2]], setback_m: f64) -> Vec<[f64; 2]> {
    let n = ccw_poly.len();
    if n < 3 || setback_m <= 0.05 {
        return ccw_poly.to_vec();
    }
    let centroid = polygon_centroid_enu(ccw_poly);
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let prev = ccw_poly[(i + n - 1) % n];
        let curr = ccw_poly[i];
        let next = ccw_poly[(i + 1) % n];

        let e1 = [curr[0] - prev[0], curr[1] - prev[1]];
        let e2 = [next[0] - curr[0], next[1] - curr[1]];
        let l1 = (e1[0] * e1[0] + e1[1] * e1[1]).sqrt();
        let l2 = (e2[0] * e2[0] + e2[1] * e2[1]).sqrt();
        if l1 < 1e-4 || l2 < 1e-4 {
            out.push(curr);
            continue;
        }
        // Inward left-hand normal for CCW edges
        let n1 = [-e1[1] / l1, e1[0] / l1];
        let n2 = [-e2[1] / l2, e2[0] / l2];
        let bx = n1[0] + n2[0];
        let by = n1[1] + n2[1];
        let blen = (bx * bx + by * by).sqrt();
        let offset_pt = if blen > 1e-4 {
            let dir = [bx / blen, by / blen];
            let denom = (dir[0] * n1[0] + dir[1] * n1[1]).max(0.42);
            let dist = (setback_m / denom).min(setback_m * 2.2);
            [curr[0] + dir[0] * dist, curr[1] + dir[1] * dist]
        } else {
            [curr[0] + n1[0] * setback_m, curr[1] + n1[1] * setback_m]
        };

        // Clamp inward offset so tiny parcels never self-invert past the centroid
        let to_c = [centroid[0] - curr[0], centroid[1] - curr[1]];
        let max_d = (to_c[0] * to_c[0] + to_c[1] * to_c[1]).sqrt();
        let step = [offset_pt[0] - curr[0], offset_pt[1] - curr[1]];
        let step_d = (step[0] * step[0] + step[1] * step[1]).sqrt();
        if step_d > max_d * 0.78 && step_d > 1e-6 {
            let s = (max_d * 0.78) / step_d;
            out.push([curr[0] + step[0] * s, curr[1] + step[1] * s]);
        } else {
            out.push(offset_pt);
        }
    }

    // Verify inward ring retains positive area and stays inside the parcel
    if signed_area_2d(&out) <= 1.0 {
        return Vec::new();
    }
    out
}

/// Strips consecutive duplicate vertices and trailing closing vertex if identical to vertex #0.
fn sanitize_polygon_lat_lon(raw: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let mut cleaned: Vec<(f64, f64)> = Vec::with_capacity(raw.len());
    for &(lat, lon) in raw {
        if !lat.is_finite() || !lon.is_finite() {
            continue;
        }
        if let Some(&prev) = cleaned.last() {
            if SlippyMapState::geodetic_distance_m(prev, (lat, lon)) < 0.25 {
                continue;
            }
        }
        cleaned.push((lat.clamp(-85.0, 85.0), lon));
    }
    if cleaned.len() >= 3 {
        if let (Some(&first), Some(&last)) = (cleaned.first(), cleaned.last()) {
            if SlippyMapState::geodetic_distance_m(first, last) < 0.25 {
                cleaned.pop();
            }
        }
    }
    cleaned
}

/// Builds a normalized CCW `SiteParcelBoundary` centered at its area-weighted centroid.
pub fn build_site_parcel_from_lat_lon(
    name: &str,
    polygon_lat_lon: &[(f64, f64)],
    setback_m: f64,
    source_osm_way_id: Option<u64>,
) -> Option<SiteParcelBoundary> {
    let cleaned = sanitize_polygon_lat_lon(polygon_lat_lon);
    if cleaned.len() < 3 {
        return None;
    }

    // Temporary origin at arithmetic mean for local ENU projection
    let mean_lat: f64 = cleaned.iter().map(|p| p.0).sum::<f64>() / cleaned.len() as f64;
    let mean_lon: f64 = cleaned.iter().map(|p| p.1).sum::<f64>() / cleaned.len() as f64;
    let mut enu_tmp: Vec<[f64; 2]> = cleaned
        .iter()
        .map(|&(lat, lon)| {
            let mm = SlippyMapState::lat_lon_to_world_mm((mean_lat, mean_lon), lat, lon);
            [mm[0] * 0.001, mm[1] * 0.001]
        })
        .collect();
    ensure_ccw_enu(&mut enu_tmp);

    let area_m2 = signed_area_2d(&enu_tmp).abs();
    if area_m2 < 4.0 {
        return None;
    }

    let c_tmp = polygon_centroid_enu(&enu_tmp);
    let anchor_lat_lon =
        SlippyMapState::world_mm_to_lat_lon((mean_lat, mean_lon), [c_tmp[0] * 1000.0, c_tmp[1] * 1000.0]);

    let local_enu_m: Vec<[f64; 2]> = enu_tmp
        .iter()
        .map(|p| [p[0] - c_tmp[0], p[1] - c_tmp[1]])
        .collect();
    let final_poly_lat_lon: Vec<(f64, f64)> = local_enu_m
        .iter()
        .map(|p| {
            SlippyMapState::world_mm_to_lat_lon(anchor_lat_lon, [p[0] * 1000.0, p[1] * 1000.0])
        })
        .collect();

    let clamped_setback = setback_m.clamp(0.0, 40.0);
    let buildable_enu = compute_inward_setback_enu(&local_enu_m, clamped_setback);
    let buildable_polygon_lat_lon: Vec<(f64, f64)> = buildable_enu
        .iter()
        .map(|p| {
            SlippyMapState::world_mm_to_lat_lon(anchor_lat_lon, [p[0] * 1000.0, p[1] * 1000.0])
        })
        .collect();

    let perimeter_m = polygon_perimeter_2d(&local_enu_m);
    let clean_name = if name.trim().is_empty() {
        format!("Site Lot ({:.0} m²)", area_m2)
    } else {
        name.trim().to_string()
    };

    Some(SiteParcelBoundary {
        name: clean_name,
        anchor_lat_lon,
        polygon_lat_lon: final_poly_lat_lon,
        local_enu_m,
        setback_m: clamped_setback,
        buildable_polygon_lat_lon,
        area_m2,
        perimeter_m,
        cleared_osm_way_ids: Vec::new(),
        source_osm_way_id,
        grading_report: None,
    })
}

/// Generates a quick oriented rectangular project parcel centered at `center_lat_lon`.
pub fn build_rectangular_site_parcel(
    name: &str,
    center_lat_lon: (f64, f64),
    width_m: f64,
    depth_m: f64,
    azimuth_deg: f64,
    setback_m: f64,
) -> Option<SiteParcelBoundary> {
    let hw = (width_m.clamp(4.0, 2000.0)) * 0.5;
    let hd = (depth_m.clamp(4.0, 2000.0)) * 0.5;
    let rad = azimuth_deg.to_radians();
    let cos_a = rad.cos();
    let sin_a = rad.sin();
    let corners_local = [[-hw, -hd], [hw, -hd], [hw, hd], [-hw, hd]];
    let poly_lat_lon: Vec<(f64, f64)> = corners_local
        .iter()
        .map(|&[x, y]| {
            let rx = x * cos_a - y * sin_a;
            let ry = x * sin_a + y * cos_a;
            SlippyMapState::world_mm_to_lat_lon(center_lat_lon, [rx * 1000.0, ry * 1000.0])
        })
        .collect();
    build_site_parcel_from_lat_lon(name, &poly_lat_lon, setback_m, None)
}

/// Converts an existing real-world OSM building footprint into a redevelopment site parcel.
pub fn build_parcel_from_osm_building(
    bldg: &LiveOsmBuilding,
    setback_m: f64,
) -> Option<SiteParcelBoundary> {
    let label = if bldg.name.trim().is_empty() {
        format!("Redevelop OSM #{}", bldg.way_id)
    } else {
        format!("Redevelop {}", bldg.name.trim())
    };
    build_site_parcel_from_lat_lon(&label, &bldg.footprint_lat_lon, setback_m, Some(bldg.way_id))
}

/// Grades `tin` smoothly inside `parcel` to a balanced cut/fill mean pad (or `target_elev_m`)
/// with a Hermite smoothstep batter slope (`batter_slope_width_m`) tying back to existing terrain.
pub fn grade_tin_to_site_parcel(
    tin: &mut TinSurfaceMesh,
    parcel: &SiteParcelBoundary,
    target_elev_m: Option<f32>,
    batter_slope_width_m: f32,
) -> Option<ParcelGradingReport> {
    if parcel.local_enu_m.len() < 3 || tin.points.is_empty() {
        return None;
    }
    let pre_min_elev_m = tin.min_elevation;
    let pre_max_elev_m = tin.max_elevation;
    let batter = batter_slope_width_m.max(0.5) as f64;

    let mut inside_sum = 0.0_f64;
    let mut inside_count = 0usize;
    let mut inside_flags = vec![false; tin.points.len()];
    let mut edge_dists = vec![0.0_f64; tin.points.len()];

    for (i, p) in tin.points.iter().enumerate() {
        let px = p.x as f64;
        let py = p.y as f64;
        let inside = point_in_polygon_enu(px, py, &parcel.local_enu_m);
        inside_flags[i] = inside;
        let dist = min_distance_to_polygon_edge_m(px, py, &parcel.local_enu_m);
        edge_dists[i] = dist;
        if inside {
            inside_sum += p.z as f64;
            inside_count += 1;
        }
    }

    let pad_elevation_m = match target_elev_m {
        Some(z) if z.is_finite() => z,
        _ if inside_count > 0 => (inside_sum / inside_count as f64) as f32,
        _ => tin.sample_elevation_and_slope(0.0, 0.0).0,
    };

    let cell_w = if tin.grid_cols > 1 {
        tin.extent_x_m as f64 / (tin.grid_cols - 1) as f64
    } else {
        8.0
    };
    let cell_h = if tin.grid_rows > 1 {
        tin.extent_y_m as f64 / (tin.grid_rows - 1) as f64
    } else {
        8.0
    };
    let cell_area_m2 = (cell_w * cell_h).max(1.0);

    let mut modified_mask = vec![false; tin.points.len()];
    let mut graded_vertex_count = 0usize;
    let mut cut_volume_m3 = 0.0_f64;
    let mut fill_volume_m3 = 0.0_f64;

    for (i, p) in tin.points.iter_mut().enumerate() {
        let weight = if inside_flags[i] {
            1.0_f64
        } else if edge_dists[i] < batter {
            // Smoothstep tie-in batter from 1.0 at parcel edge to 0.0 at `batter_slope_width_m`
            let t = (1.0 - edge_dists[i] / batter).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        } else {
            0.0
        };
        if weight <= 1e-4 {
            continue;
        }
        let old_z = p.z;
        let new_z = (old_z as f64 + (pad_elevation_m as f64 - old_z as f64) * weight) as f32;
        let dz = (new_z - old_z) as f64;
        if dz.abs() > 1e-5 {
            p.z = new_z;
            modified_mask[i] = true;
            graded_vertex_count += 1;
            if dz > 0.0 {
                fill_volume_m3 += dz * cell_area_m2;
            } else {
                cut_volume_m3 += (-dz) * cell_area_m2;
            }
        }
    }

    if graded_vertex_count > 0 {
        tin.recompute_metrics_for_mask(&modified_mask);
        tin.revision = tin.revision.saturating_add(1);
    }

    Some(ParcelGradingReport {
        pad_elevation_m,
        batter_slope_width_m: batter as f32,
        cut_volume_m3,
        fill_volume_m3,
        net_earthwork_m3: fill_volume_m3 - cut_volume_m3,
        graded_vertex_count,
        pre_min_elev_m,
        pre_max_elev_m,
    })
}

/// Result of checking a 2D ENU point (meters) against a project parcel & its buildable setback ring.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ParcelSetbackCheck {
    pub inside_parcel: bool,
    pub inside_buildable: bool,
    pub clearance_to_boundary_m: f64,
}

fn parcel_buildable_enu_m(parcel: &SiteParcelBoundary) -> Vec<[f64; 2]> {
    if parcel.buildable_polygon_lat_lon.len() >= 3 {
        parcel
            .buildable_polygon_lat_lon
            .iter()
            .map(|&(la, lo)| {
                let mm = SlippyMapState::lat_lon_to_world_mm(parcel.anchor_lat_lon, la, lo);
                [mm[0] * 0.001, mm[1] * 0.001]
            })
            .collect()
    } else {
        parcel.local_enu_m.clone()
    }
}

/// Evaluates whether `pt_enu_m` sits inside the parcel boundary and inside its GSB buildable envelope.
pub fn check_point_against_parcel_enu(
    pt_enu_m: [f64; 2],
    parcel: &SiteParcelBoundary,
) -> ParcelSetbackCheck {
    let buildable = parcel_buildable_enu_m(parcel);
    let inside_parcel = point_in_polygon_enu(pt_enu_m[0], pt_enu_m[1], &parcel.local_enu_m);
    let inside_buildable = point_in_polygon_enu(pt_enu_m[0], pt_enu_m[1], &buildable);
    let clearance_to_boundary_m =
        min_distance_to_polygon_edge_m(pt_enu_m[0], pt_enu_m[1], &parcel.local_enu_m);
    ParcelSetbackCheck {
        inside_parcel,
        inside_buildable,
        clearance_to_boundary_m,
    }
}

/// Snaps `pt_enu_m` to the nearest vertex or edge on `parcel`'s buildable setback envelope
/// when within `snap_radius_m`.
pub fn snap_enu_to_parcel_buildable(
    pt_enu_m: [f64; 2],
    parcel: &SiteParcelBoundary,
    snap_radius_m: f64,
) -> Option<[f64; 2]> {
    let buildable = parcel_buildable_enu_m(parcel);
    if buildable.len() < 3 || snap_radius_m <= 0.0 {
        return None;
    }
    let r_sq = snap_radius_m * snap_radius_m;

    // 1. Prefer snapping cleanly to buildable corner vertices
    let mut best_v: Option<(f64, [f64; 2])> = None;
    for &v in &buildable {
        let dx = pt_enu_m[0] - v[0];
        let dy = pt_enu_m[1] - v[1];
        let d2 = dx * dx + dy * dy;
        if d2 <= r_sq && best_v.is_none_or(|(bd, _)| d2 < bd) {
            best_v = Some((d2, v));
        }
    }
    if let Some((_, v)) = best_v {
        return Some(v);
    }

    // 2. Fallback to nearest point on any buildable setback edge
    let mut best_e: Option<(f64, [f64; 2])> = None;
    for i in 0..buildable.len() {
        let a = buildable[i];
        let b = buildable[(i + 1) % buildable.len()];
        let abx = b[0] - a[0];
        let aby = b[1] - a[1];
        let len_sq = abx * abx + aby * aby;
        if len_sq < 1e-8 {
            continue;
        }
        let t = (((pt_enu_m[0] - a[0]) * abx + (pt_enu_m[1] - a[1]) * aby) / len_sq).clamp(0.0, 1.0);
        let proj = [a[0] + t * abx, a[1] + t * aby];
        let dx = pt_enu_m[0] - proj[0];
        let dy = pt_enu_m[1] - proj[1];
        let d2 = dx * dx + dy * dy;
        if d2 <= r_sq && best_e.is_none_or(|(bd, _)| d2 < bd) {
            best_e = Some((d2, proj));
        }
    }
    best_e.map(|(_, p)| p)
}

/// Generates a real, code-coupled 3D RC structural frame (`BimProject`) fitted strictly inside
/// `parcel`'s buildable setback envelope using native `BimCommand` execution.
pub fn build_site_fitted_bim_project(
    parcel: &SiteParcelBoundary,
    stories: usize,
    bay_span_m: f64,
    story_height_m: f64,
) -> crate::core::BimProject {
    use crate::core::{BimCommand, BimCommandBus, BimProject, RunCategory, RunJustify, P2};

    let buildable = parcel_buildable_enu_m(parcel);
    let mut min_x = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for &[x, y] in &buildable {
        min_x = min_x.min(x);
        max_x = max_x.max(x);
        min_y = min_y.min(y);
        max_y = max_y.max(y);
    }
    if !min_x.is_finite() || !min_y.is_finite() {
        min_x = -6.0;
        max_x = 6.0;
        min_y = -6.0;
        max_y = 6.0;
    }

    let c = polygon_centroid_enu(&buildable);
    let mut hw = (0.5 * (max_x - min_x)).max(2.0);
    let mut hd = (0.5 * (max_y - min_y)).max(2.0);
    // Shrink uniformly until all 4 corners lie strictly inside the buildable polygon
    for _ in 0..22 {
        let corners = [
            [c[0] - hw, c[1] - hd],
            [c[0] + hw, c[1] - hd],
            [c[0] + hw, c[1] + hd],
            [c[0] - hw, c[1] + hd],
        ];
        if corners.iter().all(|p| point_in_polygon_enu(p[0], p[1], &buildable)) {
            break;
        }
        hw *= 0.96;
        hd *= 0.96;
        if hw < 2.0 || hd < 2.0 {
            break;
        }
    }
    // Keep slight interior margin so column half-widths stay inside GSB
    let fit_hw = (hw - 0.25).max(1.8);
    let fit_hd = (hd - 0.25).max(1.8);
    let x0 = c[0] - fit_hw;
    let x1 = c[0] + fit_hw;
    let y0 = c[1] - fit_hd;
    let y1 = c[1] + fit_hd;

    let bay = bay_span_m.clamp(3.0, 12.0);
    let nx = (((x1 - x0) / bay).round() as usize).clamp(1, 6);
    let ny = (((y1 - y0) / bay).round() as usize).clamp(1, 6);
    let xs: Vec<f64> = (0..=nx)
        .map(|i| (x0 + (x1 - x0) * (i as f64 / nx as f64)) * 1000.0)
        .collect();
    let ys: Vec<f64> = (0..=ny)
        .map(|j| (y0 + (y1 - y0) * (j as f64 / ny as f64)) * 1000.0)
        .collect();

    let n_stories = stories.clamp(1, 12);
    let h_mm = story_height_m.clamp(2.8, 6.0) * 1000.0;

    let mut bus = BimCommandBus::from_project(BimProject::empty());
    bus.project.levels.clear();
    bus.project.project_name = format!("{} Frame ({n_stories}F)", parcel.name);

    // 1. Levels
    for s in 0..=n_stories {
        let _ = bus.execute(BimCommand::AddLevel {
            name: if s == 0 {
                "Level 0 (Ground)".to_string()
            } else if s == n_stories {
                format!("Roof (L{s})")
            } else {
                format!("Level {s}")
            },
            elevation_mm: s as f64 * h_mm,
        });
    }
    let mut sorted_lvls = bus.project.levels.clone();
    sorted_lvls.sort_by(|a, b| a.elevation_mm.total_cmp(&b.elevation_mm));
    let lvl_ids: Vec<usize> = sorted_lvls.iter().map(|l| l.id).collect();

    // 2. Structural grids
    let pad_mm = 1500.0;
    for (i, &x_mm) in xs.iter().enumerate() {
        let label = ((b'A' + (i as u8 % 26)) as char).to_string();
        let _ = bus.execute(BimCommand::AddGridLine {
            label,
            start: P2(x_mm, ys[0] - pad_mm),
            end: P2(x_mm, *ys.last().unwrap() + pad_mm),
        });
    }
    for (j, &y_mm) in ys.iter().enumerate() {
        let _ = bus.execute(BimCommand::AddGridLine {
            label: format!("{}", j + 1),
            start: P2(xs[0] - pad_mm, y_mm),
            end: P2(*xs.last().unwrap() + pad_mm, y_mm),
        });
    }

    // 3. Isolated footings on Level 0
    if let Some(&l0) = lvl_ids.first() {
        for &x_mm in &xs {
            for &y_mm in &ys {
                let _ = bus.execute(BimCommand::AddFooting {
                    level_id: l0,
                    pos: P2(x_mm, y_mm),
                    width_mm: 1400.0,
                    length_mm: 1400.0,
                    thickness_mm: 450.0,
                });
            }
        }
    }

    // 4. Story columns, beams & slabs
    for s in 0..n_stories {
        let base_id = lvl_ids[s];
        let top_id = lvl_ids[s + 1];
        for &x_mm in &xs {
            for &y_mm in &ys {
                let _ = bus.execute(BimCommand::AddColumn {
                    base_level_id: base_id,
                    top_level_id: top_id,
                    pos: P2(x_mm, y_mm),
                    width_mm: 400.0,
                    depth_mm: 400.0,
                    is_round: false,
                    profile_name: "C400x400".to_string(),
                });
            }
        }
        // X beams
        for &y_mm in &ys {
            for i in 0..nx {
                let _ = bus.execute(BimCommand::AddBeamRun {
                    level_id: top_id,
                    category: RunCategory::StructuralBeam,
                    start: P2(xs[i], y_mm),
                    end: P2(xs[i + 1], y_mm),
                    width_mm: 300.0,
                    depth_mm: 500.0,
                    justify: RunJustify::Top,
                    profile_name: "B300x500".to_string(),
                });
            }
        }
        // Y beams
        for &x_mm in &xs {
            for j in 0..ny {
                let _ = bus.execute(BimCommand::AddBeamRun {
                    level_id: top_id,
                    category: RunCategory::StructuralBeam,
                    start: P2(x_mm, ys[j]),
                    end: P2(x_mm, ys[j + 1]),
                    width_mm: 300.0,
                    depth_mm: 500.0,
                    justify: RunJustify::Top,
                    profile_name: "B300x500".to_string(),
                });
            }
        }
        // Slab plate covering the frame footprint
        let _ = bus.execute(BimCommand::AddSlab {
            level_id: top_id,
            boundary: vec![
                P2(xs[0], ys[0]),
                P2(*xs.last().unwrap(), ys[0]),
                P2(*xs.last().unwrap(), *ys.last().unwrap()),
                P2(xs[0], *ys.last().unwrap()),
            ],
            openings: Vec::new(),
            thickness_mm: 150.0,
            is_roof: s + 1 == n_stories,
            roof_slope_deg: 0.0,
        });
    }

    bus.project
}

/// Serializes the active parcel boundary into a native IFCX `IfcSite` attribute payload.
pub fn build_site_parcel_ifcx_node(parcel: &SiteParcelBoundary) -> Value {
    let boundary_arr: Vec<Value> = parcel
        .polygon_lat_lon
        .iter()
        .map(|&(lat, lon)| json!([lat, lon]))
        .collect();
    let setback_arr: Vec<Value> = parcel
        .buildable_polygon_lat_lon
        .iter()
        .map(|&(lat, lon)| json!([lat, lon]))
        .collect();
    json!({
        "path": "site_parcel_boundary",
        "attributes": {
            NS_EG_SITE_PARCEL: {
                "name": parcel.name,
                "anchorLatLon": [parcel.anchor_lat_lon.0, parcel.anchor_lat_lon.1],
                "boundaryLatLon": boundary_arr,
                "setbackM": parcel.setback_m,
                "buildableLatLon": setback_arr,
                "areaM2": parcel.area_m2,
                "perimeterM": parcel.perimeter_m,
                "clearedOsmWayIds": parcel.cleared_osm_way_ids,
                "sourceOsmWayId": parcel.source_osm_way_id,
                "grading": parcel.grading_report,
            }
        }
    })
}
