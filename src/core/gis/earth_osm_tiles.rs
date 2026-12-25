//! earth_osm_tiles.rs — Automatic Spatial OSM Tile Streaming & LRU Context Cache (Update 3/10 -> v1.0.5).
//!
//! Automatically fetches real-world OpenStreetMap buildings, roads, bridges, rivers, and waterbodies
//! per Web Mercator `z = 15` tile (`~1.2 km x 1.2 km`) when zoomed in (`zoom >= 14.5`). Includes
//! strict debounce & rate limiting for public Overpass endpoints, cross-tile `way_id` deduplication,
//! ray-cast building picking, and polygon-based suppression so users can clear *only* existing
//! footprints inside their chosen project parcel while keeping neighboring 3D context intact.

use std::collections::{HashMap, HashSet};

use serde_json::Value;

use super::map_widget::{WebMercator, EARTH_RADIUS_METERS};
use super::real_world_stream::{parse_osm_building_semantics_tags, OsmRoofShape};

/// Discrete Web Mercator zoom tier used for streaming real-world OSM Overpass bounding boxes.
pub const OSM_TILE_ZOOM: u8 = 15;

/// Minimum camera zoom level that triggers automatic Overpass tile fetching.
pub const OSM_MIN_STREAM_ZOOM: f32 = 14.5;

/// Minimum camera zoom level that renders already-cached 3D OSM context geometry.
pub const OSM_MIN_DISPLAY_ZOOM: f32 = 13.8;

/// Maximum number of resident `z = 15` OSM context tiles stored in memory.
pub const OSM_TILE_CACHE_CAPACITY: usize = 32;

const MAX_IN_FLIGHT_OSM_TILES: usize = 2;
const OSM_DEBOUNCE_SECS: f64 = 0.45;
const OSM_DISPATCH_INTERVAL_SECS: f64 = 0.60;
const FAILED_OSM_COOLDOWN_FRAMES: u64 = 360;

/// Discrete Web Mercator tile identifier for an OSM Overpass context block.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OsmTileKey {
    pub z: u8,
    pub x: u32,
    pub y: u32,
}

/// Real-world OSM building footprint with parsed height, levels, typology, and roof metadata.
#[derive(Debug, Clone, PartialEq)]
pub struct LiveOsmBuilding {
    pub way_id: u64,
    pub name: String,
    pub typology: String,
    pub levels: usize,
    pub height_m: f32,
    pub min_height_m: f32,
    pub roof_shape: OsmRoofShape,
    pub footprint_lat_lon: Vec<(f64, f64)>,
    pub centroid_lat_lon: (f64, f64),
    pub footprint_area_m2: f64,
}

/// Real-world OSM road/bridge centerline polyline.
#[derive(Debug, Clone, PartialEq)]
pub struct LiveOsmRoad {
    pub way_id: u64,
    pub name: String,
    pub highway_tag: String,
    pub width_m: f32,
    pub is_bridge: bool,
    pub points_lat_lon: Vec<(f64, f64)>,
}

/// Real-world OSM river, canal, stream, or lake/waterbody polygon.
#[derive(Debug, Clone, PartialEq)]
pub struct LiveOsmWaterway {
    pub way_id: u64,
    pub name: String,
    pub width_m: f32,
    pub closed_polygon: bool,
    pub points_lat_lon: Vec<(f64, f64)>,
}

/// Parsed collection of existing OSM features belonging to a single `z = 15` tile.
#[derive(Debug, Clone)]
pub struct OsmTilePayload {
    pub key: OsmTileKey,
    pub buildings: Vec<LiveOsmBuilding>,
    pub roads: Vec<LiveOsmRoad>,
    pub waterways: Vec<LiveOsmWaterway>,
    pub last_used_frame: u64,
}

fn parse_numeric_height_m(val: &Value) -> Option<f32> {
    let raw = val.as_str().map(str::trim).or_else(|| None);
    if let Some(s) = raw {
        let cleaned = s
            .trim_end_matches("meters")
            .trim_end_matches("meter")
            .trim_end_matches('m')
            .trim()
            .replace(',', ".");
        cleaned.parse::<f32>().ok().filter(|v| v.is_finite())
    } else {
        val.as_f64().map(|v| v as f32).filter(|v| v.is_finite())
    }
}

