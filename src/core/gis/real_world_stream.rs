//! real_world_stream.rs — Real-World Earth Streamer (Update 5/10 -> v0.9.1).
//!
//! Converts live Nominatim geocoding results, Open-Meteo real-world DEM elevation grids,
//! and OpenStreetMap Overpass existing buildings/roads/waterways into pure-Rust 3D
//! `TinSurfaceMesh`, `UrbanVectorFeature`, `IfcxRoadSegment`, `IfcxSpatialZone`, and
//! composable `eigengraph::gis::real_world_site` IFCX (IFC 5) nodes, with deterministic
//! geodetically-seeded offline fallback when network access is unavailable.

use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::city_builder::{
    IfcxRoadKind, IfcxRoadSegment, IfcxSpatialZone, IfcxZoneKind, ZoneDensityTier,
};
use super::earth_globe::estimate_baseline_elevation_m;
use super::map_widget::{EARTH_RADIUS_METERS, GLOBAL_CITY_CATALOG};
use super::tin_surface::{TinPoint, TinSurfaceMesh};
use super::vector_layers::{UrbanVectorFeature, UrbanVectorKind};
use crate::core::ifcx::{ns, IfcxNode};

pub const NS_EG_REAL_WORLD_SITE: &str = "eigengraph::gis::real_world_site";

#[inline]
fn enu_meters_to_lat_lon(origin_lat: f64, origin_lon: f64, east_m: f64, north_m: f64) -> (f64, f64) {
    let cos_lat = origin_lat.to_radians().cos().abs().max(0.15);
    let lat = (origin_lat + (north_m / EARTH_RADIUS_METERS).to_degrees()).clamp(-85.0, 85.0);
    let lon = origin_lon + (east_m / (EARTH_RADIUS_METERS * cos_lat)).to_degrees();
    (lat, lon)
}

#[inline]
fn lat_lon_to_enu_meters(origin_lat: f64, origin_lon: f64, lat: f64, lon: f64) -> (f64, f64) {
    let cos_lat = origin_lat.to_radians().cos().abs().max(0.15);
    let north_m = (lat - origin_lat).to_radians() * EARTH_RADIUS_METERS;
    let east_m = (lon - origin_lon).to_radians() * EARTH_RADIUS_METERS * cos_lat;
    (east_m, north_m)
}

/// Single geocoding search result from Nominatim or offline city catalog.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RealWorldGeocodeHit {
    pub display_name: String,
    pub lat: f64,
    pub lon: f64,
    pub category: String,
}

/// Complete real-world terrain + existing urban context bundle ready to apply to the 3D Earth & BIM canvas.
#[derive(Debug, Clone)]
pub struct RealWorldSiteBundle {
    pub origin_lat: f64,
    pub origin_lon: f64,
    pub place_label: String,
    pub radius_m: f64,
    pub source_label: String,
    pub tin: TinSurfaceMesh,
    pub urban_features: Vec<UrbanVectorFeature>,
    pub city_roads: Vec<IfcxRoadSegment>,
    pub city_zones: Vec<IfcxSpatialZone>,
    pub building_count: usize,
    pub road_count: usize,
    pub min_elev_m: f32,
    pub max_elev_m: f32,
    pub relief_m: f32,
}

/// Parses raw `"lat, lon"` or `"lat lon"` coordinate pairs into `(lat, lon)`.
pub fn parse_raw_lat_lon(query: &str) -> Option<(f64, f64)> {
    let normalized = query.trim().replace(',', " ");
    let parts: Vec<&str> = normalized.split_whitespace().collect();
    if parts.len() != 2 {
        return None;
    }
    let lat = parts[0].parse::<f64>().ok()?;
    let lon = parts[1].parse::<f64>().ok()?;
    if lat.is_finite()
        && lon.is_finite()
        && (-85.0..=85.0).contains(&lat)
        && (-180.0..=180.0).contains(&lon)
    {
        Some((lat, lon))
    } else {
        None
    }
}

