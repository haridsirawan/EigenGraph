//! tile_pass.rs — Pure WebGPU `Texture2DArray` Real-Earth Satellite/Map/Topo Surface Pipeline (Update 1/10 -> v1.0.5).
//!
//! Renders live-streamed `256x256` Web Mercator imagery/cartography tiles seamlessly onto:
//! - Pass 1 (`zoom_level < 11.5`): Spherical unit Earth patches (`R = 1.0048`) with exact Mercator V mapping.
//! - Pass 2 (`zoom_level >= 11.5`): Floating-origin RTC local ENU terrain patches draped directly over
//!   active 3D `TinSurfaceMesh` elevations (when enabled) with hardware 2048px PCF sun shadows.

use crate::core::gis::earth_dem_tiles::{EarthDemTileCache, DEM_MAX_ZOOM, DEM_MIN_ZOOM};
use crate::core::gis::earth_globe::lat_lon_to_unit_sphere;
use crate::core::gis::earth_tiles::{ResolvedEarthTile, EARTH_TILE_ATLAS_LAYERS};
use crate::core::gis::map_widget::{WebMercator, EARTH_RADIUS_METERS};
use crate::core::gis::tin_surface::TinSurfaceMesh;

/// Compact `36-byte` vertex for Real Earth Web Mercator textured tile patches.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EarthTileVertex {
    pub pos: [f32; 3],
    pub normal: [f32; 3],
    /// `[u, v, atlas_layer_index_f32]`
    pub uv_layer: [f32; 3],
}

/// CPU-prepared Real Earth tile surface geometry ready for GPU upload.
#[derive(Debug, Clone, Default)]
pub struct EarthTileMeshPayload {
    pub vertices: Vec<EarthTileVertex>,
    pub indices: Vec<u32>,
}

/// Pure WGSL shader sampling the `256x256x96` `Texture2DArray` Real Earth atlas with
/// uniform-control-flow-compliant PCF hardware sun shadows and horizon atmospheric haze.
pub(crate) const EARTH_TILE_WGSL: &str = r#"
struct EarthPassUniforms {
    mvp: mat4x4<f32>,
    sun_and_lit: vec4<f32>,
    eye_and_fog_d: vec4<f32>,
    fog_and_time: vec4<f32>,
    atmo_and_night: vec4<f32>,
    golden_pad: vec4<f32>,
    clip_min_and_mode: vec4<f32>,
    clip_max_and_band: vec4<f32>,
    light_vp: mat4x4<f32>,
    shadow_params: vec4<f32>,
};

@group(0) @binding(0)
var<uniform> u: EarthPassUniforms;
@group(0) @binding(1)
var tile_atlas: texture_2d_array<f32>;
@group(0) @binding(2)
var tile_sampler: sampler;
@group(0) @binding(3)
var shadow_map: texture_depth_2d;
@group(0) @binding(4)
var shadow_sampler: sampler_comparison;

struct TileVertexIn {
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv_layer: vec3<f32>,
};

struct TileVertexOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) layer: f32,
    @location(4) cam_dist: f32,
};

@vertex
fn vs_tile(v_in: TileVertexIn) -> TileVertexOut {
    var out: TileVertexOut;
    let clip = u.mvp * vec4<f32>(v_in.pos, 1.0);
    out.clip_pos = clip;
    out.world_pos = v_in.pos;
    out.normal = v_in.normal;
    out.uv = v_in.uv_layer.xy;
    out.layer = v_in.uv_layer.z;
    out.cam_dist = max(clip.w, 0.0);
    return out;
}