fn classify_live_road_width_m(hw: &str) -> f32 {
    match hw {
        "motorway" | "motorway_link" | "trunk" | "trunk_link" => 14.0,
        "primary" | "primary_link" => 11.0,
        "secondary" | "secondary_link" => 9.0,
        "tertiary" | "tertiary_link" => 7.5,
        "residential" | "unclassified" | "road" => 6.0,
        "service" | "living_street" => 4.2,
        _ => 5.5,
    }
}

fn polygon_area_m2_enu(origin: (f64, f64), ring: &[(f64, f64)]) -> f64 {
    if ring.len() < 3 {
        return 0.0;
    }
    let cos_lat = origin.0.to_radians().cos().abs().max(0.15);
    let to_enu = |(la, lo): (f64, f64)| -> (f64, f64) {
        let e = (lo - origin.1).to_radians() * EARTH_RADIUS_METERS * cos_lat;
        let n = (la - origin.0).to_radians() * EARTH_RADIUS_METERS;
        (e, n)
    };
    let mut area2 = 0.0_f64;
    for i in 0..ring.len() {
        let (x0, y0) = to_enu(ring[i]);
        let (x1, y1) = to_enu(ring[(i + 1) % ring.len()]);
        area2 += x0 * y1 - x1 * y0;
    }
    0.5 * area2.abs()
}

