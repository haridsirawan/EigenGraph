//! webgpu_earth/mod.rs — 100% Pure-Rust Native WebGPU (`egui_wgpu` + WGSL) 3D Vector Earth Renderer (Phase 75 / v0.7.5).
//!
//! Renders the curved 3D Vector Earth globe, extruded global continents & Indonesian archipelago,
//! mountain ridges, major rivers, animated procedural oceans, Rayleigh atmospheric limb glow,
//! 3D `IfcSite` TIN topographic terrain, IFCX City-Builder roads/bridges/parcels, unified active
//! BIM/FEM/Modal/N-1/Cascade/Replay/Diff geometry, subsurface geotechnical stratigraphy & piles,
//! district multi-hazard waves, district portfolio retrofit crowns, 3D plastic hinge beacons, and
//! FEMA P-58 per-story loss halos in hardware 24-bit Z-buffered WebGPU (`wgpu` + WGSL) — using
//! 0% WebGL, 0% GLSL, 0% `glow`, and 0% raster pixel textures.

use std::borrow::Cow;
use std::num::NonZeroU64;

use eframe::egui_wgpu;
use eframe::wgpu;
use egui::{Color32, Pos2, Rect};

use crate::core::gis::city_builder::IfcxCityScene;
use crate::core::gis::earth_globe::{
    lat_lon_to_unit_sphere, GlobeCamera, GlobeScreenTransform, PlanetaryWorldState,
};
use crate::core::gis::map_widget::{SlippyMapState, VectorEarthTheme, EARTH_RADIUS_METERS};
use crate::core::gis::tin_surface::TinSurfaceMesh;
use crate::core::gis::vector_layers::UrbanVectorLayerCache;
use crate::core::gis::world_index::WorldSpatialIndex;
use crate::views::universal_canvas::EarthBimLens;

mod compute_pass;
mod dirty_cache;
mod gpu_resilience;
mod mesh_builders;
mod osm_mesh;
mod studio_mesh_builders;
mod tile_pass;
pub use compute_pass::*;
pub use dirty_cache::*;
pub use gpu_resilience::*;
pub use mesh_builders::*;
pub use osm_mesh::*;
pub use studio_mesh_builders::*;
pub use tile_pass::*;

/// Compact GPU vertex layout (`56 bytes`, `14 x f32`) shared by Planetary and RTC Site WebGPU passes.
///
/// Zero texture coordinates or raster samplers are required: all lighting, ocean wave normals,
/// ambient occlusion, procedural building facades, sedimentary bedding, and hinge pulses are
/// synthesized analytically in pure WGSL.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GpuEarthVertex {
    pub pos: [f32; 3],
    pub normal: [f32; 3],
    pub color: [f32; 4],
    pub meta: [f32; 4],
}

/// CPU-prepared pure-vector mesh payload ready for GPU vertex/index upload.
#[derive(Debug, Clone, Default)]
pub struct GpuMeshPayload {
    pub vertices: Vec<GpuEarthVertex>,
    pub indices: Vec<u32>,
}

pub const SHADOW_MAP_SIZE: u32 = 2048;

const IDENTITY_4X4: [f32; 16] = [
    1.0, 0.0, 0.0, 0.0,
    0.0, 1.0, 0.0, 0.0,
    0.0, 0.0, 1.0, 0.0,
    0.0, 0.0, 0.0, 1.0,
];

/// Builds a texel-snapped column-major orthographic light view-projection matrix (`z_ndc in [0, 1]`)
/// in local RTC ENU meters for 2048x2048 hardware depth shadow mapping.
pub fn build_sun_shadow_ortho_mvp(
    sun_dir_site: [f32; 3],
    center_enu: [f32; 3],
    half_extent_m: f32,
) -> [f32; 16] {
    let dot3 = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let cross3 = |a: [f32; 3], b: [f32; 3]| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    let norm3 = |v: [f32; 3], fallback: [f32; 3]| {
        let l2 = dot3(v, v);
        if l2 > 1e-8 {
            let inv = 1.0 / l2.sqrt();
            [v[0] * inv, v[1] * inv, v[2] * inv]
        } else {
            fallback
        }
    };

    let mut l = norm3(sun_dir_site, [0.45, 0.35, 0.82]);
    if l[2] < 0.06 {
        l = norm3([l[0], l[1], 0.06], [0.45, 0.35, 0.82]);
    }
    let fwd = [-l[0], -l[1], -l[2]];
    let up_ref = if fwd[2].abs() < 0.96 {
        [0.0_f32, 0.0, 1.0]
    } else {
        [0.0_f32, 1.0, 0.0]
    };
    let right = norm3(cross3(fwd, up_ref), [1.0, 0.0, 0.0]);
    let up = norm3(cross3(right, fwd), [0.0, 1.0, 0.0]);

    let he = half_extent_m.clamp(30.0, 180.0);
    let texel_size = (2.0 * he) / (SHADOW_MAP_SIZE as f32);
    let cx = (dot3(center_enu, right) / texel_size).round() * texel_size;
    let cy = (dot3(center_enu, up) / texel_size).round() * texel_size;
    let cz = dot3(center_enu, fwd);
    let snapped_center = [
        right[0] * cx + up[0] * cy + fwd[0] * cz,
        right[1] * cx + up[1] * cy + fwd[1] * cz,
        right[2] * cx + up[2] * cy + fwd[2] * cz,
    ];

    let z_near = 1.0_f32;
    let z_far = he * 5.2;
    let dz = (z_far - z_near).max(1.0);
    let eye = [
        snapped_center[0] + l[0] * (he * 2.5),
        snapped_center[1] + l[1] * (he * 2.5),
        snapped_center[2] + l[2] * (he * 2.5),
    ];

    [
        right[0] / he,
        up[0] / he,
        fwd[0] / dz,
        0.0,
        right[1] / he,
        up[1] / he,
        fwd[1] / dz,
        0.0,
        right[2] / he,
        up[2] / he,
        fwd[2] / dz,
        0.0,
        -dot3(eye, right) / he,
        -dot3(eye, up) / he,
        (-dot3(eye, fwd) - z_near) / dz,
        1.0,
    ]
}

/// Double-precision-derived (`f64 -> f32` RTC) per-frame WebGPU camera & atmospheric uniforms (`NDC z in [0, 1]`).
#[derive(Debug, Clone, Copy)]
pub struct RtcCameraUniforms {
    pub planet_mvp: [f32; 16],
    pub site_mvp: [f32; 16],
    pub sun_dir_world: [f32; 3],
    pub sun_dir_site: [f32; 3],
    pub cam_eye_world: [f32; 3],
    pub cam_eye_site: [f32; 3],
    pub space_bg: [f32; 3],
    pub fog_color: [f32; 3],
    pub atmo_color: [f32; 3],
    pub fog_density: f32,
    pub time_secs: f32,
    pub night_mix: f32,
    pub golden_mix: f32,
    pub enable_lighting: f32,
    pub render_site_pass: bool,
    pub section_clip_enabled: bool,
    pub section_clip_terrain: bool,
    pub section_clip_min_enu: [f32; 3],
    pub section_clip_max_enu: [f32; 3],
    pub section_cut_rim_m: f32,
    pub shadow_light_vp: [f32; 16],
    pub shadow_enabled: bool,
    pub shadow_center_enu: [f32; 3],
    pub shadow_half_extent_m: f32,
    pub glazing_reflectivity: f32,
    pub sky_dome_intensity: f32,
    pub edge_outline_strength: f32,
}

impl RtcCameraUniforms {
    /// Computes exact `f64 -> f32` Planetary and Floating-Origin RTC WebGPU (`z in [0, 1]`) matrices
    /// matching `GlobeScreenTransform::project_lat_lon_elev` to sub-pixel precision (`< 0.05 px`).
    pub fn from_globe_xform(
        xform: &GlobeScreenTransform,
        theme: VectorEarthTheme,
        camera: &GlobeCamera,
        site_origin_lat_lon: (f64, f64),
        time_secs: f32,
        render_site_pass: bool,
    ) -> Self {
        let pal = theme.palette();
        let w = (xform.rect.width().max(1.0)) as f64;
        let h = (xform.rect.height().max(1.0)) as f64;
        let sx = (2.0 * xform.f_px) / w;
        let sy = (2.0 * xform.f_px) / h;

        let st = xform.tilt_rad.sin();
        let ct = xform.tilt_rad.cos();
        let d_surf = xform.d_surf;

        let rot_to_tilted = |v: [f64; 3]| -> [f64; 3] {
            let ph = xform.world_to_tangent_h_pub(v);
            [ph[0], ph[1] * ct + ph[2] * st, -ph[1] * st + ph[2] * ct]
        };

        // --- Pass 1: Planetary Globe MVP (unit sphere R = 1.0, WebGPU depth z in [0, 1]) ---
        let near_p = (d_surf * 0.02).clamp(1.0e-6, 0.25);
        let far_p = (d_surf + 2.4).max(near_p + 0.05);
        let a_p = far_p / (far_p - near_p);
        let b_p = (-far_p * near_p) / (far_p - near_p);

        let c0 = rot_to_tilted([1.0, 0.0, 0.0]);
        let c1 = rot_to_tilted([0.0, 1.0, 0.0]);
        let c2 = rot_to_tilted([0.0, 0.0, 1.0]);

        let planet_mvp: [f32; 16] = [
            // Col 0
            (sx * c0[0]) as f32,
            (sy * c0[1]) as f32,
            (-a_p * c0[2]) as f32,
            (-c0[2]) as f32,
            // Col 1
            (sx * c1[0]) as f32,
            (sy * c1[1]) as f32,
            (-a_p * c1[2]) as f32,
            (-c1[2]) as f32,
            // Col 2
            (sx * c2[0]) as f32,
            (sy * c2[1]) as f32,
            (-a_p * c2[2]) as f32,
            (-c2[2]) as f32,
            // Col 3
            0.0,
            (sy * (-st)) as f32,
            (a_p * (d_surf + ct) + b_p) as f32,
            (d_surf + ct) as f32,
        ];

        // --- Pass 2: Floating-Origin RTC Local Site MVP (WebGPU depth z in [0, 1]) ---
        let (slat_deg, slon_deg) = site_origin_lat_lon;
        let o_site = lat_lon_to_unit_sphere(slat_deg, slon_deg);
        let o_cam_target = lat_lon_to_unit_sphere(xform.center_lat_deg, xform.center_lon_deg);

        let lat0 = slat_deg.clamp(-89.999, 89.999).to_radians();
        let lon0 = slon_deg.to_radians();
        let east_w = [lon0.cos(), 0.0, -lon0.sin()];
        let north_w = [-lat0.sin() * lon0.sin(), lat0.cos(), -lat0.sin() * lon0.cos()];
        let up_w = o_site;

        let delta_o_m = [
            (o_site[0] - o_cam_target[0]) * EARTH_RADIUS_METERS,
            (o_site[1] - o_cam_target[1]) * EARTH_RADIUS_METERS,
            (o_site[2] - o_cam_target[2]) * EARTH_RADIUS_METERS,
        ];
        let t_site = rot_to_tilted(delta_o_m);
        let e_t = rot_to_tilted(east_w);
        let n_t = rot_to_tilted(north_w);
        let u_t = rot_to_tilted(up_w);

        let d_surf_m = d_surf * EARTH_RADIUS_METERS;
        let near_m = (d_surf_m * 0.012).clamp(0.4, 250.0);
        let far_m = (d_surf_m * 36.0).clamp(6_000.0, 160_000.0);
        let a_s = far_m / (far_m - near_m);
        let b_s = (-far_m * near_m) / (far_m - near_m);

        let site_mvp: [f32; 16] = [
            // Col 0 (East meters)
            (sx * e_t[0]) as f32,
            (sy * e_t[1]) as f32,
            (-a_s * e_t[2]) as f32,
            (-e_t[2]) as f32,
            // Col 1 (North meters)
            (sx * n_t[0]) as f32,
            (sy * n_t[1]) as f32,
            (-a_s * n_t[2]) as f32,
            (-n_t[2]) as f32,
            // Col 2 (Up meters)
            (sx * u_t[0]) as f32,
            (sy * u_t[1]) as f32,
            (-a_s * u_t[2]) as f32,
            (-u_t[2]) as f32,
            // Col 3 (Floating-Origin RTC translation in meters)
            (sx * t_site[0]) as f32,
            (sy * t_site[1]) as f32,
            (a_s * (d_surf_m - t_site[2]) + b_s) as f32,
            (d_surf_m - t_site[2]) as f32,
        ];

        let sun_w = xform.sun_dir_world;
        let sun_dir_world = [sun_w[0] as f32, sun_w[1] as f32, sun_w[2] as f32];
        let dot3 = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let sun_dir_site = if camera.sun_manual_override {
            camera.local_sun_dir_enu()
        } else {
            [
                dot3(sun_w, east_w) as f32,
                dot3(sun_w, north_w) as f32,
                dot3(sun_w, up_w) as f32,
            ]
        };

        let cam_dist = 1.0 + d_surf;
        let cam_eye_world = [
            (xform.cam_dir_world[0] * cam_dist) as f32,
            (xform.cam_dir_world[1] * cam_dist) as f32,
            (xform.cam_dir_world[2] * cam_dist) as f32,
        ];
        let eye_delta_m = [
            (xform.cam_dir_world[0] * cam_dist - o_site[0]) * EARTH_RADIUS_METERS,
            (xform.cam_dir_world[1] * cam_dist - o_site[1]) * EARTH_RADIUS_METERS,
            (xform.cam_dir_world[2] * cam_dist - o_site[2]) * EARTH_RADIUS_METERS,
        ];
        let cam_eye_site = [
            dot3(eye_delta_m, east_w) as f32,
            dot3(eye_delta_m, north_w) as f32,
            dot3(eye_delta_m, up_w) as f32,
        ];

        let local_sun_elev = if camera.sun_manual_override {
            sun_dir_site[2]
        } else {
            dot3(sun_w, o_cam_target) as f32
        };
        let night_base = if theme == VectorEarthTheme::NightTwin {
            0.88_f32
        } else {
            ((0.08 - local_sun_elev) / 0.30).clamp(0.0, 1.0)
        };
        let golden_mix = if theme == VectorEarthTheme::NightTwin {
            0.12_f32
        } else {
            (1.0 - ((local_sun_elev - 0.14).abs() / 0.24)).clamp(0.0, 1.0)
        };

        let c32_to_rgb = |c: Color32| [c.r() as f32 / 255.0, c.g() as f32 / 255.0, c.b() as f32 / 255.0];
        let base_fog = c32_to_rgb(pal.sky_horizon);
        let warm_fog = [0.82_f32, 0.46, 0.28];
        let night_fog = [0.035_f32, 0.055, 0.105];
        let mut fog_color = [
            base_fog[0] * (1.0 - golden_mix * 0.45) + warm_fog[0] * (golden_mix * 0.45),
            base_fog[1] * (1.0 - golden_mix * 0.45) + warm_fog[1] * (golden_mix * 0.45),
            base_fog[2] * (1.0 - golden_mix * 0.45) + warm_fog[2] * (golden_mix * 0.45),
        ];
        for i in 0..3 {
            fog_color[i] =
                fog_color[i] * (1.0 - night_base * 0.72) + night_fog[i] * (night_base * 0.72);
        }

        let fog_density = if xform.zoom_level >= 11.5 {
            (0.00018 / (d_surf_m as f32 / 600.0).clamp(0.35, 8.0)).clamp(0.000015, 0.00028)
        } else {
            0.0
        };

        Self {
            planet_mvp,
            site_mvp,
            sun_dir_world,
            sun_dir_site,
            cam_eye_world,
            cam_eye_site,
            space_bg: c32_to_rgb(pal.space_bg),
            fog_color,
            atmo_color: [
                pal.atmosphere_rgb[0] as f32 / 255.0,
                pal.atmosphere_rgb[1] as f32 / 255.0,
                pal.atmosphere_rgb[2] as f32 / 255.0,
            ],
            fog_density,
            time_secs,
            night_mix: night_base,
            golden_mix,
            enable_lighting: if camera.day_night_lighting { 1.0 } else { 0.0 },
            render_site_pass,
            section_clip_enabled: false,
            section_clip_terrain: false,
            section_clip_min_enu: [-30.0, -30.0, -10.0],
            section_clip_max_enu: [30.0, 30.0, 24.0],
            section_cut_rim_m: 0.14,
            shadow_light_vp: build_sun_shadow_ortho_mvp(sun_dir_site, [0.0, 0.0, 10.0], 64.0),
            shadow_enabled: true,
            shadow_center_enu: [0.0, 0.0, 10.0],
            shadow_half_extent_m: 64.0,
            glazing_reflectivity: camera.glazing_reflectivity.clamp(0.2, 2.0),
            sky_dome_intensity: camera.sky_dome_intensity.clamp(0.35, 1.8),
            edge_outline_strength: camera.edge_outline_strength.clamp(0.0, 1.0),
        }
    }

    /// Configures 3D hardware WGSL Section Box / Active Level Cut Plane clipping bounds (RTC ENU meters).
    pub fn with_section_box(
        mut self,
        section: &crate::views::universal_canvas::SectionBoxConfig,
    ) -> Self {
        let (lo, hi) = section.normalized_bounds();
        self.section_clip_enabled = section.enabled;
        self.section_clip_terrain = section.clip_terrain_and_city;
        self.section_clip_min_enu = lo;
        self.section_clip_max_enu = hi;
        self
    }

    /// Configures 2048x2048 hardware depth shadow mapping bounds around the active site/BIM focus.
    pub fn with_hardware_shadows(
        mut self,
        enabled: bool,
        center_enu: [f32; 3],
        half_extent_m: f32,
    ) -> Self {
        self.shadow_enabled = enabled;
        self.shadow_center_enu = center_enu;
        self.shadow_half_extent_m = half_extent_m.clamp(30.0, 180.0);
        self.shadow_light_vp = build_sun_shadow_ortho_mvp(
            self.sun_dir_site,
            center_enu,
            self.shadow_half_extent_m,
        );
        self
    }

    /// Projects a world unit-sphere point through `planet_mvp` into screen pixels.
    pub fn project_planet_to_screen(&self, p: [f32; 3], rect: Rect) -> Option<Pos2> {
        project_mvp_to_screen(&self.planet_mvp, p, rect, 1e-6).map(|(pos, _)| pos)
    }

    /// Returns normalized WebGPU clip depth `z_ndc` (`0.0..=1.0`) for Planetary pass verification.
    pub fn project_planet_ndc_z(&self, p: [f32; 3], rect: Rect) -> Option<f32> {
        project_mvp_to_screen(&self.planet_mvp, p, rect, 1e-6).map(|(_, z)| z)
    }

    /// Projects a local ENU site point (meters) through `site_mvp` into screen pixels.
    pub fn project_site_to_screen(&self, enu_m: [f32; 3], rect: Rect) -> Option<Pos2> {
        project_mvp_to_screen(&self.site_mvp, enu_m, rect, 1e-4).map(|(pos, _)| pos)
    }

    /// Returns normalized WebGPU clip depth `z_ndc` (`0.0..=1.0`) for RTC Site pass verification.
    pub fn project_site_ndc_z(&self, enu_m: [f32; 3], rect: Rect) -> Option<f32> {
        project_mvp_to_screen(&self.site_mvp, enu_m, rect, 1e-4).map(|(_, z)| z)
    }

    fn to_planet_pass_uniforms(&self) -> EarthPassUniforms {
        EarthPassUniforms {
            mvp: self.planet_mvp,
            sun_and_lit: [
                self.sun_dir_world[0],
                self.sun_dir_world[1],
                self.sun_dir_world[2],
                self.enable_lighting,
            ],
            eye_and_fog_d: [
                self.cam_eye_world[0],
                self.cam_eye_world[1],
                self.cam_eye_world[2],
                0.0,
            ],
            fog_and_time: [
                self.fog_color[0],
                self.fog_color[1],
                self.fog_color[2],
                self.time_secs,
            ],
            atmo_and_night: [
                self.atmo_color[0],
                self.atmo_color[1],
                self.atmo_color[2],
                self.night_mix,
            ],
            golden_pad: [
                self.golden_mix,
                self.glazing_reflectivity,
                self.sky_dome_intensity,
                self.edge_outline_strength,
            ],
            clip_min_and_mode: [0.0; 4],
            clip_max_and_band: [0.0; 4],
            light_vp: IDENTITY_4X4,
            shadow_params: [0.0, 0.0, 0.0, 1.0 / (SHADOW_MAP_SIZE as f32)],
        }
    }

    fn to_site_pass_uniforms(&self) -> EarthPassUniforms {
        let sun_elev_fade =
            ((self.sun_dir_site[2] - 0.06) / 0.14).clamp(0.0, 1.0) * (1.0 - self.night_mix * 0.85);
        let shadow_active = if self.shadow_enabled && self.enable_lighting > 0.5 && sun_elev_fade > 0.01
        {
            sun_elev_fade
        } else {
            0.0
        };
        let normal_bias_m = (self.shadow_half_extent_m / 64.0 * 0.11).clamp(0.06, 0.24);
        EarthPassUniforms {
            mvp: self.site_mvp,
            sun_and_lit: [
                self.sun_dir_site[0],
                self.sun_dir_site[1],
                self.sun_dir_site[2],
                self.enable_lighting,
            ],
            eye_and_fog_d: [
                self.cam_eye_site[0],
                self.cam_eye_site[1],
                self.cam_eye_site[2],
                self.fog_density,
            ],
            fog_and_time: [
                self.fog_color[0],
                self.fog_color[1],
                self.fog_color[2],
                self.time_secs,
            ],
            atmo_and_night: [
                self.atmo_color[0],
                self.atmo_color[1],
                self.atmo_color[2],
                self.night_mix,
            ],
            golden_pad: [
                self.golden_mix,
                self.glazing_reflectivity,
                self.sky_dome_intensity,
                self.edge_outline_strength,
            ],
            clip_min_and_mode: [
                self.section_clip_min_enu[0],
                self.section_clip_min_enu[1],
                self.section_clip_min_enu[2],
                if self.section_clip_enabled { 1.0 } else { 0.0 },
            ],
            clip_max_and_band: [
                self.section_clip_max_enu[0],
                self.section_clip_max_enu[1],
                self.section_clip_max_enu[2],
                self.section_cut_rim_m,
            ],
            light_vp: self.shadow_light_vp,
            shadow_params: [
                shadow_active,
                0.72,
                normal_bias_m,
                1.0 / (SHADOW_MAP_SIZE as f32),
            ],
        }
    }

    fn to_shadow_pass_uniforms(&self) -> ShadowPassUniforms {
        ShadowPassUniforms {
            light_vp: self.shadow_light_vp,
        }
    }