fn sample_tile_shadow_pcf(world_pos: vec3<f32>, n: vec3<f32>, l: vec3<f32>) -> f32 {
    let ndotl_s = max(dot(n, l), 0.0);
    let bias_n = u.shadow_params.z * (1.25 - 0.75 * ndotl_s);
    let p_b = world_pos + n * bias_n;
    let lp = u.light_vp * vec4<f32>(p_b, 1.0);
    let ndc = lp.xyz / max(lp.w, 1e-5);
    let uv = vec2<f32>(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5);
    let z_ref = clamp(ndc.z - 0.00045, 0.0, 1.0);
    let in_bounds = uv.x > 0.002 && uv.x < 0.998 && uv.y > 0.002 && uv.y < 0.998 && ndc.z > 0.0 && ndc.z < 0.999;
    let texel = u.shadow_params.w * 1.35;
    var sum = 0.0;
    for (var ix: i32 = -1; ix <= 1; ix = ix + 1) {
        for (var iy: i32 = -1; iy <= 1; iy = iy + 1) {
            let tap_uv = clamp(
                uv + vec2<f32>(f32(ix) * texel, f32(iy) * texel),
                vec2<f32>(0.001),
                vec2<f32>(0.999),
            );
            sum += textureSampleCompare(shadow_map, shadow_sampler, tap_uv, z_ref);
        }
    }
    let pcf_avg = sum * (1.0 / 9.0);
    let edge_x = smoothstep(0.0, 0.06, min(uv.x, 1.0 - uv.x));
    let edge_y = smoothstep(0.0, 0.06, min(uv.y, 1.0 - uv.y));
    let edge_fade = edge_x * edge_y;
    let shadow_weight = u.shadow_params.x * u.shadow_params.y * edge_fade;
    return select(1.0, mix(1.0, pcf_avg, shadow_weight), in_bounds && u.shadow_params.x > 0.001);
}

@fragment
fn fs_tile(f_in: TileVertexOut) -> @location(0) vec4<f32> {
    let n = select(vec3<f32>(0.0, 0.0, 1.0), normalize(f_in.normal), dot(f_in.normal, f_in.normal) > 1e-8);
    let sun_raw = u.sun_and_lit.xyz;
    let l = select(vec3<f32>(0.0, 0.0, 1.0), normalize(sun_raw), dot(sun_raw, sun_raw) > 1e-8);
    let layer_idx = clamp(i32(round(f_in.layer)), 0, 95);

    // Uniform-control-flow sampling before any branch for strict WebGPU/Tint compliance.
    let tex = textureSample(tile_atlas, tile_sampler, f_in.uv, layer_idx);
    let shadow_vis = sample_tile_shadow_pcf(f_in.world_pos, n, l);

    let ndotl = dot(n, l);
    let u_lit = clamp(u.sun_and_lit.w, 0.0, 1.0);
    let fog_density = max(u.eye_and_fog_d.w, 0.0);
    let u_night = clamp(u.atmo_and_night.w, 0.0, 1.0);
    let u_gold = clamp(u.golden_pad.x, 0.0, 1.0);

    let is_sphere_pass = fog_density <= 0.0000005 && u.shadow_params.x <= 0.001;
    var col = tex.rgb;
    if (is_sphere_pass) {
        let day_term = mix(0.42, 1.06, smoothstep(-0.22, 0.36, ndotl));
        let warm_rim = vec3<f32>(1.04, 0.94, 0.84);
        let twilight = exp(-pow(ndotl * 4.5, 2.0)) * 0.22;
        let sphere_lit = mix(col * day_term, col * warm_rim, twilight);
        col = mix(col, sphere_lit, u_lit * 0.72);
    } else {
        let sun_factor = mix(0.62, 1.12, smoothstep(-0.18, 0.72, ndotl));
        let tint_day = vec3<f32>(1.0, 0.99, 0.97);
        let tint_gold = vec3<f32>(1.06, 0.91, 0.78);
        let tint_night = vec3<f32>(0.50, 0.60, 0.78);
        let tint = mix(mix(tint_day, tint_gold, u_gold * 0.55), tint_night, u_night * 0.68);
        let lit_col = col * sun_factor * tint * mix(0.68, 1.0, shadow_vis);
        col = mix(col, lit_col, u_lit * 0.85);
        let fog_k = clamp(1.0 - exp(-pow(f_in.cam_dist * fog_density * 0.75, 1.35)), 0.0, 0.68);
        col = mix(col, u.fog_and_time.xyz, fog_k);
    }

    return vec4<f32>(clamp(col, vec3<f32>(0.0), vec3<f32>(1.0)), tex.a);
}
"#;