/// Searches raw coordinates first, then substring-matches the curated global engineering city catalog.
pub fn search_offline_city_catalog(query: &str) -> Vec<RealWorldGeocodeHit> {
    let q = query.trim();
    if let Some((lat, lon)) = parse_raw_lat_lon(q) {
        return vec![RealWorldGeocodeHit {
            display_name: format!("Coordinates ({lat:.5}, {lon:.5})"),
            lat,
            lon,
            category: "Coordinate".to_string(),
        }];
    }
    let q_low = q.to_ascii_lowercase();
    let mut hits: Vec<RealWorldGeocodeHit> = GLOBAL_CITY_CATALOG
        .iter()
        .filter(|(name, _, _, _)| q_low.is_empty() || name.to_ascii_lowercase().contains(&q_low))
        .take(8)
        .map(|(name, lat, lon, _)| RealWorldGeocodeHit {
            display_name: (*name).to_string(),
            lat: *lat,
            lon: *lon,
            category: "City Catalog".to_string(),
        })
        .collect();
    hits.truncate(8);
    hits
}

/// Parses OpenStreetMap Nominatim `/search?format=json` array into `RealWorldGeocodeHit` records.
pub fn parse_nominatim_geocode_json(raw: &str) -> Result<Vec<RealWorldGeocodeHit>, String> {
    let val: Value =
        serde_json::from_str(raw).map_err(|e| format!("Invalid Nominatim JSON: {e}"))?;
    let arr = val
        .as_array()
        .ok_or_else(|| "Nominatim response is not a JSON array".to_string())?;
    let mut hits = Vec::with_capacity(arr.len());
    for item in arr {
        let lat_opt = item
            .get("lat")
            .and_then(|v| v.as_f64().or_else(|| v.as_str()?.parse::<f64>().ok()));
        let lon_opt = item
            .get("lon")
            .and_then(|v| v.as_f64().or_else(|| v.as_str()?.parse::<f64>().ok()));
        let (Some(lat), Some(lon)) = (lat_opt, lon_opt) else {
            continue;
        };
        if !lat.is_finite() || !lon.is_finite() {
            continue;
        }
        let display_name = item
            .get("display_name")
            .and_then(|v| v.as_str())
            .unwrap_or("Selected Location")
            .to_string();
        let category = item
            .get("type")
            .or_else(|| item.get("class"))
            .and_then(|v| v.as_str())
            .unwrap_or("Place")
            .to_string();
        hits.push(RealWorldGeocodeHit {
            display_name,
            lat,
            lon,
            category,
        });
    }
    Ok(hits)
}

/// Generates a row-major `n x n` geodetic + local ENU meter sampling lattice centered at `(origin_lat, origin_lon)`.
pub fn build_elevation_sample_grid(
    origin_lat: f64,
    origin_lon: f64,
    radius_m: f64,
    grid_res: usize,
) -> Vec<(f64, f64, f32, f32)> {
    let n = grid_res.clamp(5, 13);
    let r = radius_m.clamp(60.0, 1200.0);
    let mut out = Vec::with_capacity(n * n);
    let denom = (n - 1) as f64;
    for iy in 0..n {
        let north_m = -r + 2.0 * r * (iy as f64 / denom);
        for ix in 0..n {
            let east_m = -r + 2.0 * r * (ix as f64 / denom);
            let (lat, lon) = enu_meters_to_lat_lon(origin_lat, origin_lon, east_m, north_m);
            out.push((lat, lon, east_m as f32, north_m as f32));
        }
    }
    out
}

