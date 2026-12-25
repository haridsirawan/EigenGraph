//! earth_tiles.rs — Pure-Rust Real Earth Web Mercator Tile Quadtree & LRU Atlas Cache (Update 1/10 -> v1.0.5).
//!
//! Manages live streaming Satellite, Hybrid (Satellite + Labels), Street Map, and Topographic
//! basemap tiles as a bounded `256x256` RGBA `Texture2DArray` atlas (`96` layers) without
//! adding any image-decoding crates to WebAssembly. Decoding executes natively in the browser
//! via `createImageBitmap` + offscreen `<canvas>` inside `index.html` (`EigenGraphTileBridge`).
//! Pure-vector offline mode (`PureVectorOffline`) and all exported A3 SVG deliverables remain
//! 100% vector and zero-raster.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use super::map_widget::WebMercator;

/// Pixel resolution (width and height) of every cached Real Earth basemap tile.
pub const EARTH_TILE_SIZE: u32 = 256;

/// Maximum number of simultaneous `256x256` RGBA layers resident inside the WebGPU `Texture2DArray` atlas.
/// `96 * 256 * 256 * 4 bytes` ≈ `24.0 MiB` VRAM, keeping both desktop and mobile WebGPU memory crisp and bounded.
pub const EARTH_TILE_ATLAS_LAYERS: u32 = 96;

/// Maximum number of concurrent browser HTTP tile fetches kept in flight at one time.
const MAX_IN_FLIGHT_TILES: usize = 12;

/// Number of frames before a failed tile key becomes eligible for retry.
const FAILED_TILE_COOLDOWN_FRAMES: u64 = 240;

/// Active Real Earth 3D viewport basemap mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum RealEarthBasemapMode {
    /// Esri World Imagery true-color satellite photography.
    #[default]
    Satellite,
    /// Esri World Imagery combined with crisp Carto street/place labels overlay.
    Hybrid,
    /// Clean Carto Voyager / OpenStreetMap road, building-block, and waterway cartography.
    StreetMap,
    /// Esri World Topographic shaded relief & contour reference map.
    Topographic,
    /// Fully offline pure-Rust vector Earth globe (`WORLD_LANDMASSES` + procedural WGSL shaders).
    PureVectorOffline,
}

impl RealEarthBasemapMode {
    pub const ALL: [Self; 5] = [
        Self::Satellite,
        Self::Hybrid,
        Self::StreetMap,
        Self::Topographic,
        Self::PureVectorOffline,
    ];

    /// Stable lowercase identifier shared across Rust, JS (`EigenGraphTileBridge`), and slash commands.
    pub fn id(self) -> &'static str {
        match self {
            Self::Satellite => "satellite",
            Self::Hybrid => "hybrid",
            Self::StreetMap => "street",
            Self::Topographic => "topo",
            Self::PureVectorOffline => "vector",
        }
    }

    /// Compact label displayed on Dynamic Island ribbon tiles.
    pub fn short_label(self) -> &'static str {
        match self {
            Self::Satellite => "Satellite",
            Self::Hybrid => "Hybrid",
            Self::StreetMap => "Map",
            Self::Topographic => "Topo",
            Self::PureVectorOffline => "Vector",
        }
    }

    /// Human-readable description for tooltips and telemetry traces.
    pub fn display_name(self) -> &'static str {
        match self {
            Self::Satellite => "Satellite Imagery (Esri World Imagery)",
            Self::Hybrid => "Hybrid (Satellite + Street Labels)",
            Self::StreetMap => "Street Map (Carto Voyager / OSM)",
            Self::Topographic => "Topographic Relief (Esri World Topo)",
            Self::PureVectorOffline => "Pure Vector Earth (Offline)",
        }
    }

    /// True when this basemap streams live Web Mercator imagery/cartography tiles into the GPU atlas.
    pub fn uses_live_tiles(self) -> bool {
        !matches!(self, Self::PureVectorOffline)
    }

    /// Maximum supported zoom level for this basemap source.
    pub fn max_zoom(self) -> u8 {
        match self {
            Self::PureVectorOffline => 20,
            _ => 19,
        }
    }

    /// Parses user/command tokens into a `RealEarthBasemapMode`.
    pub fn from_token(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "sat" | "satellite" | "imagery" | "photo" | "aerial" | "esri" => Some(Self::Satellite),
            "hyb" | "hybrid" | "labels" | "sat+labels" => Some(Self::Hybrid),
            "map" | "street" | "streets" | "roadmap" | "osm" | "carto" => Some(Self::StreetMap),
            "topo" | "topographic" | "terrain" | "relief" => Some(Self::Topographic),
            "vec" | "vector" | "offline" | "pure-vector" | "purevector" => {
                Some(Self::PureVectorOffline)
            }
            _ => None,
        }
    }

    /// Cycles cleanly to the next basemap mode.
    pub fn cycle_next(self) -> Self {
        match self {
            Self::Satellite => Self::Hybrid,
            Self::Hybrid => Self::StreetMap,
            Self::StreetMap => Self::Topographic,
            Self::Topographic => Self::PureVectorOffline,
            Self::PureVectorOffline => Self::Satellite,
        }
    }
}

