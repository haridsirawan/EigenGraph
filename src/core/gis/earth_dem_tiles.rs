//! earth_dem_tiles.rs — Pure-Rust Global 3D DEM (AWS Terrarium) Tile Cache & Sampling Engine (Update 2/10 -> v1.0.5).
//!
//! Streams global Terrarium RGB elevation tiles (`(R * 256 + G + B / 256) - 32768 m`) as compact
//! boundary-aligned `33x33` floating-point grids (`~4.3 KB` each) decoded natively in the browser
//! via `EigenGraphTileBridge` (`index.html`). Powers automatic 3D mountain/valley/coastline relief
//! under Satellite/Hybrid/Map/Topo imagery, seamless skirted tile stitching, live cursor elevation
//! & slope telemetry, and 1-click extraction of local `TinSurfaceMesh` engineering sites.

use std::collections::{HashMap, HashSet};

use super::earth_globe::estimate_baseline_elevation_m;
use super::earth_tiles::EarthTileKey;
use super::map_widget::{WebMercator, EARTH_RADIUS_METERS};
use super::real_world_stream::{build_elevation_sample_grid, build_tin_from_elevation_grid};
use super::tin_surface::TinSurfaceMesh;

/// Boundary-aligned grid resolution per DEM tile (`33x33 = 1,089` elevation samples).
pub const DEM_GRID_RES: usize = 33;

/// Minimum Web Mercator zoom tier fetched for global 3D DEM elevation tiles.
pub const DEM_MIN_ZOOM: u8 = 6;

/// Maximum Web Mercator zoom tier fetched for AWS Terrarium DEM tiles (`~9 m` ground posting at equator).
pub const DEM_MAX_ZOOM: u8 = 14;

/// Maximum number of resident `33x33` DEM elevation grids cached in memory (`~550 KB` total).
pub const DEM_CACHE_CAPACITY: usize = 128;

/// Maximum concurrent HTTP DEM tile fetches kept in flight.
const MAX_IN_FLIGHT_DEM_TILES: usize = 8;

/// Frames to wait before retrying a failed DEM tile key.
const FAILED_DEM_COOLDOWN_FRAMES: u64 = 240;

/// Decodes AWS Terrarium PNG RGB pixel values into orthometric elevation in meters.
#[inline]
pub fn decode_terrarium_rgb(r: u8, g: u8, b: u8) -> f32 {
    let raw = (r as f32 * 256.0 + g as f32 + b as f32 / 256.0) - 32768.0;
    raw.clamp(-11_000.0, 9_000.0)
}

/// Discrete Web Mercator tile key for a Terrarium DEM elevation grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DemTileKey {
    pub z: u8,
    pub x: u32,
    pub y: u32,
}

/// Live elevation and slope telemetry sampled directly beneath the user's cursor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DemCursorTelemetry {
    pub elev_m: f32,
    pub slope_deg: f32,
    pub source_z: u8,
}

/// Cached boundary-aligned floating-point elevation grid for a single DEM tile.
#[derive(Debug, Clone)]
pub struct DemTileGrid {
    pub key: DemTileKey,
    pub grid_res: usize,
    pub elevations_m: Vec<f32>,
    pub min_elev_m: f32,
    pub max_elev_m: f32,
    pub last_used_frame: u64,
}

