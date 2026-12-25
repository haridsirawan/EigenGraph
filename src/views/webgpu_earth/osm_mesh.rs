//! osm_mesh.rs — Pure WebGPU 3D Live OSM Context Mesh Builder (Update 3/10 -> v1.0.5).
//!
//! Extrudes viewport-streamed real-world OpenStreetMap buildings, sloped roof caps, terrain-draped
//! roads/bridges, and waterways directly onto the live 3D DEM relief (or active `TinSurfaceMesh`),
//! anchored seamlessly with hillside foundation skirts so zero buildings float above terrain.

use crate::core::gis::earth_dem_tiles::{EarthDemTileCache, DEM_MAX_ZOOM, DEM_MIN_ZOOM};
use crate::core::gis::earth_osm_tiles::{EarthOsmContextCache, OSM_MIN_DISPLAY_ZOOM};
use crate::core::gis::map_widget::{SlippyMapState, VectorEarthTheme};
use crate::core::gis::real_world_stream::OsmRoofShape;
use crate::core::gis::tin_surface::TinSurfaceMesh;

use super::mesh_builders::{ear_clip_indices_2d, push_extruded_building_prism_enu};
use super::{GpuEarthVertex, GpuMeshPayload};

fn typology_wall_roof_colors(
    typology: &str,
    theme: VectorEarthTheme,
    is_selected: bool,
) -> ([f32; 4], [f32; 4]) {
    if is_selected {
        return ([0.18, 0.72, 0.94, 1.0], [0.46, 0.88, 0.99, 1.0]);
    }
    let night = theme == VectorEarthTheme::NightTwin;
    let blueprint = theme == VectorEarthTheme::CoastalBlueprint;
    let t = typology.to_ascii_lowercase();

    let (wall, roof) = if t.contains("office")
        || t.contains("commercial")
        || t.contains("retail")
        || t.contains("hotel")
    {
        if night {
            ([0.19, 0.28, 0.42, 1.0], [0.28, 0.36, 0.50, 1.0])
        } else if blueprint {
            ([0.28, 0.46, 0.58, 1.0], [0.42, 0.58, 0.68, 1.0])
        } else {
            ([0.74, 0.80, 0.86, 1.0], [0.64, 0.70, 0.76, 1.0])
        }
    } else if t.contains("industrial") || t.contains("warehouse") || t.contains("factory") {
        if night {
            ([0.24, 0.25, 0.30, 1.0], [0.30, 0.32, 0.36, 1.0])
        } else {
            ([0.72, 0.71, 0.68, 1.0], [0.58, 0.60, 0.62, 1.0])
        }
    } else if t.contains("hospital")
        || t.contains("school")
        || t.contains("university")
        || t.contains("civic")
        || t.contains("public")
    {
        if night {
            ([0.26, 0.30, 0.40, 1.0], [0.38, 0.34, 0.38, 1.0])
        } else {
            ([0.86, 0.83, 0.78, 1.0], [0.68, 0.52, 0.44, 1.0])
        }
    } else if night {
        ([0.22, 0.26, 0.36, 1.0], [0.32, 0.32, 0.42, 1.0])
    } else if blueprint {
        ([0.34, 0.48, 0.56, 1.0], [0.46, 0.58, 0.64, 1.0])
    } else {
        ([0.85, 0.82, 0.76, 1.0], [0.66, 0.46, 0.38, 1.0])
    };
    (wall, roof)
}

fn push_terrain_ribbon(
    verts: &mut Vec<GpuEarthVertex>,
    idxs: &mut Vec<u32>,
    pts_enu: &[[f32; 3]],
    width_m: f32,
    rgba: [f32; 4],
    mat_kind: f32,
) {
    if pts_enu.len() < 2 {
        return;
    }
    let hw = (width_m * 0.5).max(1.0);
    for w in pts_enu.windows(2) {
        let a = w[0];
        let b = w[1];
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];
        let len = dx.hypot(dy);
        if len < 0.25 {
            continue;
        }
        let px = (-dy / len) * hw;
        let py = (dx / len) * hw;
        let base = verts.len() as u32;
        for (p, ox, oy) in [
            (a, -px, -py),
            (a, px, py),
            (b, px, py),
            (b, -px, -py),
        ] {
            verts.push(GpuEarthVertex {
                pos: [p[0] + ox, p[1] + oy, p[2]],
                normal: [0.0, 0.0, 1.0],
                color: rgba,
                meta: [mat_kind, 0.2, 0.96, 0.0],
            });
        }
        idxs.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
}