/// Builds a watertight regular-grid `TinSurfaceMesh` from sample lattice points and elevations.
pub fn build_tin_from_elevation_grid(
    samples: &[(f64, f64, f32, f32)],
    elevations: &[f32],
    grid_res: usize,
) -> Result<TinSurfaceMesh, String> {
    let n = grid_res.clamp(5, 13);
    let expected = n * n;
    if samples.len() != expected || elevations.len() != expected {
        return Err(format!(
            "Elevation grid mismatch: expected {expected} points, got samples={} elevations={}",
            samples.len(),
            elevations.len()
        ));
    }
    let points: Vec<TinPoint> = samples
        .iter()
        .zip(elevations.iter())
        .enumerate()
        .map(|(id, (&(_, _, east_m, north_m), &z))| TinPoint {
            id,
            x: east_m,
            y: north_m,
            z: if z.is_finite() { z } else { 0.0 },
        })
        .collect();
    let mut triangles = Vec::with_capacity((n - 1) * (n - 1) * 2);
    for iy in 0..(n - 1) {
        for ix in 0..(n - 1) {
            let i00 = iy * n + ix;
            let i10 = iy * n + (ix + 1);
            let i01 = (iy + 1) * n + ix;
            let i11 = (iy + 1) * n + (ix + 1);
            triangles.push([i00, i10, i11]);
            triangles.push([i00, i11, i01]);
        }
    }
    let mut tin = TinSurfaceMesh::from_explicit_triangles(points, triangles);
    tin.grid_cols = n;
    tin.grid_rows = n;
    Ok(tin)
}

/// Parses Open-Meteo `/v1/elevation` `{"elevation":[...]}` JSON into a watertight 3D `TinSurfaceMesh`.
pub fn parse_open_meteo_elevation_to_tin(
    raw_json: &str,
    origin_lat: f64,
    origin_lon: f64,
    radius_m: f64,
    grid_res: usize,
) -> Result<TinSurfaceMesh, String> {
    let val: Value =
        serde_json::from_str(raw_json).map_err(|e| format!("Invalid elevation JSON: {e}"))?;
    let arr = val
        .get("elevation")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "Elevation JSON missing 'elevation' array".to_string())?;
    let n = grid_res.clamp(5, 13);
    let samples = build_elevation_sample_grid(origin_lat, origin_lon, radius_m, n);
    let mut elevations = Vec::with_capacity(samples.len());
    for (idx, item) in arr.iter().take(samples.len()).enumerate() {
        let z = item
            .as_f64()
            .filter(|f| f.is_finite())
            .map(|f| f as f32)
            .unwrap_or_else(|| estimate_baseline_elevation_m(samples[idx].0, samples[idx].1) as f32);
        elevations.push(z);
    }
    while elevations.len() < samples.len() {
        let idx = elevations.len();
        elevations.push(estimate_baseline_elevation_m(samples[idx].0, samples[idx].1) as f32);
    }
    build_tin_from_elevation_grid(&samples, &elevations, n)
}

fn parse_osm_height_m(tags: &MapRef<'_>) -> f32 {
    if let Some(raw_h) = tags.get("height").and_then(|v| v.as_str()) {
        let cleaned = raw_h
            .trim()
            .trim_end_matches('m')
            .trim()
            .replace(',', ".");
        if let Ok(h) = cleaned.parse::<f32>() {
            if h.is_finite() && (2.5..=450.0).contains(&h) {
                return h;
            }
        }
    }
    if let Some(raw_lvl) = tags.get("building:levels").and_then(|v| v.as_str()) {
        if let Ok(lv) = raw_lvl.trim().parse::<f32>() {
            if lv.is_finite() && (1.0..=120.0).contains(&lv) {
                return lv * 3.5;
            }
        }
    }
    10.5
}

type MapRef<'a> = &'a serde_json::Map<String, Value>;

