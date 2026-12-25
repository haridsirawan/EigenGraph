//! terrain_analysis.rs — Pure-Rust Live DEM Topographic Contours, SNI 8460 Slope Hazard Lens
//! & Cut/Fill Terrain Section Profile (`Update 3/10 -> v1.0.6`).
//!
//! Runs 100% deterministically in pure Rust (`wasm32` + native safe) over cached AWS Terrarium
//! `EarthDemTileCache` grids and active sculpted/graded `TinSurfaceMesh` surfaces, with graceful
//! geodetic baseline fallback before live DEM tiles finish streaming.

use serde::{Deserialize, Serialize};

use super::earth_dem_tiles::{EarthDemTileCache, DEM_MAX_ZOOM};
use super::earth_globe::estimate_baseline_elevation_m;
use super::map_widget::{SlippyMapState, EARTH_RADIUS_METERS};
use super::site_parcel::{point_in_polygon_enu, SiteParcelBoundary};
use super::tin_surface::TinSurfaceMesh;

/// Maximum contour elevation levels emitted for a single live contour set.
const MAX_CONTOUR_LEVELS: usize = 36;
/// Maximum marching-squares contour segments kept per frame for crisp interactive performance.
const MAX_CONTOUR_SEGMENTS: usize = 2_400;

/// SNI 8460:2017 slope-steepness geotechnical hazard classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SlopeHazardClass {
    /// `< 15.0°`: flat to gentle grade suitable for standard shallow footings.
    FlatSafe,
    /// `15.0° .. 30.0°`: moderate slope requiring drainage control & stepped grading.
    ModerateCaution,
    /// `>= 30.0°`: steep slope requiring slope stability / retaining wall engineering.
    SteepHazard,
}

impl SlopeHazardClass {
    pub fn classify(slope_deg: f32) -> Self {
        if slope_deg >= 30.0 {
            Self::SteepHazard
        } else if slope_deg >= 15.0 {
            Self::ModerateCaution
        } else {
            Self::FlatSafe
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::FlatSafe => "<15° Safe",
            Self::ModerateCaution => "15-30° Moderate",
            Self::SteepHazard => ">30° Steep",
        }
    }
}

/// Single iso-elevation contour segment projected back to geodetic WGS-84 coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LiveContourSegment {
    pub a_lat_lon: (f64, f64),
    pub b_lat_lon: (f64, f64),
    pub elev_m: f32,
    pub is_major: bool,
}

/// Collection of live Marching-Squares topographic contour segments around a site origin.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LiveContourSet {
    pub origin_lat_lon: (f64, f64),
    pub radius_m: f64,
    pub interval_m: f32,
    pub min_elev_m: f32,
    pub max_elev_m: f32,
    pub segments: Vec<LiveContourSegment>,
}

/// Single quad cell classified under the SNI 8460 slope-steepness hazard lens.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SlopeHazardCell {
    pub corners_lat_lon: [(f64, f64); 4],
    pub center_lat_lon: (f64, f64),
    pub elev_m: f32,
    pub slope_deg: f32,
    pub class: SlopeHazardClass,
}

/// Summary report and quad cells for the live SNI 8460 slope hazard overlay.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SlopeHazardGridReport {
    pub origin_lat_lon: (f64, f64),
    pub radius_m: f64,
    pub min_elev_m: f32,
    pub max_elev_m: f32,
    pub relief_m: f32,
    pub mean_slope_deg: f32,
    pub max_slope_deg: f32,
    pub pct_flat: f32,
    pub pct_moderate: f32,
    pub pct_steep: f32,
    pub cells: Vec<SlopeHazardCell>,
}

/// One elevation sample along a terrain section transect comparing natural vs. graded ground.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TerrainProfileSample {
    pub distance_m: f64,
    pub lat_lon: (f64, f64),
    pub natural_elev_m: f32,
    pub graded_elev_m: f32,
    pub cut_fill_delta_m: f32,
    pub slope_deg: f32,
    pub inside_parcel: bool,
}