impl DemTileGrid {
    /// Bilinearly samples orthometric elevation (meters) at normalized tile coordinates `(u, v) in [0, 1]`.
    pub fn sample_bilinear_uv(&self, u: f64, v: f64) -> f32 {
        let n = self.grid_res;
        if n < 2 || self.elevations_m.len() < n * n {
            return 0.0;
        }
        let max_idx = (n - 1) as f64;
        let fx = (u.clamp(0.0, 1.0) * max_idx).clamp(0.0, max_idx);
        let fy = (v.clamp(0.0, 1.0) * max_idx).clamp(0.0, max_idx);
        let x0 = fx.floor() as usize;
        let y0 = fy.floor() as usize;
        let x1 = (x0 + 1).min(n - 1);
        let y1 = (y0 + 1).min(n - 1);
        let tx = (fx - x0 as f64) as f32;
        let ty = (fy - y0 as f64) as f32;

        let z00 = self.elevations_m[y0 * n + x0];
        let z10 = self.elevations_m[y0 * n + x1];
        let z01 = self.elevations_m[y1 * n + x0];
        let z11 = self.elevations_m[y1 * n + x1];
        let z_top = z00 + (z10 - z00) * tx;
        let z_bot = z01 + (z11 - z01) * tx;
        z_top + (z_bot - z_top) * ty
    }
}

/// Bounded LRU cache of live global 3D DEM elevation grids (AWS Terrarium).
#[derive(Clone)]
pub struct EarthDemTileCache {
    pub enabled: bool,
    pub vertical_exaggeration: f32,
    tiles: HashMap<DemTileKey, DemTileGrid>,
    in_flight: HashSet<DemTileKey>,
    failed_cooldown: HashMap<DemTileKey, u64>,
    capacity: usize,
    frame_tick: u64,
    revision: u64,
}

impl Default for EarthDemTileCache {
    fn default() -> Self {
        Self::new(DEM_CACHE_CAPACITY)
    }
}

impl std::fmt::Debug for EarthDemTileCache {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EarthDemTileCache")
            .field("enabled", &self.enabled)
            .field("vertical_exaggeration", &self.vertical_exaggeration)
            .field("loaded_tiles", &self.tiles.len())
            .field("in_flight", &self.in_flight.len())
            .field("revision", &self.revision)
            .finish()
    }
}

impl EarthDemTileCache {
    pub fn new(capacity: usize) -> Self {
        Self {
            enabled: true,
            vertical_exaggeration: 1.0,
            tiles: HashMap::with_capacity(capacity.clamp(8, 512)),
            in_flight: HashSet::new(),
            failed_cooldown: HashMap::new(),
            capacity: capacity.clamp(8, 512),
            frame_tick: 0,
            revision: 0,
        }
    }