fn classify_zone_kind(tags: &serde_json::Map<String, Value>) -> IfcxZoneKind {
    let b = tags
        .get("building")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let am = tags
        .get("amenity")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if matches!(
        b.as_str(),
        "commercial" | "office" | "retail" | "hotel" | "supermarket" | "mall"
    ) {
        IfcxZoneKind::Commercial
    } else if matches!(b.as_str(), "industrial" | "warehouse" | "factory") {
        IfcxZoneKind::Industrial
    } else if matches!(
        b.as_str(),
        "school" | "university" | "hospital" | "civic" | "public" | "mosque" | "church"
    ) || !am.is_empty()
    {
        IfcxZoneKind::Civic
    } else {
        IfcxZoneKind::Residential
    }
}

fn classify_road_kind(hw: &str) -> (UrbanVectorKind, IfcxRoadKind, f64, u8) {
    match hw {
        "motorway" | "trunk" | "primary" | "primary_link" => (
            UrbanVectorKind::RoadMajor,
            IfcxRoadKind::Arterial,
            12.0,
            4,
        ),
        "secondary" | "secondary_link" | "tertiary" | "tertiary_link" => (
            UrbanVectorKind::RoadMajor,
            IfcxRoadKind::Collector,
            9.0,
            2,
        ),
        "footway" | "pedestrian" | "path" | "cycleway" => (
            UrbanVectorKind::RoadMinor,
            IfcxRoadKind::PedestrianBoulevard,
            4.5,
            1,
        ),
        _ => (
            UrbanVectorKind::RoadMinor,
            IfcxRoadKind::LocalStreet,
            6.5,
            2,
        ),
    }
}