    fn to_site_unclipped_pass_uniforms(&self) -> EarthPassUniforms {
        let mut u = self.to_site_pass_uniforms();
        u.clip_min_and_mode = [0.0; 4];
        u.clip_max_and_band = [0.0; 4];
        u
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct ShadowPassUniforms {
    light_vp: [f32; 16],
}

fn project_mvp_to_screen(m: &[f32; 16], p: [f32; 3], rect: Rect, min_w: f32) -> Option<(Pos2, f32)> {
    let cx = m[0] * p[0] + m[4] * p[1] + m[8] * p[2] + m[12];
    let cy = m[1] * p[0] + m[5] * p[1] + m[9] * p[2] + m[13];
    let cz = m[2] * p[0] + m[6] * p[1] + m[10] * p[2] + m[14];
    let cw = m[3] * p[0] + m[7] * p[1] + m[11] * p[2] + m[15];
    if cw <= min_w {
        return None;
    }
    let ndc_x = cx / cw;
    let ndc_y = cy / cw;
    let ndc_z = cz / cw;
    Some((
        Pos2::new(
            rect.left() + (ndc_x * 0.5 + 0.5) * rect.width(),
            rect.top() + (0.5 - ndc_y * 0.5) * rect.height(),
        ),
        ndc_z,
    ))
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct EarthPassUniforms {
    mvp: [f32; 16],
    sun_and_lit: [f32; 4],
    eye_and_fog_d: [f32; 4],
    fog_and_time: [f32; 4],
    atmo_and_night: [f32; 4],
    golden_pad: [f32; 4],
    clip_min_and_mode: [f32; 4],
    clip_max_and_band: [f32; 4],
    light_vp: [f32; 16],
    shadow_params: [f32; 4],
}

fn struct_as_u8_slice<T: Copy>(val: &T) -> &[u8] {
    unsafe { std::slice::from_raw_parts((val as *const T) as *const u8, std::mem::size_of::<T>()) }
}

fn vertices_as_u8_slice(verts: &[GpuEarthVertex]) -> &[u8] {
    unsafe {
        std::slice::from_raw_parts(
            verts.as_ptr() as *const u8,
            std::mem::size_of_val(verts),
        )
    }
}

fn indices_as_u8_slice(indices: &[u32]) -> &[u8] {
    unsafe {
        std::slice::from_raw_parts(
            indices.as_ptr() as *const u8,
            std::mem::size_of_val(indices),
        )
    }
}

const SHADOW_DEPTH_WGSL: &str = r#"
struct ShadowPassUniforms {
    light_vp: mat4x4<f32>,
};

@group(0) @binding(0)
var<uniform> su: ShadowPassUniforms;

struct ShadowVertexIn {
    @location(0) pos: vec3<f32>,
};

@vertex
fn vs_shadow(v_in: ShadowVertexIn) -> @builtin(position) vec4<f32> {
    return su.light_vp * vec4<f32>(v_in.pos, 1.0);
}
"#;

const EARTH_WGSL: &str = r#"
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
var shadow_map: texture_depth_2d;
@group(0) @binding(2)
var shadow_sampler: sampler_comparison;

fn fresnel_schlick(cos_theta: f32, f0: vec3<f32>) -> vec3<f32> {
    let x = clamp(1.0 - cos_theta, 0.0, 1.0);
    let x2 = x * x;
    return f0 + (vec3<f32>(1.0) - f0) * (x2 * x2 * x);
}

fn distribution_ggx(ndoth: f32, roughness: f32) -> f32 {
    let a = roughness * roughness;
    let a2 = a * a;
    let d = ndoth * ndoth * (a2 - 1.0) + 1.0;
    return a2 / max(3.14159265 * d * d, 1e-5);
}

fn geometry_schlick_ggx(ndotx: f32, roughness: f32) -> f32 {
    let r = roughness + 1.0;
    let k = (r * r) * 0.125;
    return ndotx / max(ndotx * (1.0 - k) + k, 1e-5);
}

fn geometry_smith(ndotv: f32, ndotl: f32, roughness: f32) -> f32 {
    return geometry_schlick_ggx(ndotv, roughness) * geometry_schlick_ggx(ndotl, roughness);
}

fn eval_sky_ibl(
    dir: vec3<f32>,
    atmo: vec3<f32>,
    sun_dir: vec3<f32>,
    sun_tint: vec3<f32>,
    night: f32,
    gold: f32,
) -> vec3<f32> {
    let sky_int = clamp(u.golden_pad.z, 0.35, 1.8);
    let up_mix = clamp(dir.z * 0.5 + 0.5, 0.0, 1.0);
    let zenith = mix(vec3<f32>(0.20, 0.43, 0.76), atmo * 1.18, 0.40);
    let horizon = mix(atmo * 1.28, vec3<f32>(0.94, 0.62, 0.38), gold * 0.58);
    let ground_bounce = mix(vec3<f32>(0.22, 0.24, 0.27), vec3<f32>(0.07, 0.09, 0.14), night);
    var sky = mix(horizon, zenith, smoothstep(0.45, 0.96, up_mix));
    let wisp = 0.5 + 0.5 * sin(dir.x * 5.2 + dir.y * 4.1 + u.fog_and_time.w * 0.03)
        * cos(dir.y * 3.8 - dir.x * 2.9);
    let cloud_band = smoothstep(0.54, 0.92, wisp) * smoothstep(0.05, 0.42, dir.z) * (1.0 - night * 0.85);
    sky = mix(sky, mix(vec3<f32>(0.95, 0.97, 1.0), sun_tint, gold * 0.55), cloud_band * 0.24);
    sky = mix(ground_bounce, sky, smoothstep(0.24, 0.56, up_mix));
    let sun_dot = max(dot(dir, sun_dir), 0.0);
    let sun_aureole = pow(sun_dot, 10.0) * (1.0 - night * 0.82);
    let sun_disc = pow(sun_dot, 128.0) * (1.0 - night * 0.88);
    sky += sun_tint * (sun_aureole * 0.30 + sun_disc * 0.85);
    return sky * mix(1.0, 0.26, night) * sky_int;
}

fn eval_pbr_surface(
    albedo: vec3<f32>,
    n: vec3<f32>,
    v: vec3<f32>,
    l: vec3<f32>,
    roughness: f32,
    metallic: f32,
    ao: f32,
    sun_tint: vec3<f32>,
    atmo: vec3<f32>,
    night: f32,
    gold: f32,
    u_lit: f32,
    shadow_vis: f32,
) -> vec3<f32> {
    let ndotv = max(abs(dot(n, v)), 0.02);
    let ndotl = max(dot(n, l), 0.0);
    let hv = l + v;
    let h = select(n, normalize(hv), dot(hv, hv) > 1e-6);
    let ndoth = max(dot(n, h), 0.0);
    let hdotv = max(dot(h, v), 0.0);

    let r = clamp(roughness, 0.05, 0.98);
    let f0 = mix(vec3<f32>(0.04), albedo, metallic);
    let F = fresnel_schlick(hdotv, f0);
    let NDF = distribution_ggx(ndoth, r);
    let G = geometry_smith(ndotv, max(ndotl, 0.001), r);
    let spec_brdf = (NDF * G * F) / max(4.0 * ndotv * max(ndotl, 0.001), 0.001);
    let k_d = (vec3<f32>(1.0) - F) * (1.0 - metallic);

    let sun_rad = sun_tint * (1.58 * (1.0 - night * 0.84));
    let direct = (k_d * albedo * 0.31830988 + spec_brdf * (1.0 - r * 0.22)) * sun_rad * ndotl * shadow_vis;

    let irrad = eval_sky_ibl(n, atmo, l, sun_tint, night, gold);
    let env_refl = eval_sky_ibl(reflect(-v, n), atmo, l, sun_tint, night, gold);
    let fresnel_env = fresnel_schlick(ndotv, f0);
    let ambient = k_d * albedo * irrad * 0.78 + fresnel_env * env_refl * mix(0.72, 0.14, r);

    let lit_col = (direct + ambient) * ao;
    return mix(albedo * ao * 0.90, lit_col, u_lit);
}

fn sample_shadow_pcf(world_pos: vec3<f32>, n: vec3<f32>, l: vec3<f32>) -> f32 {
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

fn filmic_aces_soft(c: vec3<f32>) -> vec3<f32> {
    let x = max(c, vec3<f32>(0.0));
    let mapped = (x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14);
    return mix(x, clamp(mapped, vec3<f32>(0.0), vec3<f32>(1.0)), 0.58);
}

struct VertexIn {
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec4<f32>,
    @location(3) v_meta: vec4<f32>,
};

struct VertexOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec4<f32>,
    @location(3) v_meta: vec4<f32>,
    @location(4) cam_dist: f32,
};

@vertex
fn vs_main(v_in: VertexIn) -> VertexOut {
    var v_out: VertexOut;
    let clip = u.mvp * vec4<f32>(v_in.pos, 1.0);
    v_out.clip_pos = clip;
    v_out.world_pos = v_in.pos;
    v_out.normal = v_in.normal;
    v_out.color = v_in.color;
    v_out.v_meta = v_in.v_meta;
    v_out.cam_dist = max(clip.w, 0.0);
    return v_out;
}

@fragment
fn fs_main(f_in: VertexOut, @builtin(front_facing) is_front: bool) -> @location(0) vec4<f32> {
    let dn_x = dpdx(f_in.normal);
    let dn_y = dpdy(f_in.normal);
    let crease_raw = length(dn_x) + length(dn_y);
    var n = select(vec3<f32>(0.0, 0.0, 1.0), normalize(f_in.normal), dot(f_in.normal, f_in.normal) > 1e-8);
    let sun_raw = u.sun_and_lit.xyz;
    let l = select(vec3<f32>(0.0, 0.0, 1.0), normalize(sun_raw), dot(sun_raw, sun_raw) > 1e-8);
    let shadow_vis = sample_shadow_pcf(f_in.world_pos, n, l);

    let clip_active = u.clip_min_and_mode.w;
    var cut_rim = 0.0;
    if (clip_active > 0.5) {
        let cmin = u.clip_min_and_mode.xyz;
        let cmax = u.clip_max_and_band.xyz;
        let wp = f_in.world_pos;
        if (wp.x < cmin.x || wp.x > cmax.x || wp.y < cmin.y || wp.y > cmax.y || wp.z < cmin.z || wp.z > cmax.z) {
            discard;
        }
        let band = max(u.clip_max_and_band.w, 0.02);
        let d_min = min(wp.x - cmin.x, min(wp.y - cmin.y, wp.z - cmin.z));
        let d_max = min(cmax.x - wp.x, min(cmax.y - wp.y, cmax.z - wp.z));
        let d_edge = min(d_min, d_max);
        cut_rim = 1.0 - smoothstep(0.0, band, d_edge);
    }

    let view_raw = u.eye_and_fog_d.xyz - f_in.world_pos;
    let v = select(vec3<f32>(0.0, 0.0, 1.0), normalize(view_raw), dot(view_raw, view_raw) > 1e-8);

    let kind = f_in.v_meta.x;
    let height_m = f_in.v_meta.y;
    let ao = f_in.v_meta.z;
    let phase = f_in.v_meta.w;
    let u_time = u.fog_and_time.w;
    let u_night = u.atmo_and_night.w;
    let u_gold = u.golden_pad.x;
    let u_glaze_refl = clamp(u.golden_pad.y, 0.2, 2.0);
    let u_sky_int = clamp(u.golden_pad.z, 0.35, 1.8);
    let u_edge_outline = clamp(u.golden_pad.w, 0.0, 1.0);
    let u_lit = u.sun_and_lit.w;
    let u_fog_d = u.eye_and_fog_d.w;
    let u_fog_c = u.fog_and_time.xyz;
    let u_atmo = u.atmo_and_night.xyz;

    let wp_len = length(f_in.world_pos);
    let p_dir = select(vec3<f32>(0.0, 1.0, 0.0), f_in.world_pos / wp_len, wp_len > 1e-5);
    let is_planet_sphere = (wp_len > 0.994 && wp_len < 1.012)
        && (u_fog_d <= 0.000001)
        && (abs(dot(p_dir, n)) > 0.42);

    if (kind < 0.5) {
        let w1 = sin(f_in.world_pos.x * 58.0 + u_time * 1.15) * cos(f_in.world_pos.z * 54.0 - u_time * 0.85);
        let w2 = sin((f_in.world_pos.y * 74.0 + f_in.world_pos.x * 42.0) - u_time * 1.45);
        let ripple = n + vec3<f32>(w1 * 0.024, w2 * 0.020, (w1 - w2) * 0.020);
        n = normalize(ripple);
    }

    let ndotl = dot(n, l);
    let day_diffuse = smoothstep(-0.22, 0.85, ndotl);
    let min_amb = select(0.24, 0.36, kind < 1.5 && u_night < 0.45);
    let lit = mix(1.0, mix(min_amb, 1.0, day_diffuse), u_lit);
    let hemi = 0.84 + 0.16 * clamp(n.z * 0.5 + 0.5, 0.0, 1.0);
    let sun_tint = mix(vec3<f32>(1.0, 0.99, 0.96), vec3<f32>(1.0, 0.72, 0.44), u_gold * 0.75);
    let terminator_band = exp(-pow((ndotl + 0.01) * 7.2, 2.0)) * u_lit * (1.0 - u_night * 0.65);
    var col = f_in.color.rgb * sun_tint * lit * hemi * ao;
    var out_alpha = f_in.color.a;

    // Unified seamless spherical clouds across ocean AND land (trade-wind drift around spin axis Y)
    var planet_cloud = 0.0;
    if (is_planet_sphere && kind < 1.5) {
        let drift = u_time * 0.016;
        let cd = cos(drift);
        let sd = sin(drift);
        let q = vec3<f32>(p_dir.x * cd - p_dir.z * sd, p_dir.y, p_dir.x * sd + p_dir.z * cd);
        let cw1 = sin(q.x * 6.0 + q.z * 4.6) * cos(q.y * 7.2 - q.x * 3.0);
        let cw2 = sin(q.z * 11.4 - q.y * 8.0 + cw1 * 1.45) * cos(q.x * 9.5 + q.z * 6.2);
        let cw3 = sin((q.x + q.y) * 15.8 - q.z * 12.2 + cw2 * 0.85);
        let itcz = exp(-pow(q.y * 5.0, 2.0)) * 0.20;
        let storm = exp(-pow((abs(q.y) - 0.72) * 4.6, 2.0)) * 0.24;
        let c_fbm = cw1 * 0.48 + cw2 * 0.34 + cw3 * 0.18 + itcz + storm;
        planet_cloud = smoothstep(0.30, 0.80, c_fbm);
    }

    if (kind < 0.5) {
        let hv = l + v;
        let h = select(n, normalize(hv), dot(hv, hv) > 1e-8);
        let spec = pow(max(dot(n, h), 0.0), 46.0) * max(ndotl, 0.0) * 0.48;
        let fresnel = pow(max(1.0 - max(dot(n, v), 0.0), 0.0), 2.7);
        if (is_planet_sphere) {
            let abs_lat = abs(p_dir.y);
            let tropic = 1.0 - smoothstep(0.0, 0.68, abs_lat);
            let bathy = 0.5 + 0.5 * sin(p_dir.x * 9.0 + p_dir.z * 7.0) * cos(p_dir.y * 8.5);
            let polar_ice = smoothstep(0.895, 0.965, abs_lat + (bathy - 0.5) * 0.05);
            let base_luma = dot(f_in.color.rgb, vec3<f32>(0.299, 0.587, 0.114));
            let is_daylight_ocean = step(0.18, f_in.color.b - f_in.color.r) * step(base_luma, 0.58);
            col = mix(col, col * vec3<f32>(0.84, 1.12, 1.24), tropic * (0.28 + 0.18 * bathy) * is_daylight_ocean);
            col = mix(col, vec3<f32>(0.86, 0.93, 0.98) * max(lit, 0.35), polar_ice * (0.85 * is_daylight_ocean + 0.35 * (1.0 - is_daylight_ocean)));
            let cloud_lit = mix(vec3<f32>(0.22, 0.28, 0.40), vec3<f32>(0.97, 0.98, 1.0), smoothstep(-0.18, 0.45, ndotl));
            let cloud_alpha = planet_cloud * (0.42 * (1.0 - u_night * 0.62)) * (0.35 + 0.65 * max(day_diffuse, 0.25));
            col = mix(col + sun_tint * spec, cloud_lit, cloud_alpha);
            col += vec3<f32>(0.92, 0.44, 0.20) * (terminator_band * 0.16 * is_daylight_ocean);
            col += u_atmo * (fresnel * 0.68);
        } else {
            let tropic = 1.0 - smoothstep(0.0, 0.75, abs(f_in.world_pos.y));
            col = mix(col, col * vec3<f32>(0.88, 1.08, 1.18), tropic * 0.36);
            col = col + sun_tint * spec + u_atmo * (fresnel * 0.52);
        }
    } else if (kind > 1.5 && kind < 2.5) {
        // Update v0.9.3 (8/10): Architectural Walls & Urban Buildings with Stucco/Precast Micro-Grain, Ground AO & PBR Glazing
        let px = f_in.world_pos.x;
        let py = f_in.world_pos.y;
        let wall_grain = 0.96 + 0.04 * sin(px * 13.0 + py * 11.0) * cos(height_m * 7.5);
        let contact_ao = mix(0.68, 1.0, smoothstep(0.0, 1.8, height_m));
        let wall_albedo = f_in.color.rgb * wall_grain;
        let wall_pbr = eval_pbr_surface(
            wall_albedo,
            n,
            v,
            l,
            0.80,
            0.03,
            ao * contact_ao,
            sun_tint,
            u_atmo,
            u_night,
            u_gold,
            u_lit,
            shadow_vis,
        );

        let is_wall = 1.0 - step(0.85, abs(n.z));
        let story_v = fract(height_m / 3.4);
        let mullion_u = fract(phase / 2.6);
        let win_band = step(0.24, story_v) * step(story_v, 0.76) * step(0.18, mullion_u) * step(mullion_u, 0.82);
        let glass_mask = is_wall * win_band * step(1.5, height_m);
        let hv = l + v;
        let h = select(n, normalize(hv), dot(hv, hv) > 1e-8);
        let ndotv = max(abs(dot(n, v)), 0.05);
        let fresnel_g = fresnel_schlick(ndotv, vec3<f32>(0.04));
        let sky_refl = eval_sky_ibl(reflect(-v, n), u_atmo, l, sun_tint, u_night, u_gold);
        let spec_g = distribution_ggx(max(dot(n, h), 0.0), 0.065) * max(ndotl, 0.0) * 0.24 * u_glaze_refl * shadow_vis;
        let refl_weight = clamp((0.36 + fresnel_g.r * 0.56) * u_glaze_refl, 0.12, 0.96);
        let day_glass = mix(wall_pbr * 0.40, sky_refl, refl_weight) + sun_tint * spec_g;
        col = mix(wall_pbr, day_glass, glass_mask);
        let lit_hash = fract(sin(floor(height_m / 3.4) * 12.9898 + floor(phase / 2.6) * 78.233) * 43758.5453);
        let lit_on = step(0.38, lit_hash);
        let win_glow = mix(vec3<f32>(1.0, 0.84, 0.52), vec3<f32>(0.52, 0.88, 1.0), step(0.78, lit_hash));
        let night_strength = max(u_night, u_gold * 0.45);
        col = filmic_aces_soft(col + win_glow * (glass_mask * lit_on * night_strength * 0.82));
    } else if (kind >= 45.5) {
        // Update v0.9.5 (5/10): 3D Slab Deflection, Crack-Width & Punching-Shear b0 Contours
        let is_b0 = smoothstep(0.60, 0.95, phase);
        let ndotl_sl = max(abs(dot(n, l)), 0.28);
        let pulse = 0.94 + 0.06 * sin(u_time * 3.0 + f_in.world_pos.x * 0.6 + f_in.world_pos.y * 0.6);
        col = f_in.color.rgb * mix(0.88 + 0.18 * ndotl_sl, pulse * 1.12, is_b0);
        out_alpha = clamp(f_in.color.a, 0.22, 0.96);
    } else if (kind >= 44.5) {
        // Update v0.9.5 (3/10): 3D Structural Grid Lines & Parametric Level Datum Handles
        let is_pin = smoothstep(0.65, 0.95, phase);
        let ndotl_g = max(dot(n, l), 0.0);
        col = f_in.color.rgb * mix(1.0, 0.90 + 0.24 * ndotl_g, is_pin);
        out_alpha = clamp(f_in.color.a, 0.20, 0.96);
    } else if (kind >= 43.5) {
        // Update v0.9.5 (2/10): 3D Story Drift, Torsional Irregularity & Soft-Story Elevation Bands
        let rim_hi = smoothstep(0.60, 0.98, phase);
        let ndotl_d = max(abs(dot(n, l)), 0.22);
        let wave = 0.92 + 0.08 * sin(u_time * 2.8 - f_in.world_pos.z * 0.9 + phase * 3.0);
        col = f_in.color.rgb * mix(wave, 0.95 + 0.24 * ndotl_d, rim_hi);
        out_alpha = clamp(f_in.color.a, 0.18, 0.98);
    } else if (kind >= 42.5) {
        // Update v0.9.5 (1/10): 3D Structural Load Arrows (Gravity, Lateral & Custom Point/Line/Area Loads)
        let is_head = smoothstep(0.60, 0.95, phase);
        let ndotl_l = max(dot(n, l), 0.0);
        let pulse = 0.92 + 0.08 * sin(u_time * 3.2 + phase * 3.5);
        col = f_in.color.rgb * mix(pulse, 0.90 + 0.25 * ndotl_l, is_head);
        out_alpha = clamp(f_in.color.a, 0.20, 0.98);
    } else if (kind >= 41.5) {
        // Update v0.9.3.6 (6/10 -> v0.9.4): Interactive 3D Measurement Lines, Plumb Shafts & Polygon Area Fills
        let is_pin = smoothstep(0.65, 0.95, phase);
        let ndotl_m = max(dot(n, l), 0.0);
        let pulse = 0.94 + 0.06 * sin(u_time * 3.4 + phase * 3.0);
        col = f_in.color.rgb * mix(pulse, 0.90 + 0.24 * ndotl_m, is_pin);
        out_alpha = clamp(f_in.color.a, 0.12, 0.98);
    } else if (kind >= 40.5) {
        // Update v0.9.3.4 (4/10 -> v0.9.4): Interactive 3D Section-Box Wireframe Cage & 6 Face Handles
        let is_handle = smoothstep(0.65, 0.95, phase);
        let ndotl_s = max(dot(n, l), 0.0);
        let pulse = 0.92 + 0.08 * sin(u_time * 3.0 + phase * 4.0);
        col = f_in.color.rgb * mix(pulse, 0.86 + 0.26 * ndotl_s, is_handle);
        out_alpha = clamp(f_in.color.a, 0.10, 0.98);
    } else if (kind >= 39.5) {
        // Update v0.9.3.1 (1/10 -> v0.9.4): 3D WebGPU Structural Force Diagrams (BMD/SFD/AFD & Reactions)
        let edge_hi = smoothstep(0.55, 0.98, phase);
        let ndotv = max(abs(dot(n, v)), 0.18);
        let rim = pow(1.0 - ndotv, 1.35) * 0.30;
        let pulse = 0.92 + 0.08 * sin(u_time * 2.4 + f_in.world_pos.z * 1.4);
        col = f_in.color.rgb * mix(pulse + rim * 0.6, 1.18, edge_hi);
        out_alpha = clamp(mix(f_in.color.a, 0.95, edge_hi), 0.25, 0.96);
    } else if (kind >= 38.5) {
        // Update v0.9.3 (8/10) + v0.9.3.2 (2/10): Soft Sun-Projected Umbra/Penumbra Ground Contact AO
        let penumbra = smoothstep(0.0, 1.0, clamp(phase, 0.0, 1.0));
        col = vec3<f32>(0.04, 0.07, 0.14);
        out_alpha = f_in.color.a * penumbra * (1.0 - u_night * 0.86) * mix(0.25, 1.0, u_lit) * mix(1.0, 0.20, u.shadow_params.x);
    } else if (kind >= 37.5) {
        // Update v0.9.1.8 + v0.9.3 GGX PBR: 3D SNI 2847 Rebar Cages & Ribbed Metallic Specular Steel
        let rib = 0.88 + 0.12 * sin((f_in.world_pos.x + f_in.world_pos.y + f_in.world_pos.z) * 48.0);
        let pbr = eval_pbr_surface(
            f_in.color.rgb * rib,
            n,
            v,
            l,
            0.26,
            0.88,
            ao,
            sun_tint,
            u_atmo,
            u_night,
            u_gold,
            u_lit,
            shadow_vis,
        );
        col = filmic_aces_soft(pbr);
        out_alpha = 1.0;
    } else if (kind >= 36.5) {
        // Update v0.9.1.7 (7/10 -> v0.9.2): 3D Selection/Hover Halo & Interactive XYZ Translation Gizmo
        if (phase > 0.90) {
            col = f_in.color.rgb * (0.88 + 0.22 * max(ndotl, 0.0));
            out_alpha = f_in.color.a;
        } else {
            let pulse = 0.82 + 0.18 * sin(u_time * 3.6 + phase * 4.0);
            let ndotv = max(abs(dot(n, v)), 0.10);
            let rim = pow(1.0 - ndotv, 1.45) * 0.55;
            col = f_in.color.rgb * (pulse + rim);
            out_alpha = clamp(f_in.color.a + rim * 0.25, 0.22, 0.85);
        }
    } else if (kind >= 35.5) {
        // Update v0.9.1.5 (5/10 -> v0.9.2): 3D WebGPU Eigen-Fusion 4-Pillar Gatekeeper / Bottleneck / Convergence Halo
        let pulse = 0.76 + 0.28 * sin(u_time * 3.0 + phase * 2.5);
        let ndotv = max(abs(dot(n, v)), 0.12);
        let rim = pow(1.0 - ndotv, 1.55) * 0.48;
        col = f_in.color.rgb * (pulse + rim);
        out_alpha = f_in.color.a;
    } else if (kind >= 34.5) {
        // Update v0.9.1.3 + v0.9.3 GGX PBR: Architectural Metal Trim, Mullions, Doors, Railings & Standing-Seam Roofs
        let is_sloped_roof = step(0.20, abs(n.z)) * (1.0 - step(0.985, abs(n.z)));
        let seam = 0.92 + 0.08 * sin((f_in.world_pos.x + f_in.world_pos.y) * 16.0);
        let albedo = f_in.color.rgb * mix(1.0, seam, is_sloped_roof);
        let pbr = eval_pbr_surface(
            albedo,
            n,
            v,
            l,
            0.30,
            0.72,
            ao,
            sun_tint,
            u_atmo,
            u_night,
            u_gold,
            u_lit,
            shadow_vis,
        );
        col = filmic_aces_soft(pbr);
        out_alpha = f_in.color.a;
    } else if (kind >= 33.5) {
        // Update v0.9.1.3 + v0.9.3.9 GGX PBR: Physical Fresnel Reflective Glazing, Sky Dome IBL & Horizon Contrast
        let hv = l + v;
        let h = select(n, normalize(hv), dot(hv, hv) > 1e-8);
        let ndotv = max(abs(dot(n, v)), 0.04);
        let r_dir = reflect(-v, n);
        let fresnel = fresnel_schlick(ndotv, vec3<f32>(0.045, 0.055, 0.060));
        let sky_refl = eval_sky_ibl(r_dir, u_atmo, l, sun_tint, u_night, u_gold);
        let horizon_band = (1.0 - smoothstep(0.0, 0.16, abs(r_dir.z))) * (1.0 - u_night * 0.65);
        let refl_col = mix(sky_refl, mix(u_atmo * 1.15, sun_tint, u_gold * 0.45), horizon_band * 0.24);
        let sun_spec = distribution_ggx(max(dot(n, h), 0.0), 0.045) * max(ndotl, 0.0) * 0.34 * u_glaze_refl * shadow_vis;
        let floor_band = 0.90 + 0.10 * smoothstep(0.05, 0.35, fract(height_m / 3.4));
        let refl_mix = clamp((0.34 + fresnel.g * 0.58) * u_glaze_refl, 0.14, 0.96);
        let glass_base = mix(f_in.color.rgb * floor_band * 0.62, refl_col, refl_mix);
        let low_e_rim = vec3<f32>(0.76, 0.92, 1.0) * (fresnel * 0.14 * u_glaze_refl * u_sky_int);
        let night_strength = max(u_night, u_gold * 0.52);
        let interior_glow = vec3<f32>(1.0, 0.84, 0.54) * (night_strength * 0.44);
        col = filmic_aces_soft(glass_base + low_e_rim + sun_tint * sun_spec + interior_glow);
        out_alpha = clamp(f_in.color.a + fresnel.r * 0.34 * min(u_glaze_refl, 1.35), 0.42, 0.95);
    } else if (kind >= 32.5) {
        // Update v0.8.7.7 (7/10 -> v0.8.8): Pure Analytical WGSL Subsurface Urban Utilities & Underground X-Ray (0% raster)
        let speed = 2.6 + clamp(height_m, 0.0, 1.0) * 2.4;
        let pulse = 0.78 + 0.28 * sin(phase * 2.8 - u_time * speed);
        let ndotv = max(abs(dot(n, v)), 0.14);
        let rim = pow(1.0 - ndotv, 1.45) * 0.52;
        col = f_in.color.rgb * (pulse + rim);
        out_alpha = f_in.color.a;
    } else if (kind >= 31.5) {
        // Update v0.8.7.6 (6/10 -> v0.8.8): Pure Analytical WGSL 3D Clash Detection Beacons & Overlap Boxes (0% raster)
        let sev = clamp(height_m, 0.2, 1.0);
        let pulse = 0.72 + 0.36 * sin(u_time * (3.0 + sev * 4.5) + phase * 1.5);
        let ndotv = max(abs(dot(n, v)), 0.10);
        let rim = pow(1.0 - ndotv, 1.45) * 0.55;
        col = f_in.color.rgb * (pulse + rim);
        out_alpha = f_in.color.a;
    } else if (kind >= 30.5) {
        // Update v0.8.7.5 (5/10 -> v0.8.8): Pure Analytical WGSL 3D Building MEP Ducts, Pipes & Risers (0% raster)
        let flow_wave = 0.84 + 0.16 * sin(phase * 2.4 - u_time * 3.0);
        let ndotv = max(abs(dot(n, v)), 0.14);
        let rim = pow(1.0 - ndotv, 1.65) * 0.36;
        col = f_in.color.rgb * (0.76 + 0.24 * flow_wave + rim) * mix(0.65, 1.0, lit);
        out_alpha = f_in.color.a;
    } else if (kind >= 29.5) {
        // Update v0.8.6.9 (9/10 -> v0.8.7): Emissive City Traffic Headlights (height_m > 0.5) & Taillights
        let boost = 1.0 + max(u_night, u_gold * 0.65) * 0.85;
        let beam = select(vec3<f32>(1.0, 0.22, 0.18), vec3<f32>(1.0, 0.96, 0.80), height_m > 0.5);
        col = beam * boost;
        out_alpha = 0.96;
    } else if (kind >= 28.5) {
        // Update v0.8.6.5 (5/10 -> v0.8.7): Realistic Coastal Ocean & River Water Surface (0% raster)
        let depth_m = max(height_m, 0.0);
        let p2 = f_in.world_pos.xy;
        let w_a = sin(p2.x * 0.22 + p2.y * 0.14 - u_time * 1.45);
        let w_b = cos(p2.x * 0.16 - p2.y * 0.27 - u_time * 1.85);
        let w_c = sin(p2.x * 0.58 + p2.y * 0.49 + u_time * 2.55) * 0.45;
        let w_d = cos(p2.x * 0.94 - p2.y * 0.82 - u_time * 3.10) * 0.25;
        let wave_amp = mix(0.06, 0.13, smoothstep(0.3, 6.0, depth_m));
        let n_w = normalize(vec3<f32>(
            -(w_a * 0.36 + w_b * 0.24 + w_c) * wave_amp,
            -(w_b * 0.34 - w_a * 0.22 + w_d) * wave_amp,
            1.0
        ));
        let shallow_col = vec3<f32>(0.15, 0.72, 0.76);
        let deep_col = vec3<f32>(0.02, 0.13, 0.29);
        let absorb = exp(-depth_m * vec3<f32>(0.42, 0.15, 0.07));
        let water_body = mix(deep_col, shallow_col, absorb);

        let surf_wave = sin(depth_m * 6.8 - u_time * 2.35 + phase * 4.2 + w_a * 1.4);
        let surf_band = smoothstep(0.35, 0.92, surf_wave) * (1.0 - smoothstep(0.15, 2.2, depth_m));
        let shore_froth = (1.0 - smoothstep(0.02, 0.42, depth_m)) * (0.72 + 0.28 * sin(p2.x * 0.65 - u_time * 2.0));
        let crest_foam = smoothstep(0.74, 0.96, abs(w_a * w_b) + abs(w_c)) * smoothstep(2.0, 9.0, depth_m) * 0.20;
        let foam = clamp(surf_band * 0.85 + shore_froth + crest_foam, 0.0, 1.0);

        let ndotl_w = max(dot(n_w, l), 0.0);
        let hv_w = l + v;
        let h_w = select(n_w, normalize(hv_w), dot(hv_w, hv_w) > 1e-8);
        let spec_w = pow(max(dot(n_w, h_w), 0.0), 110.0) * ndotl_w * 0.95;
        let fresnel_w = 0.04 + 0.96 * pow(clamp(1.0 - max(dot(n_w, v), 0.0), 0.0, 1.0), 4.0);
        let day_sky = mix(u_atmo * 1.15, vec3<f32>(0.38, 0.66, 0.92), 0.35);
        let sky_refl = mix(day_sky, vec3<f32>(0.98, 0.64, 0.36), u_gold * 0.55) * (1.0 - u_night * 0.72);
        let w_lit = mix(1.0, 0.32 + 0.68 * ndotl_w, u_lit);
        var base_water = mix(water_body * sun_tint * w_lit, sky_refl, clamp(fresnel_w * 0.76, 0.0, 0.85));
        base_water += sun_tint * spec_w * (1.0 - foam * 0.60);
        let foam_col = vec3<f32>(0.93, 0.97, 0.99) * sun_tint * (0.45 + 0.55 * w_lit);
        col = mix(base_water, foam_col, foam);
        out_alpha = clamp(0.46 + depth_m * 0.12 + foam * 0.45, 0.48, 0.96);
    } else if (kind >= 27.5) {
        // Update v0.8.6.5 (5/10 -> v0.8.7): Realistic Procedural Biome & Stratified Rock Mountain Terrain (0% raster)
        let px = f_in.world_pos.x;
        let py = f_in.world_pos.y;
        let n1 = sin(px * 0.055 + cos(py * 0.048) * 1.3) * cos(py * 0.052 - sin(px * 0.041) * 1.1);
        let n2 = sin(px * 0.17 - py * 0.14 + n1 * 1.6) * cos(px * 0.13 + py * 0.19);
        let n3 = sin(px * 0.46 + py * 0.41) * 0.5;
        let fbm = clamp(0.5 + 0.30 * n1 + 0.15 * n2 + 0.08 * n3, 0.0, 1.0);

        let elev_j = height_m + (fbm - 0.5) * 4.2;
        let seabed = mix(vec3<f32>(0.08, 0.22, 0.24), vec3<f32>(0.74, 0.70, 0.52), smoothstep(-10.0, -0.2, height_m));
        let wet_sand = mix(vec3<f32>(0.58, 0.52, 0.38), vec3<f32>(0.84, 0.78, 0.58), smoothstep(-0.3, 0.8, height_m));
        let grass_col = mix(vec3<f32>(0.24, 0.50, 0.22), vec3<f32>(0.36, 0.60, 0.27), fbm);
        let forest_col = mix(vec3<f32>(0.11, 0.31, 0.15), vec3<f32>(0.19, 0.42, 0.20), fbm);
        let rock_high = mix(vec3<f32>(0.27, 0.28, 0.30), vec3<f32>(0.44, 0.42, 0.39), fbm);
        let snow_cap = vec3<f32>(0.88, 0.91, 0.95);

        var biome = seabed;
        biome = mix(biome, wet_sand, smoothstep(-0.4, 0.4, elev_j));
        biome = mix(biome, grass_col, smoothstep(2.0, 5.5, elev_j));
        biome = mix(biome, forest_col, smoothstep(14.0, 26.0, elev_j));
        biome = mix(biome, rock_high, smoothstep(42.0, 56.0, elev_j));
        let snow_mask = smoothstep(68.0, 80.0, elev_j) * (1.0 - smoothstep(0.20, 0.50, phase));
        biome = mix(biome, snow_cap, snow_mask);

        let strata = 0.80 + 0.20 * sin(height_m * 1.45 + n1 * 2.2);
        let cliff_rock = mix(vec3<f32>(0.30, 0.29, 0.28), vec3<f32>(0.46, 0.43, 0.39), fbm) * strata;
        let cliff_m = smoothstep(0.15, 0.42, phase);
        var albedo = mix(biome, cliff_rock, cliff_m);

        let contour_p = fract(height_m / 5.0);
        let contour_line = (smoothstep(0.0, 0.03, contour_p) - smoothstep(0.03, 0.07, contour_p)) * step(0.2, height_m);
        albedo = mix(albedo, albedo * 0.72, contour_line * 0.22);

        let rim_terr = pow(max(1.0 - max(dot(n, v), 0.0), 0.0), 3.6);
        let terr_shadow = mix(0.42, 1.0, shadow_vis);
        col = albedo * sun_tint * lit * terr_shadow * hemi * ao + u_atmo * (rim_terr * 0.10);
    } else if (kind >= 26.5) {
        // Update v0.8.6.4 (4/10 -> v0.8.7): Pure Analytical WGSL Interior Daylight Autonomy & Lux Grid (0% raster)
        let lux_n = clamp(height_m, 0.0, 1.0);
        let shimmer = 0.86 + 0.14 * sin(phase * 2.1 - u_time * (1.4 + lux_n * 1.8));
        let ndotv = max(abs(dot(n, v)), 0.18);
        let rim = pow(1.0 - ndotv, 1.50) * (0.24 + 0.28 * lux_n);
        col = f_in.color.rgb * (0.80 + 0.20 * shimmer + rim);
    } else if (kind >= 25.5) {
        // Update v0.8.6.1 (1/10 -> v0.8.7): Pure Analytical WGSL 3D Solar Irradiation, Shadow & OTTV Heatmap (0% raster)
        let heat = clamp(height_m, 0.0, 1.0);
        let solar_pulse = 0.82 + 0.18 * sin(phase * 1.7 - u_time * (1.8 + heat * 2.2));
        let ndotv = max(abs(dot(n, v)), 0.16);
        let rim = pow(1.0 - ndotv, 1.55) * (0.28 + 0.30 * heat);
        col = f_in.color.rgb * (0.76 + 0.24 * solar_pulse + rim);
    } else if (kind >= 24.5) {
        // Update v0.8.5.8 (8/10 -> v0.8.6): Pure Analytical WGSL Multi-Option Architectural Massing Explorer (0% raster)
        let tier_wave = 0.84 + 0.16 * sin(f_in.world_pos.z * 2.1 - u_time * 1.6);
        let ndotv = max(abs(dot(n, v)), 0.16);
        let rim = pow(1.0 - ndotv, 1.55) * 0.46;
        col = f_in.color.rgb * (0.76 + 0.24 * tier_wave + rim);
    } else if (kind >= 23.5) {
        // Update v0.8.5.7: Pure Analytical WGSL Spatial Program 3D Stacked & Packed Space Blocks (0% raster)
        let band = 0.86 + 0.14 * sin(f_in.world_pos.z * 1.9 + u_time * 1.4);
        let ndotv = max(abs(dot(n, v)), 0.16);
        let rim = pow(1.0 - ndotv, 1.55) * 0.42;
        col = f_in.color.rgb * (0.78 + 0.22 * band + rim);
    } else if (kind >= 22.5) {
        // Update v0.8.5.6: Pure Analytical WGSL Site Zoning Buildable Envelope & Sun Path (0% raster)
        let grid_z = 0.82 + 0.18 * sin(f_in.world_pos.z * 2.4 - u_time * 2.6);
        let ndotv = max(abs(dot(n, v)), 0.14);
        let rim = pow(1.0 - ndotv, 1.45) * 0.52;
        col = f_in.color.rgb * (0.76 + 0.24 * grid_z + rim);
    } else if (kind >= 21.5) {
        // Update v0.8.4.9: Pure Analytical WGSL 4D/5D/6D Construction Sequence & Crane (0% raster)
        let scan = 0.78 + 0.22 * sin(f_in.world_pos.z * 3.0 - u_time * 3.6);
        let ndotv = max(abs(dot(n, v)), 0.14);
        let rim = pow(1.0 - ndotv, 1.5) * 0.44;
        col = f_in.color.rgb * (0.74 + 0.26 * scan + rim);
    } else if (kind >= 20.5) {
        // Update v0.8.4.8: Pure Analytical WGSL Deep Foundation Pile Group & Winkler Springs (0% raster)
        let soil_wave = 0.76 + 0.24 * sin(f_in.world_pos.z * 2.2 - u_time * 3.2);
        let load_norm = clamp(height_m, 0.0, 1.0);
        let ndotv = max(abs(dot(n, v)), 0.14);
        let rim = pow(1.0 - ndotv, 1.5) * (0.40 + 0.30 * load_norm);
        col = f_in.color.rgb * (0.74 + 0.28 * soil_wave + rim);
    } else if (kind >= 19.5) {
        // Update v0.8.4.7: Pure Analytical WGSL Structural Reliability FORM/SORM Beta & Risk Beacons (0% raster)
        let pulse = 0.74 + 0.28 * sin(phase * 1.8 - u_time * 4.2);
        let risk = clamp(height_m, 0.0, 1.0);
        let ndotv = max(abs(dot(n, v)), 0.12);
        let rim = pow(1.0 - ndotv, 1.45) * (0.42 + 0.34 * risk);
        col = f_in.color.rgb * (0.72 + 0.30 * pulse + rim);
    } else if (kind >= 18.5) {
        // Update v0.8.4.6: Pure Analytical WGSL Composite Metal Deck & Shear Studs (0% raster)
        let deck_rib = 0.78 + 0.20 * sin(f_in.world_pos.x * 9.0 + u_time * 3.0);
        let ndotv = max(abs(dot(n, v)), 0.12);
        let rim = pow(1.0 - ndotv, 1.5) * 0.44;
        col = f_in.color.rgb * (0.74 + 0.28 * deck_rib + rim);
    } else if (kind >= 17.5) {
        // Update v0.8.4.5: Pure Analytical WGSL Post-Tensioned Tendon Drape & Anchorages (0% raster)
        let tension = 0.72 + 0.34 * smoothstep(0.20, 0.95, sin(phase * 1.5 - u_time * 4.8));
        let ndotv = max(abs(dot(n, v)), 0.12);
        let rim = pow(1.0 - ndotv, 1.5) * 0.48;
        col = f_in.color.rgb * (0.72 + 0.36 * tension + rim);
    } else if (kind >= 16.5) {
        // Update v0.8.4.4: Pure Analytical WGSL Steel Seismic Connection Plates, Bolts & Panel Zone (0% raster)
        let glint = 0.78 + 0.24 * sin(phase * 1.6 - u_time * 3.4);
        let dcr_norm = clamp(height_m, 0.0, 1.0);
        let ndotv = max(abs(dot(n, v)), 0.12);
        let rim = pow(1.0 - ndotv, 1.4) * (0.45 + 0.25 * dcr_norm);
        col = f_in.color.rgb * (0.74 + 0.30 * glint + rim);
    } else if (kind >= 15.5) {
        // Update v0.8.4.3: Pure Analytical WGSL Special RC Shear Wall SBE Zones & Diagonal X-Cage (0% raster)
        let cage = 0.76 + 0.24 * sin(phase * 1.4 - u_time * 3.8);
        let dcr_norm = clamp(height_m, 0.0, 1.0);
        let ndotv = max(abs(dot(n, v)), 0.12);
        let rim = pow(1.0 - ndotv, 1.6) * (0.38 + 0.22 * dcr_norm);
        col = f_in.color.rgb * (0.72 + 0.34 * cage + rim);
    } else if (kind >= 14.5) {
        // Update v0.8.4.2: Pure Analytical WGSL Wind Aeroelasticity Facade Pressure & Flow Vectors (0% raster)
        let flow = 0.72 + 0.34 * smoothstep(0.20, 0.95, sin(phase * 1.3 - u_time * 5.8));
        let p_norm = clamp(height_m, 0.0, 1.0);
        let ndotv = max(abs(dot(n, v)), 0.12);
        let rim = pow(1.0 - ndotv, 1.6) * (0.40 + 0.25 * p_norm);
        col = f_in.color.rgb * (0.68 + 0.42 * flow + rim);
    } else if (kind >= 13.5) {
        // Phase 84.1: Pure Analytical WGSL Seismic Base Isolator Pads, Moat Ring & FVD Dampers (0% raster)
        let osc = 0.78 + 0.24 * sin(u_time * 3.2 + phase * 1.2);
        let stress = clamp(height_m, 0.0, 1.0);
        let ndotv = max(abs(dot(n, v)), 0.12);
        let rim = pow(1.0 - ndotv, 1.6) * (0.42 + 0.20 * stress);
        col = f_in.color.rgb * (osc + rim);
    } else if (kind >= 12.5) {
        // Phase 84: Pure Analytical WGSL Extreme Events Blast Wavefront & Fire Thermal Plume (0% raster)
        let wave_ring = 0.70 + 0.38 * smoothstep(0.15, 0.95, sin(phase * 1.1 - u_time * 6.0));
        let heat = clamp(height_m, 0.0, 1.0);
        let flicker = 0.84 + 0.24 * sin(u_time * (3.5 + heat * 6.0) + f_in.world_pos.x * 0.7 + f_in.world_pos.z * 1.1);
        let ndotv = max(abs(dot(n, v)), 0.10);
        let rim = pow(1.0 - ndotv, 1.5) * 0.52;
        col = f_in.color.rgb * (wave_ring * 0.62 + flicker * 0.58 + rim);
    } else if (kind >= 11.5) {
        // Phase 83: Pure Analytical WGSL EigenFlow Woodbury P1->P2 Load-Path & Pushover Hinges (0% raster)
        let flow_wave = 0.72 + 0.36 * smoothstep(0.25, 0.95, sin(phase * 1.4 - u_time * 5.2));
        let sev = clamp(height_m, 0.0, 1.0);
        let pulse = 0.85 + 0.25 * sin(u_time * (2.8 + sev * 4.5) + f_in.world_pos.z * 0.8);
        let ndotv = max(abs(dot(n, v)), 0.10);
        let rim = pow(1.0 - ndotv, 1.6) * 0.48;
        col = f_in.color.rgb * (flow_wave * 0.65 + pulse * 0.55 + rim);
    } else if (kind >= 10.5) {
        // Phase 82: Pure Analytical WGSL Field QA/QC Pour-Strips, ITP Hold Pins & NCR Beacons (0% raster)
        let severity = clamp(height_m, 0.0, 1.0);
        let rate = 2.0 + severity * 4.5;
        let pulse = 0.80 + 0.20 * sin(u_time * rate + f_in.world_pos.z * 0.9);
        let ndotv = max(abs(dot(n, v)), 0.10);
        let rim = pow(1.0 - ndotv, 1.6) * 0.45;
        col = f_in.color.rgb * (0.92 + 0.35 * pulse + rim);
    } else if (kind >= 9.5) {
        // Phase 80: Pure Analytical WGSL District Risk Field Iso-Contour Heatmap (0% raster)
        let r_val = clamp(height_m, 0.0, 1.0);
        let contour_phase = fract(r_val * 8.0);
        let iso_line = smoothstep(0.0, 0.06, contour_phase) * smoothstep(0.12, 0.06, contour_phase);
        let pulse = 0.88 + 0.12 * sin(u_time * 2.2 - r_val * 5.0);
        let boost = mix(f_in.color.rgb * pulse, vec3<f32>(0.98, 0.99, 1.0), iso_line * 0.55);
        col = boost;
    } else if (kind >= 8.5) {
        // Phase 77: Autonomous Evacuation Corridors, Debris Cordons & Assembly Beacons
        let flow = 0.72 + 0.34 * smoothstep(0.35, 0.95, sin(phase * 0.65 - u_time * 4.5));
        let ndotv = max(abs(dot(n, v)), 0.12);
        let rim = pow(1.0 - ndotv, 1.8) * 0.38;
        col = f_in.color.rgb * (flow + rim);
    } else if (kind >= 7.5) {
        // Phase 76: Live SHM Sensor Beacons & Post-Earthquake ATC-20 Placard Shields
        let alarm_rate = 2.6 + f_in.v_meta.w * 5.2;
        let pulse = 0.72 + 0.28 * sin(u_time * alarm_rate + f_in.world_pos.z * 0.8);
        let ndotv = max(abs(dot(n, v)), 0.08);
        let rim = pow(1.0 - ndotv, 1.8) * 0.55;
        col = f_in.color.rgb * (0.95 + 0.45 * pulse + rim);
    } else if (kind >= 6.5) {
        // FEMA P-58 Per-Story Loss Halo Bands
        let band_pulse = 0.78 + 0.22 * sin(u_time * 2.4 + f_in.world_pos.z * 0.6);
        col = mix(col, f_in.color.rgb * 1.15, 0.45) * band_pulse;
    } else if (kind >= 5.5) {
        // Pulsing 3D Plastic Hinge Beacons & Ground-Motion Pulse Ring
        let pulse = 0.68 + 0.32 * sin(u_time * (3.2 + phase * 6.0));
        col = mix(col, f_in.color.rgb * 1.18, 0.55) * pulse;
    } else if (kind >= 4.5) {
        let wave = 0.5 + 0.5 * sin(f_in.world_pos.x * 1.8 + u_time * 1.6) * cos(f_in.world_pos.y * 1.6 - u_time * 1.2);
        col += vec3<f32>(0.08, 0.24, 0.32) * wave;
    } else if (kind >= 3.5 && kind < 4.5) {
        let bed = 0.88 + 0.12 * sin(f_in.world_pos.z * 7.5 + sin(f_in.world_pos.x * 0.45 + f_in.world_pos.y * 0.35) * 1.4);
        col *= bed;
    } else if (kind >= 2.5 && kind < 3.5) {
        // Update v0.9.3 (8/10): Structural Concrete Columns/Beams/Slabs & Coated Steel Members via Cook-Torrance GGX PBR
        let px = f_in.world_pos.x;
        let py = f_in.world_pos.y;
        let aggregate = 0.97 + 0.03 * sin(px * 19.0 + py * 17.0) * cos(f_in.world_pos.z * 14.0);
        let lift_p = fract(max(height_m, 0.0) / 1.2);
        let lift_seam = mix(0.92, 1.0, smoothstep(0.0, 0.05, lift_p));
        let contact_ao = mix(0.70, 1.0, smoothstep(0.0, 1.35, height_m));
        let max_c = max(f_in.color.r, max(f_in.color.g, f_in.color.b));
        let min_c = min(f_in.color.r, min(f_in.color.g, f_in.color.b));
        let is_coated_steel = smoothstep(0.18, 0.42, max_c - min_c);
        let rough = mix(0.78, 0.42, is_coated_steel);
        let metal = mix(0.03, 0.32, is_coated_steel);
        let pbr = eval_pbr_surface(
            f_in.color.rgb * aggregate * lift_seam,
            n,
            v,
            l,
            rough,
            metal,
            ao * contact_ao,
            sun_tint,
            u_atmo,
            u_night,
            u_gold,
            u_lit,
            shadow_vis,
        );
        col = filmic_aces_soft(pbr);
    } else if (kind < 1.5) {
        if (is_planet_sphere) {
            let abs_lat = abs(p_dir.y);
            let lon_rad = atan2(p_dir.x, p_dir.z);
            let n_fbm = sin(p_dir.x * 11.0 + p_dir.z * 9.5) * cos(p_dir.y * 12.5 - p_dir.x * 6.0);
            let n_fine = sin(p_dir.x * 29.0 - p_dir.y * 23.0 + p_dir.z * 26.0) * 0.5 + 0.5;
            let relief = 0.89 + 0.12 * n_fbm + 0.07 * (n_fine - 0.5);

            // Detect theme family purely from vertex base color (zero extra uniforms needed)
            let is_daylight_land = step(0.45, f_in.color.g) * step(f_in.color.r, f_in.color.g + 0.16) * (1.0 - step(0.78, f_in.color.r * f_in.color.g));
            let is_night_theme = step(dot(f_in.color.rgb, vec3<f32>(0.299, 0.587, 0.114)), 0.23);

            // Natural global biome gradient (tropical rainforest -> desert belt -> temperate -> tundra -> polar ice)
            let rainforest_k = 1.0 - smoothstep(0.06, 0.30, abs_lat + n_fbm * 0.04);
            let sahara_arabia = exp(-pow((lon_rad - 0.50) * 2.1, 2.0)) * step(0.10, p_dir.y);
            let outback = exp(-pow((lon_rad - 2.34) * 3.8, 2.0)) * step(p_dir.y, -0.18);
            let arid_lat = exp(-pow((abs_lat - 0.40) * 4.8, 2.0)) * clamp(0.32 + sahara_arabia * 0.85 + outback * 0.80 + n_fbm * 0.18, 0.0, 1.0);
            let boreal_k = smoothstep(0.58, 0.82, abs_lat + n_fbm * 0.04);
            let snow_k = smoothstep(0.84, 0.94, abs_lat + n_fbm * 0.045);

            var biome_col = vec3<f32>(0.28, 0.54, 0.28);
            biome_col = mix(biome_col, vec3<f32>(0.14, 0.43, 0.21), rainforest_k * 0.85);
            biome_col = mix(biome_col, vec3<f32>(0.76, 0.65, 0.44), arid_lat * 0.82);
            biome_col = mix(biome_col, vec3<f32>(0.36, 0.44, 0.33), boreal_k * 0.72);
            biome_col = mix(biome_col, vec3<f32>(0.90, 0.94, 0.98), snow_k);

            let themed_land = mix(col, biome_col * sun_tint * lit * hemi * ao, is_daylight_land * 0.92);
            col = themed_land * relief;

            // Golden nocturnal city lights across inhabited latitudes on the dark hemisphere
            let dark_k = max(smoothstep(0.08, -0.22, ndotl) * u_lit, is_night_theme * 0.92);
            let inhabited_lat = (1.0 - smoothstep(0.62, 0.88, abs_lat)) * step(snow_k, 0.25);
            let cell_u = floor((lon_rad + 3.14159265) * 42.0);
            let cell_v = floor((p_dir.y + 1.0) * 42.0);
            let city_h = fract(sin(cell_u * 12.9898 + cell_v * 78.233) * 43758.5453);
            let cluster = smoothstep(0.15, 0.85, sin(lon_rad * 7.0 + p_dir.y * 9.0) * cos(lon_rad * 5.0 - p_dir.y * 11.0) * 0.5 + 0.5);
            let city_dot = smoothstep(0.84, 0.985, city_h) * cluster * inhabited_lat * dark_k;
            col += vec3<f32>(1.0, 0.78, 0.38) * (city_dot * (0.85 + 0.30 * is_night_theme));

            // Seamless swirling clouds matching the ocean shader
            let cloud_lit = mix(vec3<f32>(0.22, 0.28, 0.40), vec3<f32>(0.97, 0.98, 1.0), smoothstep(-0.18, 0.45, ndotl));
            let cloud_alpha = planet_cloud * (0.36 * (1.0 - u_night * 0.62)) * (0.35 + 0.65 * max(day_diffuse, 0.25));
            col = mix(col, cloud_lit, cloud_alpha);

            // Twilight Rayleigh terminator glow + atmospheric Fresnel limb scatter
            let fresnel = pow(max(1.0 - max(dot(n, v), 0.0), 0.0), 3.0);
            col += vec3<f32>(0.94, 0.45, 0.20) * (terminator_band * 0.20 * (1.0 - is_night_theme * 0.7));
            col += u_atmo * (fresnel * 0.36);
        } else {
            let relief = 0.91 + 0.14 * sin(f_in.world_pos.x * 24.0) * cos(f_in.world_pos.z * 22.0);
            let fresnel = pow(max(1.0 - max(dot(n, v), 0.0), 0.0), 3.2);
            let ground_shadow = mix(0.42, 1.0, shadow_vis);
            col = col * relief * ground_shadow + u_atmo * (fresnel * 0.22);
        }
    }

    if (u_edge_outline > 0.01 && is_front && ((kind > 1.5 && kind < 3.5) || (kind >= 33.5 && kind < 38.5))) {
        let crease = smoothstep(0.14, 0.62, crease_raw);
        let silhouette = pow(1.0 - max(abs(dot(n, v)), 0.0), 4.5) * 0.24;
        let edge_k = clamp((crease * 0.88 + silhouette) * u_edge_outline, 0.0, 0.76);
        let ink_col = mix(vec3<f32>(0.05, 0.06, 0.08), vec3<f32>(0.02, 0.03, 0.05), u_night);
        col = mix(col, ink_col, edge_k);
    }

    if (u_fog_d > 0.0) {
        let h_atten = exp(-clamp(f_in.world_pos.z * 0.008, 0.0, 1.6));
        let fog_f = (1.0 - exp(-f_in.cam_dist * u_fog_d)) * mix(0.45, 1.0, h_atten);
        let mie = pow(max(dot(-v, l), 0.0), 6.0) * (1.0 - u_night * 0.78);
        let aerial_col = u_fog_c + sun_tint * (mie * 0.22);
        col = mix(col, aerial_col, clamp(fog_f, 0.0, 0.84));
    }

    if (clip_active > 0.5 && !is_front && dot(n, v) < -0.02 && ((kind > 1.5 && kind < 3.5) || (kind >= 34.5 && kind < 35.5))) {
        // Update v0.9.3.4 (4/10 -> v0.9.4): Architectural Cut-Section Diagonal Hatch Fill on Clipped Interior Backfaces
        let hp = fract((f_in.world_pos.x + f_in.world_pos.y + f_in.world_pos.z) * 4.5);
        let hatch = smoothstep(0.0, 0.12, hp) * (1.0 - smoothstep(0.18, 0.30, hp));
        let poche = vec3<f32>(0.16, 0.22, 0.28);
        let hatch_col = vec3<f32>(0.32, 0.84, 0.94);
        col = mix(poche, hatch_col, hatch * 0.72);
    }

    if (cut_rim > 0.001) {
        let cut_col = vec3<f32>(0.22, 0.88, 0.96);
        col = mix(col, cut_col, cut_rim * 0.72);
    }

    return vec4<f32>(clamp(col, vec3<f32>(0.0), vec3<f32>(1.0)), out_alpha);
}
"#;

const COMPOSITE_WGSL: &str = r#"
@group(0) @binding(0) var earth_color_tex: texture_2d<f32>;
@group(0) @binding(1) var earth_sampler: sampler;

struct CompositeOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_composite(@builtin(vertex_index) vid: u32) -> CompositeOut {
    let x = f32((vid & 1u) << 2u) - 1.0;
    let y = f32((vid & 2u) << 1u) - 1.0;
    var c_out: CompositeOut;
    c_out.pos = vec4<f32>(x, y, 0.0, 1.0);
    c_out.uv = vec2<f32>((x + 1.0) * 0.5, (1.0 - y) * 0.5);
    return c_out;
}

@fragment
fn fs_composite(c_in: CompositeOut) -> @location(0) vec4<f32> {
    return textureSample(earth_color_tex, earth_sampler, c_in.uv);
}
"#;

struct GpuMeshSlot {
    vertex_buffer: Option<wgpu::Buffer>,
    index_buffer: Option<wgpu::Buffer>,
    vertex_capacity: u64,
    index_capacity: u64,
    index_count: u32,
    revision_uploaded: u64,
}

impl Default for GpuMeshSlot {
    fn default() -> Self {
        Self {
            vertex_buffer: None,
            index_buffer: None,
            vertex_capacity: 0,
            index_capacity: 0,
            index_count: 0,
            revision_uploaded: 0,
        }
    }
}

impl GpuMeshSlot {
    fn upload(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        label: &str,
        rev: u64,
        mesh: &GpuMeshPayload,
    ) {
        self.revision_uploaded = rev;
        if mesh.vertices.is_empty() || mesh.indices.is_empty() {
            self.index_count = 0;
            return;
        }
        let v_bytes = vertices_as_u8_slice(&mesh.vertices);
        let i_bytes = indices_as_u8_slice(&mesh.indices);
        let v_size = (v_bytes.len() as u64).max(64);
        let i_size = (i_bytes.len() as u64).max(64);

        if self.vertex_buffer.is_none() || v_size > self.vertex_capacity {
            let cap = v_size.next_power_of_two().max(256);
            self.vertex_buffer = Some(device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size: cap,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
            self.vertex_capacity = cap;
        }
        if self.index_buffer.is_none() || i_size > self.index_capacity {
            let cap = i_size.next_power_of_two().max(256);
            self.index_buffer = Some(device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size: cap,
                usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
            self.index_capacity = cap;
        }
        if let Some(ref vb) = self.vertex_buffer {
            queue.write_buffer(vb, 0, v_bytes);
        }
        if let Some(ref ib) = self.index_buffer {
            queue.write_buffer(ib, 0, i_bytes);
        }
        self.index_count = mesh.indices.len() as u32;
    }

    fn draw(&self, render_pass: &mut wgpu::RenderPass<'_>) {
        if self.index_count == 0 {
            return;
        }
        if let (Some(vb), Some(ib)) = (&self.vertex_buffer, &self.index_buffer) {
            render_pass.set_vertex_buffer(0, vb.slice(..));
            render_pass.set_index_buffer(ib.slice(..), wgpu::IndexFormat::Uint32);
            render_pass.draw_indexed(0..self.index_count, 0, 0..1);
        }
    }
}

struct GpuTileMeshSlot {
    vertex_buffer: Option<wgpu::Buffer>,
    index_buffer: Option<wgpu::Buffer>,
    vertex_capacity: u64,
    index_capacity: u64,
    index_count: u32,
    revision_uploaded: u64,
}

impl Default for GpuTileMeshSlot {
    fn default() -> Self {
        Self {
            vertex_buffer: None,
            index_buffer: None,
            vertex_capacity: 0,
            index_capacity: 0,
            index_count: 0,
            revision_uploaded: 0,
        }
    }
}

impl GpuTileMeshSlot {
    fn upload(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        label: &str,
        rev: u64,
        mesh: &EarthTileMeshPayload,
    ) {
        self.revision_uploaded = rev;
        if mesh.vertices.is_empty() || mesh.indices.is_empty() {
            self.index_count = 0;
            return;
        }
        let v_bytes = unsafe {
            std::slice::from_raw_parts(
                mesh.vertices.as_ptr() as *const u8,
                std::mem::size_of_val(mesh.vertices.as_slice()),
            )
        };
        let i_bytes = indices_as_u8_slice(&mesh.indices);
        let v_size = (v_bytes.len() as u64).max(64);
        let i_size = (i_bytes.len() as u64).max(64);

        if self.vertex_buffer.is_none() || v_size > self.vertex_capacity {
            let cap = v_size.next_power_of_two().max(256);
            self.vertex_buffer = Some(device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size: cap,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
            self.vertex_capacity = cap;
        }
        if self.index_buffer.is_none() || i_size > self.index_capacity {
            let cap = i_size.next_power_of_two().max(256);
            self.index_buffer = Some(device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size: cap,
                usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
            self.index_capacity = cap;
        }
        if let Some(ref vb) = self.vertex_buffer {
            queue.write_buffer(vb, 0, v_bytes);
        }
        if let Some(ref ib) = self.index_buffer {
            queue.write_buffer(ib, 0, i_bytes);
        }
        self.index_count = mesh.indices.len() as u32;
    }

    fn draw(&self, render_pass: &mut wgpu::RenderPass<'_>) {
        if self.index_count == 0 {
            return;
        }
        if let (Some(vb), Some(ib)) = (&self.vertex_buffer, &self.index_buffer) {
            render_pass.set_vertex_buffer(0, vb.slice(..));
            render_pass.set_index_buffer(ib.slice(..), wgpu::IndexFormat::Uint32);
            render_pass.draw_indexed(0..self.index_count, 0, 0..1);
        }
    }
}

struct OffscreenEarthTargets {
    size: [u32; 2],
    _color_tex: wgpu::Texture,
    color_view: wgpu::TextureView,
    _depth_tex: wgpu::Texture,
    depth_view: wgpu::TextureView,
    composite_bg: wgpu::BindGroup,
}

/// GPU pipelines, uniform bind groups, offscreen depth/color targets, and reusable vertex/index buffers
/// stored inside `egui_wgpu::CallbackResources`.
pub struct WebGpuEarthResources {
    target_format: wgpu::TextureFormat,
    opaque_pipeline: wgpu::RenderPipeline,
    translucent_pipeline: wgpu::RenderPipeline,
    xray_pipeline: wgpu::RenderPipeline,
    composite_pipeline: wgpu::RenderPipeline,
    composite_bgl: wgpu::BindGroupLayout,
    composite_sampler: wgpu::Sampler,
    targets: Option<OffscreenEarthTargets>,
    rendered_this_frame: bool,
    planet_uniform_buf: wgpu::Buffer,
    site_uniform_buf: wgpu::Buffer,
    site_unclipped_uniform_buf: wgpu::Buffer,
    planet_bind_group: wgpu::BindGroup,
    site_bind_group: wgpu::BindGroup,
    site_unclipped_bind_group: wgpu::BindGroup,
    split_terrain_clip: bool,
    planet_theme_uploaded: Option<VectorEarthTheme>,
    planet: GpuMeshSlot,
    site: GpuMeshSlot,
    tile_pipeline: wgpu::RenderPipeline,
    _tile_atlas_tex: wgpu::Texture,
    planet_tile_bind_group: wgpu::BindGroup,
    site_tile_bind_group: wgpu::BindGroup,
    planet_tiles: GpuTileMeshSlot,
    site_tiles: GpuTileMeshSlot,
    live_osm: GpuMeshSlot,
    bim: GpuMeshSlot,
    rebar_cages: GpuMeshSlot,
    concrete_xray_mode: bool,
    hinges: GpuMeshSlot,
    subsurface: GpuMeshSlot,
    portfolio: GpuMeshSlot,
    hazard: GpuMeshSlot,
    fragility_loss: GpuMeshSlot,
    shm_triage: GpuMeshSlot,
    evacuation: GpuMeshSlot,
    risk_heatmap: GpuMeshSlot,
    field_qaqc: GpuMeshSlot,
    eigenflow: GpuMeshSlot,
    eigen_fusion: GpuMeshSlot,
    direct_manip: GpuMeshSlot,
    extreme_events: GpuMeshSlot,
    isolation: GpuMeshSlot,
    wind_aero: GpuMeshSlot,
    shear_wall: GpuMeshSlot,
    steel_connection: GpuMeshSlot,
    prestress: GpuMeshSlot,
    composite_deck: GpuMeshSlot,
    reliability_form: GpuMeshSlot,
    deep_foundation: GpuMeshSlot,
    construction_lca: GpuMeshSlot,
    zoning_envelope: GpuMeshSlot,
    spatial_program: GpuMeshSlot,
    massing_study: GpuMeshSlot,
    solar_envelope: GpuMeshSlot,
    daylight_interior: GpuMeshSlot,
    mep_systems: GpuMeshSlot,
    clash_guardrail: GpuMeshSlot,
    urban_utilities: GpuMeshSlot,
    urban_utilities_xray: bool,
    water_surface: GpuMeshSlot,
    city_ambience: GpuMeshSlot,
    bim_shadows: GpuMeshSlot,
    force_diagrams: GpuMeshSlot,
    load_arrows: GpuMeshSlot,
    story_drift: GpuMeshSlot,
    grid_datum: GpuMeshSlot,
    slab_audit: GpuMeshSlot,
    section_box_gizmo: GpuMeshSlot,
    measure_3d: GpuMeshSlot,
    shadow_pipeline: wgpu::RenderPipeline,
    _shadow_tex: wgpu::Texture,
    shadow_view: wgpu::TextureView,
    _shadow_sampler: wgpu::Sampler,
    shadow_uniform_buf: wgpu::Buffer,
    shadow_bind_group: wgpu::BindGroup,
    hardware_shadows_enabled: bool,
    hazard_compute: GpuHazardParticlePipeline,
}

impl WebGpuEarthResources {
    pub(crate) fn new(device: &wgpu::Device, target_format: wgpu::TextureFormat) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("eigengraph_webgpu_earth_wgsl"),
            source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(EARTH_WGSL)),
        });

        let uniform_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("eigengraph_earth_uniform_bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: NonZeroU64::new(
                            std::mem::size_of::<EarthPassUniforms>() as u64
                        ),
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Depth,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison),
                    count: None,
                },
            ],
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("eigengraph_earth_pipeline_layout"),
            bind_group_layouts: &[Some(&uniform_bgl)],
            immediate_size: 0,
        });

        let vertex_layout = wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<GpuEarthVertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &wgpu::vertex_attr_array![
                0 => Float32x3,
                1 => Float32x3,
                2 => Float32x4,
                3 => Float32x4
            ],
        };

        // Always use Depth24PlusStencil8 with explicit depth_ops & stencil_ops on our offscreen pass
        // so wgpu 30's WebGPU backend emits `stencilReadOnly: false` (valid under W3C WebGPU spec).
        let depth_format = wgpu::TextureFormat::Depth24PlusStencil8;
        let build_pipeline = |label: &str, depth_write: bool, depth_compare: wgpu::CompareFunction| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: Some("vs_main"),
                    buffers: &[Some(vertex_layout.clone())],
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some("fs_main"),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: target_format,
                        blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                }),
                primitive: wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleList,
                    cull_mode: None,
                    ..Default::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: depth_format,
                    depth_write_enabled: Some(depth_write),
                    depth_compare: Some(depth_compare),
                    stencil: wgpu::StencilState::default(),
                    bias: wgpu::DepthBiasState::default(),
                }),
                multisample: wgpu::MultisampleState {
                    count: 1,
                    mask: !0,
                    alpha_to_coverage_enabled: false,
                },
                multiview_mask: None,
                cache: None,
            })
        };

        let opaque_pipeline = build_pipeline(
            "eigengraph_earth_opaque",
            true,
            wgpu::CompareFunction::LessEqual,
        );
        let translucent_pipeline = build_pipeline(
            "eigengraph_earth_translucent",
            false,
            wgpu::CompareFunction::LessEqual,
        );
        let xray_pipeline = build_pipeline(
            "eigengraph_earth_xray",
            false,
            wgpu::CompareFunction::Always,
        );

        let shadow_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("eigengraph_earth_shadow_depth_wgsl"),
            source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(SHADOW_DEPTH_WGSL)),
        });
        let shadow_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("eigengraph_earth_shadow_bgl"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: NonZeroU64::new(
                        std::mem::size_of::<ShadowPassUniforms>() as u64
                    ),
                },
                count: None,
            }],
        });
        let shadow_pipeline_layout =
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("eigengraph_earth_shadow_pipeline_layout"),
                bind_group_layouts: &[Some(&shadow_bgl)],
                immediate_size: 0,
            });
        let shadow_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("eigengraph_earth_shadow_depth"),
            layout: Some(&shadow_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shadow_module,
                entry_point: Some("vs_shadow"),
                buffers: &[Some(vertex_layout.clone())],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: None,
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::LessEqual),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState {
                    constant: 2,
                    slope_scale: 1.8,
                    clamp: 0.0,
                },
            }),
            multisample: wgpu::MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview_mask: None,
            cache: None,
        });
        let shadow_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("eigengraph_earth_shadow_depth_tex"),
            size: wgpu::Extent3d {
                width: SHADOW_MAP_SIZE,
                height: SHADOW_MAP_SIZE,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let shadow_view = shadow_tex.create_view(&wgpu::TextureViewDescriptor::default());
        let shadow_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("eigengraph_earth_shadow_pcf_sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..Default::default()
        });
        let shadow_uniform_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("eigengraph_shadow_uniforms"),
            size: std::mem::size_of::<ShadowPassUniforms>() as wgpu::BufferAddress,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: true,
        });
        {
            let init_su = ShadowPassUniforms {
                light_vp: build_sun_shadow_ortho_mvp([0.45, 0.35, 0.82], [0.0, 0.0, 10.0], 64.0),
            };
            if let Ok(mut view) = shadow_uniform_buf.slice(..).get_mapped_range_mut() {
                view.copy_from_slice(struct_as_u8_slice(&init_su));
            }
        }
        shadow_uniform_buf.unmap();
        let shadow_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("eigengraph_shadow_bg"),
            layout: &shadow_bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: shadow_uniform_buf.as_entire_binding(),
            }],
        });

        let composite_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("eigengraph_earth_composite_wgsl"),
            source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(COMPOSITE_WGSL)),
        });
        let composite_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("eigengraph_earth_composite_bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let composite_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("eigengraph_earth_composite_layout"),
            bind_group_layouts: &[Some(&composite_bgl)],
            immediate_size: 0,
        });
        let composite_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("eigengraph_earth_composite_pipeline"),
            layout: Some(&composite_layout),
            vertex: wgpu::VertexState {
                module: &composite_module,
                entry_point: Some("vs_composite"),
                buffers: &[],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &composite_module,
                entry_point: Some("fs_composite"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: target_format,
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview_mask: None,
            cache: None,
        });
        let composite_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("eigengraph_earth_composite_sampler"),
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });

        let u_size = std::mem::size_of::<EarthPassUniforms>() as wgpu::BufferAddress;
        let planet_uniform_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("eigengraph_planet_uniforms"),
            size: u_size,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let site_uniform_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("eigengraph_site_uniforms"),
            size: u_size,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let site_unclipped_uniform_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("eigengraph_site_unclipped_uniforms"),
            size: u_size,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let make_bg = |label: &str, buf: &wgpu::Buffer| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some(label),
                layout: &uniform_bgl,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: buf.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(&shadow_view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::Sampler(&shadow_sampler),
                    },
                ],
            })
        };
        let planet_bind_group = make_bg("eigengraph_planet_bg", &planet_uniform_buf);
        let site_bind_group = make_bg("eigengraph_site_bg", &site_uniform_buf);
        let site_unclipped_bind_group =
            make_bg("eigengraph_site_unclipped_bg", &site_unclipped_uniform_buf);

        // Real Earth Texture2DArray atlas (`256x256x96`, non-sRGB Rgba8Unorm to match egui_wgpu lighting)
        let tile_atlas_layers = crate::core::gis::EARTH_TILE_ATLAS_LAYERS;
        let tile_size = crate::core::gis::EARTH_TILE_SIZE;
        let tile_atlas_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("eigengraph_earth_tile_atlas"),
            size: wgpu::Extent3d {
                width: tile_size,
                height: tile_size,
                depth_or_array_layers: tile_atlas_layers,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let tile_atlas_view = tile_atlas_tex.create_view(&wgpu::TextureViewDescriptor {
            label: Some("eigengraph_earth_tile_atlas_view"),
            dimension: Some(wgpu::TextureViewDimension::D2Array),
            array_layer_count: Some(tile_atlas_layers),
            ..Default::default()
        });
        let tile_atlas_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("eigengraph_earth_tile_sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            ..Default::default()
        });
        let tile_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("eigengraph_earth_tile_wgsl"),
            source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(EARTH_TILE_WGSL)),
        });
        let tile_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("eigengraph_earth_tile_bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: NonZeroU64::new(
                            std::mem::size_of::<EarthPassUniforms>() as u64
                        ),
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2Array,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Depth,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 4,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison),
                    count: None,
                },
            ],
        });
        let tile_pipeline_layout =
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("eigengraph_earth_tile_pipeline_layout"),
                bind_group_layouts: &[Some(&tile_bgl)],
                immediate_size: 0,
            });
        let tile_vertex_layout = wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<EarthTileVertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &wgpu::vertex_attr_array![
                0 => Float32x3,
                1 => Float32x3,
                2 => Float32x3
            ],
        };
        let tile_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("eigengraph_earth_tile_pipeline"),
            layout: Some(&tile_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &tile_module,
                entry_point: Some("vs_tile"),
                buffers: &[Some(tile_vertex_layout)],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &tile_module,
                entry_point: Some("fs_tile"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: target_format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: depth_format,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::LessEqual),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview_mask: None,
            cache: None,
        });
        let make_tile_bg = |label: &str, buf: &wgpu::Buffer| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some(label),
                layout: &tile_bgl,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: buf.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(&tile_atlas_view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::Sampler(&tile_atlas_sampler),
                    },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: wgpu::BindingResource::TextureView(&shadow_view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 4,
                        resource: wgpu::BindingResource::Sampler(&shadow_sampler),
                    },
                ],
            })
        };
        let planet_tile_bind_group =
            make_tile_bg("eigengraph_planet_tile_bg", &planet_uniform_buf);
        let site_tile_bind_group =
            make_tile_bg("eigengraph_site_tile_bg", &site_unclipped_uniform_buf);

        Self {
            target_format,
            opaque_pipeline,
            translucent_pipeline,
            xray_pipeline,
            composite_pipeline,
            composite_bgl,
            composite_sampler,
            targets: None,
            rendered_this_frame: false,
            planet_uniform_buf,
            site_uniform_buf,
            site_unclipped_uniform_buf,
            planet_bind_group,
            site_bind_group,
            site_unclipped_bind_group,
            split_terrain_clip: false,
            planet_theme_uploaded: None,
            planet: GpuMeshSlot::default(),
            site: GpuMeshSlot::default(),
            tile_pipeline,
            _tile_atlas_tex: tile_atlas_tex,
            planet_tile_bind_group,
            site_tile_bind_group,
            planet_tiles: GpuTileMeshSlot::default(),
            site_tiles: GpuTileMeshSlot::default(),
            live_osm: GpuMeshSlot::default(),
            water_surface: GpuMeshSlot::default(),
            city_ambience: GpuMeshSlot::default(),
            bim_shadows: GpuMeshSlot::default(),
            force_diagrams: GpuMeshSlot::default(),
            load_arrows: GpuMeshSlot::default(),
            story_drift: GpuMeshSlot::default(),
            grid_datum: GpuMeshSlot::default(),
            slab_audit: GpuMeshSlot::default(),
            section_box_gizmo: GpuMeshSlot::default(),
            measure_3d: GpuMeshSlot::default(),
            shadow_pipeline,
            _shadow_tex: shadow_tex,
            shadow_view,
            _shadow_sampler: shadow_sampler,
            shadow_uniform_buf,
            shadow_bind_group,
            hardware_shadows_enabled: true,
            bim: GpuMeshSlot::default(),
            rebar_cages: GpuMeshSlot::default(),
            concrete_xray_mode: false,
            hinges: GpuMeshSlot::default(),
            subsurface: GpuMeshSlot::default(),
            portfolio: GpuMeshSlot::default(),
            hazard: GpuMeshSlot::default(),
            fragility_loss: GpuMeshSlot::default(),
            shm_triage: GpuMeshSlot::default(),
            evacuation: GpuMeshSlot::default(),
            risk_heatmap: GpuMeshSlot::default(),
            field_qaqc: GpuMeshSlot::default(),
            eigenflow: GpuMeshSlot::default(),
            eigen_fusion: GpuMeshSlot::default(),
            direct_manip: GpuMeshSlot::default(),
            extreme_events: GpuMeshSlot::default(),
            isolation: GpuMeshSlot::default(),
            wind_aero: GpuMeshSlot::default(),
            shear_wall: GpuMeshSlot::default(),
            steel_connection: GpuMeshSlot::default(),
            prestress: GpuMeshSlot::default(),
            composite_deck: GpuMeshSlot::default(),
            reliability_form: GpuMeshSlot::default(),
            deep_foundation: GpuMeshSlot::default(),
            construction_lca: GpuMeshSlot::default(),
            zoning_envelope: GpuMeshSlot::default(),
            spatial_program: GpuMeshSlot::default(),
            massing_study: GpuMeshSlot::default(),
            solar_envelope: GpuMeshSlot::default(),
            daylight_interior: GpuMeshSlot::default(),
            mep_systems: GpuMeshSlot::default(),
            clash_guardrail: GpuMeshSlot::default(),
            urban_utilities: GpuMeshSlot::default(),
            urban_utilities_xray: true,
            hazard_compute: GpuHazardParticlePipeline::new(device),
        }
    }

    pub(crate) fn upload_tile_layer(
        &self,
        queue: &wgpu::Queue,
        up: &crate::core::gis::PendingTileUpload,
    ) {
        if up.layer >= crate::core::gis::EARTH_TILE_ATLAS_LAYERS
            || up.width == 0
            || up.height == 0
            || up.rgba.len() != (up.width * up.height * 4) as usize
        {
            return;
        }
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self._tile_atlas_tex,
                mip_level: 0,
                origin: wgpu::Origin3d {
                    x: 0,
                    y: 0,
                    z: up.layer,
                },
                aspect: wgpu::TextureAspect::All,
            },
            &up.rgba,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(up.width * 4),
                rows_per_image: Some(up.height),
            },
            wgpu::Extent3d {
                width: up.width,
                height: up.height,
                depth_or_array_layers: 1,
            },
        );
    }

    pub(crate) fn ensure_targets(&mut self, device: &wgpu::Device, width: u32, height: u32) {
        let max_dim = device.limits().max_texture_dimension_2d.max(64);
        let w = width.clamp(1, max_dim);
        let h = height.clamp(1, max_dim);
        if self.targets.as_ref().is_some_and(|t| t.size == [w, h]) {
            return;
        }
        let color_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("eigengraph_earth_color_target"),
            size: wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.target_format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let color_view = color_tex.create_view(&wgpu::TextureViewDescriptor::default());
        let depth_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("eigengraph_earth_depth_stencil_target"),
            size: wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth24PlusStencil8,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let depth_view = depth_tex.create_view(&wgpu::TextureViewDescriptor::default());
        let composite_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("eigengraph_earth_composite_bg"),
            layout: &self.composite_bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&color_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.composite_sampler),
                },
            ],
        });
        self.targets = Some(OffscreenEarthTargets {
            size: [w, h],
            _color_tex: color_tex,
            color_view,
            _depth_tex: depth_tex,
            depth_view,
            composite_bg,
        });
    }

    pub(crate) fn render_offscreen_passes(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        render_site_pass: bool,
    ) {
        let Some(ref target) = self.targets else {
            return;
        };

        // Pass 1: Planetary Vector Globe in dedicated full [0.0, 1.0] Depth24PlusStencil8 pass
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("eigengraph_earth_planet_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &target.color_view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &target.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Discard,
                    }),
                    stencil_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(0),
                        store: wgpu::StoreOp::Discard,
                    }),
                }),
                occlusion_query_set: None,
                timestamp_writes: None,
                multiview_mask: None,
            });
            if self.planet.index_count > 0 {
                pass.set_pipeline(&self.opaque_pipeline);
                pass.set_bind_group(0, &self.planet_bind_group, &[]);
                self.planet.draw(&mut pass);
            }
            if self.planet_tiles.index_count > 0 {
                pass.set_pipeline(&self.tile_pipeline);
                pass.set_bind_group(0, &self.planet_tile_bind_group, &[]);
                self.planet_tiles.draw(&mut pass);
            }
        }

        // Pass 2: Floating-Origin RTC Local Site Scene with fresh [0.0, 1.0] 24-bit depth
        let has_site = self.site.index_count > 0
            || self.site_tiles.index_count > 0
            || self.live_osm.index_count > 0
            || self.water_surface.index_count > 0
            || self.city_ambience.index_count > 0
            || self.bim_shadows.index_count > 0
            || self.force_diagrams.index_count > 0
            || self.load_arrows.index_count > 0
            || self.story_drift.index_count > 0
            || self.grid_datum.index_count > 0
            || self.slab_audit.index_count > 0
            || self.section_box_gizmo.index_count > 0
            || self.measure_3d.index_count > 0
            || self.bim.index_count > 0
            || self.rebar_cages.index_count > 0
            || self.hinges.index_count > 0
            || self.subsurface.index_count > 0
            || self.portfolio.index_count > 0
            || self.hazard.index_count > 0
            || self.fragility_loss.index_count > 0
            || self.shm_triage.index_count > 0
            || self.evacuation.index_count > 0
            || self.risk_heatmap.index_count > 0
            || self.field_qaqc.index_count > 0
            || self.eigenflow.index_count > 0
            || self.eigen_fusion.index_count > 0
            || self.direct_manip.index_count > 0
            || self.extreme_events.index_count > 0
            || self.isolation.index_count > 0
            || self.wind_aero.index_count > 0
            || self.shear_wall.index_count > 0
            || self.steel_connection.index_count > 0
            || self.prestress.index_count > 0
            || self.composite_deck.index_count > 0
            || self.reliability_form.index_count > 0
            || self.deep_foundation.index_count > 0
            || self.construction_lca.index_count > 0
            || self.zoning_envelope.index_count > 0
            || self.spatial_program.index_count > 0
            || self.massing_study.index_count > 0
            || self.solar_envelope.index_count > 0
            || self.daylight_interior.index_count > 0
            || self.mep_systems.index_count > 0
            || self.clash_guardrail.index_count > 0
            || self.urban_utilities.index_count > 0
            || self.hazard_compute.active_vertex_count > 0;
        if render_site_pass && has_site {
            // Pass 1.5: Hardware 2048x2048 Depth32Float Sun Shadow Map Pass
            {
                let mut shadow_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("eigengraph_earth_shadow_pass"),
                    color_attachments: &[],
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                        view: &self.shadow_view,
                        depth_ops: Some(wgpu::Operations {
                            load: wgpu::LoadOp::Clear(1.0),
                            store: wgpu::StoreOp::Store,
                        }),
                        stencil_ops: None,
                    }),
                    occlusion_query_set: None,
                    timestamp_writes: None,
                    multiview_mask: None,
                });
                if self.hardware_shadows_enabled {
                    shadow_pass.set_pipeline(&self.shadow_pipeline);
                    shadow_pass.set_bind_group(0, &self.shadow_bind_group, &[]);
                    self.site.draw(&mut shadow_pass);
                    self.live_osm.draw(&mut shadow_pass);
                    self.rebar_cages.draw(&mut shadow_pass);
                    if !self.concrete_xray_mode {
                        self.bim.draw(&mut shadow_pass);
                    }
                }
            }

            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("eigengraph_earth_site_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &target.color_view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &target.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Discard,
                    }),
                    stencil_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(0),
                        store: wgpu::StoreOp::Discard,
                    }),
                }),
                occlusion_query_set: None,
                timestamp_writes: None,
                multiview_mask: None,
            });
            let terrain_bg = if self.split_terrain_clip {
                &self.site_unclipped_bind_group
            } else {
                &self.site_bind_group
            };
            if self.site_tiles.index_count > 0 {
                pass.set_pipeline(&self.tile_pipeline);
                pass.set_bind_group(0, &self.site_tile_bind_group, &[]);
                self.site_tiles.draw(&mut pass);
            }
            pass.set_pipeline(&self.opaque_pipeline);
            pass.set_bind_group(0, terrain_bg, &[]);
            self.site.draw(&mut pass);
            self.live_osm.draw(&mut pass);
            pass.set_bind_group(0, &self.site_bind_group, &[]);
            self.rebar_cages.draw(&mut pass);
            if !self.concrete_xray_mode {
                self.bim.draw(&mut pass);
            }

            pass.set_pipeline(&self.translucent_pipeline);
            pass.set_bind_group(0, terrain_bg, &[]);
            self.water_surface.draw(&mut pass);
            self.city_ambience.draw(&mut pass);
            pass.set_bind_group(0, &self.site_bind_group, &[]);
            self.bim_shadows.draw(&mut pass);
            if self.concrete_xray_mode {
                self.bim.draw(&mut pass);
            }
            self.force_diagrams.draw(&mut pass);
            self.load_arrows.draw(&mut pass);
            self.story_drift.draw(&mut pass);
            self.grid_datum.draw(&mut pass);
            self.slab_audit.draw(&mut pass);
            self.hinges.draw(&mut pass);
            self.subsurface.draw(&mut pass);
            self.risk_heatmap.draw(&mut pass);
            self.field_qaqc.draw(&mut pass);
            self.eigenflow.draw(&mut pass);
            self.eigen_fusion.draw(&mut pass);
            self.direct_manip.draw(&mut pass);
            self.extreme_events.draw(&mut pass);
            self.isolation.draw(&mut pass);
            self.wind_aero.draw(&mut pass);
            self.shear_wall.draw(&mut pass);
            self.steel_connection.draw(&mut pass);
            self.prestress.draw(&mut pass);
            self.composite_deck.draw(&mut pass);
            self.reliability_form.draw(&mut pass);
            self.deep_foundation.draw(&mut pass);
            self.construction_lca.draw(&mut pass);
            self.zoning_envelope.draw(&mut pass);
            self.spatial_program.draw(&mut pass);
            self.massing_study.draw(&mut pass);
            self.solar_envelope.draw(&mut pass);
            self.daylight_interior.draw(&mut pass);
            self.mep_systems.draw(&mut pass);
            self.clash_guardrail.draw(&mut pass);
            self.portfolio.draw(&mut pass);
            self.hazard.draw(&mut pass);
            self.hazard_compute.draw(&mut pass);
            self.fragility_loss.draw(&mut pass);
            self.shm_triage.draw(&mut pass);
            self.evacuation.draw(&mut pass);
            if self.urban_utilities.index_count > 0 {
                if self.urban_utilities_xray {
                    pass.set_pipeline(&self.xray_pipeline);
                } else {
                    pass.set_pipeline(&self.translucent_pipeline);
                }
                self.urban_utilities.draw(&mut pass);
            }
            if self.section_box_gizmo.index_count > 0 {
                pass.set_pipeline(&self.translucent_pipeline);
                pass.set_bind_group(0, &self.site_unclipped_bind_group, &[]);
                self.section_box_gizmo.draw(&mut pass);
            }
            if self.measure_3d.index_count > 0 {
                pass.set_pipeline(&self.translucent_pipeline);
                pass.set_bind_group(0, &self.site_unclipped_bind_group, &[]);
                self.measure_3d.draw(&mut pass);
            }
        }
    }
}