fn push_sloped_roof_cap(
    verts: &mut Vec<GpuEarthVertex>,
    idxs: &mut Vec<u32>,
    fp: &[[f64; 2]],
    eave_z: f32,
    ridge_rise_m: f32,
    roof_rgba: [f32; 4],
) {
    if fp.len() < 3 || fp.len() > 8 {
        return;
    }
    let mut cx = 0.0_f64;
    let mut cy = 0.0_f64;
    for p in fp {
        cx += p[0];
        cy += p[1];
    }
    cx /= fp.len() as f64;
    cy /= fp.len() as f64;
    let apex = [cx as f32, cy as f32, eave_z + ridge_rise_m];
    let n = fp.len();
    for i in 0..n {
        let a = fp[i];
        let b = fp[(i + 1) % n];
        let pa = [a[0] as f32, a[1] as f32, eave_z];
        let pb = [b[0] as f32, b[1] as f32, eave_z];
        let u = [pb[0] - pa[0], pb[1] - pa[1], pb[2] - pa[2]];
        let v = [apex[0] - pa[0], apex[1] - pa[1], apex[2] - pa[2]];
        let mut nx = u[1] * v[2] - u[2] * v[1];
        let mut ny = u[2] * v[0] - u[0] * v[2];
        let mut nz = u[0] * v[1] - u[1] * v[0];
        if nz < 0.0 {
            nx = -nx;
            ny = -ny;
            nz = -nz;
        }
        let inv = 1.0 / (nx * nx + ny * ny + nz * nz).sqrt().max(1e-6);
        let base = verts.len() as u32;
        for p in [pa, pb, apex] {
            verts.push(GpuEarthVertex {
                pos: p,
                normal: [nx * inv, ny * inv, nz * inv],
                color: roof_rgba,
                meta: [2.0, ridge_rise_m + 1.0, 0.98, 0.0],
            });
        }
        idxs.extend_from_slice(&[base, base + 1, base + 2]);
    }
}