/// Parses OpenStreetMap Overpass JSON (`out geom` or `node`+`way` topology) into pure-Rust vector
/// features, promotable `IfcxSpatialZone` building parcels, and terrain-coupled `IfcxRoadSegment`s.
pub fn parse_overpass_osm_to_geobim(
    raw_json: &str,
    origin_lat: f64,
    origin_lon: f64,
    tin: Option<&TinSurfaceMesh>,
) -> Result<(Vec<UrbanVectorFeature>, Vec<IfcxRoadSegment>, Vec<IfcxSpatialZone>), String> {
    let val: Value =
        serde_json::from_str(raw_json).map_err(|e| format!("Invalid Overpass JSON: {e}"))?;
    let elements = val
        .get("elements")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "Overpass JSON missing 'elements' array".to_string())?;

    let mut node_coords: HashMap<u64, (f64, f64)> = HashMap::new();
    for el in elements {
        if el.get("type").and_then(|v| v.as_str()) == Some("node") {
            if let (Some(id), Some(la), Some(lo)) = (
                el.get("id").and_then(|v| v.as_u64()),
                el.get("lat").and_then(|v| v.as_f64()),
                el.get("lon").and_then(|v| v.as_f64()),
            ) {
                node_coords.insert(id, (la, lo));
            }
        }
    }

    let mut urban_features = Vec::new();
    let mut building_candidates: Vec<(f64, IfcxSpatialZone)> = Vec::new();
    let mut city_roads = Vec::new();
    let mut next_road_id = 1usize;
    let empty_tags = serde_json::Map::new();

    for el in elements {
        if el.get("type").and_then(|v| v.as_str()) != Some("way") {
            continue;
        }
        let way_id = el.get("id").and_then(|v| v.as_u64()).unwrap_or(0);
        let tags = el.get("tags").and_then(|v| v.as_object()).unwrap_or(&empty_tags);

        let mut pts_ll: Vec<(f64, f64)> = Vec::new();
        if let Some(geom) = el.get("geometry").and_then(|v| v.as_array()) {
            for pt in geom {
                if let (Some(la), Some(lo)) = (
                    pt.get("lat").and_then(|v| v.as_f64()),
                    pt.get("lon").and_then(|v| v.as_f64()),
                ) {
                    pts_ll.push((la, lo));
                }
            }
        } else if let Some(nids) = el.get("nodes").and_then(|v| v.as_array()) {
            for nid in nids {
                if let Some(coord) = nid.as_u64().and_then(|id| node_coords.get(&id)) {
                    pts_ll.push(*coord);
                }
            }
        }
        if pts_ll.len() < 2 {
            continue;
        }

        let name = tags
            .get("name")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("")
            .to_string();

        if tags.contains_key("building") && pts_ll.len() >= 3 {
            let height_m = parse_osm_height_m(&tags);
            let b_label = if name.is_empty() {
                format!("OSM Building #{way_id}")
            } else {
                name.clone()
            };
            urban_features.push(UrbanVectorFeature {
                id: way_id,
                kind: UrbanVectorKind::ContextBuilding,
                name: b_label.clone(),
                points_lat_lon: pts_ll.clone(),
                closed: true,
                height_m,
            });

            // Convert footprint into local ENU oriented bounding parcel for City-to-BIM promotion
            let mut enu_pts: Vec<[f64; 2]> = pts_ll
                .iter()
                .map(|&(la, lo)| {
                    let (e, n) = lat_lon_to_enu_meters(origin_lat, origin_lon, la, lo);
                    [e, n]
                })
                .collect();
            if enu_pts.len() >= 2 && enu_pts.first() == enu_pts.last() {
                enu_pts.pop();
            }
            if !enu_pts.is_empty() {
                let mut cx = 0.0_f64;
                let mut cy = 0.0_f64;
                for p in &enu_pts {
                    cx += p[0];
                    cy += p[1];
                }
                cx /= enu_pts.len() as f64;
                cy /= enu_pts.len() as f64;
                // Principal edge orientation from longest footprint edge
                let mut best_ang = 0.0_f64;
                let mut best_len = 0.0_f64;
                for i in 0..enu_pts.len() {
                    let a = enu_pts[i];
                    let b = enu_pts[(i + 1) % enu_pts.len()];
                    let dx = b[0] - a[0];
                    let dy = b[1] - a[1];
                    let l = dx.hypot(dy);
                    if l > best_len {
                        best_len = l;
                        best_ang = dy.atan2(dx);
                    }
                }
                let (sa, ca) = (best_ang.sin(), best_ang.cos());
                let (mut min_u, mut max_u) = (f64::INFINITY, f64::NEG_INFINITY);
                let (mut min_v, mut max_v) = (f64::INFINITY, f64::NEG_INFINITY);
                for p in &enu_pts {
                    let dx = p[0] - cx;
                    let dy = p[1] - cy;
                    let u = dx * ca + dy * sa;
                    let v = -dx * sa + dy * ca;
                    min_u = min_u.min(u);
                    max_u = max_u.max(u);
                    min_v = min_v.min(v);
                    max_v = max_v.max(v);
                }
                let width_m = (max_u - min_u).clamp(6.0, 120.0);
                let depth_m = (max_v - min_v).clamp(6.0, 120.0);
                let area = width_m * depth_m;
                let density = if height_m >= 28.0 {
                    ZoneDensityTier::HighDensity
                } else if height_m >= 12.0 {
                    ZoneDensityTier::MediumDensity
                } else {
                    ZoneDensityTier::LowDensity
                };
                building_candidates.push((
                    area,
                    IfcxSpatialZone {
                        id: 0,
                        name: b_label,
                        kind: classify_zone_kind(tags),
                        center_enu_m: [cx, cy],
                        width_m,
                        depth_m,
                        rotation_deg: best_ang.to_degrees(),
                        synthesize_context_towers: true,
                        tree_density: 0,
                        density,
                    },
                ));
            }
        } else if let Some(hw) = tags.get("highway").and_then(|v| v.as_str()) {
            let (uv_kind, road_kind, width_m, lanes) = classify_road_kind(hw);
            let r_label = if name.is_empty() {
                format!("OSM Road #{way_id}")
            } else {
                name
            };
            urban_features.push(UrbanVectorFeature {
                id: way_id,
                kind: uv_kind,
                name: r_label.clone(),
                points_lat_lon: pts_ll.clone(),
                closed: false,
                height_m: 0.2,
            });
            let ref_z = tin
                .map(|t| t.sample_elevation_and_slope(0.0, 0.0).0 as f64)
                .unwrap_or(0.0);
            for w in pts_ll.windows(2) {
                if city_roads.len() >= 80 {
                    break;
                }
                let p0 = lat_lon_to_enu_meters(origin_lat, origin_lon, w[0].0, w[0].1);
                let p1 = lat_lon_to_enu_meters(origin_lat, origin_lon, w[1].0, w[1].1);
                let len = (p1.0 - p0.0).hypot(p1.1 - p0.1);
                if len < 6.0 {
                    continue;
                }
                let deck_elev = tin
                    .map(|t| {
                        t.sample_elevation_and_slope(
                            (0.5 * (p0.0 + p1.0)) as f32,
                            (0.5 * (p0.1 + p1.1)) as f32,
                        )
                        .0 as f64
                            - ref_z
                            + 0.22
                    })
                    .unwrap_or(0.22);
                city_roads.push(IfcxRoadSegment {
                    id: next_road_id,
                    name: r_label.clone(),
                    kind: road_kind,
                    start_enu_m: [p0.0, p0.1],
                    end_enu_m: [p1.0, p1.1],
                    width_m,
                    lanes,
                    is_bridge: matches!(tags.get("bridge").and_then(|v| v.as_str()), Some("yes")),
                    deck_elev_m: deck_elev,
                    pier_spacing_m: 22.0,
                    control_enu_m: None,
                    auto_bridge_over_water: true,
                    elevation_offset_m: 0.0,
                });
                next_road_id += 1;
            }
        } else if tags.contains_key("waterway")
            || tags.get("natural").and_then(|v| v.as_str()) == Some("water")
        {
            let w_label = if name.is_empty() {
                format!("Waterway #{way_id}")
            } else {
                name
            };
            urban_features.push(UrbanVectorFeature {
                id: way_id,
                kind: UrbanVectorKind::RiverWaterway,
                name: w_label,
                points_lat_lon: pts_ll,
                closed: tags.get("natural").and_then(|v| v.as_str()) == Some("water"),
                height_m: 0.0,
            });
        }
    }

    // Keep top 60 largest buildings so 3D WebGPU stays smooth and promotable
    building_candidates.sort_by(|a, b| b.0.total_cmp(&a.0));
    building_candidates.truncate(60);
    let mut city_zones: Vec<IfcxSpatialZone> = building_candidates
        .into_iter()
        .enumerate()
        .map(|(idx, (_, mut z))| {
            z.id = next_road_id + idx;
            z
        })
        .collect();
    if city_zones.is_empty() && city_roads.is_empty() && urban_features.is_empty() {
        return Err("Overpass returned zero building, road, or waterway features".to_string());
    }
    // Deduplicate sequential road IDs against zone IDs
    let _ = &mut city_zones;
    Ok((urban_features, city_roads, city_zones))
}