#[inline]
fn dot3_f64(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Builds either spherical globe tile patches (`zoom_level < 11.5`) or floating-origin RTC local
/// ENU patches draped over `active_site_tin` (`zoom_level >= 11.5`) with exact Web Mercator V alignment.
pub fn build_earth_tile_surface_mesh(
    resolved_tiles: &[ResolvedEarthTile],
    site_origin_lat_lon: (f64, f64),
    zoom_level: f32,
    show_terrain_contours: bool,
    active_site_tin: Option<&TinSurfaceMesh>,
) -> EarthTileMeshPayload {
    build_earth_tile_surface_mesh_with_dem(
        resolved_tiles,
        site_origin_lat_lon,
        zoom_level,
        show_terrain_contours,
        active_site_tin,
        None,
    )
}

/// Builds Real Earth tile patches with automatic global 3D DEM relief (AWS Terrarium),
/// active `TinSurfaceMesh` priority override for sculpted/graded engineering pads, and
/// downward anti-crack perimeter skirts to seal seams between neighboring zoom tiers.
pub fn build_earth_tile_surface_mesh_with_dem(
    resolved_tiles: &[ResolvedEarthTile],
    site_origin_lat_lon: (f64, f64),
    zoom_level: f32,
    show_terrain_contours: bool,
    active_site_tin: Option<&TinSurfaceMesh>,
    dem_cache: Option<&EarthDemTileCache>,
) -> EarthTileMeshPayload {
    if resolved_tiles.is_empty() {
        return EarthTileMeshPayload::default();
    }
    let sphere_mode = zoom_level < 11.5;

    // Sort coarser fallback tiles first so higher-detail exact tiles always win depth/draw order.
    let mut ordered: Vec<&ResolvedEarthTile> = resolved_tiles.iter().collect();
    ordered.sort_by_key(|t| (t.key.z, !t.is_fallback));

    let mut vertices = Vec::with_capacity(ordered.len() * 225);
    let mut indices = Vec::with_capacity(ordered.len() * 1200);

    let (slat_deg, slon_deg) = site_origin_lat_lon;
    let o_site = lat_lon_to_unit_sphere(slat_deg, slon_deg);
    let lat0 = slat_deg.clamp(-89.999, 89.999).to_radians();
    let lon0 = slon_deg.to_radians();
    let east_w = [lon0.cos(), 0.0, -lon0.sin()];
    let north_w = [-lat0.sin() * lon0.sin(), lat0.cos(), -lat0.sin() * lon0.cos()];
    let up_w = o_site;

    let tin_opt = if !sphere_mode && show_terrain_contours {
        active_site_tin.filter(|t| !t.points.is_empty())
    } else {
        None
    };
    let dem_opt = dem_cache.filter(|d| d.enabled && d.loaded_tile_count() > 0);
    let dem_z = ((zoom_level.round() as i32) - 1)
        .clamp(DEM_MIN_ZOOM as i32, DEM_MAX_ZOOM as i32) as u8;
    let exag = dem_opt.map_or(1.0_f32, |d| d.vertical_exaggeration.clamp(0.0, 4.0));
    let orbital_boost = ((11.5 - zoom_level).clamp(0.0, 4.5) * 1.5 + 1.0) as f64;

    let ref_z = if let Some(tin) = tin_opt {
        tin.sample_elevation_and_slope(0.0, 0.0).0
    } else if let Some(dem) = dem_opt {
        dem.sample_elevation_m(slat_deg, slon_deg, dem_z)
            .or_else(|| {
                let k0 = ordered[0].key;
                let (clat, clon) = WebMercator::tile_coords_to_lat_lon(
                    k0.x as f64 + 0.5,
                    k0.y as f64 + 0.5,
                    k0.z as f32,
                );
                dem.sample_elevation_m(clat, clon, dem_z)
            })
            .unwrap_or(0.0)
    } else {
        0.0
    };

    let max_layer_f = (EARTH_TILE_ATLAS_LAYERS.saturating_sub(1)) as f32;

    for rt in ordered {
        let key = rt.key;
        let zf = key.z as f32;
        let layer_f = (rt.atlas_layer as f32).clamp(0.0, max_layer_f);
        let [u0, v0, us, vs] = rt.uv_rect;

        // Increase mesh resolution when live 3D DEM or an active site TIN provides elevation relief.
        let mut subdiv: usize = if dem_opt.is_some() {
            if sphere_mode { 10 } else { 14 }
        } else {
            6
        };
        let (lat_n, lon_w) = WebMercator::tile_coords_to_lat_lon(key.x as f64, key.y as f64, zf);
        let (lat_s, lon_e) =
            WebMercator::tile_coords_to_lat_lon((key.x + 1) as f64, (key.y + 1) as f64, zf);
        let p_nw = lat_lon_to_unit_sphere(lat_n, lon_w);
        let p_se = lat_lon_to_unit_sphere(lat_s, lon_e);
        let d_nw = [
            (p_nw[0] - o_site[0]) * EARTH_RADIUS_METERS,
            (p_nw[1] - o_site[1]) * EARTH_RADIUS_METERS,
            (p_nw[2] - o_site[2]) * EARTH_RADIUS_METERS,
        ];
        let d_se = [
            (p_se[0] - o_site[0]) * EARTH_RADIUS_METERS,
            (p_se[1] - o_site[1]) * EARTH_RADIUS_METERS,
            (p_se[2] - o_site[2]) * EARTH_RADIUS_METERS,
        ];
        let tile_span_m = (dot3_f64(d_nw, east_w) - dot3_f64(d_se, east_w))
            .abs()
            .max((dot3_f64(d_nw, north_w) - dot3_f64(d_se, north_w)).abs())
            .max(10.0) as f32;

        if let Some(tin) = tin_opt {
            let e_min = dot3_f64(d_nw, east_w).min(dot3_f64(d_se, east_w));
            let e_max = dot3_f64(d_nw, east_w).max(dot3_f64(d_se, east_w));
            let n_min = dot3_f64(d_nw, north_w).min(dot3_f64(d_se, north_w));
            let n_max = dot3_f64(d_nw, north_w).max(dot3_f64(d_se, north_w));
            let hx = (tin.extent_x_m * 0.5) as f64;
            let hy = (tin.extent_y_m * 0.5) as f64;
            if e_max >= -hx && e_min <= hx && n_max >= -hy && n_min <= hy {
                subdiv = subdiv.max(10);
            }
        }

        // Subtle radial lift per zoom tier avoids z-fighting between exact tiles and ancestor fallbacks.
        let zoom_lift = (key.z as f64) * 0.000018;
        let sphere_r = 1.0048 + zoom_lift;
        let base_site_z = -0.14 + (key.z as f64) * 0.003;

        let stride = subdiv + 1;
        let base_v = vertices.len() as u32;

        for iy in 0..=subdiv {
            let tv_raw = iy as f64 / subdiv as f64;
            let tv_uv = (tv_raw as f32).clamp(0.002, 0.998);
            let ty_f = key.y as f64 + tv_raw;
            for ix in 0..=subdiv {
                let tu_raw = ix as f64 / subdiv as f64;
                let tu_uv = (tu_raw as f32).clamp(0.002, 0.998);
                let tx_f = key.x as f64 + tu_raw;

                let (lat, lon) = WebMercator::tile_coords_to_lat_lon(tx_f, ty_f, zf);
                let p_unit = lat_lon_to_unit_sphere(lat, lon);
                let u = u0 + tu_uv * us;
                let v = v0 + tv_uv * vs;

                if sphere_mode {
                    let dem_lift = dem_opt
                        .and_then(|d| d.sample_elevation_m(lat, lon, dem_z))
                        .map_or(0.0_f64, |h| {
                            (h.max(0.0) as f64 * exag as f64 * orbital_boost) / EARTH_RADIUS_METERS
                        });
                    let r = sphere_r + dem_lift;
                    let normal = dem_opt
                        .and_then(|d| d.sample_elevation_and_normal_enu(lat, lon, dem_z, exag))
                        .map_or([p_unit[0] as f32, p_unit[1] as f32, p_unit[2] as f32], |(_, n_enu, _, _)| {
                            let lr = lat.to_radians();
                            let lor = lon.to_radians();
                            let ew = [lor.cos(), 0.0, -lor.sin()];
                            let nw = [-lr.sin() * lor.sin(), lr.cos(), -lr.sin() * lor.cos()];
                            let ux = ew[0] * n_enu[0] as f64 + nw[0] * n_enu[1] as f64 + p_unit[0] * n_enu[2] as f64;
                            let uy = ew[1] * n_enu[0] as f64 + nw[1] * n_enu[1] as f64 + p_unit[1] * n_enu[2] as f64;
                            let uz = ew[2] * n_enu[0] as f64 + nw[2] * n_enu[1] as f64 + p_unit[2] * n_enu[2] as f64;
                            let inv = 1.0 / (ux * ux + uy * uy + uz * uz).sqrt().max(1e-6);
                            [(ux * inv) as f32, (uy * inv) as f32, (uz * inv) as f32]
                        });
                    vertices.push(EarthTileVertex {
                        pos: [
                            (p_unit[0] * r) as f32,
                            (p_unit[1] * r) as f32,
                            (p_unit[2] * r) as f32,
                        ],
                        normal,
                        uv_layer: [u, v, layer_f],
                    });
                } else {
                    let raw_d = [
                        (p_unit[0] - o_site[0]) * EARTH_RADIUS_METERS,
                        (p_unit[1] - o_site[1]) * EARTH_RADIUS_METERS,
                        (p_unit[2] - o_site[2]) * EARTH_RADIUS_METERS,
                    ];
                    let e_approx = dot3_f64(raw_d, east_w) as f32;
                    let n_approx = dot3_f64(raw_d, north_w) as f32;

                    let (elev_m, normal) = if let Some(tin) = tin_opt {
                        let hx = tin.extent_x_m * 0.5;
                        let hy = tin.extent_y_m * 0.5;
                        if e_approx >= -hx && e_approx <= hx && n_approx >= -hy && n_approx <= hy {
                            let (z_tin, _) = tin.sample_elevation_and_slope(e_approx, n_approx);
                            let eps = (tin.extent_x_m / tin.grid_cols.max(8) as f32).clamp(1.0, 12.0);
                            let (z_xp, _) =
                                tin.sample_elevation_and_slope((e_approx + eps).min(hx), n_approx);
                            let (z_xm, _) =
                                tin.sample_elevation_and_slope((e_approx - eps).max(-hx), n_approx);
                            let (z_yp, _) =
                                tin.sample_elevation_and_slope(e_approx, (n_approx + eps).min(hy));
                            let (z_ym, _) =
                                tin.sample_elevation_and_slope(e_approx, (n_approx - eps).max(-hy));
                            let nx = -(z_xp - z_xm) / (2.0 * eps);
                            let ny = -(z_yp - z_ym) / (2.0 * eps);
                            let nz = 1.0_f32;
                            let inv = 1.0 / (nx * nx + ny * ny + nz * nz).sqrt().max(1e-6);
                            (
                                (z_tin - ref_z) as f64 + 0.08 + (key.z as f64) * 0.002,
                                [nx * inv, ny * inv, nz * inv],
                            )
                        } else if let Some((h, n_enu, _, _)) = dem_opt
                            .and_then(|d| d.sample_elevation_and_normal_enu(lat, lon, dem_z, exag))
                        {
                            (
                                ((h - ref_z) * exag) as f64 - 0.08 + (key.z as f64) * 0.002,
                                n_enu,
                            )
                        } else {
                            (base_site_z, [0.0, 0.0, 1.0])
                        }
                    } else if let Some((h, n_enu, _, _)) = dem_opt
                        .and_then(|d| d.sample_elevation_and_normal_enu(lat, lon, dem_z, exag))
                    {
                        (
                            ((h - ref_z) * exag) as f64 - 0.08 + (key.z as f64) * 0.002,
                            n_enu,
                        )
                    } else {
                        (base_site_z, [0.0, 0.0, 1.0])
                    };

                    let r_scaled = EARTH_RADIUS_METERS + elev_m;
                    let d = [
                        p_unit[0] * r_scaled - o_site[0] * EARTH_RADIUS_METERS,
                        p_unit[1] * r_scaled - o_site[1] * EARTH_RADIUS_METERS,
                        p_unit[2] * r_scaled - o_site[2] * EARTH_RADIUS_METERS,
                    ];
                    let ex = dot3_f64(d, east_w) as f32;
                    let ny = dot3_f64(d, north_w) as f32;
                    let uz = dot3_f64(d, up_w) as f32;
                    vertices.push(EarthTileVertex {
                        pos: [ex, ny, uz],
                        normal,
                        uv_layer: [u, v, layer_f],
                    });
                }
            }
        }

        for iy in 0..subdiv {
            for ix in 0..subdiv {
                let a = base_v + (iy * stride + ix) as u32;
                let b = a + 1;
                let c = a + stride as u32;
                let d = c + 1;
                indices.extend_from_slice(&[a, c, b, b, c, d]);
            }
        }

        // Seamless downward anti-crack skirts on all 4 tile perimeter edges in Pass 2 relief mode.
        if !sphere_mode && (dem_opt.is_some() || tin_opt.is_some()) {
            let skirt_drop_m = (tile_span_m * 0.04).clamp(4.0, 120.0);
            let add_skirt_edge =
                |verts: &mut Vec<EarthTileVertex>, idxs: &mut Vec<u32>, edge_v: &[u32]| {
                    let sbase = verts.len() as u32;
                    for &vi in edge_v {
                        let mut sv = verts[vi as usize];
                        sv.pos[2] -= skirt_drop_m;
                        verts.push(sv);
                    }
                    for i in 0..edge_v.len().saturating_sub(1) {
                        let t0 = edge_v[i];
                        let t1 = edge_v[i + 1];
                        let b0 = sbase + i as u32;
                        let b1 = b0 + 1;
                        idxs.extend_from_slice(&[t0, b0, t1, t1, b0, b1]);
                    }
                };
            let top: Vec<u32> = (0..=subdiv).map(|ix| base_v + ix as u32).collect();
            let bot: Vec<u32> = (0..=subdiv)
                .map(|ix| base_v + (subdiv * stride + ix) as u32)
                .collect();
            let left: Vec<u32> = (0..=subdiv)
                .map(|iy| base_v + (iy * stride) as u32)
                .collect();
            let right: Vec<u32> = (0..=subdiv)
                .map(|iy| base_v + (iy * stride + subdiv) as u32)
                .collect();
            add_skirt_edge(&mut vertices, &mut indices, &top);
            add_skirt_edge(&mut vertices, &mut indices, &bot);
            add_skirt_edge(&mut vertices, &mut indices, &left);
            add_skirt_edge(&mut vertices, &mut indices, &right);
        }
    }

    EarthTileMeshPayload { vertices, indices }
}

/// Computes a deterministic hash for resolved tile placement & terrain draping parameters.
pub fn compute_tile_mesh_hash(
    resolved_tiles: &[ResolvedEarthTile],
    site_origin_lat_lon: (f64, f64),
    sphere_mode: bool,
    show_terrain_contours: bool,
    tin_sig: u64,
) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    let mix = |acc: &mut u64, v: u64| {
        *acc ^= v;
        *acc = acc.wrapping_mul(0x100000001b3);
    };
    mix(&mut h, u64::from(sphere_mode));
    mix(&mut h, u64::from(show_terrain_contours));
    mix(&mut h, tin_sig);
    mix(&mut h, (site_origin_lat_lon.0 * 100_000.0).round() as i64 as u64);
    mix(&mut h, (site_origin_lat_lon.1 * 100_000.0).round() as i64 as u64);
    mix(&mut h, resolved_tiles.len() as u64);
    for rt in resolved_tiles {
        mix(&mut h, rt.key.basemap as u64 + 1);
        mix(&mut h, rt.key.z as u64);
        mix(&mut h, rt.key.x as u64);
        mix(&mut h, rt.key.y as u64);
        mix(&mut h, rt.atlas_layer as u64);
        mix(&mut h, rt.uv_rect[0].to_bits() as u64);
        mix(&mut h, rt.uv_rect[1].to_bits() as u64);
        mix(&mut h, rt.uv_rect[2].to_bits() as u64);
    }
    h
}