/// Builds the Floating-Origin RTC 3D GPU mesh for live-streamed OpenStreetMap buildings,
/// sloped roofs, roads/bridges, and waterways seated accurately onto active TIN or live 3D DEM relief.
pub fn build_rtc_live_osm_context_mesh(
    osm_cache: &EarthOsmContextCache,
    site_origin_lat_lon: (f64, f64),
    zoom_level: f32,
    show_terrain_contours: bool,
    active_site_tin: Option<&TinSurfaceMesh>,
    dem_cache: Option<&EarthDemTileCache>,
    theme: VectorEarthTheme,
) -> GpuMeshPayload {
    if !osm_cache.enabled
        || zoom_level < OSM_MIN_DISPLAY_ZOOM
        || osm_cache.loaded_tile_count() == 0
    {
        return GpuMeshPayload::default();
    }

    let tin_opt = if show_terrain_contours {
        active_site_tin.filter(|t| !t.points.is_empty())
    } else {
        None
    };
    let dem_opt = dem_cache.filter(|d| d.enabled && d.loaded_tile_count() > 0);
    let dem_z = ((zoom_level.round() as i32) - 1)
        .clamp(DEM_MIN_ZOOM as i32, DEM_MAX_ZOOM as i32) as u8;
    let exag = dem_opt.map_or(1.0_f32, |d| d.vertical_exaggeration.clamp(0.0, 4.0));

    // Exact same ref_z priority as tile_pass.rs so every building seats cleanly on the 3D surface.
    let ref_z = if let Some(tin) = tin_opt {
        tin.sample_elevation_and_slope(0.0, 0.0).0
    } else if let Some(dem) = dem_opt {
        dem.sample_elevation_m(site_origin_lat_lon.0, site_origin_lat_lon.1, dem_z)
            .unwrap_or(0.0)
    } else {
        0.0
    };

    let sample_ground_z = |lat: f64, lon: f64, ex: f32, ny: f32| -> f32 {
        if let Some(tin) = tin_opt {
            if ex.abs() <= tin.extent_x_m * 0.5 && ny.abs() <= tin.extent_y_m * 0.5 {
                let (z_tin, _) = tin.sample_elevation_and_slope(ex, ny);
                return z_tin - ref_z;
            }
        }
        if let Some(dem) = dem_opt {
            if let Some(h) = dem.sample_elevation_m(lat, lon, dem_z) {
                return (h - ref_z) * exag;
            }
        }
        0.0
    };

    let (buildings, roads, waterways) = osm_cache.collect_visible_features(site_origin_lat_lon, 1_450.0);
    let mut vertices = Vec::with_capacity(buildings.len() * 32 + roads.len() * 16 + 256);
    let mut indices = Vec::with_capacity(buildings.len() * 48 + roads.len() * 24 + 512);

    // 1. Existing 3D OSM Buildings (with hillside foundation skirt & optional pitched roof caps)
    if osm_cache.show_buildings {
        for b in buildings.into_iter().take(650) {
            if b.footprint_lat_lon.len() < 3 {
                continue;
            }
            let mut fp: Vec<[f64; 2]> = Vec::with_capacity(b.footprint_lat_lon.len());
            let mut z_min = f32::INFINITY;
            let mut z_max = f32::NEG_INFINITY;
            for &(la, lo) in &b.footprint_lat_lon {
                let mm = SlippyMapState::lat_lon_to_world_mm(site_origin_lat_lon, la, lo);
                let ex = (mm[0] * 0.001) as f32;
                let ny = (mm[1] * 0.001) as f32;
                let gz = sample_ground_z(la, lo, ex, ny);
                z_min = z_min.min(gz);
                z_max = z_max.max(gz);
                fp.push([ex as f64, ny as f64]);
            }
            if !z_min.is_finite() || !z_max.is_finite() {
                continue;
            }
            let base_z = z_min + b.min_height_m - if b.min_height_m < 0.1 { 1.5 } else { 0.0 };
            let target_top = z_max + b.height_m.clamp(3.2, 420.0);
            let eave_h = (target_top - base_z).max(3.5);
            let is_sel = osm_cache.selected_way_id == Some(b.way_id);
            let (wall_col, roof_col) = typology_wall_roof_colors(&b.typology, theme, is_sel);

            push_extruded_building_prism_enu(
                &mut vertices,
                &mut indices,
                &fp,
                base_z,
                eave_h,
                wall_col,
                roof_col,
            );

            if matches!(
                b.roof_shape,
                OsmRoofShape::Gabled | OsmRoofShape::Hipped | OsmRoofShape::Pyramidal
            ) && b.height_m <= 24.0
                && (3..=8).contains(&fp.len())
            {
                let rise = (b.height_m * 0.22).clamp(1.6, 3.4);
                push_sloped_roof_cap(
                    &mut vertices,
                    &mut indices,
                    &fp,
                    base_z + eave_h,
                    rise,
                    roof_col,
                );
            }
        }
    }

    // 2. Terrain-Draped OSM Roads & Bridges
    if osm_cache.show_roads {
        let road_col = match theme {
            VectorEarthTheme::NightTwin => [0.22, 0.26, 0.34, 1.0],
            VectorEarthTheme::CoastalBlueprint => [0.24, 0.34, 0.42, 1.0],
            _ => [0.30, 0.32, 0.35, 1.0],
        };
        let bridge_col = [0.46, 0.48, 0.52, 1.0];
        for r in roads.into_iter().take(360) {
            let z_off = if r.is_bridge { 4.2 } else { 0.16 };
            let pts: Vec<[f32; 3]> = r
                .points_lat_lon
                .iter()
                .map(|&(la, lo)| {
                    let mm = SlippyMapState::lat_lon_to_world_mm(site_origin_lat_lon, la, lo);
                    let ex = (mm[0] * 0.001) as f32;
                    let ny = (mm[1] * 0.001) as f32;
                    [ex, ny, sample_ground_z(la, lo, ex, ny) + z_off]
                })
                .collect();
            push_terrain_ribbon(
                &mut vertices,
                &mut indices,
                &pts,
                r.width_m,
                if r.is_bridge { bridge_col } else { road_col },
                3.0,
            );
        }
    }

    // 3. Terrain-Draped OSM Waterways & Waterbodies
    if osm_cache.show_waterways {
        let water_col = match theme {
            VectorEarthTheme::NightTwin => [0.10, 0.34, 0.56, 0.92],
            _ => [0.16, 0.56, 0.78, 0.90],
        };
        for w in waterways.into_iter().take(120) {
            if w.closed_polygon && w.points_lat_lon.len() >= 3 {
                let mut fp: Vec<[f64; 2]> = Vec::with_capacity(w.points_lat_lon.len());
                let mut z_sum = 0.0_f32;
                for &(la, lo) in &w.points_lat_lon {
                    let mm = SlippyMapState::lat_lon_to_world_mm(site_origin_lat_lon, la, lo);
                    let ex = (mm[0] * 0.001) as f32;
                    let ny = (mm[1] * 0.001) as f32;
                    z_sum += sample_ground_z(la, lo, ex, ny);
                    fp.push([ex as f64, ny as f64]);
                }
                let avg_z = z_sum / w.points_lat_lon.len() as f32 + 0.10;
                let tris = ear_clip_indices_2d(&fp);
                if !tris.is_empty() {
                    let base = vertices.len() as u32;
                    for pt in &fp {
                        vertices.push(GpuEarthVertex {
                            pos: [pt[0] as f32, pt[1] as f32, avg_z],
                            normal: [0.0, 0.0, 1.0],
                            color: water_col,
                            meta: [4.5, 0.4, 0.96, 0.0],
                        });
                    }
                    for [i0, i1, i2] in tris {
                        indices.extend_from_slice(&[base + i0 as u32, base + i1 as u32, base + i2 as u32]);
                    }
                }
            } else if w.points_lat_lon.len() >= 2 {
                let pts: Vec<[f32; 3]> = w
                    .points_lat_lon
                    .iter()
                    .map(|&(la, lo)| {
                        let mm = SlippyMapState::lat_lon_to_world_mm(site_origin_lat_lon, la, lo);
                        let ex = (mm[0] * 0.001) as f32;
                        let ny = (mm[1] * 0.001) as f32;
                        [ex, ny, sample_ground_z(la, lo, ex, ny) + 0.10]
                    })
                    .collect();
                push_terrain_ribbon(&mut vertices, &mut indices, &pts, w.width_m, water_col, 4.5);
            }
        }
    }

    GpuMeshPayload { vertices, indices }
}