/// Discrete Web Mercator tile identifier scoped by basemap mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EarthTileKey {
    pub basemap: RealEarthBasemapMode,
    pub z: u8,
    pub x: u32,
    pub y: u32,
}

/// Decoded RGBA pixel payload queued for upload into one slice of the WebGPU `Texture2DArray`.
#[derive(Debug, Clone)]
pub struct PendingTileUpload {
    pub layer: u32,
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// Resolved atlas layer and UV sub-rectangle for a visible tile (either exact or ancestor fallback).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedEarthTile {
    pub key: EarthTileKey,
    pub atlas_layer: u32,
    /// `[u_min, v_min, u_span, v_span]` inside the referenced atlas slice.
    pub uv_rect: [f32; 4],
    pub is_fallback: bool,
}

/// Returns `(lat_south, lat_north, lon_west, lon_east)` in WGS84 degrees for Web Mercator tile `(z, x, y)`.
pub fn tile_bounds_lat_lon(z: u8, x: u32, y: u32) -> (f64, f64, f64, f64) {
    let zf = z as f32;
    let (lat_north, lon_west) = WebMercator::tile_coords_to_lat_lon(x as f64, y as f64, zf);
    let (lat_south, lon_east) =
        WebMercator::tile_coords_to_lat_lon((x + 1) as f64, (y + 1) as f64, zf);
    (lat_south, lat_north, lon_west, lon_east)
}

/// Computes visible Web Mercator tiles ordered from viewport center outward for crisp center-first streaming.
pub fn compute_visible_tiles(
    center_lat: f64,
    center_lon: f64,
    zoom_level: f32,
    viewport_w: f32,
    viewport_h: f32,
    tilt_deg: f32,
    basemap: RealEarthBasemapMode,
) -> Vec<EarthTileKey> {
    if !basemap.uses_live_tiles() {
        return Vec::new();
    }
    let z_target = (zoom_level.round() as i32).clamp(2, basemap.max_zoom() as i32) as u8;
    let n = 1_u32 << z_target;
    let n_i64 = n as i64;
    let (cx, cy) = WebMercator::lat_lon_to_tile_coords(center_lat, center_lon, z_target as f32);
    let cx_i = cx.floor() as i64;
    let cy_i = cy.floor() as i64;

    let tilt_boost = 1.0 + (tilt_deg.clamp(0.0, 65.0) / 65.0) * 0.65;
    let rx = (((viewport_w.max(320.0) / EARTH_TILE_SIZE as f32) * 0.68 * tilt_boost).ceil() as i64)
        .clamp(1, 4);
    let ry = (((viewport_h.max(320.0) / EARTH_TILE_SIZE as f32) * 0.68 * tilt_boost).ceil() as i64)
        .clamp(1, 4);

    let mut seen: HashSet<(u32, u32)> = HashSet::new();
    let mut ranked: Vec<(f64, EarthTileKey)> = Vec::new();

    for dy in -ry..=ry {
        let ty_i = cy_i + dy;
        if ty_i < 0 || ty_i >= n_i64 {
            continue;
        }
        let ty = ty_i as u32;
        for dx in -rx..=rx {
            let tx = (cx_i + dx).rem_euclid(n_i64) as u32;
            if !seen.insert((tx, ty)) {
                continue;
            }
            let ddx = (cx_i + dx) as f64 + 0.5 - cx;
            let ddy = ty_i as f64 + 0.5 - cy;
            let dist_sq = ddx * ddx + ddy * ddy;
            ranked.push((
                dist_sq,
                EarthTileKey {
                    basemap,
                    z: z_target,
                    x: tx,
                    y: ty,
                },
            ));
        }
    }

    ranked.sort_by(|a, b| a.0.total_cmp(&b.0));
    ranked.truncate(42);
    ranked.into_iter().map(|(_, k)| k).collect()
}

#[derive(Clone)]
struct AtlasSlot {
    key: Option<EarthTileKey>,
    last_used_frame: u64,
}

impl Default for AtlasSlot {
    fn default() -> Self {
        Self {
            key: None,
            last_used_frame: 0,
        }
    }
}

/// Bounded LRU tile atlas cache backing the WebGPU `Texture2DArray` Real Earth surface shader.
#[derive(Clone)]
pub struct EarthTileAtlasCache {
    slots: Vec<AtlasSlot>,
    key_to_layer: HashMap<EarthTileKey, u32>,
    in_flight: HashSet<EarthTileKey>,
    failed_cooldown: HashMap<EarthTileKey, u64>,
    pending_uploads: Vec<PendingTileUpload>,
    frame_tick: u64,
    atlas_revision: u64,
}