/// Deterministic geodetically-seeded TIN + baseline street/parcel bundle when live DEM/OSM is offline.
pub fn synthesize_offline_real_world_bundle(
    origin_lat: f64,
    origin_lon: f64,
    place_label: &str,
    radius_m: f64,
    grid_res: usize,
) -> RealWorldSiteBundle {
    let n = grid_res.clamp(5, 13);
    let samples = build_elevation_sample_grid(origin_lat, origin_lon, radius_m, n);
    let base_z = estimate_baseline_elevation_m(origin_lat, origin_lon) as f32;
    let phase_a = (origin_lat * 13.7 + origin_lon * 7.3).sin() as f32;
    let phase_b = (origin_lon * 11.1 - origin_lat * 5.9).cos() as f32;
    let elevations: Vec<f32> = samples
        .iter()
        .map(|&(_, _, ex, ny)| {
            let rx = ex / (radius_m.max(80.0) as f32);
            let ry = ny / (radius_m.max(80.0) as f32);
            let ridge = (rx * 2.4 + phase_a).sin() * 4.5 + (ry * 2.1 + phase_b).cos() * 3.8;
            let slope = rx * 3.2 * phase_a + ry * 2.6 * phase_b;
            (base_z + ridge + slope).max(0.5)
        })
        .collect();
    let tin = build_tin_from_elevation_grid(&samples, &elevations, n).unwrap_or_else(|_| {
        TinSurfaceMesh::generate_from_dem_preset(
            super::tin_surface::DemTerrainPreset::VolcanicFoothillsRidge,
            400.0,
            400.0,
            36,
            36,
            1.0,
        )
    });

    let span = (radius_m * 0.65).clamp(70.0, 220.0);
    let city_roads = vec![
        IfcxRoadSegment {
            id: 1,
            name: "Main Arterial".to_string(),
            kind: IfcxRoadKind::Arterial,
            start_enu_m: [-span, 0.0],
            end_enu_m: [span, 0.0],
            width_m: 11.0,
            lanes: 4,
            is_bridge: false,
            deck_elev_m: 0.22,
            pier_spacing_m: 22.0,
            control_enu_m: None,
            auto_bridge_over_water: true,
            elevation_offset_m: 0.0,
        },
        IfcxRoadSegment {
            id: 2,
            name: "Cross Collector".to_string(),
            kind: IfcxRoadKind::Collector,
            start_enu_m: [0.0, -span],
            end_enu_m: [0.0, span],
            width_m: 8.5,
            lanes: 2,
            is_bridge: false,
            deck_elev_m: 0.22,
            pier_spacing_m: 22.0,
            control_enu_m: None,
            auto_bridge_over_water: true,
            elevation_offset_m: 0.0,
        },
    ];
    let city_zones = vec![
        IfcxSpatialZone {
            id: 3,
            name: "Existing North-East Block".to_string(),
            kind: IfcxZoneKind::Commercial,
            center_enu_m: [38.0, 34.0],
            width_m: 24.0,
            depth_m: 18.0,
            rotation_deg: 0.0,
            synthesize_context_towers: true,
            tree_density: 0,
            density: ZoneDensityTier::MediumDensity,
        },
        IfcxSpatialZone {
            id: 4,
            name: "Existing South-West Block".to_string(),
            kind: IfcxZoneKind::Residential,
            center_enu_m: [-42.0, -32.0],
            width_m: 20.0,
            depth_m: 14.0,
            rotation_deg: 0.0,
            synthesize_context_towers: true,
            tree_density: 0,
            density: ZoneDensityTier::LowDensity,
        },
    ];
    let mut urban_features = Vec::new();
    for r in &city_roads {
        let p0 = enu_meters_to_lat_lon(origin_lat, origin_lon, r.start_enu_m[0], r.start_enu_m[1]);
        let p1 = enu_meters_to_lat_lon(origin_lat, origin_lon, r.end_enu_m[0], r.end_enu_m[1]);
        urban_features.push(UrbanVectorFeature {
            id: r.id as u64,
            kind: UrbanVectorKind::RoadMajor,
            name: r.name.clone(),
            points_lat_lon: vec![p0, p1],
            closed: false,
            height_m: 0.2,
        });
    }
    for z in &city_zones {
        let poly: Vec<(f64, f64)> = z
            .footprint_enu_m()
            .into_iter()
            .map(|[e, n]| enu_meters_to_lat_lon(origin_lat, origin_lon, e, n))
            .collect();
        urban_features.push(UrbanVectorFeature {
            id: z.id as u64,
            kind: UrbanVectorKind::ContextBuilding,
            name: z.name.clone(),
            points_lat_lon: poly,
            closed: true,
            height_m: if z.density == ZoneDensityTier::MediumDensity { 16.0 } else { 8.0 },
        });
    }

    let min_elev_m = tin.min_elevation;
    let max_elev_m = tin.max_elevation;
    let relief_m = (max_elev_m - min_elev_m).max(0.0);
    RealWorldSiteBundle {
        origin_lat,
        origin_lon,
        place_label: place_label.to_string(),
        radius_m,
        source_label: "Geodetic Offline Synthetic DEM + Urban Grid".to_string(),
        tin,
        urban_features,
        building_count: city_zones.len(),
        road_count: city_roads.len(),
        city_roads,
        city_zones,
        min_elev_m,
        max_elev_m,
        relief_m,
    }
}