    pub fn begin_frame(&mut self) {
        self.frame_tick = self.frame_tick.saturating_add(1);
        let tick = self.frame_tick;
        self.failed_cooldown
            .retain(|_, &mut fail_tick| tick.saturating_sub(fail_tick) < FAILED_DEM_COOLDOWN_FRAMES);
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

    pub fn is_cached(&self, key: &DemTileKey) -> bool {
        self.tiles.contains_key(key)
    }

    /// Clears all in-memory cached DEM grids, pending requests, and cooldown entries.
    pub fn clear_cache(&mut self) {
        self.tiles.clear();
        self.in_flight.clear();
        self.failed_cooldown.clear();
        self.revision = self.revision.wrapping_add(1);
    }

    /// Updates terrain vertical exaggeration (`0.0..=4.0`) and invalidates dependent meshes.
    pub fn set_vertical_exaggeration(&mut self, exag: f32) {
        let clamped = exag.clamp(0.0, 4.0);
        if (self.vertical_exaggeration - clamped).abs() > 1e-4 {
            self.vertical_exaggeration = clamped;
            self.revision = self.revision.wrapping_add(1);
        }
    }

    /// Cycles terrain relief scale cleanly through `1.0x -> 1.5x -> 2.0x -> 3.0x -> 1.0x`.
    pub fn cycle_exaggeration(&mut self) -> f32 {
        let next = if self.vertical_exaggeration < 1.25 {
            1.5
        } else if self.vertical_exaggeration < 1.75 {
            2.0
        } else if self.vertical_exaggeration < 2.5 {
            3.0
        } else {
            1.0
        };
        self.set_vertical_exaggeration(next);
        next
    }

    /// Computes center-first DEM tiles aligned to `visible_imagery` (or a `3x3` window around center).
    pub fn compute_needed_dem_tiles(
        center_lat: f64,
        center_lon: f64,
        zoom_level: f32,
        visible_imagery: &[EarthTileKey],
    ) -> Vec<DemTileKey> {
        if zoom_level < 7.5 {
            return Vec::new();
        }
        let dem_z = ((zoom_level.round() as i32) - 1)
            .clamp(DEM_MIN_ZOOM as i32, DEM_MAX_ZOOM as i32) as u8;
        let n = 1_u32 << dem_z;
        let n_i64 = n as i64;
        let mut seen: HashSet<DemTileKey> = HashSet::new();
        let mut out: Vec<DemTileKey> = Vec::new();

        if !visible_imagery.is_empty() && visible_imagery[0].z >= dem_z {
            for img in visible_imagery {
                let shift = img.z - dem_z;
                let k = DemTileKey {
                    z: dem_z,
                    x: (img.x >> shift) % n,
                    y: (img.y >> shift).min(n - 1),
                };
                if seen.insert(k) {
                    out.push(k);
                    if out.len() >= 16 {
                        break;
                    }
                }
            }
            return out;
        }

        let (cx, cy) = WebMercator::lat_lon_to_tile_coords(center_lat, center_lon, dem_z as f32);
        let cx_i = cx.floor() as i64;
        let cy_i = cy.floor() as i64;
        let mut ranked: Vec<(f64, DemTileKey)> = Vec::new();
        for dy in -1_i64..=1 {
            let ty_i = cy_i + dy;
            if ty_i < 0 || ty_i >= n_i64 {
                continue;
            }
            for dx in -1_i64..=1 {
                let tx = (cx_i + dx).rem_euclid(n_i64) as u32;
                let ty = ty_i as u32;
                let k = DemTileKey {
                    z: dem_z,
                    x: tx,
                    y: ty,
                };
                if seen.insert(k) {
                    let ddx = (cx_i + dx) as f64 + 0.5 - cx;
                    let ddy = ty_i as f64 + 0.5 - cy;
                    ranked.push((ddx * ddx + ddy * ddy, k));
                }
            }
        }
        ranked.sort_by(|a, b| a.0.total_cmp(&b.0));
        ranked.into_iter().map(|(_, k)| k).collect()
    }

    fn can_queue(&self, key: &DemTileKey) -> bool {
        if key.z < DEM_MIN_ZOOM || key.z > DEM_MAX_ZOOM {
            return false;
        }
        if self.tiles.contains_key(key) || self.in_flight.contains(key) {
            return false;
        }
        if let Some(&fail_tick) = self.failed_cooldown.get(key) {
            if self.frame_tick.saturating_sub(fail_tick) < FAILED_DEM_COOLDOWN_FRAMES {
                return false;
            }
        }
        true
    }

    /// Selects up to `MAX_IN_FLIGHT_DEM_TILES` missing tiles, seeding a coarse parent anchor when zoomed deep.
    pub fn request_missing_dem_tiles(&mut self, needed: &[DemTileKey]) -> Vec<DemTileKey> {
        if !self.enabled || needed.is_empty() || self.in_flight.len() >= MAX_IN_FLIGHT_DEM_TILES {
            return Vec::new();
        }
        let mut to_fetch = Vec::new();
        let remaining = MAX_IN_FLIGHT_DEM_TILES - self.in_flight.len();

        if let Some(&center) = needed.first() {
            if center.z >= DEM_MIN_ZOOM + 2 {
                let mut has_ancestor = self.tiles.contains_key(&center);
                if !has_ancestor {
                    for shift in 1..=center.z.saturating_sub(DEM_MIN_ZOOM) {
                        let pkey = DemTileKey {
                            z: center.z - shift,
                            x: center.x >> shift,
                            y: center.y >> shift,
                        };
                        if self.tiles.contains_key(&pkey) {
                            has_ancestor = true;
                            break;
                        }
                    }
                }
                if !has_ancestor {
                    let pz = (center.z.saturating_sub(2)).max(DEM_MIN_ZOOM);
                    let shift = center.z - pz;
                    let pkey = DemTileKey {
                        z: pz,
                        x: center.x >> shift,
                        y: center.y >> shift,
                    };
                    if to_fetch.len() < remaining && self.can_queue(&pkey) {
                        self.in_flight.insert(pkey);
                        to_fetch.push(pkey);
                    }
                }
            }
        }

        for &key in needed {
            if to_fetch.len() >= remaining {
                break;
            }
            if self.can_queue(&key) {
                self.in_flight.insert(key);
                to_fetch.push(key);
            }
        }
        to_fetch
    }

    /// Inserts a decoded `grid_res x grid_res` DEM elevation tile with LRU eviction.
    pub fn ingest_dem_tile(
        &mut self,
        key: DemTileKey,
        grid_res: usize,
        mut elevations_m: Vec<f32>,
    ) -> bool {
        if grid_res < 5 || elevations_m.len() != grid_res * grid_res {
            self.in_flight.remove(&key);
            return false;
        }
        self.in_flight.remove(&key);
        self.failed_cooldown.remove(&key);

        let mut min_e = f32::INFINITY;
        let mut max_e = f32::NEG_INFINITY;
        for z in &mut elevations_m {
            if !z.is_finite() {
                *z = 0.0;
            }
            *z = z.clamp(-11_000.0, 9_000.0);
            if *z < min_e {
                min_e = *z;
            }
            if *z > max_e {
                max_e = *z;
            }
        }

        if !self.tiles.contains_key(&key) && self.tiles.len() >= self.capacity {
            if let Some(evict_key) = self
                .tiles
                .iter()
                .min_by_key(|(_, g)| g.last_used_frame)
                .map(|(k, _)| *k)
            {
                self.tiles.remove(&evict_key);
            }
        }

        self.tiles.insert(
            key,
            DemTileGrid {
                key,
                grid_res,
                elevations_m,
                min_elev_m: if min_e.is_finite() { min_e } else { 0.0 },
                max_elev_m: if max_e.is_finite() { max_e } else { 0.0 },
                last_used_frame: self.frame_tick,
            },
        );
        self.revision = self.revision.wrapping_add(1);
        true
    }

    pub fn record_failed_dem_tile(&mut self, key: DemTileKey) {
        self.in_flight.remove(&key);
        self.failed_cooldown.insert(key, self.frame_tick);
    }

    /// Samples the highest-available cached DEM tile elevation at `(lat, lon)` along with its zoom tier.
    pub fn sample_elevation_with_zoom(&self, lat: f64, lon: f64, preferred_z: u8) -> Option<(f32, u8)> {
        if self.tiles.is_empty() {
            return None;
        }
        let start_z = preferred_z.clamp(DEM_MIN_ZOOM, DEM_MAX_ZOOM);
        for z in (DEM_MIN_ZOOM..=start_z).rev() {
            let n = 1_u32 << z;
            let (tx, ty) = WebMercator::lat_lon_to_tile_coords(lat, lon, z as f32);
            let ix = (tx.floor() as i64).rem_euclid(n as i64) as u32;
            let iy = (ty.floor() as i64).clamp(0, (n - 1) as i64) as u32;
            let key = DemTileKey { z, x: ix, y: iy };
            if let Some(grid) = self.tiles.get(&key) {
                let u = tx - tx.floor();
                let v = ty - ty.floor();
                return Some((grid.sample_bilinear_uv(u, v), z));
            }
        }
        None
    }

    /// Convenience helper returning only the interpolated orthometric elevation in meters.
    pub fn sample_elevation_m(&self, lat: f64, lon: f64, preferred_z: u8) -> Option<f32> {
        self.sample_elevation_with_zoom(lat, lon, preferred_z)
            .map(|(z, _)| z)
    }

    /// Samples elevation, smooth ENU unit normal, slope angle (deg), and resolved DEM zoom tier.
    pub fn sample_elevation_and_normal_enu(
        &self,
        lat: f64,
        lon: f64,
        preferred_z: u8,
        exaggeration: f32,
    ) -> Option<(f32, [f32; 3], f32, u8)> {
        let (elev_c, source_z) = self.sample_elevation_with_zoom(lat, lon, preferred_z)?;
        let step_m = (WebMercator::ground_resolution_m_px(lat, source_z as f32) * 8.0)
            .clamp(12.0, 220.0);
        let dlat = (step_m / EARTH_RADIUS_METERS).to_degrees();
        let cos_lat = lat.to_radians().cos().abs().max(0.15);
        let dlon = (step_m / (EARTH_RADIUS_METERS * cos_lat)).to_degrees();

        let z_e = self
            .sample_elevation_m(lat, lon + dlon, source_z)
            .unwrap_or(elev_c);
        let z_w = self
            .sample_elevation_m(lat, lon - dlon, source_z)
            .unwrap_or(elev_c);
        let z_n = self
            .sample_elevation_m((lat + dlat).clamp(-85.0, 85.0), lon, source_z)
            .unwrap_or(elev_c);
        let z_s = self
            .sample_elevation_m((lat - dlat).clamp(-85.0, 85.0), lon, source_z)
            .unwrap_or(elev_c);

        let exag = exaggeration.clamp(0.0, 4.0);
        let dz_de = ((z_e - z_w) * exag) as f64 / (2.0 * step_m);
        let dz_dn = ((z_n - z_s) * exag) as f64 / (2.0 * step_m);
        let nx = -dz_de as f32;
        let ny = -dz_dn as f32;
        let nz = 1.0_f32;
        let inv = 1.0 / (nx * nx + ny * ny + nz * nz).sqrt().max(1e-6);
        let normal = [nx * inv, ny * inv, nz * inv];
        let slope_deg = dz_de.hypot(dz_dn).atan().to_degrees() as f32;
        Some((elev_c, normal, slope_deg, source_z))
    }

    /// Samples live elevation & unexaggerated physical slope under the cursor for the Dynamic Island pill.
    pub fn sample_cursor_telemetry(
        &self,
        lat: f64,
        lon: f64,
        zoom_level: f32,
    ) -> Option<DemCursorTelemetry> {
        let pref_z = ((zoom_level.round() as i32) - 1)
            .clamp(DEM_MIN_ZOOM as i32, DEM_MAX_ZOOM as i32) as u8;
        let (elev_m, _, slope_deg, source_z) =
            self.sample_elevation_and_normal_enu(lat, lon, pref_z, 1.0)?;
        Some(DemCursorTelemetry {
            elev_m,
            slope_deg,
            source_z,
        })
    }

    /// Extracts a watertight local `TinSurfaceMesh` directly from cached live DEM tiles around `(origin_lat, origin_lon)`.
    pub fn extract_local_site_tin(
        &self,
        origin_lat: f64,
        origin_lon: f64,
        radius_m: f64,
        grid_res: usize,
    ) -> Option<TinSurfaceMesh> {
        let n = grid_res.clamp(5, 13);
        let samples = build_elevation_sample_grid(origin_lat, origin_lon, radius_m, n);
        let mut live_hits = 0usize;
        let mut elevs = Vec::with_capacity(samples.len());
        for &(la, lo, _, _) in &samples {
            if let Some(h) = self.sample_elevation_m(la, lo, DEM_MAX_ZOOM) {
                elevs.push(h);
                live_hits += 1;
            } else {
                elevs.push(estimate_baseline_elevation_m(la, lo));
            }
        }
        if live_hits == 0 {
            return None;
        }
        build_tin_from_elevation_grid(&samples, &elevs, n).ok()
    }
}