struct WebGpuEarthPaintCallback {
    viewport_rect: Rect,
    uniforms: RtcCameraUniforms,
    pending_planet: Option<(VectorEarthTheme, GpuMeshPayload)>,
    pending_site: Option<(u64, GpuMeshPayload)>,
    pending_tile_uploads: Vec<crate::core::gis::PendingTileUpload>,
    pending_planet_tiles: Option<(u64, EarthTileMeshPayload)>,
    pending_site_tiles: Option<(u64, EarthTileMeshPayload)>,
    pending_live_osm: Option<(u64, GpuMeshPayload)>,
    pending_bim: Option<(u64, GpuMeshPayload)>,
    pending_bim_shadows: Option<(u64, GpuMeshPayload)>,
    pending_force_diagrams: Option<(u64, GpuMeshPayload)>,
    pending_load_arrows: Option<(u64, GpuMeshPayload)>,
    pending_story_drift: Option<(u64, GpuMeshPayload)>,
    pending_grid_datum: Option<(u64, GpuMeshPayload)>,
    pending_slab_audit: Option<(u64, GpuMeshPayload)>,
    pending_section_box_gizmo: Option<(u64, GpuMeshPayload)>,
    pending_measure_3d: Option<(u64, GpuMeshPayload)>,
    pending_rebar_cages: Option<(u64, GpuMeshPayload)>,
    concrete_xray_mode: bool,
    pending_hazard: Option<(u64, GpuMeshPayload)>,
    pending_subsurface: Option<(u64, GpuMeshPayload)>,
    pending_portfolio: Option<(u64, GpuMeshPayload)>,
    pending_hinges: Option<(u64, GpuMeshPayload)>,
    pending_fragility: Option<(u64, GpuMeshPayload)>,
    pending_shm: Option<(u64, GpuMeshPayload)>,
    pending_evacuation: Option<(u64, GpuMeshPayload)>,
    pending_risk_heatmap: Option<(u64, GpuMeshPayload)>,
    pending_field_qaqc: Option<(u64, GpuMeshPayload)>,
    pending_eigenflow: Option<(u64, GpuMeshPayload)>,
    pending_eigen_fusion: Option<(u64, GpuMeshPayload)>,
    pending_direct_manip: Option<(u64, GpuMeshPayload)>,
    pending_extreme_events: Option<(u64, GpuMeshPayload)>,
    pending_isolation: Option<(u64, GpuMeshPayload)>,
    pending_wind: Option<(u64, GpuMeshPayload)>,
    pending_shear_wall: Option<(u64, GpuMeshPayload)>,
    pending_connection: Option<(u64, GpuMeshPayload)>,
    pending_prestress: Option<(u64, GpuMeshPayload)>,
    pending_composite: Option<(u64, GpuMeshPayload)>,
    pending_reliability: Option<(u64, GpuMeshPayload)>,
    pending_foundation: Option<(u64, GpuMeshPayload)>,
    pending_construction_lca: Option<(u64, GpuMeshPayload)>,
    pending_zoning_envelope: Option<(u64, GpuMeshPayload)>,
    pending_spatial_program: Option<(u64, GpuMeshPayload)>,
    pending_massing_study: Option<(u64, GpuMeshPayload)>,
    pending_solar_envelope: Option<(u64, GpuMeshPayload)>,
    pending_daylight_interior: Option<(u64, GpuMeshPayload)>,
    pending_mep_systems: Option<(u64, GpuMeshPayload)>,
    pending_clash_guardrail: Option<(u64, GpuMeshPayload)>,
    pending_urban_utilities: Option<(u64, GpuMeshPayload)>,
    urban_utilities_xray: bool,
    pending_water_surface: Option<(u64, GpuMeshPayload)>,
    pending_city_ambience: Option<(u64, GpuMeshPayload)>,
    pending_hazard_compute: Option<HazardComputeInput>,
}