impl Default for EarthTileAtlasCache {
    fn default() -> Self {
        Self::new(EARTH_TILE_ATLAS_LAYERS)
    }
}

impl std::fmt::Debug for EarthTileAtlasCache {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EarthTileAtlasCache")
            .field("capacity", &self.slots.len())
            .field("loaded", &self.key_to_layer.len())
            .field("in_flight", &self.in_flight.len())
            .field("pending_uploads", &self.pending_uploads.len())
            .field("atlas_revision", &self.atlas_revision)
            .finish()
    }
}

impl EarthTileAtlasCache {
    pub fn new(capacity: u32) -> Self {
        let cap = capacity.clamp(8, 256) as usize;
        Self {
            slots: vec![AtlasSlot::default(); cap],
            key_to_layer: HashMap::with_capacity(cap),
            in_flight: HashSet::new(),
            failed_cooldown: HashMap::new(),
            pending_uploads: Vec::new(),
            frame_tick: 0,
            atlas_revision: 0,
        }
    }

    pub fn begin_frame(&mut self) {
        self.frame_tick = self.frame_tick.saturating_add(1);
        let tick = self.frame_tick;
        self.failed_cooldown
            .retain(|_, &mut fail_tick| tick.saturating_sub(fail_tick) < FAILED_TILE_COOLDOWN_FRAMES);
    }

    pub fn atlas_revision(&self) -> u64 {
        self.atlas_revision
    }

    pub fn loaded_tile_count(&self) -> usize {
        self.key_to_layer.len()
    }

    pub fn in_flight_count(&self) -> usize {
        self.in_flight.len()
    }

    pub fn is_cached(&self, key: &EarthTileKey) -> bool {
        self.key_to_layer.contains_key(key)
    }

    /// Resolves `key` to an exact cached atlas slice or crops the closest cached ancestor slice (`uv_rect`).
    pub fn resolve_tile_with_ancestor_fallback(
        &mut self,
        key: EarthTileKey,
    ) -> Option<ResolvedEarthTile> {
        if let Some(&layer) = self.key_to_layer.get(&key) {
            if let Some(slot) = self.slots.get_mut(layer as usize) {
                slot.last_used_frame = self.frame_tick;
            }
            return Some(ResolvedEarthTile {
                key,
                atlas_layer: layer,
                uv_rect: [0.0, 0.0, 1.0, 1.0],
                is_fallback: false,
            });
        }

        let max_shift = key.z.saturating_sub(2);
        for shift in 1..=max_shift {
            let pz = key.z - shift;
            let px = key.x >> shift;
            let py = key.y >> shift;
            let pkey = EarthTileKey {
                basemap: key.basemap,
                z: pz,
                x: px,
                y: py,
            };
            if let Some(&layer) = self.key_to_layer.get(&pkey) {
                if let Some(slot) = self.slots.get_mut(layer as usize) {
                    slot.last_used_frame = self.frame_tick;
                }
                let scale = (1_u32 << shift) as f32;
                let sub_x = (key.x - (px << shift)) as f32 / scale;
                let sub_y = (key.y - (py << shift)) as f32 / scale;
                let span = 1.0 / scale;
                return Some(ResolvedEarthTile {
                    key,
                    atlas_layer: layer,
                    uv_rect: [sub_x, sub_y, span, span],
                    is_fallback: true,
                });
            }
        }
        None
    }

    /// Returns missing tiles (including up to 2 coarse parent anchor tiles) up to `MAX_IN_FLIGHT_TILES`.
    pub fn request_missing_tiles(&mut self, visible: &[EarthTileKey]) -> Vec<EarthTileKey> {
        if visible.is_empty() || self.in_flight.len() >= MAX_IN_FLIGHT_TILES {
            return Vec::new();
        }
        let mut to_fetch: Vec<EarthTileKey> = Vec::new();
        let remaining_budget = MAX_IN_FLIGHT_TILES - self.in_flight.len();

        // Opportunistically seed up to 2 low-res parent anchor tiles for the center tile
        // when no ancestor covers it yet, ensuring real imagery appears immediately on fast zoom.
        if let Some(&center_key) = visible.first() {
            if center_key.z >= 4 {
                let mut has_ancestor = self.key_to_layer.contains_key(&center_key);
                if !has_ancestor {
                    for shift in 1..=center_key.z.saturating_sub(2) {
                        let pkey = EarthTileKey {
                            basemap: center_key.basemap,
                            z: center_key.z - shift,
                            x: center_key.x >> shift,
                            y: center_key.y >> shift,
                        };
                        if self.key_to_layer.contains_key(&pkey) {
                            has_ancestor = true;
                            break;
                        }
                    }
                }
                if !has_ancestor {
                    let parent_z_candidates = [
                        (center_key.z.saturating_sub(2)).max(2),
                        (center_key.z.saturating_sub(4)).max(2),
                    ];
                    let mut seeded = 0usize;
                    for pz in parent_z_candidates {
                        if seeded >= 2 || to_fetch.len() >= remaining_budget || pz >= center_key.z {
                            continue;
                        }
                        let shift = center_key.z - pz;
                        let pkey = EarthTileKey {
                            basemap: center_key.basemap,
                            z: pz,
                            x: center_key.x >> shift,
                            y: center_key.y >> shift,
                        };
                        if self.can_queue(&pkey) {
                            self.in_flight.insert(pkey);
                            to_fetch.push(pkey);
                            seeded += 1;
                        }
                    }
                }
            }
        }

        for &key in visible {
            if to_fetch.len() >= remaining_budget {
                break;
            }
            if self.can_queue(&key) {
                self.in_flight.insert(key);
                to_fetch.push(key);
            }
        }

        to_fetch
    }