/// Combines live Open-Meteo DEM and Overpass OSM payloads when available, gracefully falling back per layer.
pub fn build_real_world_bundle_from_payloads(
    origin_lat: f64,
    origin_lon: f64,
    place_label: &str,
    radius_m: f64,
    grid_res: usize,
    elevation_json: Option<&str>,
    overpass_json: Option<&str>,
) -> RealWorldSiteBundle {
    let mut bundle =
        synthesize_offline_real_world_bundle(origin_lat, origin_lon, place_label, radius_m, grid_res);
    let mut dem_live = false;
    let mut osm_live = false;

    if let Some(raw_elev) = elevation_json.map(str::trim).filter(|s| !s.is_empty()) {
        if let Ok(live_tin) =
            parse_open_meteo_elevation_to_tin(raw_elev, origin_lat, origin_lon, radius_m, grid_res)
        {
            bundle.min_elev_m = live_tin.min_elevation;
            bundle.max_elev_m = live_tin.max_elevation;
            bundle.relief_m = (live_tin.max_elevation - live_tin.min_elevation).max(0.0);
            bundle.tin = live_tin;
            dem_live = true;
        }
    }

    if let Some(raw_osm) = overpass_json.map(str::trim).filter(|s| !s.is_empty()) {
        if let Ok((uv, roads, zones)) =
            parse_overpass_osm_to_geobim(raw_osm, origin_lat, origin_lon, Some(&bundle.tin))
        {
            bundle.building_count = zones.len();
            bundle.road_count = roads.len();
            bundle.urban_features = uv;
            bundle.city_roads = roads;
            bundle.city_zones = zones;
            osm_live = true;
        }
    }

    bundle.source_label = match (dem_live, osm_live) {
        (true, true) => "Live Open-Meteo DEM + Live OSM Overpass".to_string(),
        (true, false) => "Live Open-Meteo DEM + Offline Urban Context".to_string(),
        (false, true) => "Geodetic DEM + Live OSM Overpass".to_string(),
        (false, false) => "Geodetic Offline Synthetic DEM + Urban Grid".to_string(),
    };
    bundle
}

/// Emits a composable `eigengraph::gis::real_world_site` IFCX (IFC 5) node describing the loaded site.
pub fn build_real_world_ifcx_node(bundle: &RealWorldSiteBundle) -> IfcxNode {
    let mut attributes = BTreeMap::new();
    attributes.insert(
        ns::BSI_CLASS.to_string(),
        json!({ "code": "IfcSite", "uri": "https://identifier.buildingsmart.org/uri/buildingsmart/ifc/4.3/class/IfcSite" }),
    );
    attributes.insert(
        NS_EG_REAL_WORLD_SITE.to_string(),
        json!({
            "place_label": bundle.place_label,
            "origin_lat": bundle.origin_lat,
            "origin_lon": bundle.origin_lon,
            "radius_m": bundle.radius_m,
            "source_label": bundle.source_label,
            "building_count": bundle.building_count,
            "road_count": bundle.road_count,
            "min_elev_m": bundle.min_elev_m,
            "max_elev_m": bundle.max_elev_m,
            "relief_m": bundle.relief_m,
        }),
    );
    IfcxNode {
        path: "Site/RealWorldContext".to_string(),
        children: BTreeMap::new(),
        inherits: BTreeMap::new(),
        attributes,
    }
}