impl egui_wgpu::CallbackTrait for WebGpuEarthPaintCallback {
    fn prepare(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        screen_descriptor: &egui_wgpu::ScreenDescriptor,
        egui_encoder: &mut wgpu::CommandEncoder,
        callback_resources: &mut egui_wgpu::CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        let Some(res) = callback_resources.get_mut::<WebGpuEarthResources>() else {
            return Vec::new();
        };
        if let Some((th, ref mesh)) = self.pending_planet {
            if res.planet_theme_uploaded != Some(th) {
                res.planet.upload(device, queue, "planet_mesh", 1, mesh);
                res.planet_theme_uploaded = Some(th);
            }
        }
        if let Some((rev, ref mesh)) = self.pending_site {
            if res.site.revision_uploaded != rev {
                res.site.upload(device, queue, "site_mesh", rev, mesh);
            }
        }
        for up in &self.pending_tile_uploads {
            res.upload_tile_layer(queue, up);
        }
        if let Some((rev, ref mesh)) = self.pending_planet_tiles {
            if res.planet_tiles.revision_uploaded != rev {
                res.planet_tiles
                    .upload(device, queue, "planet_tiles_mesh", rev, mesh);
            }
        }
        if let Some((rev, ref mesh)) = self.pending_site_tiles {
            if res.site_tiles.revision_uploaded != rev {
                res.site_tiles
                    .upload(device, queue, "site_tiles_mesh", rev, mesh);
            }
        }
        if let Some((rev, ref mesh)) = self.pending_live_osm {
            if res.live_osm.revision_uploaded != rev {
                res.live_osm
                    .upload(device, queue, "live_osm_context_mesh", rev, mesh);
            }
        }
        res.concrete_xray_mode = self.concrete_xray_mode;
        if let Some((rev, ref mesh)) = self.pending_bim {
            if res.bim.revision_uploaded != rev {
                res.bim.upload(device, queue, "bim_mesh", rev, mesh);
            }
        }
        if let Some((rev, ref mesh)) = self.pending_bim_shadows {
            if res.bim_shadows.revision_uploaded != rev {
                res.bim_shadows
                    .upload(device, queue, "bim_shadows_mesh", rev, mesh);
            }
        }
        if let Some((rev, ref mesh)) = self.pending_force_diagrams {
            if res.force_diagrams.revision_uploaded != rev {
                res.force_diagrams
                    .upload(device, queue, "force_diagrams_mesh", rev, mesh);
            }
        }
        if let Some((rev, ref mesh)) = self.pending_load_arrows {
            if res.load_arrows.revision_uploaded != rev {
                res.load_arrows
                    .upload(device, queue, "load_arrows_mesh", rev, mesh);
            }
        }
        if let Some((rev, ref mesh)) = self.pending_story_drift {
            if res.story_drift.revision_uploaded != rev {
                res.story_drift
                    .upload(device, queue, "story_drift_mesh", rev, mesh);
            }
        }
        if let Some((rev, ref mesh)) = self.pending_grid_datum {
            if res.grid_datum.revision_uploaded != rev {
                res.grid_datum
                    .upload(device, queue, "grid_datum_mesh", rev, mesh);
            }
        }
        if let Some((rev, ref mesh)) = self.pending_slab_audit {
            if res.slab_audit.revision_uploaded != rev {
                res.slab_audit
                    .upload(device, queue, "slab_audit_mesh", rev, mesh);
            }
        }
        if let Some((rev, ref mesh)) = self.pending_section_box_gizmo {
            if res.section_box_gizmo.revision_uploaded != rev {
                res.section_box_gizmo
                    .upload(device, queue, "section_box_gizmo_mesh", rev, mesh);
            }
        }
        if let Some((rev, ref mesh)) = self.pending_measure_3d {
            if res.measure_3d.revision_uploaded != rev {
                res.measure_3d
                    .upload(device, queue, "measure_3d_mesh", rev, mesh);
            }
        }
        if let Some((rev, ref mesh)) = self.pending_rebar_cages {
            if res.rebar_cages.revision_uploaded != rev {
                res.rebar_cages.upload(device, queue, "rebar_cages_mesh", rev, mesh);
            }
        }
        if let Some((rev, ref mesh)) = self.pending_hazard {
            if res.hazard.revision_uploaded != rev {
                res.hazard.upload(device, queue, "hazard_mesh", rev, mesh);
            }
        }
        if let Some((rev, ref mesh)) = self.pending_subsurface {
            if res.subsurface.revision_uploaded != rev {
                res.subsurface.upload(device, queue, "subsurface_mesh", rev, mesh);
            }
        }
        if let Some((rev, ref mesh)) = self.pending_portfolio {
            if res.portfolio.revision_uploaded != rev {
                res.portfolio.upload(device, queue, "portfolio_mesh", rev, mesh);
            }
        }
        if let Some((rev, ref mesh)) = self.pending_hinges {
            if res.hinges.revision_uploaded != rev {
                res.hinges.upload(device, queue, "hinge_mesh", rev, mesh);
            }
        }
        if let Some((rev, ref mesh)) = self.pending_fragility {
            if res.fragility_loss.revision_uploaded != rev {
                res.fragility_loss
                    .upload(device, queue, "fragility_loss_mesh", rev, mesh);
            }
        }
        if let Some((rev, ref mesh)) = self.pending_shm {
            if res.shm_triage.revision_uploaded != rev {
                res.shm_triage
                    .upload(device, queue, "shm_triage_mesh", rev, mesh);
            }
        }
        if let Some(ref ev_in) = self.pending_evacuation {
            if res.evacuation.revision_uploaded != ev_in.0 {
                res.evacuation
                    .upload(device, queue, "evacuation_mesh", ev_in.0, &ev_in.1);
            }
        }
        if let Some(ref rh_in) = self.pending_risk_heatmap {
            if res.risk_heatmap.revision_uploaded != rh_in.0 {
                res.risk_heatmap
                    .upload(device, queue, "risk_heatmap_mesh", rh_in.0, &rh_in.1);
            }
        }
        if let Some(ref fq_in) = self.pending_field_qaqc {
            if res.field_qaqc.revision_uploaded != fq_in.0 {
                res.field_qaqc
                    .upload(device, queue, "field_qaqc_mesh", fq_in.0, &fq_in.1);
            }
        }
        if let Some(ref ef_in) = self.pending_eigenflow {
            if res.eigenflow.revision_uploaded != ef_in.0 {
                res.eigenflow
                    .upload(device, queue, "eigenflow_mesh", ef_in.0, &ef_in.1);
            }
        }
        if let Some(ref fu_in) = self.pending_eigen_fusion {
            if res.eigen_fusion.revision_uploaded != fu_in.0 {
                res.eigen_fusion
                    .upload(device, queue, "eigen_fusion_mesh", fu_in.0, &fu_in.1);
            }
        }
        if let Some(ref dm_in) = self.pending_direct_manip {
            if res.direct_manip.revision_uploaded != dm_in.0 {
                res.direct_manip
                    .upload(device, queue, "direct_manip_mesh", dm_in.0, &dm_in.1);
            }
        }
        if let Some(ref ex_in) = self.pending_extreme_events {
            if res.extreme_events.revision_uploaded != ex_in.0 {
                res.extreme_events
                    .upload(device, queue, "extreme_events_mesh", ex_in.0, &ex_in.1);
            }
        }
        if let Some(ref is_in) = self.pending_isolation {
            if res.isolation.revision_uploaded != is_in.0 {
                res.isolation
                    .upload(device, queue, "isolation_mesh", is_in.0, &is_in.1);
            }
        }
        if let Some(ref wi_in) = self.pending_wind {
            if res.wind_aero.revision_uploaded != wi_in.0 {
                res.wind_aero
                    .upload(device, queue, "wind_aero_mesh", wi_in.0, &wi_in.1);
            }
        }
        if let Some(ref sw_in) = self.pending_shear_wall {
            if res.shear_wall.revision_uploaded != sw_in.0 {
                res.shear_wall
                    .upload(device, queue, "shear_wall_mesh", sw_in.0, &sw_in.1);
            }
        }
        if let Some(ref cn_in) = self.pending_connection {
            if res.steel_connection.revision_uploaded != cn_in.0 {
                res.steel_connection
                    .upload(device, queue, "steel_connection_mesh", cn_in.0, &cn_in.1);
            }
        }
        if let Some(ref pt_in) = self.pending_prestress {
            if res.prestress.revision_uploaded != pt_in.0 {
                res.prestress
                    .upload(device, queue, "prestress_tendon_mesh", pt_in.0, &pt_in.1);
            }
        }
        if let Some(ref cp_in) = self.pending_composite {
            if res.composite_deck.revision_uploaded != cp_in.0 {
                res.composite_deck
                    .upload(device, queue, "composite_deck_mesh", cp_in.0, &cp_in.1);
            }
        }
        if let Some(ref rel_in) = self.pending_reliability {
            if res.reliability_form.revision_uploaded != rel_in.0 {
                res.reliability_form
                    .upload(device, queue, "reliability_form_mesh", rel_in.0, &rel_in.1);
            }
        }
        if let Some(ref fnd_in) = self.pending_foundation {
            if res.deep_foundation.revision_uploaded != fnd_in.0 {
                res.deep_foundation
                    .upload(device, queue, "deep_foundation_mesh", fnd_in.0, &fnd_in.1);
            }
        }
        if let Some(ref lca_in) = self.pending_construction_lca {
            if res.construction_lca.revision_uploaded != lca_in.0 {
                res.construction_lca
                    .upload(device, queue, "construction_lca_mesh", lca_in.0, &lca_in.1);
            }
        }
        if let Some(ref zon_in) = self.pending_zoning_envelope {
            if res.zoning_envelope.revision_uploaded != zon_in.0 {
                res.zoning_envelope
                    .upload(device, queue, "zoning_envelope_mesh", zon_in.0, &zon_in.1);
            }
        }
        if let Some(ref prg_in) = self.pending_spatial_program {
            if res.spatial_program.revision_uploaded != prg_in.0 {
                res.spatial_program
                    .upload(device, queue, "spatial_program_mesh", prg_in.0, &prg_in.1);
            }
        }
        if let Some(ref ms_in) = self.pending_massing_study {
            if res.massing_study.revision_uploaded != ms_in.0 {
                res.massing_study
                    .upload(device, queue, "massing_study_mesh", ms_in.0, &ms_in.1);
            }
        }
        if let Some(ref sol_in) = self.pending_solar_envelope {
            if res.solar_envelope.revision_uploaded != sol_in.0 {
                res.solar_envelope
                    .upload(device, queue, "solar_envelope_mesh", sol_in.0, &sol_in.1);
            }
        }
        if let Some(ref dl_in) = self.pending_daylight_interior {
            if res.daylight_interior.revision_uploaded != dl_in.0 {
                res.daylight_interior
                    .upload(device, queue, "daylight_interior_mesh", dl_in.0, &dl_in.1);
            }
        }
        if let Some(ref mep_in) = self.pending_mep_systems {
            if res.mep_systems.revision_uploaded != mep_in.0 {
                res.mep_systems
                    .upload(device, queue, "mep_systems_mesh", mep_in.0, &mep_in.1);
            }
        }
        if let Some(ref cl_in) = self.pending_clash_guardrail {
            if res.clash_guardrail.revision_uploaded != cl_in.0 {
                res.clash_guardrail
                    .upload(device, queue, "clash_guardrail_mesh", cl_in.0, &cl_in.1);
            }
        }
        res.urban_utilities_xray = self.urban_utilities_xray;
        if let Some(ref util_in) = self.pending_urban_utilities {
            if res.urban_utilities.revision_uploaded != util_in.0 {
                res.urban_utilities
                    .upload(device, queue, "urban_utilities_mesh", util_in.0, &util_in.1);
            }
        }
        if let Some(ref ws_in) = self.pending_water_surface {
            if res.water_surface.revision_uploaded != ws_in.0 {
                res.water_surface
                    .upload(device, queue, "water_surface_mesh", ws_in.0, &ws_in.1);
            }
        }
        if let Some(ref ca_in) = self.pending_city_ambience {
            if res.city_ambience.revision_uploaded != ca_in.0 {
                res.city_ambience
                    .upload(device, queue, "city_ambience_mesh", ca_in.0, &ca_in.1);
            }
        }
        if let Some(ref h_cmp) = self.pending_hazard_compute {
            res.hazard_compute.dispatch(queue, egui_encoder, h_cmp);
        } else {
            res.hazard_compute.active_vertex_count = 0;
        }

        let pu = self.uniforms.to_planet_pass_uniforms();
        let su = self.uniforms.to_site_pass_uniforms();
        let su_unclipped = self.uniforms.to_site_unclipped_pass_uniforms();
        let shadow_u = self.uniforms.to_shadow_pass_uniforms();
        res.hardware_shadows_enabled = self.uniforms.shadow_enabled;
        res.split_terrain_clip =
            self.uniforms.section_clip_enabled && !self.uniforms.section_clip_terrain;
        queue.write_buffer(&res.planet_uniform_buf, 0, struct_as_u8_slice(&pu));
        queue.write_buffer(&res.site_uniform_buf, 0, struct_as_u8_slice(&su));
        queue.write_buffer(
            &res.site_unclipped_uniform_buf,
            0,
            struct_as_u8_slice(&su_unclipped),
        );
        queue.write_buffer(&res.shadow_uniform_buf, 0, struct_as_u8_slice(&shadow_u));

        let vp = egui::epaint::ViewportInPixels::from_points(
            &self.viewport_rect,
            screen_descriptor.pixels_per_point,
            screen_descriptor.size_in_pixels,
        );
        if vp.width_px <= 0 || vp.height_px <= 0 {
            res.rendered_this_frame = false;
            return Vec::new();
        }
        res.ensure_targets(device, vp.width_px as u32, vp.height_px as u32);
        res.render_offscreen_passes(egui_encoder, self.uniforms.render_site_pass);
        res.rendered_this_frame = true;
        Vec::new()
    }