/// Complete cross-sectional terrain elevation profile and integrated cut/fill areas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TerrainElevationProfile {
    pub label: String,
    pub start_lat_lon: (f64, f64),
    pub end_lat_lon: (f64, f64),
    pub total_length_m: f64,
    pub min_elev_m: f32,
    pub max_elev_m: f32,
    pub max_slope_deg: f32,
    pub pad_elev_m: Option<f32>,
    pub cut_area_m2: f64,
    pub fill_area_m2: f64,
    pub samples: Vec<TerrainProfileSample>,
}

/// Samples orthometric ground elevation (m MSL), optionally prioritizing an active local TIN mesh.
fn sample_combined_elev_m(
    lat: f64,
    lon: f64,
    origin_lat_lon: (f64, f64),
    dem_cache: Option<&EarthDemTileCache>,
    active_tin: Option<&TinSurfaceMesh>,
    prefer_tin: bool,
) -> f32 {
    if prefer_tin {
        if let Some(tin) = active_tin.filter(|t| !t.points.is_empty()) {
            let mm = SlippyMapState::lat_lon_to_world_mm(origin_lat_lon, lat, lon);
            let ex = (mm[0] * 0.001) as f32;
            let ny = (mm[1] * 0.001) as f32;
            if ex.abs() <= tin.extent_x_m * 0.5 && ny.abs() <= tin.extent_y_m * 0.5 {
                let z = tin.sample_elevation_and_slope(ex, ny).0;
                if z.is_finite() {
                    return z;
                }
            }
        }
    }
    if let Some(dem) = dem_cache.filter(|d| d.loaded_tile_count() > 0) {
        if let Some(z) = dem.sample_elevation_m(lat, lon, DEM_MAX_ZOOM) {
            if z.is_finite() {
                return z;
            }
        }
    }
    let fallback = estimate_baseline_elevation_m(lat, lon);
    if fallback.is_finite() {
        fallback
    } else {
        0.0
    }
}

#[inline]
fn lerp_edge_pt(
    pa: (f64, f64),
    pb: (f64, f64),
    za: f32,
    zb: f32,
    level: f32,
) -> (f64, f64) {
    let denom = zb - za;
    let t = if denom.abs() > 1e-5 {
        ((level - za) / denom).clamp(0.0, 1.0) as f64
    } else {
        0.5
    };
    (pa.0 + (pb.0 - pa.0) * t, pa.1 + (pb.1 - pa.1) * t)
}