fn point_in_poly_lat_lon(lat: f64, lon: f64, poly: &[(f64, f64)]) -> bool {
    if poly.len() < 3 {
        return false;
    }
    let mut inside = false;
    let mut j = poly.len() - 1;
    for i in 0..poly.len() {
        let (yi, xi) = poly[i];
        let (yj, xj) = poly[j];
        let intersects = ((yi > lat) != (yj > lat))
            && (lon < (xj - xi) * (lat - yi) / ((yj - yi) + 1e-12) + xi);
        if intersects {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// Parses an Overpass JSON bounding-box response (`out geom` or `node`+`way`) into a bounded `OsmTilePayload`.
pub fn parse_overpass_tile_json(key: OsmTileKey, raw_json: &str) -> Result<OsmTilePayload, String> {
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

    let empty_tags = serde_json::Map::new();
    let mut buildings = Vec::new();
    let mut roads = Vec::new();
    let mut waterways = Vec::new();

    for el in elements {
        if el.get("type").and_then(|v| v.as_str()) != Some("way") {
            continue;
        }
        let way_id = el.get("id").and_then(|v| v.as_u64()).unwrap_or(0);
        let tags = el
            .get("tags")
            .and_then(|v| v.as_object())
            .unwrap_or(&empty_tags);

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

        if tags.contains_key("building") && buildings.len() < 900 {
            if pts_ll.len() >= 2 && pts_ll.first() == pts_ll.last() {
                pts_ll.pop();
            }
            if pts_ll.len() < 3 {
                continue;
            }
            let (typology, levels, height_m, roof_shape, _, _) =
                parse_osm_building_semantics_tags(tags);
            let min_h_raw = tags
                .get("min_height")
                .and_then(parse_numeric_height_m)
                .or_else(|| {
                    tags.get("building:min_level")
                        .and_then(parse_numeric_height_m)
                        .map(|lv| lv * 3.2)
                })
                .unwrap_or(0.0);
            let min_height_m = min_h_raw.clamp(0.0, (height_m - 2.0).max(0.0));

            let mut sum_lat = 0.0_f64;
            let mut sum_lon = 0.0_f64;
            for &(la, lo) in &pts_ll {
                sum_lat += la;
                sum_lon += lo;
            }
            let centroid = (sum_lat / pts_ll.len() as f64, sum_lon / pts_ll.len() as f64);
            let area_m2 = polygon_area_m2_enu(centroid, &pts_ll);
            if area_m2 < 4.0 {
                continue;
            }

            buildings.push(LiveOsmBuilding {
                way_id,
                name: if name.is_empty() {
                    format!("OSM Building #{way_id}")
                } else {
                    name
                },
                typology,
                levels,
                height_m,
                min_height_m,
                roof_shape,
                footprint_lat_lon: pts_ll,
                centroid_lat_lon: centroid,
                footprint_area_m2: area_m2,
            });
        } else if let Some(hw) = tags.get("highway").and_then(|v| v.as_str()) {
            if roads.len() >= 450 {
                continue;
            }
            let is_bridge = tags
                .get("bridge")
                .and_then(|v| v.as_str())
                .is_some_and(|v| v != "no");
            roads.push(LiveOsmRoad {
                way_id,
                name,
                highway_tag: hw.to_string(),
                width_m: classify_live_road_width_m(hw),
                is_bridge,
                points_lat_lon: pts_ll,
            });
        } else if (tags.contains_key("waterway")
            || tags.get("natural").and_then(|v| v.as_str()) == Some("water"))
            && waterways.len() < 180
        {
            let natural_water = tags.get("natural").and_then(|v| v.as_str()) == Some("water");
            let closed_polygon =
                natural_water || (pts_ll.len() >= 4 && pts_ll.first() == pts_ll.last());
            if closed_polygon && pts_ll.len() >= 2 && pts_ll.first() == pts_ll.last() {
                pts_ll.pop();
            }
            let width_m = match tags.get("waterway").and_then(|v| v.as_str()) {
                Some("river") => 18.0,
                Some("canal") => 10.0,
                Some("stream") => 4.5,
                _ => 12.0,
            };
            waterways.push(LiveOsmWaterway {
                way_id,
                name,
                width_m,
                closed_polygon,
                points_lat_lon: pts_ll,
            });
        }
    }

    Ok(OsmTilePayload {
        key,
        buildings,
        roads,
        waterways,
        last_used_frame: 0,
    })
}

/// Bounded LRU cache of live viewport-streamed 3D OSM buildings, roads, and waterways.
#[derive(Clone)]
pub struct EarthOsmContextCache {
    pub enabled: bool,
    pub show_buildings: bool,
    pub show_roads: bool,
    pub show_waterways: bool,
    pub suppressed_way_ids: HashSet<u64>,
    pub selected_way_id: Option<u64>,
    tiles: HashMap<OsmTileKey, OsmTilePayload>,
    in_flight: HashSet<OsmTileKey>,
    failed_cooldown: HashMap<OsmTileKey, u64>,
    capacity: usize,
    frame_tick: u64,
    revision: u64,
    last_camera_move_secs: f64,
    last_dispatch_secs: f64,
}

impl Default for EarthOsmContextCache {
    fn default() -> Self {
        Self::new(OSM_TILE_CACHE_CAPACITY)
    }
}

impl std::fmt::Debug for EarthOsmContextCache {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EarthOsmContextCache")
            .field("enabled", &self.enabled)
            .field("loaded_tiles", &self.tiles.len())
            .field("in_flight", &self.in_flight.len())
            .field("buildings", &self.total_buildings_cached())
            .field("roads", &self.total_roads_cached())
            .field("revision", &self.revision)
            .finish()
    }
}

impl EarthOsmContextCache {
    pub fn new(capacity: usize) -> Self {
        Self {
            enabled: true,
            show_buildings: true,
            show_roads: true,
            show_waterways: true,
            suppressed_way_ids: HashSet::new(),
            selected_way_id: None,
            tiles: HashMap::with_capacity(capacity.clamp(4, 96)),
            in_flight: HashSet::new(),
            failed_cooldown: HashMap::new(),
            capacity: capacity.clamp(4, 96),
            frame_tick: 0,
            revision: 0,
            last_camera_move_secs: 0.0,
            last_dispatch_secs: 0.0,
        }
    }

    pub fn begin_frame(&mut self) {
        self.frame_tick = self.frame_tick.saturating_add(1);
        let tick = self.frame_tick;
        self.failed_cooldown
            .retain(|_, &mut fail_tick| tick.saturating_sub(fail_tick) < FAILED_OSM_COOLDOWN_FRAMES);
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn loaded_tile_count(&self) -> usize {
        self.tiles.len()
    }

    pub fn in_flight_count(&self) -> usize {
        self.in_flight.len()
    }

    pub fn is_cached(&self, key: &OsmTileKey) -> bool {
        self.tiles.contains_key(key)
    }

    pub fn total_buildings_cached(&self) -> usize {
        self.tiles.values().map(|t| t.buildings.len()).sum()
    }

    pub fn total_roads_cached(&self) -> usize {
        self.tiles.values().map(|t| t.roads.len()).sum()
    }

    pub fn clear_cache(&mut self) {
        self.tiles.clear();
        self.in_flight.clear();
        self.failed_cooldown.clear();
        self.selected_way_id = None;
        self.revision = self.revision.wrapping_add(1);
    }

    /// Computes up to 4 nearest `z = 15` OSM context tiles covering the viewport center & edges.
    pub fn compute_needed_osm_tiles(
        center_lat: f64,
        center_lon: f64,
        zoom_level: f32,
    ) -> Vec<OsmTileKey> {
        if zoom_level < OSM_MIN_STREAM_ZOOM {
            return Vec::new();
        }
        let n = 1_u32 << OSM_TILE_ZOOM;
        let n_i64 = n as i64;
        let (cx, cy) =
            WebMercator::lat_lon_to_tile_coords(center_lat, center_lon, OSM_TILE_ZOOM as f32);
        let cx_i = cx.floor() as i64;
        let cy_i = cy.floor() as i64;
        let fx = cx - cx.floor();
        let fy = cy - cy.floor();

        let dx_opt = if fx < 0.30 {
            Some(-1_i64)
        } else if fx > 0.70 {
            Some(1_i64)
        } else {
            None
        };
        let dy_opt = if fy < 0.30 {
            Some(-1_i64)
        } else if fy > 0.70 {
            Some(1_i64)
        } else {
            None
        };

        let mut offsets = vec![(0_i64, 0_i64)];
        if let Some(dx) = dx_opt {
            offsets.push((dx, 0));
        }
        if let Some(dy) = dy_opt {
            offsets.push((0, dy));
        }
        if let (Some(dx), Some(dy)) = (dx_opt, dy_opt) {
            offsets.push((dx, dy));
        }

        let mut seen = HashSet::new();
        let mut ranked = Vec::new();
        for (dx, dy) in offsets {
            let ty_i = cy_i + dy;
            if ty_i < 0 || ty_i >= n_i64 {
                continue;
            }
            let tx = (cx_i + dx).rem_euclid(n_i64) as u32;
            let ty = ty_i as u32;
            let key = OsmTileKey {
                z: OSM_TILE_ZOOM,
                x: tx,
                y: ty,
            };
            if seen.insert(key) {
                let ddx = (cx_i + dx) as f64 + 0.5 - cx;
                let ddy = ty_i as f64 + 0.5 - cy;
                ranked.push((ddx * ddx + ddy * ddy, key));
            }
        }
        ranked.sort_by(|a, b| a.0.total_cmp(&b.0));
        ranked.truncate(4);
        ranked.into_iter().map(|(_, k)| k).collect()
    }

    /// Selects missing OSM tiles only after camera motion settles, respecting strict Overpass rate limits.
    pub fn request_missing_osm_tiles(
        &mut self,
        needed: &[OsmTileKey],
        now_secs: f64,
        camera_moving: bool,
    ) -> Vec<OsmTileKey> {
        if !self.enabled || needed.is_empty() {
            return Vec::new();
        }
        if camera_moving {
            self.last_camera_move_secs = now_secs;
            return Vec::new();
        }
        if self.last_camera_move_secs > 0.0
            && (now_secs - self.last_camera_move_secs) < OSM_DEBOUNCE_SECS
        {
            return Vec::new();
        }
        if self.last_dispatch_secs > 0.0
            && (now_secs - self.last_dispatch_secs) < OSM_DISPATCH_INTERVAL_SECS
        {
            return Vec::new();
        }
        if self.in_flight.len() >= MAX_IN_FLIGHT_OSM_TILES {
            return Vec::new();
        }

        let remaining = MAX_IN_FLIGHT_OSM_TILES - self.in_flight.len();
        let mut out = Vec::new();
        for &key in needed {
            if out.len() >= remaining {
                break;
            }
            if self.tiles.contains_key(&key) || self.in_flight.contains(&key) {
                continue;
            }
            if let Some(&fail_tick) = self.failed_cooldown.get(&key) {
                if self.frame_tick.saturating_sub(fail_tick) < FAILED_OSM_COOLDOWN_FRAMES {
                    continue;
                }
            }
            self.in_flight.insert(key);
            out.push(key);
        }
        if !out.is_empty() {
            self.last_dispatch_secs = now_secs;
        }
        out
    }

    /// Inserts a parsed OSM tile payload with LRU eviction when capacity is reached.
    pub fn ingest_osm_tile(&mut self, key: OsmTileKey, mut payload: OsmTilePayload) {
        self.in_flight.remove(&key);
        self.failed_cooldown.remove(&key);
        payload.key = key;
        payload.last_used_frame = self.frame_tick;

        if !self.tiles.contains_key(&key) && self.tiles.len() >= self.capacity {
            if let Some(evict_key) = self
                .tiles
                .iter()
                .min_by_key(|(_, p)| p.last_used_frame)
                .map(|(k, _)| *k)
            {
                self.tiles.remove(&evict_key);
            }
        }
        self.tiles.insert(key, payload);
        self.revision = self.revision.wrapping_add(1);
    }

    pub fn record_failed_osm_tile(&mut self, key: OsmTileKey) {
        self.in_flight.remove(&key);
        self.failed_cooldown.insert(key, self.frame_tick);
    }

    /// Collects deduplicated visible OSM buildings (sorted nearest-first), roads, and waterways within `max_radius_m`.
    pub fn collect_visible_features(
        &self,
        origin_lat_lon: (f64, f64),
        max_radius_m: f64,
    ) -> (
        Vec<&LiveOsmBuilding>,
        Vec<&LiveOsmRoad>,
        Vec<&LiveOsmWaterway>,
    ) {
        let cos_lat = origin_lat_lon.0.to_radians().cos().abs().max(0.15);
        let r_sq = max_radius_m * max_radius_m;
        let dist_sq_m = |la: f64, lo: f64| -> f64 {
            let e = (lo - origin_lat_lon.1).to_radians() * EARTH_RADIUS_METERS * cos_lat;
            let n = (la - origin_lat_lon.0).to_radians() * EARTH_RADIUS_METERS;
            e * e + n * n
        };

        let mut seen_b = HashSet::new();
        let mut seen_r = HashSet::new();
        let mut seen_w = HashSet::new();
        let mut bldgs: Vec<(f64, &LiveOsmBuilding)> = Vec::new();
        let mut roads: Vec<&LiveOsmRoad> = Vec::new();
        let mut waters: Vec<&LiveOsmWaterway> = Vec::new();

        for tile in self.tiles.values() {
            for b in &tile.buildings {
                if self.suppressed_way_ids.contains(&b.way_id) || !seen_b.insert(b.way_id) {
                    continue;
                }
                let d2 = dist_sq_m(b.centroid_lat_lon.0, b.centroid_lat_lon.1);
                if d2 <= r_sq {
                    bldgs.push((d2, b));
                }
            }
            for r in &tile.roads {
                if !seen_r.insert(r.way_id) {
                    continue;
                }
                if r.points_lat_lon
                    .iter()
                    .any(|&(la, lo)| dist_sq_m(la, lo) <= r_sq)
                {
                    roads.push(r);
                }
            }
            for w in &tile.waterways {
                if !seen_w.insert(w.way_id) {
                    continue;
                }
                if w.points_lat_lon
                    .iter()
                    .any(|&(la, lo)| dist_sq_m(la, lo) <= r_sq)
                {
                    waters.push(w);
                }
            }
        }
        bldgs.sort_by(|a, b| a.0.total_cmp(&b.0));
        (bldgs.into_iter().map(|(_, b)| b).collect(), roads, waters)
    }

    /// Finds the cached non-suppressed OSM building whose footprint contains `(lat, lon)`.
    pub fn pick_building_at_lat_lon(&self, lat: f64, lon: f64) -> Option<LiveOsmBuilding> {
        for tile in self.tiles.values() {
            for b in &tile.buildings {
                if self.suppressed_way_ids.contains(&b.way_id) {
                    continue;
                }
                if point_in_poly_lat_lon(lat, lon, &b.footprint_lat_lon) {
                    return Some(b.clone());
                }
            }
        }
        None
    }

    /// Returns the cached non-suppressed OSM building matching `way_id`.
    pub fn building_by_way_id(&self, way_id: u64) -> Option<LiveOsmBuilding> {
        if self.suppressed_way_ids.contains(&way_id) {
            return None;
        }
        for tile in self.tiles.values() {
            if let Some(b) = tile.buildings.iter().find(|b| b.way_id == way_id) {
                return Some(b.clone());
            }
        }
        None
    }

    /// Selects the cached non-suppressed OSM building containing `(lat, lon)`, bumping `revision` on change.
    pub fn select_building_at_lat_lon(&mut self, lat: f64, lon: f64) -> Option<LiveOsmBuilding> {
        let hit = self.pick_building_at_lat_lon(lat, lon);
        let new_id = hit.as_ref().map(|b| b.way_id);
        if self.selected_way_id != new_id {
            self.selected_way_id = new_id;
            self.revision = self.revision.wrapping_add(1);
        }
        hit
    }

    /// Clears the active OSM building highlight selection.
    pub fn clear_selection(&mut self) {
        if self.selected_way_id.take().is_some() {
            self.revision = self.revision.wrapping_add(1);
        }
    }

    /// Restores every suppressed OSM building `way_id`, returning how many were restored.
    pub fn restore_all_suppressed(&mut self) -> usize {
        let count = self.suppressed_way_ids.len();
        if count > 0 {
            self.suppressed_way_ids.clear();
            self.revision = self.revision.wrapping_add(1);
        }
        count
    }

    /// Suppresses all cached OSM buildings whose centroids lie inside `polygon_lat_lon`
    /// (used when clearing a selected project parcel while keeping neighboring 3D context).
    pub fn suppress_buildings_inside_polygon(&mut self, polygon_lat_lon: &[(f64, f64)]) -> usize {
        self.suppress_buildings_inside_polygon_returning_ids(polygon_lat_lon)
            .len()
    }

    /// Suppresses all cached OSM buildings whose centroids lie inside `polygon_lat_lon`
    /// and returns the newly suppressed OSM `way_id`s so clearing a parcel can restore them later.
    pub fn suppress_buildings_inside_polygon_returning_ids(
        &mut self,
        polygon_lat_lon: &[(f64, f64)],
    ) -> Vec<u64> {
        if polygon_lat_lon.len() < 3 {
            return Vec::new();
        }
        let mut added_ids = Vec::new();
        for tile in self.tiles.values() {
            for b in &tile.buildings {
                if point_in_poly_lat_lon(
                    b.centroid_lat_lon.0,
                    b.centroid_lat_lon.1,
                    polygon_lat_lon,
                ) && self.suppressed_way_ids.insert(b.way_id)
                {
                    added_ids.push(b.way_id);
                }
            }
        }
        added_ids.sort_unstable();
        if !added_ids.is_empty() {
            self.revision = self.revision.wrapping_add(1);
        }
        added_ids
    }

    /// Suppresses explicit OSM building `way_id`s (e.g. a picked redevelopment target or restored archive).
    pub fn suppress_way_ids(&mut self, ids: &[u64]) -> usize {
        let mut added = 0usize;
        for &id in ids {
            if self.suppressed_way_ids.insert(id) {
                added += 1;
            }
        }
        if added > 0 {
            self.revision = self.revision.wrapping_add(1);
        }
        added
    }

    /// Restores previously suppressed OSM building `way_id`s (e.g., when a parcel is cleared or replaced).
    pub fn restore_suppressed_way_ids(&mut self, ids: &[u64]) -> usize {
        let mut restored = 0usize;
        for &id in ids {
            if self.suppressed_way_ids.remove(&id) {
                restored += 1;
            }
        }
        if restored > 0 {
            self.revision = self.revision.wrapping_add(1);
        }
        restored
    }
}