    fn paint(
        &self,
        info: egui::PaintCallbackInfo,
        render_pass: &mut wgpu::RenderPass<'static>,
        callback_resources: &egui_wgpu::CallbackResources,
    ) {
        let Some(res) = callback_resources.get::<WebGpuEarthResources>() else {
            return;
        };
        if !res.rendered_this_frame {
            return;
        }
        let Some(ref target) = res.targets else {
            return;
        };
        let vp = info.viewport_in_pixels();
        let cp = info.clip_rect_in_pixels();
        let max_w = info.screen_size_px[0];
        let max_h = info.screen_size_px[1];
        if max_w == 0 || max_h == 0 || vp.width_px <= 0 || vp.height_px <= 0 || cp.width_px <= 0 || cp.height_px <= 0 {
            return;
        }
        let sx = (vp.left_px.max(0) as u32).min(max_w.saturating_sub(1));
        let sy = (vp.top_px.max(0) as u32).min(max_h.saturating_sub(1));
        let sw = (vp.width_px as u32).min(max_w.saturating_sub(sx));
        let sh = (vp.height_px as u32).min(max_h.saturating_sub(sy));

        let cx = (cp.left_px.max(0) as u32).min(max_w.saturating_sub(1));
        let cy = (cp.top_px.max(0) as u32).min(max_h.saturating_sub(1));
        let cw = (cp.width_px as u32).min(max_w.saturating_sub(cx));
        let ch = (cp.height_px as u32).min(max_h.saturating_sub(cy));
        if sw == 0 || sh == 0 || cw == 0 || ch == 0 {
            return;
        }
        render_pass.set_viewport(sx as f32, sy as f32, sw as f32, sh as f32, 0.0, 1.0);
        render_pass.set_scissor_rect(cx, cy, cw, ch);
        render_pass.set_pipeline(&res.composite_pipeline);
        render_pass.set_bind_group(0, &target.composite_bg, &[]);
        render_pass.draw(0..3, 0..1);
    }
}

/// Always-on policy: 100% Pure WebGPU (WGSL) 3D Earth & BIM rendering is permanently enabled when hardware is ready.
pub const ALWAYS_ON_PURE_WEBGPU: bool = true;
/// Dormant UI flag: hide the manual "WebGPU" toggle button from the ribbon while Pure WebGPU is always enabled.
pub const SHOW_PURE_WEBGPU_TOGGLE: bool = false;

/// Computes zenith and horizon atmospheric sky dome colors synchronized with active WebGPU lighting.
pub fn compute_sky_dome_zenith_horizon_colors(
    theme: VectorEarthTheme,
    night_mix: f32,
    golden_mix: f32,
    sky_dome_intensity: f32,
) -> (Color32, Color32) {
    let pal = theme.palette();
    let n = night_mix.clamp(0.0, 1.0);
    let g = golden_mix.clamp(0.0, 1.0);
    let intensity = sky_dome_intensity.clamp(0.35, 1.8);
    let atmo = [
        pal.atmosphere_rgb[0] as f32 / 255.0,
        pal.atmosphere_rgb[1] as f32 / 255.0,
        pal.atmosphere_rgb[2] as f32 / 255.0,
    ];
    let hor_base = [
        pal.sky_horizon.r() as f32 / 255.0,
        pal.sky_horizon.g() as f32 / 255.0,
        pal.sky_horizon.b() as f32 / 255.0,
    ];
    let day_zen = [0.22 + atmo[0] * 0.32, 0.45 + atmo[1] * 0.30, 0.78 + atmo[2] * 0.18];
    let gold_hor = [0.94, 0.60, 0.36];
    let night_zen = [0.025, 0.045, 0.095];
    let night_hor = [0.055, 0.085, 0.165];
    let day_hor = [
        hor_base[0] * (1.0 - g * 0.48) + gold_hor[0] * (g * 0.48),
        hor_base[1] * (1.0 - g * 0.48) + gold_hor[1] * (g * 0.48),
        hor_base[2] * (1.0 - g * 0.48) + gold_hor[2] * (g * 0.48),
    ];
    let gain = intensity * (1.0 - n * 0.72) + n * 0.28;
    let to_c32 = |a: [f32; 3], b: [f32; 3]| -> Color32 {
        let r = ((a[0] * (1.0 - n) + b[0] * n) * gain).clamp(0.0, 1.0);
        let gr = ((a[1] * (1.0 - n) + b[1] * n) * gain).clamp(0.0, 1.0);
        let bl = ((a[2] * (1.0 - n) + b[2] * n) * gain).clamp(0.0, 1.0);
        Color32::from_rgb((r * 255.0) as u8, (gr * 255.0) as u8, (bl * 255.0) as u8)
    };
    (to_c32(day_zen, night_zen), to_c32(day_hor, night_hor))
}

/// Manages 100% Pure WebGPU (`egui_wgpu`) Vector Earth state with CPU vector fallback in headless tests.
#[derive(Clone)]
pub struct WebGpuEarthState {
    ready: bool,
    pub enabled: bool,
    pub adapter_label: String,
    pub last_init_error: Option<String>,
    cached_planet_theme: Option<VectorEarthTheme>,
    cached_site_hash: u64,
    cached_bim_hash: u64,
    pub(crate) bim_dirty_cache: dirty_cache::BimDirtyMeshCache,
    pub gpu_resilience: gpu_resilience::GpuResilienceState,
    cached_bim_shadows_hash: u64,
    cached_force_diagrams_hash: u64,
    cached_load_arrows_hash: u64,
    cached_story_drift_hash: u64,
    cached_grid_datum_hash: u64,
    cached_slab_audit_hash: u64,
    cached_section_box_gizmo_hash: u64,
    cached_rebar_cages_hash: u64,
    cached_hazard_hash: u64,
    cached_subsurface_hash: u64,
    cached_portfolio_hash: u64,
    cached_hinge_hash: u64,
    cached_fragility_hash: u64,
    cached_shm_hash: u64,
    cached_evacuation_hash: u64,
    cached_risk_heatmap_hash: u64,
    cached_field_qaqc_hash: u64,
    cached_eigenflow_hash: u64,
    cached_eigen_fusion_hash: u64,
    cached_direct_manip_hash: u64,
    cached_extreme_events_hash: u64,
    cached_isolation_hash: u64,
    cached_wind_hash: u64,
    cached_shear_wall_hash: u64,
    cached_connection_hash: u64,
    cached_prestress_hash: u64,
    cached_composite_hash: u64,
    cached_reliability_hash: u64,
    cached_foundation_hash: u64,
    cached_construction_lca_hash: u64,
    cached_zoning_envelope_hash: u64,
    cached_spatial_program_hash: u64,
    cached_massing_study_hash: u64,
    cached_solar_envelope_hash: u64,
    cached_daylight_interior_hash: u64,
    cached_mep_systems_hash: u64,
    cached_clash_guardrail_hash: u64,
    cached_urban_utilities_hash: u64,
    cached_water_surface_hash: u64,
    cached_city_ambience_hash: u64,
    cached_measure_3d_hash: u64,
    pub last_planet_tris: usize,
    pub last_site_tris: usize,
    pub last_bim_tris: usize,
    pub last_bim_shadows_tris: usize,
    pub last_force_diagrams_tris: usize,
    pub last_load_arrows_tris: usize,
    pub last_story_drift_tris: usize,
    pub last_grid_datum_tris: usize,
    pub last_slab_audit_tris: usize,
    pub last_section_box_gizmo_tris: usize,
    pub last_measure_3d_tris: usize,
    pub last_rebar_cages_tris: usize,
    pub last_hazard_tris: usize,
    pub last_subsurface_tris: usize,
    pub last_portfolio_tris: usize,
    pub last_hinge_tris: usize,
    pub last_fragility_tris: usize,
    pub last_shm_tris: usize,
    pub last_evacuation_tris: usize,
    pub last_risk_heatmap_tris: usize,
    pub last_field_qaqc_tris: usize,
    pub last_eigenflow_tris: usize,
    pub last_eigen_fusion_tris: usize,
    pub last_direct_manip_tris: usize,
    pub last_extreme_events_tris: usize,
    pub last_isolation_tris: usize,
    pub last_wind_tris: usize,
    pub last_shear_wall_tris: usize,
    pub last_connection_tris: usize,
    pub last_prestress_tris: usize,
    pub last_composite_tris: usize,
    pub last_reliability_tris: usize,
    pub last_foundation_tris: usize,
    pub last_construction_lca_tris: usize,
    pub last_zoning_envelope_tris: usize,
    pub last_spatial_program_tris: usize,
    pub last_massing_study_tris: usize,
    pub last_solar_envelope_tris: usize,
    pub last_daylight_interior_tris: usize,
    pub last_mep_systems_tris: usize,
    pub last_clash_guardrail_tris: usize,
    pub last_urban_utilities_tris: usize,
    pub last_water_surface_tris: usize,
    pub last_city_ambience_tris: usize,
    pub last_compute_particles: u32,
    pub active_eigen_fusion_overlay: Option<crate::core::eigen_fusion::EigenFusionReport>,
    pub active_direct_manip: Option<DirectManipOverlayState>,
    pub section_box_hovered_face: crate::views::universal_canvas::SectionBoxFaceHandle,
    pub section_box_active_face: crate::views::universal_canvas::SectionBoxFaceHandle,
    pub active_force_diagram_snapshot: Option<crate::core::StructuralForceDiagramSnapshot>,
    pub force_diagram_mode: crate::core::ForceDiagramKind,
    pub force_diagram_scale: f32,
    pub show_load_arrows: bool,
    pub load_arrows_scale: f32,
    pub show_story_drift: bool,
    pub active_story_drift_report: Option<crate::core::StoryDriftAuditReport>,
    pub show_3d_grid_datum: bool,
    pub active_datum_story_idx: usize,
    pub show_slab_audit: bool,
    pub active_slab_audit_report: Option<crate::core::SlabAuditReport>,
    pub hardware_shadows_enabled: bool,
    pub rebar_3d_visible: bool,
    pub concrete_xray_mode: bool,
    pub bim_visibility: crate::views::universal_canvas::BimCategoryVisibility,
    pending_tile_uploads: Vec<crate::core::gis::PendingTileUpload>,
    pending_planet_tiles: Option<(u64, EarthTileMeshPayload)>,
    pending_site_tiles: Option<(u64, EarthTileMeshPayload)>,
    cached_tile_mesh_hash: u64,
    pub last_earth_tile_tris: usize,
    pending_live_osm: Option<(u64, GpuMeshPayload)>,
    cached_live_osm_hash: u64,
    pub last_live_osm_tris: usize,
    #[cfg(not(target_arch = "wasm32"))]
    wgpu_device: Option<wgpu::Device>,
    #[cfg(not(target_arch = "wasm32"))]
    wgpu_queue: Option<wgpu::Queue>,
}

impl Default for WebGpuEarthState {
    fn default() -> Self {
        Self {
            ready: false,
            enabled: ALWAYS_ON_PURE_WEBGPU,
            adapter_label: String::new(),
            last_init_error: None,
            cached_planet_theme: None,
            cached_site_hash: 0,
            cached_bim_hash: 0,
            bim_dirty_cache: dirty_cache::BimDirtyMeshCache::default(),
            gpu_resilience: gpu_resilience::GpuResilienceState::default(),
            cached_bim_shadows_hash: 0,
            cached_force_diagrams_hash: 0,
            cached_load_arrows_hash: 0,
            cached_story_drift_hash: 0,
            cached_grid_datum_hash: 0,
            cached_slab_audit_hash: 0,
            cached_section_box_gizmo_hash: 0,
            cached_measure_3d_hash: 0,
            cached_rebar_cages_hash: 0,
            cached_hazard_hash: 0,
            cached_subsurface_hash: 0,
            cached_portfolio_hash: 0,
            cached_hinge_hash: 0,
            cached_fragility_hash: 0,
            cached_shm_hash: 0,
            cached_evacuation_hash: 0,
            cached_risk_heatmap_hash: 0,
            cached_field_qaqc_hash: 0,
            cached_eigenflow_hash: 0,
            cached_eigen_fusion_hash: 0,
            cached_direct_manip_hash: 0,
            cached_extreme_events_hash: 0,
            cached_isolation_hash: 0,
            cached_wind_hash: 0,
            cached_shear_wall_hash: 0,
            cached_connection_hash: 0,
            cached_prestress_hash: 0,
            cached_composite_hash: 0,
            cached_reliability_hash: 0,
            cached_foundation_hash: 0,
            cached_construction_lca_hash: 0,
            cached_zoning_envelope_hash: 0,
            cached_spatial_program_hash: 0,
            cached_massing_study_hash: 0,
            cached_solar_envelope_hash: 0,
            cached_daylight_interior_hash: 0,
            cached_mep_systems_hash: 0,
            cached_clash_guardrail_hash: 0,
            cached_urban_utilities_hash: 0,
            cached_water_surface_hash: 0,
            cached_city_ambience_hash: 0,
            last_planet_tris: 0,
            last_site_tris: 0,
            last_bim_tris: 0,
            last_bim_shadows_tris: 0,
            last_force_diagrams_tris: 0,
            last_load_arrows_tris: 0,
            last_story_drift_tris: 0,
            last_grid_datum_tris: 0,
            last_slab_audit_tris: 0,
            last_section_box_gizmo_tris: 0,
            last_measure_3d_tris: 0,
            last_rebar_cages_tris: 0,
            last_hazard_tris: 0,
            last_subsurface_tris: 0,
            last_portfolio_tris: 0,
            last_hinge_tris: 0,
            last_fragility_tris: 0,
            last_shm_tris: 0,
            last_evacuation_tris: 0,
            last_risk_heatmap_tris: 0,
            last_field_qaqc_tris: 0,
            last_eigenflow_tris: 0,
            last_eigen_fusion_tris: 0,
            last_direct_manip_tris: 0,
            last_extreme_events_tris: 0,
            last_isolation_tris: 0,
            last_wind_tris: 0,
            last_shear_wall_tris: 0,
            last_connection_tris: 0,
            last_prestress_tris: 0,
            last_composite_tris: 0,
            last_reliability_tris: 0,
            last_foundation_tris: 0,
            last_construction_lca_tris: 0,
            last_zoning_envelope_tris: 0,
            last_spatial_program_tris: 0,
            last_massing_study_tris: 0,
            last_solar_envelope_tris: 0,
            last_daylight_interior_tris: 0,
            last_mep_systems_tris: 0,
            last_clash_guardrail_tris: 0,
            last_urban_utilities_tris: 0,
            last_water_surface_tris: 0,
            last_city_ambience_tris: 0,
            last_compute_particles: 0,
            active_eigen_fusion_overlay: None,
            active_direct_manip: None,
            section_box_hovered_face: crate::views::universal_canvas::SectionBoxFaceHandle::None,
            section_box_active_face: crate::views::universal_canvas::SectionBoxFaceHandle::None,
            active_force_diagram_snapshot: None,
            force_diagram_mode: crate::core::ForceDiagramKind::Off,
            force_diagram_scale: 1.0,
            show_load_arrows: false,
            load_arrows_scale: 1.0,
            show_story_drift: false,
            active_story_drift_report: None,
            show_3d_grid_datum: false,
            active_datum_story_idx: 0,
            show_slab_audit: false,
            active_slab_audit_report: None,
            hardware_shadows_enabled: true,
            rebar_3d_visible: false,
            concrete_xray_mode: false,
            bim_visibility: crate::views::universal_canvas::BimCategoryVisibility::default(),
            pending_tile_uploads: Vec::new(),
            pending_planet_tiles: None,
            pending_site_tiles: None,
            cached_tile_mesh_hash: 0,
            last_earth_tile_tris: 0,
            pending_live_osm: None,
            cached_live_osm_hash: 0,
            last_live_osm_tris: 0,
            #[cfg(not(target_arch = "wasm32"))]
            wgpu_device: None,
            #[cfg(not(target_arch = "wasm32"))]
            wgpu_queue: None,
        }
    }
}

impl std::fmt::Debug for WebGpuEarthState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WebGpuEarthState")
            .field("ready", &self.ready)
            .field("enabled", &self.enabled)
            .field("adapter", &self.adapter_label)
            .field("last_planet_tris", &self.last_planet_tris)
            .field("last_site_tris", &self.last_site_tris)
            .finish()
    }
}