/// Extracts Marching-Squares iso-elevation contour lines from cached live DEM tiles / active TIN.
pub fn extract_live_dem_contours(
    origin_lat_lon: (f64, f64),
    radius_m: f64,
    grid_res: usize,
    interval_m: f32,
    dem_cache: Option<&EarthDemTileCache>,
    active_tin: Option<&TinSurfaceMesh>,
) -> LiveContourSet {
    let r = radius_m.clamp(30.0, 2_500.0);
    let n = grid_res.clamp(9, 33);
    let req_interval = interval_m.clamp(0.5, 100.0);

    let mut coords = Vec::with_capacity(n * n);
    let mut elevs = Vec::with_capacity(n * n);
    let mut min_e = f32::INFINITY;
    let mut max_e = f32::NEG_INFINITY;
    let denom = (n - 1) as f64;

    for iy in 0..n {
        let ny = -r + (2.0 * r) * (iy as f64 / denom);
        for ix in 0..n {
            let ex = -r + (2.0 * r) * (ix as f64 / denom);
            let ll = SlippyMapState::world_mm_to_lat_lon(origin_lat_lon, [ex * 1000.0, ny * 1000.0]);
            let z = sample_combined_elev_m(ll.0, ll.1, origin_lat_lon, dem_cache, active_tin, true);
            coords.push(ll);
            elevs.push(z);
            min_e = min_e.min(z);
            max_e = max_e.max(z);
        }
    }

    if !min_e.is_finite() || !max_e.is_finite() {
        return LiveContourSet {
            origin_lat_lon,
            radius_m: r,
            interval_m: req_interval,
            min_elev_m: 0.0,
            max_elev_m: 0.0,
            segments: Vec::new(),
        };
    }

    let span = (max_e - min_e).max(0.0);
    let mut step = req_interval;
    if span > step * MAX_CONTOUR_LEVELS as f32 {
        step = (span / MAX_CONTOUR_LEVELS as f32).ceil();
    }

    let mut segments = Vec::new();
    if span >= 0.05 {
        let k_start = (min_e / step).ceil() as i32;
        let k_end = (max_e / step).floor() as i32;
        let level_count = (k_end - k_start + 1).clamp(0, MAX_CONTOUR_LEVELS as i32);

        for offset in 0..level_count {
            if segments.len() >= MAX_CONTOUR_SEGMENTS {
                break;
            }
            let k = k_start + offset;
            let level = k as f32 * step;
            let is_major = k.rem_euclid(5) == 0;

            for iy in 0..(n - 1) {
                if segments.len() >= MAX_CONTOUR_SEGMENTS {
                    break;
                }
                for ix in 0..(n - 1) {
                    if segments.len() >= MAX_CONTOUR_SEGMENTS {
                        break;
                    }
                    let i00 = iy * n + ix;
                    let i10 = i00 + 1;
                    let i11 = i00 + n + 1;
                    let i01 = i00 + n;

                    let z0 = elevs[i00];
                    let z1 = elevs[i10];
                    let z2 = elevs[i11];
                    let z3 = elevs[i01];

                    let mask = (u8::from(z0 >= level))
                        | (u8::from(z1 >= level) << 1)
                        | (u8::from(z2 >= level) << 2)
                        | (u8::from(z3 >= level) << 3);
                    if mask == 0 || mask == 15 {
                        continue;
                    }

                    let p0 = coords[i00];
                    let p1 = coords[i10];
                    let p2 = coords[i11];
                    let p3 = coords[i01];

                    // Edges: 0 = bottom (0-1), 1 = right (1-2), 2 = top (2-3), 3 = left (3-0)
                    let e0 = lerp_edge_pt(p0, p1, z0, z1, level);
                    let e1 = lerp_edge_pt(p1, p2, z1, z2, level);
                    let e2 = lerp_edge_pt(p2, p3, z2, z3, level);
                    let e3 = lerp_edge_pt(p3, p0, z3, z0, level);

                    let mut push_seg = |a: (f64, f64), b: (f64, f64)| {
                        if segments.len() < MAX_CONTOUR_SEGMENTS {
                            segments.push(LiveContourSegment {
                                a_lat_lon: a,
                                b_lat_lon: b,
                                elev_m: level,
                                is_major,
                            });
                        }
                    };

                    match mask {
                        1 | 14 => push_seg(e3, e0),
                        2 | 13 => push_seg(e0, e1),
                        3 | 12 => push_seg(e3, e1),
                        4 | 11 => push_seg(e1, e2),
                        5 => {
                            let center_above = 0.25 * (z0 + z1 + z2 + z3) >= level;
                            if center_above {
                                push_seg(e3, e2);
                                push_seg(e0, e1);
                            } else {
                                push_seg(e3, e0);
                                push_seg(e1, e2);
                            }
                        }
                        6 | 9 => push_seg(e0, e2),
                        7 | 8 => push_seg(e3, e2),
                        10 => {
                            let center_above = 0.25 * (z0 + z1 + z2 + z3) >= level;
                            if center_above {
                                push_seg(e3, e0);
                                push_seg(e1, e2);
                            } else {
                                push_seg(e3, e2);
                                push_seg(e0, e1);
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    LiveContourSet {
        origin_lat_lon,
        radius_m: r,
        interval_m: step,
        min_elev_m: min_e,
        max_elev_m: max_e,
        segments,
    }
}

/// Evaluates an unexaggerated physical SNI 8460 slope-steepness hazard grid around `origin_lat_lon`.
pub fn evaluate_live_slope_hazard_grid(
    origin_lat_lon: (f64, f64),
    radius_m: f64,
    grid_res: usize,
    dem_cache: Option<&EarthDemTileCache>,
    active_tin: Option<&TinSurfaceMesh>,
) -> SlopeHazardGridReport {
    let r = radius_m.clamp(30.0, 2_500.0);
    let cells_n = grid_res.clamp(6, 22);
    let pts_n = cells_n + 1;
    let cell_m = (2.0 * r) / cells_n as f64;

    let mut coords = Vec::with_capacity(pts_n * pts_n);
    let mut elevs = Vec::with_capacity(pts_n * pts_n);
    let mut min_e = f32::INFINITY;
    let mut max_e = f32::NEG_INFINITY;

    for iy in 0..pts_n {
        let ny = -r + iy as f64 * cell_m;
        for ix in 0..pts_n {
            let ex = -r + ix as f64 * cell_m;
            let ll = SlippyMapState::world_mm_to_lat_lon(origin_lat_lon, [ex * 1000.0, ny * 1000.0]);
            let z = sample_combined_elev_m(ll.0, ll.1, origin_lat_lon, dem_cache, active_tin, true);
            coords.push(ll);
            elevs.push(z);
            min_e = min_e.min(z);
            max_e = max_e.max(z);
        }
    }

    let mut cells = Vec::with_capacity(cells_n * cells_n);
    let mut flat_cnt = 0usize;
    let mut mod_cnt = 0usize;
    let mut steep_cnt = 0usize;
    let mut slope_sum = 0.0_f64;
    let mut max_slope = 0.0_f32;

    for iy in 0..cells_n {
        for ix in 0..cells_n {
            let i00 = iy * pts_n + ix;
            let i10 = i00 + 1;
            let i11 = i00 + pts_n + 1;
            let i01 = i00 + pts_n;

            let z00 = elevs[i00] as f64;
            let z10 = elevs[i10] as f64;
            let z11 = elevs[i11] as f64;
            let z01 = elevs[i01] as f64;

            let dz_dx = ((z10 - z00) + (z11 - z01)) / (2.0 * cell_m);
            let dz_dy = ((z01 - z00) + (z11 - z10)) / (2.0 * cell_m);
            let slope_deg = dz_dx.hypot(dz_dy).atan().to_degrees() as f32;
            let elev_m = (0.25 * (z00 + z10 + z11 + z01)) as f32;
            let class = SlopeHazardClass::classify(slope_deg);

            match class {
                SlopeHazardClass::FlatSafe => flat_cnt += 1,
                SlopeHazardClass::ModerateCaution => mod_cnt += 1,
                SlopeHazardClass::SteepHazard => steep_cnt += 1,
            }
            slope_sum += slope_deg as f64;
            if slope_deg > max_slope {
                max_slope = slope_deg;
            }

            let c0 = coords[i00];
            let c1 = coords[i10];
            let c2 = coords[i11];
            let c3 = coords[i01];
            let center_lat_lon = (
                0.25 * (c0.0 + c1.0 + c2.0 + c3.0),
                0.25 * (c0.1 + c1.1 + c2.1 + c3.1),
            );
            cells.push(SlopeHazardCell {
                corners_lat_lon: [c0, c1, c2, c3],
                center_lat_lon,
                elev_m,
                slope_deg,
                class,
            });
        }
    }

    let total = cells.len().max(1) as f32;
    if !min_e.is_finite() {
        min_e = 0.0;
        max_e = 0.0;
    }
    SlopeHazardGridReport {
        origin_lat_lon,
        radius_m: r,
        min_elev_m: min_e,
        max_elev_m: max_e,
        relief_m: (max_e - min_e).max(0.0),
        mean_slope_deg: (slope_sum / cells.len().max(1) as f64) as f32,
        max_slope_deg: max_slope,
        pct_flat: flat_cnt as f32 * 100.0 / total,
        pct_moderate: mod_cnt as f32 * 100.0 / total,
        pct_steep: steep_cnt as f32 * 100.0 / total,
        cells,
    }
}

/// Computes a default cross-sectional transect line `A-B` aligned across the active parcel's
/// principal diagonal (extended by `15 m` for batter tie-in) or an East–West line when no parcel is set.
pub fn compute_parcel_profile_transect(
    origin_lat_lon: (f64, f64),
    parcel: Option<&SiteParcelBoundary>,
    default_length_m: f64,
) -> (String, (f64, f64), (f64, f64)) {
    if let Some(p) = parcel.filter(|p| p.local_enu_m.len() >= 3) {
        let mut best_d2 = -1.0_f64;
        let mut a = p.local_enu_m[0];
        let mut b = p.local_enu_m[1];
        for i in 0..p.local_enu_m.len() {
            for j in (i + 1)..p.local_enu_m.len() {
                let dx = p.local_enu_m[j][0] - p.local_enu_m[i][0];
                let dy = p.local_enu_m[j][1] - p.local_enu_m[i][1];
                let d2 = dx * dx + dy * dy;
                if d2 > best_d2 {
                    best_d2 = d2;
                    a = p.local_enu_m[i];
                    b = p.local_enu_m[j];
                }
            }
        }
        let len = best_d2.sqrt().max(1.0);
        let ux = (b[0] - a[0]) / len;
        let uy = (b[1] - a[1]) / len;
        let ext = 15.0;
        let start_ll = SlippyMapState::world_mm_to_lat_lon(
            p.anchor_lat_lon,
            [(a[0] - ux * ext) * 1000.0, (a[1] - uy * ext) * 1000.0],
        );
        let end_ll = SlippyMapState::world_mm_to_lat_lon(
            p.anchor_lat_lon,
            [(b[0] + ux * ext) * 1000.0, (b[1] + uy * ext) * 1000.0],
        );
        return ("Parcel Section A-B".to_string(), start_ll, end_ll);
    }

    let half = default_length_m.clamp(30.0, 2_000.0) * 0.5;
    let start_ll = SlippyMapState::world_mm_to_lat_lon(origin_lat_lon, [-half * 1000.0, 0.0]);
    let end_ll = SlippyMapState::world_mm_to_lat_lon(origin_lat_lon, [half * 1000.0, 0.0]);
    ("Terrain Section E-W".to_string(), start_ll, end_ll)
}

/// Samples a natural-vs-graded terrain elevation profile along `start_lat_lon -> end_lat_lon`
/// and integrates cross-sectional cut/fill areas (`m²`) via the trapezoidal rule.
pub fn sample_terrain_elevation_profile(
    label: &str,
    start_lat_lon: (f64, f64),
    end_lat_lon: (f64, f64),
    sample_count: usize,
    dem_cache: Option<&EarthDemTileCache>,
    active_tin: Option<&TinSurfaceMesh>,
    parcel: Option<&SiteParcelBoundary>,
) -> TerrainElevationProfile {
    let n = sample_count.clamp(9, 81);
    let mid_origin = parcel
        .map(|p| p.anchor_lat_lon)
        .unwrap_or((0.5 * (start_lat_lon.0 + end_lat_lon.0), 0.5 * (start_lat_lon.1 + end_lat_lon.1)));

    let dlat = (end_lat_lon.0 - start_lat_lon.0).to_radians() * EARTH_RADIUS_METERS;
    let cos_lat = mid_origin.0.to_radians().cos().abs().max(0.15);
    let dlon = (end_lat_lon.1 - start_lat_lon.1).to_radians() * EARTH_RADIUS_METERS * cos_lat;
    let total_length_m = dlat.hypot(dlon).max(1.0);
    let pad_elev_m = parcel.and_then(|p| p.grading_report.as_ref().map(|g| g.pad_elevation_m));

    let has_live_dem = dem_cache.is_some_and(|d| d.loaded_tile_count() > 0);
    let has_tin = active_tin.is_some_and(|t| !t.points.is_empty());

    let mut samples = Vec::with_capacity(n);
    let mut min_e = f32::INFINITY;
    let mut max_e = f32::NEG_INFINITY;

    for i in 0..n {
        let t = i as f64 / (n - 1) as f64;
        let lat = start_lat_lon.0 + (end_lat_lon.0 - start_lat_lon.0) * t;
        let lon = start_lat_lon.1 + (end_lat_lon.1 - start_lat_lon.1) * t;
        let distance_m = t * total_length_m;

        let inside_parcel = parcel.is_some_and(|p| {
            let mm = SlippyMapState::lat_lon_to_world_mm(p.anchor_lat_lon, lat, lon);
            point_in_polygon_enu(mm[0] * 0.001, mm[1] * 0.001, &p.local_enu_m)
        });

        let natural_elev_m = if has_live_dem {
            sample_combined_elev_m(lat, lon, mid_origin, dem_cache, None, false)
        } else if has_tin && pad_elev_m.is_none() {
            sample_combined_elev_m(lat, lon, mid_origin, dem_cache, active_tin, true)
        } else {
            sample_combined_elev_m(lat, lon, mid_origin, None, None, false)
        };

        let graded_elev_m = if has_tin {
            sample_combined_elev_m(lat, lon, mid_origin, dem_cache, active_tin, true)
        } else if inside_parcel {
            pad_elev_m.unwrap_or(natural_elev_m)
        } else {
            natural_elev_m
        };

        let cut_fill_delta_m = graded_elev_m - natural_elev_m;
        min_e = min_e.min(natural_elev_m).min(graded_elev_m);
        max_e = max_e.max(natural_elev_m).max(graded_elev_m);

        samples.push(TerrainProfileSample {
            distance_m,
            lat_lon: (lat, lon),
            natural_elev_m,
            graded_elev_m,
            cut_fill_delta_m,
            slope_deg: 0.0,
            inside_parcel,
        });
    }

    let mut max_slope_deg = 0.0_f32;
    let mut cut_area_m2 = 0.0_f64;
    let mut fill_area_m2 = 0.0_f64;

    for i in 0..samples.len() {
        let slope = if i == 0 {
            let ds = (samples[1].distance_m - samples[0].distance_m).max(0.01);
            ((samples[1].natural_elev_m - samples[0].natural_elev_m) as f64 / ds)
                .abs()
                .atan()
                .to_degrees() as f32
        } else if i + 1 == samples.len() {
            let ds = (samples[i].distance_m - samples[i - 1].distance_m).max(0.01);
            ((samples[i].natural_elev_m - samples[i - 1].natural_elev_m) as f64 / ds)
                .abs()
                .atan()
                .to_degrees() as f32
        } else {
            let ds = (samples[i + 1].distance_m - samples[i - 1].distance_m).max(0.01);
            ((samples[i + 1].natural_elev_m - samples[i - 1].natural_elev_m) as f64 / ds)
                .abs()
                .atan()
                .to_degrees() as f32
        };
        samples[i].slope_deg = slope;
        if slope > max_slope_deg {
            max_slope_deg = slope;
        }

        if i + 1 < samples.len() {
            let ds = (samples[i + 1].distance_m - samples[i].distance_m).max(0.0);
            let d0 = samples[i].cut_fill_delta_m as f64;
            let d1 = samples[i + 1].cut_fill_delta_m as f64;
            let c0 = (-d0).max(0.0);
            let c1 = (-d1).max(0.0);
            let f0 = d0.max(0.0);
            let f1 = d1.max(0.0);
            cut_area_m2 += 0.5 * (c0 + c1) * ds;
            fill_area_m2 += 0.5 * (f0 + f1) * ds;
        }
    }

    if !min_e.is_finite() {
        min_e = 0.0;
        max_e = 0.0;
    }

    TerrainElevationProfile {
        label: label.to_string(),
        start_lat_lon,
        end_lat_lon,
        total_length_m,
        min_elev_m: min_e,
        max_elev_m: max_e,
        max_slope_deg,
        pad_elev_m,
        cut_area_m2,
        fill_area_m2,
        samples,
    }
}