    fn can_queue(&self, key: &EarthTileKey) -> bool {
        if !key.basemap.uses_live_tiles() {
            return false;
        }
        if self.key_to_layer.contains_key(key) || self.in_flight.contains(key) {
            return false;
        }
        if let Some(&fail_tick) = self.failed_cooldown.get(key) {
            if self.frame_tick.saturating_sub(fail_tick) < FAILED_TILE_COOLDOWN_FRAMES {
                return false;
            }
        }
        true
    }

    /// Inserts or updates a decoded `256x256` RGBA tile in the LRU atlas and queues GPU texture upload.
    pub fn ingest_decoded_tile(
        &mut self,
        key: EarthTileKey,
        width: u32,
        height: u32,
        rgba: Vec<u8>,
    ) -> bool {
        let expected_len = (EARTH_TILE_SIZE * EARTH_TILE_SIZE * 4) as usize;
        if width != EARTH_TILE_SIZE || height != EARTH_TILE_SIZE || rgba.len() != expected_len {
            self.in_flight.remove(&key);
            return false;
        }
        self.in_flight.remove(&key);
        self.failed_cooldown.remove(&key);

        let layer = if let Some(&existing) = self.key_to_layer.get(&key) {
            existing
        } else if let Some(empty_idx) = self.slots.iter().position(|s| s.key.is_none()) {
            empty_idx as u32
        } else {
            // Prefer evicting the oldest slot not used during the current frame.
            let tick = self.frame_tick;
            let victim_idx = self
                .slots
                .iter()
                .enumerate()
                .filter(|(_, s)| s.last_used_frame < tick)
                .min_by_key(|(_, s)| s.last_used_frame)
                .or_else(|| {
                    self.slots
                        .iter()
                        .enumerate()
                        .min_by_key(|(_, s)| s.last_used_frame)
                })
                .map(|(idx, _)| idx)
                .unwrap_or(0);
            if let Some(old_key) = self.slots[victim_idx].key.take() {
                self.key_to_layer.remove(&old_key);
            }
            victim_idx as u32
        };

        self.slots[layer as usize] = AtlasSlot {
            key: Some(key),
            last_used_frame: self.frame_tick,
        };
        self.key_to_layer.insert(key, layer);
        self.pending_uploads.push(PendingTileUpload {
            layer,
            width,
            height,
            rgba,
        });
        self.atlas_revision = self.atlas_revision.wrapping_add(1);
        true
    }

    /// Marks a tile fetch as temporarily failed so we avoid hammering an unreachable endpoint.
    pub fn record_failed_tile(&mut self, key: EarthTileKey) {
        self.in_flight.remove(&key);
        self.failed_cooldown.insert(key, self.frame_tick);
    }

    /// Drains pending RGBA uploads destined for `queue.write_texture` into the WebGPU `Texture2DArray`.
    pub fn take_pending_gpu_uploads(&mut self) -> Vec<PendingTileUpload> {
        std::mem::take(&mut self.pending_uploads)
    }

    /// Cancels in-flight requests for other basemap modes while keeping cached LRU slices warm.
    pub fn clear_for_basemap_switch(&mut self, active: RealEarthBasemapMode) {
        self.in_flight.retain(|k| k.basemap == active);
    }

    /// Clears all in-memory cached imagery slices, pending uploads, and cooldown entries.
    pub fn clear_cache(&mut self) {
        for slot in &mut self.slots {
            slot.key = None;
            slot.last_used_frame = 0;
        }
        self.key_to_layer.clear();
        self.in_flight.clear();
        self.failed_cooldown.clear();
        self.pending_uploads.clear();
        self.atlas_revision = self.atlas_revision.wrapping_add(1);
    }
}