impl WebGpuEarthState {
    /// Initializes pure WebGPU (`wgpu` + WGSL) render pipelines and uniform buffers inside `RenderState`.
    pub fn init_wgpu(&mut self, render_state: &egui_wgpu::RenderState) {
        let info = render_state.adapter.get_info();
        let backend_lbl = match info.backend {
            wgpu::Backend::BrowserWebGpu => "WebGPU",
            wgpu::Backend::Metal => "WebGPU (Metal)",
            wgpu::Backend::Vulkan => "WebGPU (Vulkan)",
            wgpu::Backend::Dx12 => "WebGPU (DX12)",
            _ => "WebGPU",
        };
        render_state
            .device
            .on_uncaptured_error(std::sync::Arc::new(|err| {
                let msg = err.to_string();
                gpu_resilience::signal_uncaptured_error(msg.clone());
                #[cfg(target_arch = "wasm32")]
                log::error!("WebGPU uncaptured device error: {msg}");
                #[cfg(not(target_arch = "wasm32"))]
                eprintln!("WebGPU uncaptured device error: {msg}");
            }));
        render_state
            .device
            .set_device_lost_callback(|reason, msg| {
                let text = format!("{reason:?}: {msg}");
                gpu_resilience::signal_device_lost(text.clone());
                #[cfg(target_arch = "wasm32")]
                log::error!("WebGPU device lost: {text}");
                #[cfg(not(target_arch = "wasm32"))]
                eprintln!("WebGPU device lost: {text}");
            });
        self.gpu_resilience.record_adapter(&info);
        let resources = WebGpuEarthResources::new(&render_state.device, render_state.target_format);
        render_state
            .renderer
            .write()
            .callback_resources
            .insert(resources);
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.wgpu_device = Some(render_state.device.clone());
            self.wgpu_queue = Some(render_state.queue.clone());
        }
        self.ready = true;
        self.enabled = true;
        self.adapter_label = backend_lbl.to_string();
        self.last_init_error = None;
    }

    /// Polls lock-free `DeviceLost` & uncaptured-error signals; when a loss event occurs,
    /// invalidates GPU mesh caches so the next render pass rebuilds cleanly without losing BIM state.
    pub fn poll_device_health(&mut self) -> Option<String> {
        if let Some(reason) = self.gpu_resilience.poll_device_events() {
            self.bim_dirty_cache.invalidate_all();
            self.cached_bim_hash = 0;
            self.cached_bim_shadows_hash = 0;
            self.cached_site_hash = 0;
            self.last_init_error = Some(format!("WebGPU DeviceLost: {reason}"));
            return Some(reason);
        }
        None
    }

    /// Attempts hardware `@compute` WGSL FEMA P-58 Monte Carlo execution when native `wgpu` Device & Queue are available.
    pub fn try_run_mc_on_gpu(
        &self,
        project: &crate::core::BimProject,
        replay_opt: Option<&crate::core::ground_motion_replay::GroundMotionReplayReport>,
        hazard_opt: Option<&crate::core::gis::DistrictMultiHazardReport>,
        ssi_opt: Option<&crate::core::geotech::SubsurfaceSsiAnalysisReport>,
        config: &crate::core::gpu_fragility_mc::MonteCarloFragilityConfig,
    ) -> Option<crate::core::gpu_fragility_mc::MonteCarloFragilityReport> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            if let (Some(ref dev), Some(ref q)) = (&self.wgpu_device, &self.wgpu_queue) {
                return crate::core::gpu_fragility_mc::run_fema_p58_monte_carlo_wgpu(
                    dev, q, project, replay_opt, hazard_opt, ssi_opt, config,
                )
                .ok();
            }
        }
        #[cfg(target_arch = "wasm32")]
        let _ = (project, replay_opt, hazard_opt, ssi_opt, config);
        None
    }

    /// True when the native WebGPU pipeline is initialized and active (always-on policy).
    pub fn is_active(&self) -> bool {
        self.ready && (ALWAYS_ON_PURE_WEBGPU || self.enabled)
    }

    /// True when a WebGPU adapter & pipeline were successfully initialized.
    pub fn is_available(&self) -> bool {
        self.ready
    }

    #[allow(clippy::too_many_arguments)]
    fn compute_site_hash(
        theme: VectorEarthTheme,
        origin: (f64, f64),
        zoom_bucket: i32,
        show_tin: bool,
        realistic_landscape: bool,
        sea_level_m: f32,
        tin: Option<&TinSurfaceMesh>,
        world_index: &WorldSpatialIndex,
        active_rel: Option<&str>,
        urban_vectors: &UrbanVectorLayerCache,
        city_scene: Option<&IfcxCityScene>,
    ) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        let mix = |acc: &mut u64, val: u64| {
            *acc ^= val;
            *acc = acc.wrapping_mul(0x0000_0100_0000_01b3);
        };
        mix(&mut h, theme as u64 + 1);
        mix(&mut h, (origin.0 * 1e5).round() as i64 as u64);
        mix(&mut h, (origin.1 * 1e5).round() as i64 as u64);
        mix(&mut h, zoom_bucket as u64);
        mix(&mut h, u64::from(show_tin));
        mix(&mut h, u64::from(realistic_landscape) * 71);
        mix(&mut h, sea_level_m.to_bits() as u64);
        if let Some(t) = tin {
            mix(&mut h, t.points.len() as u64);
            mix(&mut h, t.triangles.len() as u64);
            mix(&mut h, t.min_elevation.to_bits() as u64);
            mix(&mut h, (t.max_elevation * 100.0) as i32 as u64);
            mix(&mut h, t.extent_x_m.to_bits() as u64);
            mix(&mut h, t.revision.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        }
        mix(&mut h, world_index.buildings.len() as u64);
        for b in world_index.buildings.iter().take(64) {
            mix(&mut h, b.id as u64);
            mix(&mut h, (b.lat * 1e4).round() as i64 as u64);
            mix(&mut h, (b.lon * 1e4).round() as i64 as u64);
            mix(&mut h, (b.total_height_m * 10.0) as u64);
        }
        if let Some(rel) = active_rel {
            for byte in rel.bytes() {
                mix(&mut h, byte as u64);
            }
        }
        mix(&mut h, urban_vectors.feature_count() as u64);
        if let Some(c) = city_scene {
            mix(&mut h, c.content_revision_hash());
        }
        h
    }

    pub(crate) fn compute_active_bim_hash(input: &ActiveBimGpuInput<'_>) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        let mix = |acc: &mut u64, val: u64| {
            *acc ^= val;
            *acc = acc.wrapping_mul(0x0000_0100_0000_01b3);
        };
        mix(&mut h, input.project.content_revision_hash());
        for c in &input.project.columns {
            mix(&mut h, u64::from(c.profile_name.contains("Jacket")));
        }
        for r in &input.project.runs {
            mix(&mut h, r.start_offset_mm.to_bits());
            mix(&mut h, r.end_offset_mm.to_bits());
            mix(&mut h, u64::from(r.profile_name.contains("Jacket")));
            mix(&mut h, r.category as u64);
        }
        for w in &input.project.walls {
            mix(&mut h, u64::from(w.name.contains("Retrofit")));
            mix(&mut h, u64::from(w.is_structural));
            mix(&mut h, u64::from(w.name.to_ascii_lowercase().contains("parapet")));
            mix(&mut h, w.openings.len() as u64);
            for op in &w.openings {
                let packed = (op.kind as u64 + 1)
                    ^ ((op.offset_along_mm.round() as i64) as u64).wrapping_mul(31)
                    ^ ((op.width_mm.round() as i64) as u64).wrapping_mul(131)
                    ^ ((op.height_mm.round() as i64) as u64).wrapping_mul(257)
                    ^ ((op.sill_height_mm.round() as i64) as u64).wrapping_mul(521);
                mix(&mut h, packed);
            }
        }
        for s in &input.project.slabs {
            mix(&mut h, u64::from(s.is_roof));
            mix(&mut h, (s.roof_slope_deg * 100.0).round() as i64 as u64);
            mix(&mut h, s.openings.len() as u64);
            mix(&mut h, s.boundary.len() as u64);
        }
        mix(&mut h, input.lens as u64 + 1);
        mix(&mut h, input.erection_day_limit as u64);
        mix(&mut h, (input.deform_scale * 100.0) as u64);
        mix(&mut h, input.active_modal_mode as u64);
        mix(&mut h, (input.heading_deg * 100.0) as i64 as u64);
        mix(&mut h, input.members.len() as u64);
        if let Some((k, id)) = input.n1_removed_bim {
            mix(&mut h, (k as u64 + 1) * 1_000_003 ^ id as u64);
        }
        mix(&mut h, input.cascade_failed_bim.len() as u64);
        for &(k, id) in input.cascade_failed_bim {
            mix(&mut h, (k as u64 + 7) * 2_000_003 ^ id as u64);
        }
        mix(
            &mut h,
            ((input.cascade_step_progress * 100.0).round() as u32) as u64,
        );
        mix(
            &mut h,
            ((input.subsurface_pile_depth_m * 10.0).round() as u32) as u64,
        );
        mix(&mut h, u64::from(input.diff_overlay_active));
        mix(&mut h, input.diff_added_bim.len() as u64);
        mix(&mut h, input.diff_modified_bim.len() as u64);
        mix(&mut h, input.diff_deleted_ghosts.len() as u64);
        for &(k, id) in input.diff_added_bim {
            mix(&mut h, (k as u64 + 13) * 1_000_033 ^ id as u64);
        }
        for &(k, id) in input.diff_modified_bim {
            mix(&mut h, (k as u64 + 29) * 1_000_037 ^ id as u64);
        }
        if input.lens == EarthBimLens::ModalVibration {
            mix(&mut h, ((input.modal_phase_sin * 1000.0).round() as i32) as u64);
        }
        if input.lens == EarthBimLens::TimeHistoryReplay {
            mix(
                &mut h,
                ((input.replay_ground_shake_xyz_m[0] * 10_000.0).round() as i64) as u64,
            );
            mix(
                &mut h,
                ((input.replay_ground_shake_xyz_m[1] * 10_000.0).round() as i64) as u64,
            );
            mix(
                &mut h,
                ((input.replay_ground_shake_xyz_m[2] * 10_000.0).round() as i64) as u64,
            );
            for d in input.replay_story_disp_xyz_m {
                mix(&mut h, ((d[0] * 10_000.0).round() as i64) as u64);
                mix(&mut h, ((d[1] * 10_000.0).round() as i64) as u64);
                mix(&mut h, ((d[2] * 10_000.0).round() as i64) as u64);
            }
            for &(k, id, st) in input.replay_hinge_states {
                mix(&mut h, (k as u64 + 1) * 1_000_003 ^ id as u64 ^ (st as u64 * 97));
            }
        }
        if input.lens == EarthBimLens::ShmDigitalTwin {
            for &(elev, ret) in input.shm_story_retention {
                mix(&mut h, ((elev * 100.0).round() as i64) as u64);
                mix(&mut h, ((ret * 1000.0).round() as i64) as u64);
            }
        }
        h
    }

    fn compute_subsurface_hash(input: &SubsurfaceSsiGpuInput<'_>) -> u64 {
        let mut h = 0xcbf29ce484222325_u64;
        let mix = |acc: &mut u64, v: u64| {
            *acc ^= v;
            *acc = acc.wrapping_mul(0x100000001b3);
        };
        mix(&mut h, u64::from(input.config.ssi_coupling_enabled));
        mix(&mut h, u64::from(input.config.xray_subsurface_visible));
        mix(&mut h, input.config.borehole_preset as u64 + 1);
        mix(&mut h, input.config.groundwater_depth_m.to_bits());
        mix(&mut h, u64::from(input.config.liquefaction_trigger_active));
        mix(&mut h, (input.heading_deg * 100.0).round() as i64 as u64);
        mix(&mut h, input.project.columns.len() as u64);
        mix(&mut h, input.project.footings.len() as u64);
        if let Some((bmin, bmax)) = input.project.plan_extents_mm() {
            mix(&mut h, bmin[0].to_bits() ^ bmax[0].to_bits());
            mix(&mut h, bmin[1].to_bits() ^ bmax[1].to_bits());
        }
        if let Some(rep) = input.report {
            mix(&mut h, (rep.vs30_m_s * 10.0).round() as u64);
            mix(&mut h, (rep.liquefaction_potential_index * 100.0).round() as u64);
            mix(&mut h, (rep.recommended_pile_depth_m * 10.0).round() as u64);
        }
        h
    }

    /// Synchronizes decoded Real Earth Web Mercator tiles from `atlas` into pending GPU uploads
    /// and rebuilds the spherical (`zoom < 11.5`) or RTC ENU draped (`zoom >= 11.5`) tile surface mesh.
    #[allow(clippy::too_many_arguments)]
    pub fn sync_real_earth_tiles(
        &mut self,
        rect: Rect,
        world_map: &SlippyMapState,
        camera: &GlobeCamera,
        ground_origin_lat_lon: (f64, f64),
        ground_origin_anchored: bool,
        show_terrain_contours: bool,
        active_site_tin: Option<&TinSurfaceMesh>,
        basemap: crate::core::gis::RealEarthBasemapMode,
        atlas: &mut crate::core::gis::EarthTileAtlasCache,
        dem_cache: Option<&crate::core::gis::EarthDemTileCache>,
    ) {
        let new_uploads = atlas.take_pending_gpu_uploads();
        if !new_uploads.is_empty() {
            self.pending_tile_uploads.extend(new_uploads);
        }

        if !basemap.uses_live_tiles() {
            if self.cached_tile_mesh_hash != 0 {
                self.cached_tile_mesh_hash = 0;
                self.last_earth_tile_tris = 0;
                self.pending_planet_tiles = Some((0, EarthTileMeshPayload::default()));
                self.pending_site_tiles = Some((0, EarthTileMeshPayload::default()));
            }
            return;
        }

        let visible = crate::core::gis::compute_visible_tiles(
            world_map.center_lat_lon.0,
            world_map.center_lat_lon.1,
            world_map.zoom_level,
            rect.width(),
            rect.height(),
            camera.tilt_deg,
            basemap,
        );
        let mut resolved = Vec::with_capacity(visible.len());
        for key in visible {
            if let Some(rt) = atlas.resolve_tile_with_ancestor_fallback(key) {
                resolved.push(rt);
            }
        }

        let effective_site_origin = if ground_origin_anchored
            && (ground_origin_lat_lon.0 - world_map.center_lat_lon.0).abs() < 0.35
            && (ground_origin_lat_lon.1 - world_map.center_lat_lon.1).abs() < 0.35
        {
            ground_origin_lat_lon
        } else {
            world_map.center_lat_lon
        };
        let sphere_mode = world_map.zoom_level < 11.5;
        let tin_sig = active_site_tin.map_or(0_u64, |t| {
            (t.points.len() as u64)
                ^ (t.min_elevation.to_bits() as u64).rotate_left(13)
                ^ (t.max_elevation.to_bits() as u64).rotate_left(29)
                ^ (t.extent_x_m.to_bits() as u64).rotate_left(41)
        });
        let dem_sig = dem_cache.map_or(0_u64, |d| {
            d.revision()
                ^ (u64::from(d.enabled) << 63)
                ^ (d.vertical_exaggeration.to_bits() as u64).rotate_left(17)
                ^ ((world_map.zoom_level.round() as i64 as u64).rotate_left(7))
        });
        let rev = compute_tile_mesh_hash(
            &resolved,
            effective_site_origin,
            sphere_mode,
            show_terrain_contours,
            tin_sig ^ dem_sig.wrapping_mul(0x9e37_79b9_7f4a_7c15),
        );
        if rev == self.cached_tile_mesh_hash {
            return;
        }
        self.cached_tile_mesh_hash = rev;
        let mesh = build_earth_tile_surface_mesh_with_dem(
            &resolved,
            effective_site_origin,
            world_map.zoom_level,
            show_terrain_contours,
            active_site_tin,
            dem_cache,
        );
        self.last_earth_tile_tris = mesh.indices.len() / 3;
        if sphere_mode {
            self.pending_planet_tiles = Some((rev, mesh));
            self.pending_site_tiles = Some((rev, EarthTileMeshPayload::default()));
        } else {
            self.pending_planet_tiles = Some((rev, EarthTileMeshPayload::default()));
            self.pending_site_tiles = Some((rev, mesh));
        }
    }

    /// Rebuilds the live-streamed 3D OpenStreetMap context mesh (buildings, roads, waterways)
    /// when OSM cache, visibility toggles, selected building, origin, DEM relief, or theme changes.
    #[allow(clippy::too_many_arguments)]
    pub fn sync_live_osm_context(
        &mut self,
        osm_cache: &crate::core::gis::EarthOsmContextCache,
        world_map: &SlippyMapState,
        ground_origin_lat_lon: (f64, f64),
        ground_origin_anchored: bool,
        show_terrain_contours: bool,
        active_site_tin: Option<&TinSurfaceMesh>,
        dem_cache: Option<&crate::core::gis::EarthDemTileCache>,
    ) {
        if !osm_cache.enabled
            || world_map.zoom_level < crate::core::gis::OSM_MIN_DISPLAY_ZOOM
            || osm_cache.loaded_tile_count() == 0
        {
            if self.cached_live_osm_hash != 0 {
                self.cached_live_osm_hash = 0;
                self.last_live_osm_tris = 0;
                self.pending_live_osm = Some((0, GpuMeshPayload::default()));
            }
            return;
        }
        let effective_origin = if ground_origin_anchored
            && (ground_origin_lat_lon.0 - world_map.center_lat_lon.0).abs() < 0.35
            && (ground_origin_lat_lon.1 - world_map.center_lat_lon.1).abs() < 0.35
        {
            ground_origin_lat_lon
        } else {
            world_map.center_lat_lon
        };
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        let mix = |acc: &mut u64, v: u64| {
            *acc ^= v;
            *acc = acc.wrapping_mul(0x0100_0000_01b3);
        };
        mix(&mut h, osm_cache.revision());
        mix(&mut h, u64::from(osm_cache.show_buildings));
        mix(&mut h, u64::from(osm_cache.show_roads) << 1);
        mix(&mut h, u64::from(osm_cache.show_waterways) << 2);
        mix(&mut h, osm_cache.selected_way_id.unwrap_or(0));
        mix(&mut h, osm_cache.suppressed_way_ids.len() as u64);
        mix(&mut h, (effective_origin.0 * 100_000.0).round() as i64 as u64);
        mix(&mut h, (effective_origin.1 * 100_000.0).round() as i64 as u64);
        mix(&mut h, u64::from(show_terrain_contours));
        mix(&mut h, world_map.tile_provider as u64 + 1);
        if let Some(d) = dem_cache {
            mix(&mut h, d.revision());
            mix(&mut h, u64::from(d.enabled));
            mix(&mut h, d.vertical_exaggeration.to_bits() as u64);
        }
        if let Some(t) = active_site_tin {
            mix(&mut h, t.points.len() as u64);
            mix(&mut h, t.min_elevation.to_bits() as u64);
        }
        if h == self.cached_live_osm_hash {
            return;
        }
        self.cached_live_osm_hash = h;
        let mesh = build_rtc_live_osm_context_mesh(
            osm_cache,
            effective_origin,
            world_map.zoom_level,
            show_terrain_contours,
            active_site_tin,
            dem_cache,
            world_map.tile_provider,
        );
        self.last_live_osm_tris = mesh.indices.len() / 3;
        self.pending_live_osm = Some((h, mesh));
    }

    /// Schedules the 100% Pure WebGPU (`egui_wgpu`) 3D Vector Earth pass onto `painter`.
    #[allow(clippy::too_many_arguments)]
    pub fn schedule_paint_pass(
        &mut self,
        ui: &egui::Ui,
        painter: &egui::Painter,
        rect: Rect,
        earth_world: &PlanetaryWorldState,
        world_map: &SlippyMapState,
        ground_origin_lat_lon: (f64, f64),
        ground_origin_anchored: bool,
        show_terrain_contours: bool,
        realistic_landscape: bool,
        sea_level_m: f32,
        active_site_tin: Option<&TinSurfaceMesh>,
        world_index: &WorldSpatialIndex,
        active_rel_path: Option<&str>,
        urban_vectors: &UrbanVectorLayerCache,
        city_scene: Option<&IfcxCityScene>,
        water_surface_input: Option<CoastalWaterGpuInput<'_>>,
        active_bim: Option<ActiveBimGpuInput<'_>>,
        hazard_input: Option<DistrictHazardGpuInput<'_>>,
        subsurface_input: Option<SubsurfaceSsiGpuInput<'_>>,
        portfolio_input: Option<PortfolioGpuOverlayInput<'_>>,
        hinge_input: Option<PlasticHingeGpuInput<'_>>,
        fragility_input: Option<FragilityLossGpuInput<'_>>,
        shm_input: Option<ShmTriageGpuInput<'_>>,
        evacuation_input: Option<EvacuationLifelineGpuInput<'_>>,
        risk_heatmap_input: Option<DistrictRiskHeatmapGpuInput<'_>>,
        field_qaqc_input: Option<FieldQaqcGpuInput<'_>>,
        eigenflow_input: Option<EigenFlowGpuInput<'_>>,
        extreme_events_input: Option<ExtremeEventsGpuInput<'_>>,
        isolation_input: Option<IsolationGpuInput<'_>>,
        wind_input: Option<WindGpuInput<'_>>,
        shear_wall_input: Option<ShearWallGpuInput<'_>>,
        connection_input: Option<ConnectionGpuInput<'_>>,
        prestress_input: Option<PrestressGpuInput<'_>>,
        composite_input: Option<CompositeGpuInput<'_>>,
        reliability_input: Option<ReliabilityGpuInput<'_>>,
        foundation_input: Option<FoundationGpuInput<'_>>,
        construction_lca_input: Option<ConstructionLcaGpuInput<'_>>,
        zoning_envelope_input: Option<ZoningEnvelopeGpuInput<'_>>,
        spatial_program_input: Option<SpatialProgramGpuInput<'_>>,
        massing_study_input: Option<MassingStudyGpuInput<'_>>,
        solar_envelope_input: Option<SolarEnvelopeGpuInput<'_>>,
        daylight_interior_input: Option<DaylightInteriorGpuInput<'_>>,
        mep_systems_input: Option<MepSystemsGpuInput<'_>>,
        clash_guardrail_input: Option<ClashGuardrailGpuInput<'_>>,
        urban_utilities_input: Option<UrbanUtilitiesGpuInput<'_>>,
        hazard_compute_input: Option<HazardComputeInput>,
        section_box: &crate::views::universal_canvas::SectionBoxConfig,
        measure_3d: &crate::views::universal_canvas::SpatialMeasure3DState,
    ) -> bool {
        if !self.ready || (!ALWAYS_ON_PURE_WEBGPU && !self.enabled) || !rect.is_positive() {
            return false;
        }

        let theme = world_map.tile_provider;
        let xform = GlobeScreenTransform::from_view(
            rect,
            world_map.center_lat_lon.0,
            world_map.center_lat_lon.1,
            world_map.zoom_level,
            &earth_world.camera,
        );
        let site_origin = if ground_origin_anchored
            && (ground_origin_lat_lon.0 - world_map.center_lat_lon.0).abs() < 0.35
            && (ground_origin_lat_lon.1 - world_map.center_lat_lon.1).abs() < 0.35
        {
            ground_origin_lat_lon
        } else {
            world_map.center_lat_lon
        };
        let render_site_pass = world_map.zoom_level >= 10.5;
        let time_secs = (ui.ctx().input(|i| i.time) % 3600.0) as f32;
        let (shadow_center_enu, shadow_half_extent_m) = if let Some(ref bim_in) = active_bim {
            let max_z_m = bim_in
                .project
                .levels
                .iter()
                .map(|l| l.elevation_mm as f32 * 0.001)
                .fold(0.0_f32, f32::max);
            if let Some((bmin, bmax)) = bim_in.project.plan_extents_mm() {
                let cx_m = 0.5 * (bmin[0] + bmax[0]) * 0.001;
                let cy_m = 0.5 * (bmin[1] + bmax[1]) * 0.001;
                let rad = bim_in.heading_deg.to_radians();
                let (sr, cr) = (rad.sin(), rad.cos());
                let ex = (cx_m * cr - cy_m * sr) as f32;
                let ey = (cx_m * sr + cy_m * cr) as f32;
                let span_x = ((bmax[0] - bmin[0]) * 0.001) as f32;
                let span_y = ((bmax[1] - bmin[1]) * 0.001) as f32;
                let he = (span_x.hypot(span_y).max(max_z_m) * 0.85 + 22.0).clamp(36.0, 140.0);
                ([ex, ey, max_z_m * 0.45], he)
            } else {
                ([0.0, 0.0, (max_z_m * 0.45).max(8.0)], 64.0)
            }
        } else {
            ([0.0, 0.0, 10.0], 64.0)
        };
        let uniforms = RtcCameraUniforms::from_globe_xform(
            &xform,
            theme,
            &earth_world.camera,
            site_origin,
            time_secs,
            render_site_pass,
        )
        .with_section_box(section_box)
        .with_hardware_shadows(
            self.hardware_shadows_enabled,
            shadow_center_enu,
            shadow_half_extent_m,
        );

        let pal = theme.palette();
        if render_site_pass && xform.d_surf < 0.25 {
            let (zenith_c, horizon_c) = compute_sky_dome_zenith_horizon_colors(
                theme,
                uniforms.night_mix,
                uniforms.golden_mix,
                uniforms.sky_dome_intensity,
            );
            let mut sky_mesh = egui::epaint::Mesh::default();
            for (pos, color) in [
                (rect.left_top(), zenith_c),
                (rect.right_top(), zenith_c),
                (rect.right_bottom(), horizon_c),
                (rect.left_bottom(), horizon_c),
            ] {
                sky_mesh.vertices.push(egui::epaint::Vertex {
                    pos,
                    uv: egui::epaint::WHITE_UV,
                    color,
                });
            }
            sky_mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
            painter.add(egui::Shape::mesh(sky_mesh));
        } else {
            painter.rect_filled(rect, egui::CornerRadius::same(10), pal.space_bg);
            crate::core::gis::earth_globe::paint_cosmos_starfield(
                painter,
                rect,
                world_map.center_lat_lon,
                theme,
            );
        }
        let r_limb = xform.globe_limb_radius_px();
        if earth_world.show_atmosphere && xform.d_surf > 0.25 && r_limb < rect.height() * 2.2 {
            let [ar, ag, ab] = pal.atmosphere_rgb;
            let limb_center = xform
                .project_lat_lon_elev(0.0, 0.0, -EARTH_RADIUS_METERS)
                .map_or(rect.center(), |(p, _, _)| p);
            for (scale, alpha) in [(1.14_f32, 10_u8), (1.09, 20), (1.045, 42), (1.015, 76)] {
                painter.circle_filled(
                    limb_center,
                    r_limb * scale,
                    Color32::from_rgba_unmultiplied(ar, ag, ab, alpha),
                );
            }
        }

        let pending_planet = if self.cached_planet_theme != Some(theme) {
            let mesh = build_planetary_vector_globe_mesh(theme);
            self.last_planet_tris = mesh.indices.len() / 3;
            self.cached_planet_theme = Some(theme);
            Some((theme, mesh))
        } else {
            None
        };

        let zoom_bucket = if world_map.zoom_level >= 16.5 {
            2
        } else if world_map.zoom_level >= 12.5 {
            1
        } else {
            0
        };
        let pending_site = if render_site_pass {
            let rev = Self::compute_site_hash(
                theme,
                site_origin,
                zoom_bucket,
                show_terrain_contours,
                realistic_landscape,
                sea_level_m,
                active_site_tin,
                world_index,
                active_rel_path,
                urban_vectors,
                city_scene,
            );
            if rev != self.cached_site_hash {
                let mesh = build_rtc_site_scene_mesh_with_landscape(
                    theme,
                    site_origin,
                    world_map.zoom_level,
                    show_terrain_contours,
                    active_site_tin,
                    world_index,
                    active_rel_path,
                    urban_vectors,
                    city_scene,
                    realistic_landscape,
                    sea_level_m,
                );
                self.last_site_tris = mesh.indices.len() / 3;
                self.cached_site_hash = rev;
                Some((rev, mesh))
            } else {
                None
            }
        } else {
            None
        };

        let pending_bim = if render_site_pass {
            if let Some(ref bim_in) = active_bim {
                let rev = Self::compute_active_bim_hash(bim_in)
                    ^ self.bim_visibility.bitmask().wrapping_mul(0x9e37_79b9_7f4a_7c15)
                    ^ u64::from(self.concrete_xray_mode).wrapping_mul(0x517c_c1b7_2722_0a95);
                if rev != self.cached_bim_hash {
                    let mesh = self.bim_dirty_cache.rebuild(
                        bim_in,
                        &self.bim_visibility,
                        self.concrete_xray_mode,
                        rev,
                    );
                    self.last_bim_tris = mesh.indices.len() / 3;
                    self.cached_bim_hash = rev;
                    Some((rev, mesh))
                } else {
                    None
                }
            } else {
                None
            }
        } else {
            None
        };

        let pending_bim_shadows = if render_site_pass {
            if let Some(ref bim_in) = active_bim {
                let qx = (uniforms.sun_dir_site[0] * 100.0).round() as i64 as u64;
                let qy = (uniforms.sun_dir_site[1] * 100.0).round() as i64 as u64;
                let qz = (uniforms.sun_dir_site[2] * 100.0).round() as i64 as u64;
                let sh_rev = Self::compute_active_bim_hash(bim_in)
                    ^ qx.wrapping_mul(0x9e37_79b9_7f4a_7c15)
                    ^ qy.wrapping_mul(0xbf58_476d_1ce4_e5b9)
                    ^ qz.wrapping_mul(0x94d0_49bb_1331_11eb);
                if sh_rev != self.cached_bim_shadows_hash {
                    let mesh = build_rtc_bim_ground_shadows_mesh(
                        bim_in.project,
                        bim_in.heading_deg,
                        uniforms.sun_dir_site,
                        0.0,
                    );
                    self.last_bim_shadows_tris = mesh.indices.len() / 3;
                    self.cached_bim_shadows_hash = sh_rev;
                    Some((sh_rev, mesh))
                } else {
                    None
                }
            } else {
                None
            }
        } else {
            None
        };

        let pending_force_diagrams = if render_site_pass && self.force_diagram_mode.is_active() {
            if let Some(ref snap) = self.active_force_diagram_snapshot {
                let heading_deg = active_bim.as_ref().map_or(0.0, |b| b.heading_deg);
                let mut rev: u64 = ((self.force_diagram_mode as u64) + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15)
                    ^ ((snap.combination as u64) + 1).wrapping_mul(0xbf58_476d_1ce4_e5b9)
                    ^ (self.force_diagram_scale.to_bits() as u64).rotate_left(13)
                    ^ (heading_deg.to_bits().rotate_left(7))
                    ^ ((snap.members.len() as u64) << 16)
                    ^ ((snap.reactions.len() as u64) << 32)
                    ^ snap.peak_moment_knm.to_bits()
                    ^ snap.peak_shear_kn.to_bits().rotate_left(19)
                    ^ snap.peak_axial_kn.to_bits().rotate_left(37);
                if rev == 0 {
                    rev = 1;
                }
                if rev != self.cached_force_diagrams_hash {
                    let mesh = build_rtc_force_diagram_mesh(&ForceDiagramGpuInput {
                        snapshot: snap,
                        mode: self.force_diagram_mode,
                        scale: self.force_diagram_scale,
                        heading_deg,
                    });
                    self.last_force_diagrams_tris = mesh.indices.len() / 3;
                    self.cached_force_diagrams_hash = rev;
                    Some((rev, mesh))
                } else {
                    None
                }
            } else if self.cached_force_diagrams_hash != 0 {
                self.cached_force_diagrams_hash = 0;
                self.last_force_diagrams_tris = 0;
                Some((0, GpuMeshPayload::default()))
            } else {
                None
            }
        } else if self.cached_force_diagrams_hash != 0 {
            self.cached_force_diagrams_hash = 0;
            self.last_force_diagrams_tris = 0;
            Some((0, GpuMeshPayload::default()))
        } else {
            None
        };

        let pending_load_arrows = if render_site_pass && self.show_load_arrows {
            if let Some(ref bim_in) = active_bim {
                let mut rev: u64 = bim_in.project.content_revision_hash()
                    ^ (self.load_arrows_scale.to_bits() as u64).rotate_left(17)
                    ^ (bim_in.heading_deg.to_bits().rotate_left(9))
                    ^ 0x517c_c1b7_2722_0a95;
                if let Some(ref snap) = self.active_force_diagram_snapshot {
                    rev ^= ((snap.combination as u64) + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15)
                        ^ ((snap.applied_loads.len() as u64) << 24)
                        ^ snap.total_vertical_reaction_kn.to_bits().rotate_left(7);
                }
                if rev == 0 {
                    rev = 1;
                }
                if rev != self.cached_load_arrows_hash {
                    let mesh = build_rtc_load_arrows_mesh(&LoadArrowsGpuInput {
                        snapshot: self.active_force_diagram_snapshot.as_ref(),
                        project: &bim_in.project,
                        scale: self.load_arrows_scale,
                        heading_deg: bim_in.heading_deg,
                    });
                    self.last_load_arrows_tris = mesh.indices.len() / 3;
                    self.cached_load_arrows_hash = rev;
                    Some((rev, mesh))
                } else {
                    None
                }
            } else if self.cached_load_arrows_hash != 0 {
                self.cached_load_arrows_hash = 0;
                self.last_load_arrows_tris = 0;
                Some((0, GpuMeshPayload::default()))
            } else {
                None
            }
        } else if self.cached_load_arrows_hash != 0 {
            self.cached_load_arrows_hash = 0;
            self.last_load_arrows_tris = 0;
            Some((0, GpuMeshPayload::default()))
        } else {
            None
        };

        let pending_story_drift = if render_site_pass && self.show_story_drift {
            if let Some(ref rep) = self.active_story_drift_report {
                let heading_deg = active_bim.as_ref().map_or(0.0, |b| b.heading_deg);
                let mut rev: u64 = ((rep.stories.len() as u64) + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15)
                    ^ ((rep.config.risk_category as u64) + 1).wrapping_mul(0xbf58_476d_1ce4_e5b9)
                    ^ (rep.config.cd_factor.to_bits().rotate_left(11))
                    ^ (rep.max_drift_ratio.to_bits().rotate_left(19))
                    ^ (rep.max_torsional_ratio.to_bits().rotate_left(29))
                    ^ (rep.max_pdelta_theta.to_bits().rotate_left(37))
                    ^ (heading_deg.to_bits().rotate_left(7));
                if rev == 0 {
                    rev = 1;
                }
                if rev != self.cached_story_drift_hash {
                    let mesh = build_rtc_story_drift_mesh(&StoryDriftGpuInput {
                        report: rep,
                        heading_deg,
                    });
                    self.last_story_drift_tris = mesh.indices.len() / 3;
                    self.cached_story_drift_hash = rev;
                    Some((rev, mesh))
                } else {
                    None
                }
            } else if self.cached_story_drift_hash != 0 {
                self.cached_story_drift_hash = 0;
                self.last_story_drift_tris = 0;
                Some((0, GpuMeshPayload::default()))
            } else {
                None
            }
        } else if self.cached_story_drift_hash != 0 {
            self.cached_story_drift_hash = 0;
            self.last_story_drift_tris = 0;
            Some((0, GpuMeshPayload::default()))
        } else {
            None
        };

        let pending_grid_datum = if render_site_pass && self.show_3d_grid_datum {
            if let Some(ref bim_in) = active_bim {
                let show_grids = self.bim_visibility.show_grid_and_axes;
                let mut rev: u64 = bim_in.project.content_revision_hash()
                    ^ ((self.active_datum_story_idx as u64) + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15)
                    ^ (bim_in.heading_deg.to_bits().rotate_left(13))
                    ^ ((show_grids as u64) << 41);
                if rev == 0 {
                    rev = 1;
                }
                if rev != self.cached_grid_datum_hash {
                    let mesh = build_rtc_grid_datum_mesh(&GridDatumGpuInput {
                        project: &bim_in.project,
                        active_story_idx: self.active_datum_story_idx,
                        show_grids,
                        show_levels: true,
                        heading_deg: bim_in.heading_deg,
                    });
                    self.last_grid_datum_tris = mesh.indices.len() / 3;
                    self.cached_grid_datum_hash = rev;
                    Some((rev, mesh))
                } else {
                    None
                }
            } else if self.cached_grid_datum_hash != 0 {
                self.cached_grid_datum_hash = 0;
                self.last_grid_datum_tris = 0;
                Some((0, GpuMeshPayload::default()))
            } else {
                None
            }
        } else if self.cached_grid_datum_hash != 0 {
            self.cached_grid_datum_hash = 0;
            self.last_grid_datum_tris = 0;
            Some((0, GpuMeshPayload::default()))
        } else {
            None
        };

        let pending_slab_audit = if render_site_pass && self.show_slab_audit {
            if let (Some(ref rep), Some(ref bim_in)) = (&self.active_slab_audit_report, &active_bim) {
                let heading_deg = bim_in.heading_deg;
                let mut rev: u64 = bim_in.project.content_revision_hash()
                    ^ ((rep.config.metric as u64) + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15)
                    ^ rep.config.fc_mpa.to_bits().rotate_left(17)
                    ^ rep.config.deflection_limit_ratio.to_bits().rotate_left(29)
                    ^ heading_deg.to_bits().rotate_left(9);
                if rev == 0 {
                    rev = 1;
                }
                if rev != self.cached_slab_audit_hash {
                    let mesh = build_rtc_slab_audit_mesh(&SlabAuditGpuInput {
                        project: &bim_in.project,
                        report: rep,
                        heading_deg,
                    });
                    self.last_slab_audit_tris = mesh.indices.len() / 3;
                    self.cached_slab_audit_hash = rev;
                    Some((rev, mesh))
                } else {
                    None
                }
            } else if self.cached_slab_audit_hash != 0 {
                self.cached_slab_audit_hash = 0;
                self.last_slab_audit_tris = 0;
                Some((0, GpuMeshPayload::default()))
            } else {
                None
            }
        } else if self.cached_slab_audit_hash != 0 {
            self.cached_slab_audit_hash = 0;
            self.last_slab_audit_tris = 0;
            Some((0, GpuMeshPayload::default()))
        } else {
            None
        };

        let pending_rebar_cages = if render_site_pass && (self.rebar_3d_visible || self.concrete_xray_mode) {
            if let Some(ref bim_in) = active_bim {
                if !bim_in.project.rebars.is_empty() {
                    let highlight_host_id = self
                        .active_direct_manip
                        .as_ref()
                        .and_then(|dm| dm.selected)
                        .map(|(_, id)| id);
                    let mut rev: u64 = (bim_in.project.rebars.len() as u64).wrapping_mul(131)
                        ^ ((bim_in.heading_deg.round() as i64 as u64) << 18)
                        ^ highlight_host_id.map_or(0, |id| (id as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
                    for bar in bim_in.project.rebars.iter().take(64) {
                        rev = rev
                            .wrapping_mul(131)
                            .wrapping_add((bar.id as u64) ^ ((bar.host_id as u64) << 16))
                            ^ (bar.diameter_mm.to_bits().rotate_left(7))
                            ^ ((bar.points_3d.len() as u64) << 24);
                        if let Some(p0) = bar.points_3d.first() {
                            rev ^= p0[0].to_bits() ^ p0[2].to_bits().rotate_left(19);
                        }
                    }
                    if rev == 0 {
                        rev = 1;
                    }
                    if rev != self.cached_rebar_cages_hash {
                        let mesh = build_rtc_rebar_cage_mesh(&RebarCageGpuInput {
                            project: bim_in.project,
                            heading_deg: bim_in.heading_deg,
                            highlight_host_id,
                        });
                        self.last_rebar_cages_tris = mesh.indices.len() / 3;
                        self.cached_rebar_cages_hash = rev;
                        Some((rev, mesh))
                    } else {
                        None
                    }
                } else if self.cached_rebar_cages_hash != 0 {
                    self.cached_rebar_cages_hash = 0;
                    self.last_rebar_cages_tris = 0;
                    Some((0, GpuMeshPayload::default()))
                } else {
                    None
                }
            } else {
                None
            }
        } else if self.cached_rebar_cages_hash != 0 {
            self.cached_rebar_cages_hash = 0;
            self.last_rebar_cages_tris = 0;
            Some((0, GpuMeshPayload::default()))
        } else {
            None
        };

        let pending_hazard = if render_site_pass {
            if let Some(ref hz_in) = hazard_input {
                let rev = hz_in.config.content_revision_hash()
                    ^ ((hz_in.report.resilience_score * 100.0).round() as u64).wrapping_mul(2654435761)
                    ^ (hz_in.neighborhood.contacts.len() as u64).wrapping_mul(1_000_003);
                if rev != self.cached_hazard_hash {
                    let mesh = build_rtc_district_hazard_mesh(hz_in);
                    self.last_hazard_tris = mesh.indices.len() / 3;
                    self.cached_hazard_hash = rev;
                    Some((rev, mesh))
                } else {
                    None
                }
            } else if self.cached_hazard_hash != 0 {
                self.cached_hazard_hash = 0;
                self.last_hazard_tris = 0;
                Some((0, GpuMeshPayload::default()))
            } else {
                None
            }
        } else {
            None
        };

        let pending_subsurface = if render_site_pass {
            if let Some(ref ss_in) = subsurface_input {
                let rev = Self::compute_subsurface_hash(ss_in);
                if rev != self.cached_subsurface_hash {
                    let mesh = build_rtc_subsurface_ssi_mesh(ss_in);
                    self.last_subsurface_tris = mesh.indices.len() / 3;
                    self.cached_subsurface_hash = rev;
                    Some((rev, mesh))
                } else {
                    None
                }
            } else if self.cached_subsurface_hash != 0 {
                self.cached_subsurface_hash = 0;
                self.last_subsurface_tris = 0;
                Some((0, GpuMeshPayload::default()))
            } else {
                None
            }
        } else {
            None
        };

        let pending_portfolio = if render_site_pass {
            if let Some(ref pf_in) = portfolio_input {
                let rev = pf_in.report.config.content_revision_hash()
                    ^ (pf_in.report.selected_frontier_idx as u64 + 1).wrapping_mul(1_000_003)
                    ^ (pf_in.report.total_buildings_evaluated as u64).wrapping_mul(2_654_435_761);
                if rev != self.cached_portfolio_hash {
                    let mesh = build_rtc_portfolio_retrofit_mesh(pf_in);
                    self.last_portfolio_tris = mesh.indices.len() / 3;
                    self.cached_portfolio_hash = rev;
                    Some((rev, mesh))
                } else {
                    None
                }
            } else if self.cached_portfolio_hash != 0 {
                self.cached_portfolio_hash = 0;
                self.last_portfolio_tris = 0;
                Some((0, GpuMeshPayload::default()))
            } else {
                None
            }
        } else {
            None
        };

        let pending_hinges = if render_site_pass {
            if let Some(ref hg_in) = hinge_input {
                let mut rev = ((hg_in.frame.time_s * 1000.0).round() as u64).wrapping_mul(2_654_435_761)
                    ^ (hg_in.frame.active_hinges.len() as u64).wrapping_mul(1_000_003)
                    ^ u64::from(hg_in.show_hinges)
                    ^ ((hg_in.deform_scale * 100.0).round() as u64)
                    ^ ((hg_in.heading_deg * 100.0).round() as i64 as u64);
                rev ^= (hg_in.frame.ground_accel_g * 10_000.0).round() as i64 as u64;
                rev ^= (hg_in.frame.ground_accel_z_g * 10_000.0).round() as i64 as u64;
                if rev != self.cached_hinge_hash {
                    let mesh = build_rtc_plastic_hinge_mesh(hg_in);
                    self.last_hinge_tris = mesh.indices.len() / 3;
                    self.cached_hinge_hash = rev;
                    Some((rev, mesh))
                } else {
                    None
                }
            } else if self.cached_hinge_hash != 0 {
                self.cached_hinge_hash = 0;
                self.last_hinge_tris = 0;
                Some((0, GpuMeshPayload::default()))
            } else {
                None
            }
        } else {
            None
        };

        let pending_fragility = if render_site_pass {
            if let Some(ref fg_in) = fragility_input {
                let rev = (fg_in.synthesis.story_losses.len() as u64 + 1).wrapping_mul(1_000_003)
                    ^ ((fg_in.synthesis.total_repair_cost_usd * 10.0).round() as u64)
                    ^ u64::from(fg_in.visible).wrapping_mul(2_654_435_761)
                    ^ ((fg_in.heading_deg * 100.0).round() as i64 as u64);
                if rev != self.cached_fragility_hash {
                    let mesh = build_rtc_fragility_loss_mesh(fg_in);
                    self.last_fragility_tris = mesh.indices.len() / 3;
                    self.cached_fragility_hash = rev;
                    Some((rev, mesh))
                } else {
                    None
                }
            } else if self.cached_fragility_hash != 0 {
                self.cached_fragility_hash = 0;
                self.last_fragility_tris = 0;
                Some((0, GpuMeshPayload::default()))
            } else {
                None
            }
        } else {
            None
        };

        let pending_shm = if render_site_pass {
            if let Some(ref sh_in) = shm_input {
                let rev = sh_in.report.bim_revision_hash
                    ^ ((sh_in.report.sensors.len() as u64 + 1).wrapping_mul(1_000_003))
                    ^ ((sh_in.report.atc20_placard as u64 + 1).wrapping_mul(2_654_435_761))
                    ^ ((sh_in.report.district_placards.len() as u64).wrapping_mul(97))
                    ^ u64::from(sh_in.visible).wrapping_mul(73)
                    ^ ((sh_in.heading_deg * 100.0).round() as i64 as u64);
                if rev != self.cached_shm_hash {
                    let mesh = build_rtc_shm_triage_mesh(sh_in);
                    self.last_shm_tris = mesh.indices.len() / 3;
                    self.cached_shm_hash = rev;
                    Some((rev, mesh))
                } else {
                    None
                }
            } else if self.cached_shm_hash != 0 {
                self.cached_shm_hash = 0;
                self.last_shm_tris = 0;
                Some((0, GpuMeshPayload::default()))
            } else {
                None
            }
        } else {
            None
        };

        let pending_evacuation = if render_site_pass {
            if let Some(ref ev_in) = evacuation_input {
                let rev = ev_in.report.config.content_revision_hash()
                    ^ ((ev_in.report.edges.len() as u64 + 1).wrapping_mul(1_000_003))
                    ^ ((ev_in.report.blocked_edges as u64 + 1).wrapping_mul(2_654_435_761))
                    ^ ((ev_in.report.routes.len() as u64).wrapping_mul(131))
                    ^ u64::from(ev_in.visible).wrapping_mul(97);
                if rev != self.cached_evacuation_hash {
                    let mesh = build_rtc_evacuation_lifelines_mesh(ev_in);
                    self.last_evacuation_tris = mesh.indices.len() / 3;
                    self.cached_evacuation_hash = rev;
                    Some((rev, mesh))
                } else {
                    None
                }
            } else if self.cached_evacuation_hash != 0 {
                self.cached_evacuation_hash = 0;
                self.last_evacuation_tris = 0;
                Some((0, GpuMeshPayload::default()))
            } else {
                None
            }
        } else {
            None
        };

        let pending_risk_heatmap = if render_site_pass {
            if let Some(ref rh_in) = risk_heatmap_input {
                let rev = rh_in.report.content_hash
                    ^ ((rh_in.opacity * 100.0).round() as u64).wrapping_mul(1_000_003)
                    ^ u64::from(rh_in.visible).wrapping_mul(2_654_435_761);
                if rev != self.cached_risk_heatmap_hash {
                    let mesh = build_rtc_district_risk_heatmap_mesh(rh_in);
                    self.last_risk_heatmap_tris = mesh.indices.len() / 3;
                    self.cached_risk_heatmap_hash = rev;
                    Some((rev, mesh))
                } else {
                    None
                }
            } else if self.cached_risk_heatmap_hash != 0 {
                self.cached_risk_heatmap_hash = 0;
                self.last_risk_heatmap_tris = 0;
                Some((0, GpuMeshPayload::default()))
            } else {
                None
            }
        } else {
            None
        };

        let pending_field_qaqc = if render_site_pass {
            if let Some(ref fq_in) = field_qaqc_input {
                let mut rev: u64 = (fq_in.report.waypoints.len() as u64)
                    ^ ((fq_in.report.open_ncr_count as u64) << 12)
                    ^ ((fq_in.report.itp_cleared_count as u64) << 20)
                    ^ ((fq_in.heading_deg.round() as u64) << 28)
                    ^ u64::from(fq_in.visible).wrapping_mul(0x9E37_79B9_7F4A_7C15);
                for wp in &fq_in.report.waypoints {
                    rev = rev.wrapping_mul(131).wrapping_add(wp.id as u64 + wp.status as u64 * 17);
                }
                if rev != self.cached_field_qaqc_hash {
                    let mesh = build_rtc_field_qaqc_mesh(fq_in);
                    self.last_field_qaqc_tris = mesh.indices.len() / 3;
                    self.cached_field_qaqc_hash = rev;
                    Some((rev, mesh))
                } else {
                    None
                }
            } else if self.cached_field_qaqc_hash != 0 {
                self.cached_field_qaqc_hash = 0;
                self.last_field_qaqc_tris = 0;
                Some((0, GpuMeshPayload::default()))
            } else {
                None
            }
        } else {
            None
        };

        let pending_eigen_fusion = if render_site_pass {
            if let (Some(ref bim_in), Some(ref fusion_rep)) =
                (active_bim.as_ref(), self.active_eigen_fusion_overlay.as_ref())
            {
                let mut rev: u64 = (fusion_rep.iterations.len() as u64).wrapping_mul(131)
                    ^ ((fusion_rep.bottleneck_member_ids.len() as u64) << 12)
                    ^ ((fusion_rep.total_retrofit_steps as u64) << 20)
                    ^ ((bim_in.heading_deg.round() as i64 as u64) << 28)
                    ^ u64::from(fusion_rep.converged).wrapping_mul(0x9E37_79B9_7F4A_7C15);
                for b in fusion_rep.final_ifcx_sha256_prefix.bytes() {
                    rev = rev.wrapping_mul(131).wrapping_add(b as u64);
                }
                if rev != self.cached_eigen_fusion_hash {
                    let mesh = build_rtc_eigen_fusion_mesh(&EigenFusionGpuInput {
                        project: bim_in.project,
                        report: fusion_rep,
                        heading_deg: bim_in.heading_deg,
                    });
                    self.last_eigen_fusion_tris = mesh.indices.len() / 3;
                    self.cached_eigen_fusion_hash = rev;
                    Some((rev, mesh))
                } else {
                    None
                }
            } else if self.cached_eigen_fusion_hash != 0 {
                self.cached_eigen_fusion_hash = 0;
                self.last_eigen_fusion_tris = 0;
                Some((0, GpuMeshPayload::default()))
            } else {
                None
            }
        } else {
            None
        };

        let pending_direct_manip = if render_site_pass {
            if let (Some(ref bim_in), Some(ref dm_in)) =
                (active_bim.as_ref(), self.active_direct_manip.as_ref())
            {
                if dm_in.selected.is_some()
                    || !dm_in.extra_selected.is_empty()
                    || dm_in.hovered.is_some()
                {
                    let mut rev: u64 = 0x517C_C1B7_2722_0A95;
                    let hash_pair = |r: &mut u64, pair: Option<(crate::core::BimElementKind, usize)>| {
                        *r = r.wrapping_mul(131);
                        if let Some((k, id)) = pair {
                            *r = r.wrapping_add(((k as u64 + 1) << 24) ^ (id as u64));
                        }
                    };
                    hash_pair(&mut rev, dm_in.selected);
                    hash_pair(&mut rev, dm_in.hovered);
                    rev = rev
                        .wrapping_mul(131)
                        .wrapping_add(dm_in.extra_selected.len() as u64);
                    for &(ek, eid) in &dm_in.extra_selected {
                        hash_pair(&mut rev, Some((ek, eid)));
                    }
                    rev = rev
                        .wrapping_mul(131)
                        .wrapping_add(dm_in.active_axis as u64 + 1)
                        ^ (u64::from(dm_in.show_gizmo) << 33)
                        ^ ((bim_in.heading_deg.round() as i64 as u64) << 18)
                        ^ ((bim_in.project.element_count() as u64) << 8);
                    for d in dm_in.drag_preview_delta_mm {
                        rev = rev.wrapping_mul(131).wrapping_add(d.round() as i64 as u64);
                    }
                    if let Some((sk, sid)) = dm_in.selected {
                        let pos_seed = match sk {
                            crate::core::BimElementKind::Column => bim_in
                                .project
                                .columns
                                .iter()
                                .find(|c| c.id == sid)
                                .map(|c| {
                                    (c.pos.0.round() as i64 as u64)
                                        ^ ((c.pos.1.round() as i64 as u64) << 16)
                                        ^ ((c.base_level_id as u64 + c.top_level_id as u64) << 32)
                                })
                                .unwrap_or(0),
                            crate::core::BimElementKind::Run => bim_in
                                .project
                                .runs
                                .iter()
                                .find(|r| r.id == sid)
                                .map(|r| {
                                    (r.start.0.round() as i64 as u64)
                                        ^ ((r.start.1.round() as i64 as u64) << 16)
                                })
                                .unwrap_or(0),
                            crate::core::BimElementKind::Wall => bim_in
                                .project
                                .walls
                                .iter()
                                .find(|w| w.id == sid)
                                .map(|w| {
                                    (w.start.0.round() as i64 as u64)
                                        ^ ((w.start.1.round() as i64 as u64) << 16)
                                })
                                .unwrap_or(0),
                            crate::core::BimElementKind::Slab => bim_in
                                .project
                                .slabs
                                .iter()
                                .find(|s| s.id == sid)
                                .and_then(|s| s.boundary.first())
                                .map(|p| (p.0.round() as i64 as u64) ^ ((p.1.round() as i64 as u64) << 16))
                                .unwrap_or(0),
                            crate::core::BimElementKind::Footing => bim_in
                                .project
                                .footings
                                .iter()
                                .find(|f| f.id == sid)
                                .map(|f| (f.pos.0.round() as i64 as u64) ^ ((f.pos.1.round() as i64 as u64) << 16))
                                .unwrap_or(0),
                        };
                        rev ^= pos_seed.wrapping_mul(0x9E37_79B9_7F4A_7C15);
                    }
                    if rev != self.cached_direct_manip_hash {
                        let mesh = build_rtc_direct_manip_mesh(&DirectManipGpuInput {
                            project: bim_in.project,
                            selected: dm_in.selected,
                            extra_selected: &dm_in.extra_selected,
                            hovered: dm_in.hovered,
                            active_axis: dm_in.active_axis,
                            drag_preview_delta_mm: dm_in.drag_preview_delta_mm,
                            heading_deg: bim_in.heading_deg,
                            show_gizmo: dm_in.show_gizmo,
                        });
                        self.last_direct_manip_tris = mesh.indices.len() / 3;
                        self.cached_direct_manip_hash = rev;
                        Some((rev, mesh))
                    } else {
                        None
                    }
                } else if self.cached_direct_manip_hash != 0 {
                    self.cached_direct_manip_hash = 0;
                    self.last_direct_manip_tris = 0;
                    Some((0, GpuMeshPayload::default()))
                } else {
                    None
                }
            } else if self.cached_direct_manip_hash != 0 {
                self.cached_direct_manip_hash = 0;
                self.last_direct_manip_tris = 0;
                Some((0, GpuMeshPayload::default()))
            } else {
                None
            }
        } else {
            None
        };

        let pending_eigenflow = if render_site_pass {
            if let Some(ref ef_in) = eigenflow_input {
                let wb = &ef_in.report.woodbury;
                let pat = ef_in.report.config.load_pattern as u64;
                let rev: u64 = (wb.disrupted_element_id as u64).wrapping_mul(131)
                    ^ wb.lambda_val.to_bits()
                    ^ (pat << 18)
                    ^ ((ef_in.active_step_idx as u64) << 24)
                    ^ ((ef_in.active_cascade_wave as u64) << 30)
                    ^ ((wb.redistributed_p2.len() as u64) << 36)
                    ^ ((ef_in.heading_deg.round() as u64) << 44)
                    ^ ((ef_in.report.cascade.waves.len() as u64) << 52)
                    ^ u64::from(ef_in.visible).wrapping_mul(0x9E37_79B9_7F4A_7C15);
                if rev != self.cached_eigenflow_hash {
                    let mesh = build_rtc_eigenflow_mesh(ef_in);
                    self.last_eigenflow_tris = mesh.indices.len() / 3;
                    self.cached_eigenflow_hash = rev;
                    Some((rev, mesh))
                } else {
                    None
                }
            } else if self.cached_eigenflow_hash != 0 {
                self.cached_eigenflow_hash = 0;
                self.last_eigenflow_tris = 0;
                Some((0, GpuMeshPayload::default()))
            } else {
                None
            }
        } else {
            None
        };

        let pending_extreme_events = if render_site_pass {
            if let Some(ref ex_in) = extreme_events_input {
                let c = &ex_in.report.config;
                let rev: u64 = ((c.mode as u64) << 4)
                    ^ ((c.explosive_type as u64) << 8)
                    ^ c.explosive_mass_kg.to_bits()
                    ^ c.standoff_distance_m.to_bits().rotate_left(7)
                    ^ c.exposure_minutes.to_bits().rotate_left(13)
                    ^ ((c.fire_story_idx as u64) << 28)
                    ^ ((c.fire_curve as u64) << 36)
                    ^ ((c.protection_kind as u64) << 40)
                    ^ ((ex_in.heading_deg.round() as u64) << 46)
                    ^ u64::from(ex_in.visible).wrapping_mul(0x9E37_79B9_7F4A_7C15);
                if rev != self.cached_extreme_events_hash {
                    let mesh = build_rtc_extreme_events_mesh(ex_in);
                    self.last_extreme_events_tris = mesh.indices.len() / 3;
                    self.cached_extreme_events_hash = rev;
                    Some((rev, mesh))
                } else {
                    None
                }
            } else if self.cached_extreme_events_hash != 0 {
                self.cached_extreme_events_hash = 0;
                self.last_extreme_events_tris = 0;
                Some((0, GpuMeshPayload::default()))
            } else {
                None
            }
        } else {
            None
        };

        let pending_isolation = if render_site_pass {
            if let Some(ref is_in) = isolation_input {
                let c = &is_in.report.config;
                let rev: u64 = ((c.isolator_type as u64) << 4)
                    ^ c.lrb_outer_diameter_mm.to_bits()
                    ^ c.fps_radius_mm.to_bits().rotate_left(7)
                    ^ c.fvd_damping_c.to_bits().rotate_left(13)
                    ^ ((c.num_dampers as u64) << 24)
                    ^ ((is_in.report.pads_3d.len() as u64) << 32)
                    ^ ((is_in.heading_deg.round() as u64) << 44)
                    ^ u64::from(is_in.visible).wrapping_mul(0x9E37_79B9_7F4A_7C15);
                if rev != self.cached_isolation_hash {
                    let mesh = build_rtc_isolation_mesh(is_in);
                    self.last_isolation_tris = mesh.indices.len() / 3;
                    self.cached_isolation_hash = rev;
                    Some((rev, mesh))
                } else {
                    None
                }
            } else if self.cached_isolation_hash != 0 {
                self.cached_isolation_hash = 0;
                self.last_isolation_tris = 0;
                Some((0, GpuMeshPayload::default()))
            } else {
                None
            }
        } else {
            None
        };

        let pending_wind = if render_site_pass {
            if let Some(ref wi_in) = wind_input {
                let c = &wi_in.report.config;
                let rev: u64 = ((c.exposure as u64) << 4)
                    ^ ((c.risk_category as u64) << 8)
                    ^ ((c.enclosure as u64) << 12)
                    ^ c.basic_wind_speed_ms.to_bits()
                    ^ c.wind_azimuth_deg.to_bits().rotate_left(9)
                    ^ c.damping_ratio.to_bits().rotate_left(17)
                    ^ (u64::from(c.occupancy_residential) << 20)
                    ^ ((wi_in.report.panels_3d.len() as u64) << 28)
                    ^ ((wi_in.heading_deg.round() as u64) << 44)
                    ^ u64::from(wi_in.visible).wrapping_mul(0x9E37_79B9_7F4A_7C15);
                if rev != self.cached_wind_hash {
                    let mesh = build_rtc_wind_mesh(wi_in);
                    self.last_wind_tris = mesh.indices.len() / 3;
                    self.cached_wind_hash = rev;
                    Some((rev, mesh))
                } else {
                    None
                }
            } else if self.cached_wind_hash != 0 {
                self.cached_wind_hash = 0;
                self.last_wind_tris = 0;
                Some((0, GpuMeshPayload::default()))
            } else {
                None
            }
        } else {
            None
        };

        let pending_shear_wall = if render_site_pass {
            if let Some(ref sw_in) = shear_wall_input {
                let c = &sw_in.report.config;
                let rev: u64 = c.wall_thickness_mm.to_bits()
                    ^ c.fc_mpa.to_bits().rotate_left(7)
                    ^ c.design_drift_ratio.to_bits().rotate_left(13)
                    ^ c.cb_clear_span_m.to_bits().rotate_left(19)
                    ^ c.cb_depth_m.to_bits().rotate_left(23)
                    ^ c.cb_diag_bar_dia_mm.to_bits().rotate_left(29)
                    ^ ((c.cb_bars_per_group as u64) << 12)
                    ^ ((sw_in.report.piers_3d.len() as u64) << 24)
                    ^ ((sw_in.heading_deg.round() as u64) << 44)
                    ^ u64::from(sw_in.visible).wrapping_mul(0x9E37_79B9_7F4A_7C15);
                if rev != self.cached_shear_wall_hash {
                    let mesh = build_rtc_shear_wall_mesh(sw_in);
                    self.last_shear_wall_tris = mesh.indices.len() / 3;
                    self.cached_shear_wall_hash = rev;
                    Some((rev, mesh))
                } else {
                    None
                }
            } else if self.cached_shear_wall_hash != 0 {
                self.cached_shear_wall_hash = 0;
                self.last_shear_wall_tris = 0;
                Some((0, GpuMeshPayload::default()))
            } else {
                None
            }
        } else {
            None
        };

        let pending_connection = if render_site_pass {
            if let Some(ref cn_in) = connection_input {
                let c = &cn_in.report.config;
                let rev: u64 = ((c.connection_type as u64) << 4)
                    ^ ((c.bolt_grade as u64) << 8)
                    ^ c.bolt_diameter_mm.to_bits()
                    ^ c.plate_thickness_mm.to_bits().rotate_left(7)
                    ^ ((c.bolt_rows as u64) << 16)
                    ^ ((cn_in.report.joints_3d.len() as u64) << 24)
                    ^ ((cn_in.heading_deg.round() as u64) << 44)
                    ^ u64::from(cn_in.visible).wrapping_mul(0x9E37_79B9_7F4A_7C15);
                if rev != self.cached_connection_hash {
                    let mesh = build_rtc_connection_mesh(cn_in);
                    self.last_connection_tris = mesh.indices.len() / 3;
                    self.cached_connection_hash = rev;
                    Some((rev, mesh))
                } else {
                    None
                }
            } else if self.cached_connection_hash != 0 {
                self.cached_connection_hash = 0;
                self.last_connection_tris = 0;
                Some((0, GpuMeshPayload::default()))
            } else {
                None
            }
        } else {
            None
        };

        let pending_prestress = if render_site_pass {
            if let Some(ref pt_in) = prestress_input {
                let c = &pt_in.report.config;
                let rev: u64 = ((c.profile_kind as u64) << 4)
                    ^ ((c.method as u64) << 8)
                    ^ ((c.archetype as u64) << 12)
                    ^ ((c.num_strands as u64) << 16)
                    ^ c.eccentricity_mid_mm.to_bits()
                    ^ c.fc_prime_mpa.to_bits().rotate_left(9)
                    ^ ((pt_in.report.bays_3d.len() as u64) << 28)
                    ^ ((pt_in.heading_deg.round() as u64) << 44)
                    ^ u64::from(pt_in.visible).wrapping_mul(0x9E37_79B9_7F4A_7C15);
                if rev != self.cached_prestress_hash {
                    let mesh = build_rtc_prestress_mesh(pt_in);
                    self.last_prestress_tris = mesh.indices.len() / 3;
                    self.cached_prestress_hash = rev;
                    Some((rev, mesh))
                } else {
                    None
                }
            } else if self.cached_prestress_hash != 0 {
                self.cached_prestress_hash = 0;
                self.last_prestress_tris = 0;
                Some((0, GpuMeshPayload::default()))
            } else {
                None
            }
        } else {
            None
        };

        let pending_composite = if render_site_pass {
            if let Some(ref cp_in) = composite_input {
                let c = &cp_in.report.config;
                let rev: u64 = ((c.deck_orientation as u64) << 4)
                    ^ ((c.studs_per_rib as u64) << 8)
                    ^ ((c.studs_provided as u64) << 12)
                    ^ (u64::from(c.unshored) << 20)
                    ^ c.total_slab_h_mm.to_bits()
                    ^ c.slab_fc_mpa.to_bits().rotate_left(11)
                    ^ ((cp_in.report.bays_3d.len() as u64) << 28)
                    ^ ((cp_in.heading_deg.round() as u64) << 44)
                    ^ u64::from(cp_in.visible).wrapping_mul(0x9E37_79B9_7F4A_7C15);
                if rev != self.cached_composite_hash {
                    let mesh = build_rtc_composite_mesh(cp_in);
                    self.last_composite_tris = mesh.indices.len() / 3;
                    self.cached_composite_hash = rev;
                    Some((rev, mesh))
                } else {
                    None
                }
            } else if self.cached_composite_hash != 0 {
                self.cached_composite_hash = 0;
                self.last_composite_tris = 0;
                Some((0, GpuMeshPayload::default()))
            } else {
                None
            }
        } else {
            None
        };

        let pending_reliability = if render_site_pass {
            if let Some(ref rel_in) = reliability_input {
                let c = &rel_in.report.config;
                let rev: u64 = ((c.method as u64) << 4)
                    ^ ((c.limit_state as u64) << 8)
                    ^ c.target_beta.to_bits()
                    ^ c.demand_to_capacity_ratio.to_bits().rotate_left(13)
                    ^ c.resistance_cov.to_bits().rotate_left(23)
                    ^ c.seismic_fraction.to_bits().rotate_left(31)
                    ^ ((rel_in.report.members_3d.len() as u64) << 28)
                    ^ ((rel_in.heading_deg.round() as u64) << 44)
                    ^ u64::from(rel_in.visible).wrapping_mul(0x9E37_79B9_7F4A_7C15);
                if rev != self.cached_reliability_hash {
                    let mesh = build_rtc_reliability_mesh(rel_in);
                    self.last_reliability_tris = mesh.indices.len() / 3;
                    self.cached_reliability_hash = rev;
                    Some((rev, mesh))
                } else {
                    None
                }
            } else if self.cached_reliability_hash != 0 {
                self.cached_reliability_hash = 0;
                self.last_reliability_tris = 0;
                Some((0, GpuMeshPayload::default()))
            } else {
                None
            }
        } else {
            None
        };

        let pending_foundation = if render_site_pass {
            if let Some(ref fnd_in) = foundation_input {
                let c = &fnd_in.report.config;
                let rev: u64 = ((c.soil_type as u64) << 4)
                    ^ ((c.piles_x as u64) << 8)
                    ^ ((c.piles_y as u64) << 12)
                    ^ c.pile_length_m.to_bits()
                    ^ c.pile_diameter_m.to_bits().rotate_left(13)
                    ^ c.cap_thickness_m.to_bits().rotate_left(23)
                    ^ c.column_pu_kn.to_bits().rotate_left(31)
                    ^ ((fnd_in.report.piles_3d.len() as u64) << 28)
                    ^ ((fnd_in.heading_deg.round() as u64) << 44)
                    ^ u64::from(fnd_in.visible).wrapping_mul(0x9E37_79B9_7F4A_7C15);
                if rev != self.cached_foundation_hash {
                    let mesh = build_rtc_foundation_mesh(fnd_in);
                    self.last_foundation_tris = mesh.indices.len() / 3;
                    self.cached_foundation_hash = rev;
                    Some((rev, mesh))
                } else {
                    None
                }
            } else if self.cached_foundation_hash != 0 {
                self.cached_foundation_hash = 0;
                self.last_foundation_tris = 0;
                Some((0, GpuMeshPayload::default()))
            } else {
                None
            }
        } else {
            None
        };

        let pending_construction_lca = if render_site_pass {
            if let Some(ref lca_in) = construction_lca_input {
                let c = &lca_in.report.config;
                let rev: u64 = (c.active_day as u64)
                    ^ ((c.steel_route as u64) << 12)
                    ^ ((c.concrete_mix as u64) << 16)
                    ^ ((c.crane_crews as u64) << 20)
                    ^ ((lca_in.report.story_zones_3d.len() as u64) << 28)
                    ^ ((lca_in.heading_deg.round() as u64) << 44)
                    ^ u64::from(lca_in.visible).wrapping_mul(0x9E37_79B9_7F4A_7C15);
                if rev != self.cached_construction_lca_hash {
                    let mesh = build_rtc_construction_lca_mesh(lca_in);
                    self.last_construction_lca_tris = mesh.indices.len() / 3;
                    self.cached_construction_lca_hash = rev;
                    Some((rev, mesh))
                } else {
                    None
                }
            } else if self.cached_construction_lca_hash != 0 {
                self.cached_construction_lca_hash = 0;
                self.last_construction_lca_tris = 0;
                Some((0, GpuMeshPayload::default()))
            } else {
                None
            }
        } else {
            None
        };

        let pending_zoning_envelope = if render_site_pass {
            if let Some(ref zon_in) = zoning_envelope_input {
                let c = &zon_in.report.config;
                let rev: u64 = ((c.preset as u64) << 2)
                    ^ c.lot_width_m.to_bits()
                    ^ c.lot_depth_m.to_bits().rotate_left(7)
                    ^ c.kdb_bcr_pct.to_bits().rotate_left(13)
                    ^ c.klb_far.to_bits().rotate_left(19)
                    ^ c.max_height_m.to_bits().rotate_left(25)
                    ^ c.setback_front_m.to_bits().rotate_left(31)
                    ^ c.setback_side_m.to_bits().rotate_left(37)
                    ^ c.solar_hour_local.to_bits().rotate_left(43)
                    ^ ((c.podium_stories as u64) << 10)
                    ^ ((c.solar_month as u64) << 16)
                    ^ u64::from(c.show_sun_path).wrapping_mul(0x517C_C1B7_2722_0A95)
                    ^ u64::from(zon_in.report.overall_compliant).wrapping_mul(0x94D0_49BB_1331_11EB)
                    ^ ((zon_in.heading_deg.round() as u64) << 48)
                    ^ u64::from(zon_in.visible).wrapping_mul(0x9E37_79B9_7F4A_7C15);
                if rev != self.cached_zoning_envelope_hash {
                    let mesh = build_rtc_zoning_envelope_mesh(zon_in);
                    self.last_zoning_envelope_tris = mesh.indices.len() / 3;
                    self.cached_zoning_envelope_hash = rev;
                    Some((rev, mesh))
                } else {
                    None
                }
            } else if self.cached_zoning_envelope_hash != 0 {
                self.cached_zoning_envelope_hash = 0;
                self.last_zoning_envelope_tris = 0;
                Some((0, GpuMeshPayload::default()))
            } else {
                None
            }
        } else {
            None
        };

        let pending_spatial_program = if render_site_pass {
            if let Some(ref prg_in) = spatial_program_input {
                let c = &prg_in.report.config;
                let rev: u64 = ((c.typology as u64) << 2)
                    ^ ((c.spaces.len() as u64) << 8)
                    ^ prg_in.report.total_nfa_m2.to_bits()
                    ^ c.circulation_factor_pct.to_bits().rotate_left(11)
                    ^ c.core_ratio_pct.to_bits().rotate_left(19)
                    ^ ((prg_in.report.stacked_stories as u64) << 24)
                    ^ ((prg_in.report.packed_blocks_3d.len() as u64) << 32)
                    ^ c.selected_story_filter
                        .map_or(0xFFFF, |f| (f as u64) + 1)
                        .rotate_left(40)
                    ^ ((prg_in.heading_deg.round() as u64) << 48)
                    ^ u64::from(prg_in.visible).wrapping_mul(0x9E37_79B9_7F4A_7C15);
                if rev != self.cached_spatial_program_hash {
                    let mesh = build_rtc_spatial_program_mesh(prg_in);
                    self.last_spatial_program_tris = mesh.indices.len() / 3;
                    self.cached_spatial_program_hash = rev;
                    Some((rev, mesh))
                } else {
                    None
                }
            } else if self.cached_spatial_program_hash != 0 {
                self.cached_spatial_program_hash = 0;
                self.last_spatial_program_tris = 0;
                Some((0, GpuMeshPayload::default()))
            } else {
                None
            }
        } else {
            None
        };

        let pending_massing_study = if render_site_pass {
            if let Some(ref ms_in) = massing_study_input {
                let c = &ms_in.report.config;
                let active_gfa_bits = ms_in
                    .report
                    .active_option()
                    .map_or(0, |o| o.gfa_m2.to_bits() ^ o.estimated_eigengate_ari.to_bits());
                let rev: u64 = ((ms_in.report.selected_index as u64 + 1) << 2)
                    ^ ((c.structural_system as u64 + 1) << 8)
                    ^ c.bay_x_m.to_bits().rotate_left(13)
                    ^ c.bay_y_m.to_bits().rotate_left(21)
                    ^ c.core_wall_thick_mm.to_bits().rotate_left(29)
                    ^ u64::from(c.show_structural_grid_preview).rotate_left(37)
                    ^ active_gfa_bits
                    ^ ((ms_in.heading_deg.round() as u64) << 48)
                    ^ u64::from(ms_in.visible).wrapping_mul(0x9E37_79B9_7F4A_7C15);
                if rev != self.cached_massing_study_hash {
                    let mesh = build_rtc_massing_study_mesh(ms_in);
                    self.last_massing_study_tris = mesh.indices.len() / 3;
                    self.cached_massing_study_hash = rev;
                    Some((rev, mesh))
                } else {
                    None
                }
            } else if self.cached_massing_study_hash != 0 {
                self.cached_massing_study_hash = 0;
                self.last_massing_study_tris = 0;
                Some((0, GpuMeshPayload::default()))
            } else {
                None
            }
        } else {
            None
        };

        let pending_solar_envelope = if render_site_pass {
            if let Some(ref solar) = solar_envelope_input.as_ref().filter(|s| s.visible) {
                let c = &solar.report.config;
                let rev: u64 = ((c.glazing_preset as u64 + 1) << 2)
                    ^ ((c.shading_strategy as u64 + 1) << 7)
                    ^ c.wwr_pct.to_bits().rotate_left(11)
                    ^ c.shgc.to_bits().rotate_left(17)
                    ^ c.u_wall_w_m2k.to_bits().rotate_left(23)
                    ^ c.shading_depth_m.to_bits().rotate_left(29)
                    ^ ((c.inspection_month as u64) << 33)
                    ^ c.inspection_hour_local.to_bits().rotate_left(39)
                    ^ u64::from(c.show_shadow_polygon).rotate_left(43)
                    ^ solar.report.overall_ottv_w_m2.to_bits().rotate_left(47)
                    ^ solar.report.sun_altitude_deg.to_bits().rotate_left(53)
                    ^ ((solar.heading_deg.round() as u64) << 57)
                    ^ u64::from(solar.visible).wrapping_mul(0x9E37_79B9_7F4A_7C15);
                if rev != self.cached_solar_envelope_hash {
                    let mesh = build_rtc_solar_envelope_mesh(solar);
                    self.last_solar_envelope_tris = mesh.indices.len() / 3;
                    self.cached_solar_envelope_hash = rev;
                    Some((rev, mesh))
                } else {
                    None
                }
            } else if self.cached_solar_envelope_hash != 0 {
                self.cached_solar_envelope_hash = 0;
                self.last_solar_envelope_tris = 0;
                Some((0, GpuMeshPayload::default()))
            } else {
                None
            }
        } else {
            None
        };

        let pending_daylight_interior = if render_site_pass {
            if let Some(ref dl) = daylight_interior_input.as_ref().filter(|d| d.visible) {
                let c = &dl.report.config;
                let rev: u64 = ((c.finish_palette as u64 + 1) << 2)
                    ^ ((c.space_typology as u64 + 1) << 7)
                    ^ c.wwr_pct.to_bits().rotate_left(11)
                    ^ c.visible_transmittance_vlt.to_bits().rotate_left(17)
                    ^ c.shading_transmittance.to_bits().rotate_left(23)
                    ^ ((c.active_story_index as u64) << 29)
                    ^ c.work_plane_height_m.to_bits().rotate_left(35)
                    ^ dl.report.sda_300_50_pct.to_bits().rotate_left(41)
                    ^ dl.report.mean_lux.to_bits().rotate_left(47)
                    ^ ((dl.heading_deg.round() as u64) << 55)
                    ^ u64::from(dl.visible).wrapping_mul(0x9E37_79B9_7F4A_7C15);
                if rev != self.cached_daylight_interior_hash {
                    let mesh = build_rtc_daylight_interior_mesh(dl);
                    self.last_daylight_interior_tris = mesh.indices.len() / 3;
                    self.cached_daylight_interior_hash = rev;
                    Some((rev, mesh))
                } else {
                    None
                }
            } else if self.cached_daylight_interior_hash != 0 {
                self.cached_daylight_interior_hash = 0;
                self.last_daylight_interior_tris = 0;
                Some((0, GpuMeshPayload::default()))
            } else {
                None
            }
        } else {
            None
        };

        let pending_water_surface = if render_site_pass {
            if let Some(ref ws) = water_surface_input.as_ref().filter(|w| w.visible) {
                let t = ws.tin;
                let rev: u64 = (t.points.len() as u64).wrapping_mul(1_000_003)
                    ^ (t.triangles.len() as u64).wrapping_mul(2_654_435_761)
                    ^ ws.sea_level_m.to_bits() as u64
                    ^ t.min_elevation.to_bits().rotate_left(13) as u64
                    ^ t.max_elevation.to_bits().rotate_left(23) as u64
                    ^ t.revision.wrapping_mul(0x9E37_79B9_7F4A_7C15)
                    ^ u64::from(ws.visible).wrapping_mul(0x517C_C1B7_2722_0A95);
                if rev != self.cached_water_surface_hash {
                    let mesh = build_rtc_coastal_water_mesh(ws);
                    self.last_water_surface_tris = mesh.indices.len() / 3;
                    self.cached_water_surface_hash = rev;
                    Some((rev, mesh))
                } else {
                    None
                }
            } else if self.cached_water_surface_hash != 0 {
                self.cached_water_surface_hash = 0;
                self.last_water_surface_tris = 0;
                Some((0, GpuMeshPayload::default()))
            } else {
                None
            }
        } else {
            None
        };

        let ambience_active = render_site_pass
            && city_scene.is_some_and(|c| {
                !c.is_empty() && (c.ambience.show_animated_traffic || c.ambience.show_dynamic_shadows)
            });
        let pending_city_ambience = if ambience_active {
            if let Some(city) = city_scene {
                let anim_bucket = if city.ambience.show_animated_traffic && !city.roads.is_empty() {
                    (time_secs * 24.0).floor() as u64
                } else {
                    0
                };
                let sun_q = ((uniforms.sun_dir_site[0] * 100.0).round() as i64 as u64)
                    ^ ((uniforms.sun_dir_site[1] * 100.0).round() as i64 as u64).rotate_left(13)
                    ^ ((uniforms.sun_dir_site[2] * 100.0).round() as i64 as u64).rotate_left(27);
                let rev: u64 = city.content_revision_hash()
                    ^ (anim_bucket.wrapping_mul(1_000_003))
                    ^ sun_q
                    ^ sea_level_m.to_bits() as u64
                    ^ active_site_tin.map(|t| t.revision).unwrap_or(0)
                    ^ u64::from(city.ambience.show_animated_traffic).wrapping_mul(73)
                    ^ u64::from(city.ambience.show_dynamic_shadows).wrapping_mul(131);
                if rev != self.cached_city_ambience_hash {
                    let mesh = build_rtc_city_ambience_mesh(&CityAmbienceGpuInput {
                        city,
                        tin: active_site_tin,
                        sea_level_m,
                        sun_dir_site: uniforms.sun_dir_site,
                        time_secs,
                        visible: true,
                    });
                    self.last_city_ambience_tris = mesh.indices.len() / 3;
                    self.cached_city_ambience_hash = rev;
                    Some((rev, mesh))
                } else {
                    None
                }
            } else {
                None
            }
        } else if self.cached_city_ambience_hash != 0 {
            self.cached_city_ambience_hash = 0;
            self.last_city_ambience_tris = 0;
            Some((0, GpuMeshPayload::default()))
        } else {
            None
        };

        let pending_hazard_compute = if render_site_pass {
            if let Some(hc) = hazard_compute_input {
                if hc.enabled {
                    self.last_compute_particles =
                        (hc.params.particle_count_f32.round() as u32).clamp(64, MAX_GPU_HAZARD_PARTICLES);
                    Some(hc)
                } else {
                    self.last_compute_particles = 0;
                    None
                }
            } else {
                self.last_compute_particles = 0;
                None
            }
        } else {
            self.last_compute_particles = 0;
            None
        };
        let compute_animated = pending_hazard_compute.is_some();

        let pending_mep_systems = if render_site_pass {
            if let Some(ref mp) = mep_systems_input.as_ref().filter(|m| m.visible) {
                let c = &mp.report.config;
                let vis_mask = u64::from(c.show_hvac)
                    | (u64::from(c.show_plumbing) << 1)
                    | (u64::from(c.show_electrical) << 2)
                    | (u64::from(c.show_fire) << 3);
                let rev: u64 = ((c.hvac_preset as u64 + 1) << 2)
                    ^ ((c.fire_hazard as u64 + 1) << 6)
                    ^ (vis_mask << 10)
                    ^ ((mp.report.segments_3d.len() as u64) << 16)
                    ^ mp.report.cooling_tr.to_bits().rotate_left(23)
                    ^ mp.report.elec_demand_kva.to_bits().rotate_left(31)
                    ^ c.plenum_drop_below_slab_m.to_bits().rotate_left(39)
                    ^ ((mp.heading_deg.round() as u64) << 51)
                    ^ u64::from(mp.visible).wrapping_mul(0x9E37_79B9_7F4A_7C15);
                if rev != self.cached_mep_systems_hash {
                    let mesh = build_rtc_mep_systems_mesh(mp);
                    self.last_mep_systems_tris = mesh.indices.len() / 3;
                    self.cached_mep_systems_hash = rev;
                    Some((rev, mesh))
                } else {
                    None
                }
            } else if self.cached_mep_systems_hash != 0 {
                self.cached_mep_systems_hash = 0;
                self.last_mep_systems_tris = 0;
                Some((0, GpuMeshPayload::default()))
            } else {
                None
            }
        } else {
            None
        };

        let pending_clash_guardrail = if render_site_pass {
            if let Some(ref cl) = clash_guardrail_input.as_ref().filter(|c| c.visible) {
                let c = &cl.report.config;
                let rev: u64 = ((cl.report.clashes.len() as u64) << 2)
                    ^ ((cl.report.hard_clashes as u64) << 12)
                    ^ ((cl.report.clearance_warnings as u64) << 20)
                    ^ c.clearance_tolerance_mm.to_bits().rotate_left(27)
                    ^ (u64::from(c.show_hard_only) << 39)
                    ^ (u64::from(c.check_structure_vs_mep) << 40)
                    ^ (u64::from(c.check_mep_vs_mep) << 41)
                    ^ (u64::from(c.include_sleeve_advisories) << 42)
                    ^ ((cl.heading_deg.round() as u64) << 51)
                    ^ u64::from(cl.visible).wrapping_mul(0x9E37_79B9_7F4A_7C15);
                if rev != self.cached_clash_guardrail_hash {
                    let mesh = build_rtc_clash_guardrail_mesh(cl);
                    self.last_clash_guardrail_tris = mesh.indices.len() / 3;
                    self.cached_clash_guardrail_hash = rev;
                    Some((rev, mesh))
                } else {
                    None
                }
            } else if self.cached_clash_guardrail_hash != 0 {
                self.cached_clash_guardrail_hash = 0;
                self.last_clash_guardrail_tris = 0;
                Some((0, GpuMeshPayload::default()))
            } else {
                None
            }
        } else {
            None
        };

        let urban_utilities_xray = urban_utilities_input
            .as_ref()
            .map_or(true, |u| u.report.config.xray_underground);
        let pending_urban_utilities = if render_site_pass {
            if let Some(ref ut) = urban_utilities_input.as_ref().filter(|u| u.visible) {
                let c = &ut.report.config;
                let vis_mask = u64::from(c.show_water)
                    | (u64::from(c.show_sewer) << 1)
                    | (u64::from(c.show_power) << 2)
                    | (u64::from(c.xray_underground) << 3);
                let rev: u64 = (vis_mask << 2)
                    ^ ((ut.report.segments_3d.len() as u64) << 10)
                    ^ ((ut.report.plants_3d.len() as u64) << 20)
                    ^ ut.report.total_water_length_m.to_bits().rotate_left(13)
                    ^ ut.report.total_sewer_length_m.to_bits().rotate_left(29)
                    ^ ut.report.total_power_length_m.to_bits().rotate_left(41)
                    ^ c.water_burial_depth_m.to_bits().rotate_left(53)
                    ^ u64::from(ut.visible).wrapping_mul(0x9E37_79B9_7F4A_7C15);
                if rev != self.cached_urban_utilities_hash {
                    let mesh = build_rtc_urban_utilities_mesh(ut);
                    self.last_urban_utilities_tris = mesh.indices.len() / 3;
                    self.cached_urban_utilities_hash = rev;
                    Some((rev, mesh))
                } else {
                    None
                }
            } else if self.cached_urban_utilities_hash != 0 {
                self.cached_urban_utilities_hash = 0;
                self.last_urban_utilities_tris = 0;
                Some((0, GpuMeshPayload::default()))
            } else {
                None
            }
        } else {
            None
        };

        let pending_section_box_gizmo = if render_site_pass
            && section_box.enabled
            && section_box.show_wireframe
        {
            let (lo, hi) = section_box.normalized_bounds();
            let mut rev: u64 = 0x4141_9E37_79B9_7F4A;
            for v in lo.into_iter().chain(hi.into_iter()) {
                rev = rev
                    .wrapping_mul(131)
                    .wrapping_add((v * 100.0).round() as i64 as u64);
            }
            rev = rev
                .wrapping_mul(131)
                .wrapping_add(self.section_box_hovered_face as u64 + 1);
            rev = rev
                .wrapping_mul(131)
                .wrapping_add(self.section_box_active_face as u64 + 1);
            if rev == 0 {
                rev = 1;
            }
            if rev != self.cached_section_box_gizmo_hash {
                let mesh = build_rtc_section_box_gizmo_mesh(&SectionBoxGizmoGpuInput {
                    section: section_box,
                    hovered_face: self.section_box_hovered_face,
                    active_face: self.section_box_active_face,
                });
                self.last_section_box_gizmo_tris = mesh.indices.len() / 3;
                self.cached_section_box_gizmo_hash = rev;
                Some((rev, mesh))
            } else {
                None
            }
        } else if self.cached_section_box_gizmo_hash != 0 {
            self.cached_section_box_gizmo_hash = 0;
            self.last_section_box_gizmo_tris = 0;
            Some((0, GpuMeshPayload::default()))
        } else {
            None
        };

        let pending_measure_3d = if render_site_pass
            && (measure_3d.show_annotations || measure_3d.active)
            && (!measure_3d.pinned.is_empty()
                || !measure_3d.pending_points_enu_m.is_empty()
                || (measure_3d.active && measure_3d.hover_point_enu_m.is_some()))
        {
            let rev = measure_3d.content_hash();
            if rev != self.cached_measure_3d_hash {
                let mesh = build_rtc_measure_3d_mesh(&Measure3DOverlayGpuInput { state: measure_3d });
                self.last_measure_3d_tris = mesh.indices.len() / 3;
                self.cached_measure_3d_hash = rev;
                Some((rev, mesh))
            } else {
                None
            }
        } else if self.cached_measure_3d_hash != 0 {
            self.cached_measure_3d_hash = 0;
            self.last_measure_3d_tris = 0;
            Some((0, GpuMeshPayload::default()))
        } else {
            None
        };

        painter.add(egui_wgpu::Callback::new_paint_callback(
            rect,
            WebGpuEarthPaintCallback {
                viewport_rect: rect,
                uniforms,
                pending_planet,
                pending_site,
                pending_tile_uploads: std::mem::take(&mut self.pending_tile_uploads),
                pending_planet_tiles: self.pending_planet_tiles.take(),
                pending_site_tiles: self.pending_site_tiles.take(),
                pending_live_osm: self.pending_live_osm.take(),
                pending_bim,
                pending_bim_shadows,
                pending_force_diagrams,
                pending_load_arrows,
                pending_story_drift,
                pending_grid_datum,
                pending_slab_audit,
                pending_section_box_gizmo,
                pending_measure_3d,
                pending_rebar_cages,
                concrete_xray_mode: self.concrete_xray_mode,
                pending_hazard,
                pending_subsurface,
                pending_portfolio,
                pending_hinges,
                pending_fragility,
                pending_shm,
                pending_evacuation,
                pending_risk_heatmap,
                pending_field_qaqc,
                pending_eigenflow,
                pending_eigen_fusion,
                pending_direct_manip,
                pending_extreme_events,
                pending_isolation,
                pending_wind,
                pending_shear_wall,
                pending_connection,
                pending_prestress,
                pending_composite,
                pending_reliability,
                pending_foundation,
                pending_construction_lca,
                pending_zoning_envelope,
                pending_spatial_program,
                pending_massing_study,
                pending_solar_envelope,
                pending_daylight_interior,
                pending_mep_systems,
                pending_clash_guardrail,
                pending_urban_utilities,
                urban_utilities_xray,
                pending_water_surface,
                pending_city_ambience,
                pending_hazard_compute,
            },
        ));

        let hazard_animated = hazard_input
            .as_ref()
            .is_some_and(|h| h.config.is_animated());
        let subsurface_animated = subsurface_input
            .as_ref()
            .is_some_and(|s| s.config.xray_subsurface_visible);
        let replay_animated = hinge_input.is_some()
            || fragility_input.as_ref().is_some_and(|f| f.visible)
            || active_bim
                .as_ref()
                .is_some_and(|b| b.lens == EarthBimLens::TimeHistoryReplay);
        let shm_animated = shm_input.as_ref().is_some_and(|s| s.visible)
            || active_bim
                .as_ref()
                .is_some_and(|b| b.lens == EarthBimLens::ShmDigitalTwin);
        let evac_animated = evacuation_input.as_ref().is_some_and(|e| e.visible);
        let risk_heatmap_animated = risk_heatmap_input.as_ref().is_some_and(|r| r.visible);
        let field_qaqc_animated = field_qaqc_input.as_ref().is_some_and(|f| f.visible);
        let eigenflow_animated = eigenflow_input.as_ref().is_some_and(|e| e.visible)
            || self.active_eigen_fusion_overlay.is_some()
            || self
                .active_direct_manip
                .as_ref()
                .is_some_and(|dm| dm.selected.is_some() || dm.hovered.is_some());
        let extreme_events_animated = extreme_events_input.as_ref().is_some_and(|x| x.visible);
        let isolation_animated = isolation_input.as_ref().is_some_and(|i| i.visible);
        let wind_animated = wind_input.as_ref().is_some_and(|w| w.visible);
        let shear_wall_animated = shear_wall_input.as_ref().is_some_and(|s| s.visible);
        let connection_animated = connection_input.as_ref().is_some_and(|c| c.visible);
        let prestress_animated = prestress_input.as_ref().is_some_and(|p| p.visible);
        let composite_animated = composite_input.as_ref().is_some_and(|cp| cp.visible);
        let reliability_animated = reliability_input.as_ref().is_some_and(|r| r.visible);
        let foundation_animated = foundation_input.as_ref().is_some_and(|f| f.visible);
        let construction_lca_animated = construction_lca_input.as_ref().is_some_and(|l| l.visible);
        let zoning_animated = zoning_envelope_input.as_ref().is_some_and(|z| z.visible);
        let program_animated = spatial_program_input.as_ref().is_some_and(|p| p.visible);
        let massing_animated = massing_study_input.as_ref().is_some_and(|m| m.visible);
        let solar_animated = solar_envelope_input.as_ref().is_some_and(|s| s.visible);
        let daylight_animated = daylight_interior_input.as_ref().is_some_and(|d| d.visible);
        let mep_animated = mep_systems_input.as_ref().is_some_and(|m| m.visible);
        let clash_animated = clash_guardrail_input.as_ref().is_some_and(|c| c.visible);
        let urban_utilities_animated = urban_utilities_input.as_ref().is_some_and(|u| u.visible);
        let water_animated = water_surface_input.as_ref().is_some_and(|w| w.visible);
        let ambience_animated = render_site_pass
            && city_scene.is_some_and(|c| c.ambience.show_animated_traffic && !c.roads.is_empty());
        let frame_ms = if hazard_animated
            || compute_animated
            || subsurface_animated
            || replay_animated
            || shm_animated
            || evac_animated
            || risk_heatmap_animated
            || field_qaqc_animated
            || eigenflow_animated
            || extreme_events_animated
            || isolation_animated
            || wind_animated
            || shear_wall_animated
            || connection_animated
            || prestress_animated
            || composite_animated
            || reliability_animated
            || foundation_animated
            || construction_lca_animated
            || zoning_animated
            || program_animated
            || massing_animated
            || solar_animated
            || daylight_animated
            || mep_animated
            || clash_animated
            || urban_utilities_animated
            || water_animated
            || ambience_animated
            || active_bim
                .as_ref()
                .is_some_and(|b| b.lens == EarthBimLens::ModalVibration)
        {
            16
        } else {
            33
        };
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(frame_ms));
        true
    }
}

#[cfg(test)]
mod tests;
