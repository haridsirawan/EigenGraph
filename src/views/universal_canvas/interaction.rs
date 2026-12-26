//! Earth 3D orbit/zoom interaction, sketching, and screen-space BIM/world picking.

use super::*;
use egui::{Align2, Color32, CornerRadius, Pos2, Rect, Stroke, Ui, Vec2};

use crate::core::gis::SlippyMapState;
use crate::core::BimProject;
use crate::models::NavigationPillar;
use crate::theme::MacTheme;

/// Canonical face of the interactive top-right 3D Engineering ViewCube.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewCubeFace {
    Top,
    South,
    North,
    East,
    West,
    Bottom,
}

impl ViewCubeFace {
    pub fn label(self) -> &'static str {
        match self {
            Self::Top => "TOP",
            Self::South => "S",
            Self::North => "N",
            Self::East => "E",
            Self::West => "W",
            Self::Bottom => "BOT",
        }
    }
}

/// Interactive hit target on the top-right 3D ViewCube widget.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewCubeHitTarget {
    Face(ViewCubeFace),
    CornerSw,
    CornerSe,
    CornerNe,
    CornerNw,
    CardinalNorth,
    CardinalEast,
    CardinalSouth,
    CardinalWest,
    Home,
}

impl ViewCubeHitTarget {
    /// Returns target `(heading_deg, tilt_deg)` for smooth camera snapping.
    pub fn target_orientation(self) -> (Option<f32>, Option<f32>) {
        match self {
            Self::Face(ViewCubeFace::Top) => (None, Some(0.0)),
            Self::Face(ViewCubeFace::South) => (Some(0.0), Some(60.0)),
            Self::Face(ViewCubeFace::North) => (Some(180.0), Some(60.0)),
            Self::Face(ViewCubeFace::West) => (Some(90.0), Some(60.0)),
            Self::Face(ViewCubeFace::East) => (Some(270.0), Some(60.0)),
            Self::Face(ViewCubeFace::Bottom) => (None, Some(65.0)),
            Self::CornerSw => (Some(45.0), Some(38.0)),
            Self::CornerSe => (Some(315.0), Some(38.0)),
            Self::CornerNe => (Some(225.0), Some(38.0)),
            Self::CornerNw => (Some(135.0), Some(38.0)),
            Self::CardinalNorth => (Some(0.0), None),
            Self::CardinalEast => (Some(90.0), None),
            Self::CardinalSouth => (Some(180.0), None),
            Self::CardinalWest => (Some(270.0), None),
            Self::Home => (Some(35.0), Some(38.0)),
        }
    }

    pub fn status_label(self) -> &'static str {
        match self {
            Self::Face(ViewCubeFace::Top) => "ViewCube: TOP (2D Plan)",
            Self::Face(ViewCubeFace::South) => "ViewCube: SOUTH Elevation",
            Self::Face(ViewCubeFace::North) => "ViewCube: NORTH Elevation",
            Self::Face(ViewCubeFace::East) => "ViewCube: EAST Elevation",
            Self::Face(ViewCubeFace::West) => "ViewCube: WEST Elevation",
            Self::Face(ViewCubeFace::Bottom) => "ViewCube: LOW Orbit",
            Self::CornerSw => "ViewCube: SW Isometric",
            Self::CornerSe => "ViewCube: SE Isometric",
            Self::CornerNe => "ViewCube: NE Isometric",
            Self::CornerNw => "ViewCube: NW Isometric",
            Self::CardinalNorth => "ViewCube: Aligned to True North",
            Self::CardinalEast => "ViewCube: Heading East (90°)",
            Self::CardinalSouth => "ViewCube: Heading South (180°)",
            Self::CardinalWest => "ViewCube: Heading West (270°)",
            Self::Home => "ViewCube: Home 3D",
        }
    }
}

/// Perspective-projected face polygon of the 3D Engineering ViewCube.
#[derive(Debug, Clone)]
pub struct ProjectedViewCubeFace {
    pub face: ViewCubeFace,
    pub label: &'static str,
    pub corners: [Pos2; 4],
    pub center: Pos2,
    pub normal_depth: f32,
    pub shade_01: f32,
}

fn project_viewcube_point(
    p: [f32; 3],
    center: Pos2,
    radius: f32,
    heading_deg: f32,
    tilt_deg: f32,
) -> (Pos2, f32) {
    let h = heading_deg.to_radians();
    let t = tilt_deg.clamp(0.0, 65.0).to_radians();
    let (sh, ch) = h.sin_cos();
    let (st, ct) = t.sin_cos();
    let vx = p[0] * ch - p[1] * sh;
    let vy = p[0] * sh + p[1] * ch;
    let vz = p[2];
    let screen_up = vy * ct + vz * st;
    let depth = -vy * st + vz * ct;
    let persp = 4.6 / (4.6 - depth).max(1.2);
    (
        Pos2::new(
            center.x + vx * radius * persp,
            center.y - screen_up * radius * persp,
        ),
        depth,
    )
}

fn rotate_viewcube_normal(n: [f32; 3], heading_deg: f32, tilt_deg: f32) -> (f32, f32, f32) {
    let h = heading_deg.to_radians();
    let t = tilt_deg.clamp(0.0, 65.0).to_radians();
    let (sh, ch) = h.sin_cos();
    let (st, ct) = t.sin_cos();
    let vx = n[0] * ch - n[1] * sh;
    let vy = n[0] * sh + n[1] * ch;
    let vz = n[2];
    let screen_up = vy * ct + vz * st;
    let depth = -vy * st + vz * ct;
    (vx, screen_up, depth)
}

fn point_in_quad_2d(p: Pos2, q: &[Pos2; 4]) -> bool {
    let mut pos_cnt = 0i32;
    let mut neg_cnt = 0i32;
    for i in 0..4 {
        let a = q[i];
        let b = q[(i + 1) % 4];
        let cross = (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x);
        if cross >= -0.05 {
            pos_cnt += 1;
        }
        if cross <= 0.05 {
            neg_cnt += 1;
        }
    }
    pos_cnt == 4 || neg_cnt == 4
}

/// Projects all visible front-facing faces of the 3D Engineering ViewCube, sorted back-to-front.
pub fn project_viewcube_faces(
    center: Pos2,
    radius: f32,
    heading_deg: f32,
    tilt_deg: f32,
) -> Vec<ProjectedViewCubeFace> {
    let defs: [(ViewCubeFace, [f32; 3], [[f32; 3]; 4]); 6] = [
        (
            ViewCubeFace::Top,
            [0.0, 0.0, 1.0],
            [[-1.0, -1.0, 1.0], [1.0, -1.0, 1.0], [1.0, 1.0, 1.0], [-1.0, 1.0, 1.0]],
        ),
        (
            ViewCubeFace::Bottom,
            [0.0, 0.0, -1.0],
            [[-1.0, 1.0, -1.0], [1.0, 1.0, -1.0], [1.0, -1.0, -1.0], [-1.0, -1.0, -1.0]],
        ),
        (
            ViewCubeFace::South,
            [0.0, -1.0, 0.0],
            [[-1.0, -1.0, -1.0], [1.0, -1.0, -1.0], [1.0, -1.0, 1.0], [-1.0, -1.0, 1.0]],
        ),
        (
            ViewCubeFace::North,
            [0.0, 1.0, 0.0],
            [[1.0, 1.0, -1.0], [-1.0, 1.0, -1.0], [-1.0, 1.0, 1.0], [1.0, 1.0, 1.0]],
        ),
        (
            ViewCubeFace::East,
            [1.0, 0.0, 0.0],
            [[1.0, -1.0, -1.0], [1.0, 1.0, -1.0], [1.0, 1.0, 1.0], [1.0, -1.0, 1.0]],
        ),
        (
            ViewCubeFace::West,
            [-1.0, 0.0, 0.0],
            [[-1.0, 1.0, -1.0], [-1.0, -1.0, -1.0], [-1.0, -1.0, 1.0], [-1.0, 1.0, 1.0]],
        ),
    ];

    let mut out = Vec::with_capacity(4);
    for (face, n, pts) in defs {
        let (nx, ny, nd) = rotate_viewcube_normal(n, heading_deg, tilt_deg);
        if nd <= 0.04 {
            continue;
        }
        let mut corners = [Pos2::ZERO; 4];
        let mut cx = 0.0_f32;
        let mut cy = 0.0_f32;
        for (i, pt) in pts.iter().enumerate() {
            let (sp, _) = project_viewcube_point(*pt, center, radius, heading_deg, tilt_deg);
            corners[i] = sp;
            cx += sp.x;
            cy += sp.y;
        }
        // Subtle directional studio lighting from upper-left front
        let light = (-0.30 * nx + 0.55 * ny + 0.78 * nd).clamp(0.0, 1.0);
        let shade_01 = (0.35 + 0.65 * light).clamp(0.0, 1.0);
        out.push(ProjectedViewCubeFace {
            face,
            label: face.label(),
            corners,
            center: Pos2::new(cx * 0.25, cy * 0.25),
            normal_depth: nd,
            shade_01,
        });
    }
    out.sort_by(|a, b| a.normal_depth.total_cmp(&b.normal_depth));
    out
}

fn earth_viewcube_rects(rect: Rect) -> (Rect, Rect, Rect) {
    if rect.width() < 460.0 {
        let size = 58.0;
        let cube_rect = Rect::from_min_size(
            Pos2::new(rect.right() - size - 10.0, rect.top() + 12.0),
            Vec2::splat(size),
        );
        let home_rect = Rect::from_min_size(
            Pos2::new(cube_rect.left() - 2.0, cube_rect.top()),
            Vec2::splat(16.0),
        );
        let tilt_rect = Rect::from_min_size(
            Pos2::new(cube_rect.center().x - 21.0, cube_rect.bottom() + 4.0),
            Vec2::new(42.0, 18.0),
        );
        (cube_rect, home_rect, tilt_rect)
    } else {
        let size = 74.0;
        let cube_rect = Rect::from_min_size(
            Pos2::new(rect.right() - size - 12.0, rect.top() + 14.0),
            Vec2::splat(size),
        );
        let home_rect = Rect::from_min_size(
            Pos2::new(cube_rect.left() - 4.0, cube_rect.top()),
            Vec2::splat(18.0),
        );
        let tilt_rect = Rect::from_min_size(
            Pos2::new(cube_rect.center().x - 23.0, cube_rect.bottom() + 4.0),
            Vec2::new(46.0, 18.0),
        );
        (cube_rect, home_rect, tilt_rect)
    }
}

fn viewcube_upper_corners(
    center: Pos2,
    radius: f32,
    heading_deg: f32,
    tilt_deg: f32,
) -> [(ViewCubeHitTarget, Pos2, f32); 4] {
    let defs = [
        (ViewCubeHitTarget::CornerSw, [-1.0, -1.0, 1.0]),
        (ViewCubeHitTarget::CornerSe, [1.0, -1.0, 1.0]),
        (ViewCubeHitTarget::CornerNe, [1.0, 1.0, 1.0]),
        (ViewCubeHitTarget::CornerNw, [-1.0, 1.0, 1.0]),
    ];
    defs.map(|(t, p)| {
        let (sp, d) = project_viewcube_point(p, center, radius, heading_deg, tilt_deg);
        (t, sp, d)
    })
}

fn viewcube_cardinals(
    center: Pos2,
    ring_r: f32,
    heading_deg: f32,
) -> [(ViewCubeHitTarget, &'static str, Pos2); 4] {
    let defs = [
        (ViewCubeHitTarget::CardinalNorth, "N", 0.0_f32),
        (ViewCubeHitTarget::CardinalEast, "E", 90.0_f32),
        (ViewCubeHitTarget::CardinalSouth, "S", 180.0_f32),
        (ViewCubeHitTarget::CardinalWest, "W", 270.0_f32),
    ];
    defs.map(|(t, lbl, az)| {
        let ang = (az - heading_deg).to_radians();
        let p = Pos2::new(center.x + ang.sin() * ring_r, center.y - ang.cos() * ring_r);
        (t, lbl, p)
    })
}

/// Hit-tests the top-right 3D ViewCube (`Home` -> upper isometric corners -> front faces -> cardinals).
pub fn hit_test_viewcube(
    pos: Pos2,
    cube_rect: Rect,
    home_rect: Rect,
    heading_deg: f32,
    tilt_deg: f32,
) -> Option<ViewCubeHitTarget> {
    if home_rect.expand(1.5).contains(pos) {
        return Some(ViewCubeHitTarget::Home);
    }
    let center = cube_rect.center();
    let cube_r = cube_rect.width() * 0.24;
    if tilt_deg > 5.0 {
        for (target, sp, depth) in viewcube_upper_corners(center, cube_r, heading_deg, tilt_deg) {
            if depth > -0.25 && (pos - sp).length() <= 6.5 {
                return Some(target);
            }
        }
    }
    let faces = project_viewcube_faces(center, cube_r, heading_deg, tilt_deg);
    for f in faces.iter().rev() {
        if point_in_quad_2d(pos, &f.corners) {
            return Some(ViewCubeHitTarget::Face(f.face));
        }
    }
    let ring_r = cube_rect.width() * 0.43;
    for (target, _, cp) in viewcube_cardinals(center, ring_r, heading_deg) {
        if (pos - cp).length() <= 8.5 {
            return Some(target);
        }
    }
    None
}

impl UniversalCanvasState {
    /// Samples terrain height relative to the current floating-origin datum (meters),
    /// matching `tile_pass.rs` priority (`active_site_tin` -> live `earth_dem_cache` -> `0.0`).
    pub fn sample_active_terrain_rel_elev_m(&self, lat: f64, lon: f64) -> f64 {
        if !self.globe_mode || self.world_map.zoom_level < 11.5 {
            return 0.0;
        }
        let origin = if self.ground_origin_anchored {
            self.ground_origin_lat_lon
        } else {
            self.world_map.center_lat_lon
        };
        if self.show_terrain_contours {
            if let Some(ref tin) = self.active_site_tin {
                if !tin.points.is_empty() {
                    let mm = SlippyMapState::lat_lon_to_world_mm(origin, lat, lon);
                    let ex = (mm[0] * 0.001) as f32;
                    let ey = (mm[1] * 0.001) as f32;
                    if ex.abs() <= tin.extent_x_m * 0.5 && ey.abs() <= tin.extent_y_m * 0.5 {
                        let ref_z = tin.sample_elevation_and_slope(0.0, 0.0).0;
                        let z = tin.sample_elevation_and_slope(ex, ey).0;
                        return (z - ref_z) as f64;
                    }
                }
            }
        }
        if self.earth_dem_cache.enabled && self.earth_dem_cache.loaded_tile_count() > 0 {
            let dem_z = ((self.world_map.zoom_level.round() as i32) - 1)
                .clamp(
                    crate::core::gis::DEM_MIN_ZOOM as i32,
                    crate::core::gis::DEM_MAX_ZOOM as i32,
                ) as u8;
            if let Some(elev) = self.earth_dem_cache.sample_elevation_m(lat, lon, dem_z) {
                let ref_z = self
                    .earth_dem_cache
                    .sample_elevation_m(origin.0, origin.1, dem_z)
                    .or_else(|| {
                        self.earth_dem_cache.sample_elevation_m(
                            self.world_map.center_lat_lon.0,
                            self.world_map.center_lat_lon.1,
                            dem_z,
                        )
                    })
                    .unwrap_or(0.0);
                let exag = self.earth_dem_cache.vertical_exaggeration.clamp(0.0, 4.0);
                return ((elev - ref_z) * exag) as f64;
            }
        }
        0.0
    }

    /// Unprojects `screen` onto the active 3D terrain surface using 3 fixed-point ray-elevation
    /// iterations when relief data is loaded, returning `(lat, lon, rel_elev_m, hit_globe)`.
    pub fn screen_to_lat_lon_on_terrain(&self, screen: Pos2, rect: Rect) -> (f64, f64, f64, bool) {
        if !self.globe_mode {
            let (lat, lon) = self.world_map.screen_to_lat_lon(screen, rect);
            return (lat, lon, 0.0, true);
        }
        let xform = self
            .last_globe_xform
            .as_ref()
            .filter(|x| x.rect == rect)
            .cloned()
            .unwrap_or_else(|| {
                GlobeScreenTransform::from_view(
                    rect,
                    self.world_map.center_lat_lon.0,
                    self.world_map.center_lat_lon.1,
                    self.world_map.zoom_level,
                    &self.earth_world.camera,
                )
            });
        let (mut lat, mut lon, mut hit) = xform.screen_to_lat_lon_at_elev(screen, 0.0);
        if !hit {
            return (lat, lon, 0.0, false);
        }
        let mut rel_elev = self.sample_active_terrain_rel_elev_m(lat, lon);
        if rel_elev.abs() <= 0.05 {
            return (lat, lon, 0.0, true);
        }
        for _ in 0..3 {
            let (nlat, nlon, nhit) = xform.screen_to_lat_lon_at_elev(screen, rel_elev);
            if !nhit {
                break;
            }
            lat = nlat;
            lon = nlon;
            hit = nhit;
            rel_elev = self.sample_active_terrain_rel_elev_m(lat, lon);
        }
        (lat, lon, rel_elev, hit)
    }

    pub(super) fn apply_globe_zoom_at_screen(&mut self, rect: Rect, raw_dz: f32, focus_pos: Option<Pos2>) {
        let z_curr = self.world_map.zoom_level;
        // Gently taper scroll/pinch increment when zoomed close to city/site scale
        let zoom_taper = 1.0 - ((z_curr - 8.0) / 22.0).clamp(0.0, 0.42);
        let dz = (raw_dz * zoom_taper).clamp(-0.28, 0.28);
        if dz.abs() <= 1e-5 {
            return;
        }

        self.earth_world.camera.fly_to = None;
        self.earth_world.camera.cancel_smooth_orientation();
        self.earth_world.camera.angular_vel_lat = 0.0;
        self.earth_world.camera.angular_vel_lon = 0.0;

        let pre_hit = focus_pos.map(|pos| (pos, self.screen_to_lat_lon_on_terrain(pos, rect)));

        let old_center = self.world_map.center_lat_lon;
        self.world_map.zoom_level = (self.world_map.zoom_level + dz).clamp(1.0, 20.5);

        if let Some((pos, (lat_before, lon_before, rel_elev, hit_before))) = pre_hit {
            if hit_before {
                let post_xf = GlobeScreenTransform::from_view(
                    rect,
                    old_center.0,
                    old_center.1,
                    self.world_map.zoom_level,
                    &self.earth_world.camera,
                );
                let (lat_after, lon_after, hit_after) =
                    post_xf.screen_to_lat_lon_at_elev(pos, rel_elev);
                if hit_after {
                    let max_step_deg = (post_xf.d_surf * 65.0).clamp(1e-4, 18.0);
                    let dlat = (lat_before - lat_after).clamp(-max_step_deg, max_step_deg);
                    let mut dlon = lon_before - lon_after;
                    if dlon > 180.0 {
                        dlon -= 360.0;
                    } else if dlon < -180.0 {
                        dlon += 360.0;
                    }
                    let dlon = dlon.clamp(-max_step_deg * 1.4, max_step_deg * 1.4);
                    self.world_map
                        .set_center((old_center.0 + dlat).clamp(-85.0, 85.0), old_center.1 + dlon);
                }
            }
        }

        self.last_globe_xform = Some(GlobeScreenTransform::from_view(
            rect,
            self.world_map.center_lat_lon.0,
            self.world_map.center_lat_lon.1,
            self.world_map.zoom_level,
            &self.earth_world.camera,
        ));
    }

    pub(super) fn orbit_globe_by_pixels(&mut self, rect: Rect, delta: Vec2, alt_held: bool, dt: f32) {
        self.earth_world.camera.fly_to = None;
        self.earth_world.camera.cancel_smooth_orientation();
        self.camera_tour_playing = false;
        if alt_held {
            self.earth_world.camera.tilt_deg =
                (self.earth_world.camera.tilt_deg - delta.y * 0.30).clamp(0.0, 65.0);
            self.earth_world.camera.heading_deg =
                (self.earth_world.camera.heading_deg + delta.x * 0.38).rem_euclid(360.0);
            self.earth_world.camera.angular_vel_lat = 0.0;
            self.earth_world.camera.angular_vel_lon = 0.0;
            return;
        }
        let xform = self
            .last_globe_xform
            .as_ref()
            .filter(|x| x.rect == rect)
            .cloned()
            .unwrap_or_else(|| {
                GlobeScreenTransform::from_view(
                    rect,
                    self.world_map.center_lat_lon.0,
                    self.world_map.center_lat_lon.1,
                    self.world_map.zoom_level,
                    &self.earth_world.camera,
                )
            });
        let dpp_x = xform.deg_per_pixel();
        let dpp_y = xform.deg_per_pixel_y();
        let cos_lat = self
            .world_map
            .center_lat_lon
            .0
            .to_radians()
            .cos()
            .abs()
            .max(0.25);
        let hr = self.earth_world.camera.heading_deg.to_radians() as f64;
        let dx_h = (delta.x as f64) * dpp_x;
        let dy_h = -(delta.y as f64) * dpp_y;
        let d_east = dx_h * hr.cos() + dy_h * hr.sin();
        let d_north = -dx_h * hr.sin() + dy_h * hr.cos();
        let dlon = -d_east / cos_lat;
        let dlat = -d_north;
        let nlat = (self.world_map.center_lat_lon.0 + dlat).clamp(-85.0, 85.0);
        let nlon = self.world_map.center_lat_lon.1 + dlon;
        self.world_map.set_center(nlat, nlon);
        self.last_globe_xform = Some(GlobeScreenTransform::from_view(
            rect,
            self.world_map.center_lat_lon.0,
            self.world_map.center_lat_lon.1,
            self.world_map.zoom_level,
            &self.earth_world.camera,
        ));
        if self.world_map.zoom_level < 11.0 {
            let inv_dt = 1.0 / dt.max(0.008);
            self.earth_world.camera.angular_vel_lat =
                (dlat as f32 * inv_dt * 0.28).clamp(-35.0, 35.0);
            self.earth_world.camera.angular_vel_lon =
                (dlon as f32 * inv_dt * 0.28).clamp(-45.0, 45.0);
        } else {
            self.earth_world.camera.angular_vel_lat = 0.0;
            self.earth_world.camera.angular_vel_lon = 0.0;
        }
    }

    pub(super) fn handle_canvas_interaction(
        &mut self,
        ui: &Ui,
        response: &egui::Response,
        rect: Rect,
        active_pillar: NavigationPillar,
        bim_project: &BimProject,
        pointer_in_inspector: bool,
    ) {
        if self.is_frozen || pointer_in_inspector {
            self.pending_start_mm = None;
            self.pending_earth_arc_start = None;
            self.marquee_anchor_mm = None;
            self.marquee_current_mm = None;
            self.active_freehand_mm.clear();
            return;
        }

        // Scroll Wheel & Pinch Zoom around cursor on 3D Globe or 2D World Map
        if response.hovered() {
            let (scroll_y, pinch_factor) =
                ui.input(|i| (i.smooth_scroll_delta.y, i.zoom_delta()));
            let pinch_dz = if (pinch_factor - 1.0).abs() > 0.002 {
                pinch_factor.log2()
            } else {
                0.0
            };
            let wheel_dz = if scroll_y.abs() > 0.2 {
                scroll_y * 0.0022
            } else {
                0.0
            };
            let raw_dz = wheel_dz + pinch_dz;
            if raw_dz.abs() > 1e-4 {
                if self.ortho_2d.is_active() {
                    self.ortho_2d.zoom_at_screen(
                        2.0_f64.powf(raw_dz as f64),
                        response.hover_pos(),
                        rect,
                    );
                } else if self.globe_mode {
                    self.apply_globe_zoom_at_screen(rect, raw_dz, response.hover_pos());
                } else {
                    let zoom_taper =
                        1.0 - ((self.world_map.zoom_level - 8.0) / 22.0).clamp(0.0, 0.42);
                    let dz = (raw_dz * zoom_taper).clamp(-0.28, 0.28);
                    self.world_map
                        .zoom_at_screen_pos(dz, response.hover_pos(), rect);
                }
            }
        }

        let scale = if self.ortho_2d.is_active() {
            self.ortho_2d.px_per_mm as f32
        } else {
            self.world_map.pixels_per_mm_at_origin(self.ground_origin_lat_lon)
        };
        let hit_radius_mm = (18.0 / scale.max(1e-9)) as f64;
        self.last_osnap_radius_mm = hit_radius_mm.clamp(250.0, 2500.0);

        if let Some(hover) = response.hover_pos() {
            let (lat, lon, _) = self.screen_to_lat_lon_with_hit(hover, rect);
            self.cursor_lat_lon = (lat, lon);
            let raw_mm = self.screen_to_world(rect, hover);
            let (snapped, kind) = self.snap_point_with_osnap(
                raw_mm,
                self.pending_start_mm,
                Some(bim_project),
                self.last_osnap_radius_mm,
            );
            self.cursor_world_mm = snapped;
            self.last_osnap_kind = kind;
        }

        let (shift_held, alt_held, dt, page_up, page_down, tab_pressed) = ui.input(|i| {
            (
                i.modifiers.shift,
                i.modifiers.alt,
                i.unstable_dt,
                i.key_pressed(egui::Key::PageUp),
                i.key_pressed(egui::Key::PageDown),
                i.key_pressed(egui::Key::Tab),
            )
        });

        // Fluid BIM Stage 2 (v1.0.1) + v1.0.3 (2/10): Elevation stepping (`PageUp`/`PageDown`),
        // justify cycle (`Tab`), mid-stroke numeric entry (`6.5`, `@45`, `R12`, `6.5@30`, `Enter`),
        // and live Ghost Preview + Cursor HUD Pill update while authoring is active.
        if self.fluid_authoring.active {
            let wants_kb = ui.ctx().egui_wants_keyboard_input();
            if page_up {
                self.fluid_authoring.elevation.step_up();
            }
            if page_down {
                self.fluid_authoring.elevation.step_down();
            }
            if tab_pressed && !wants_kb {
                self.fluid_authoring.cycle_wall_justify();
            }
            if !wants_kb {
                let (typed_chars, bksp, enter, esc) = ui.input(|i| {
                    let mut chars = Vec::new();
                    for ev in &i.events {
                        if let egui::Event::Text(t) = ev {
                            for ch in t.chars() {
                                if ch.is_ascii_digit() || matches!(ch, '.' | '@' | 'r' | 'R' | '-') {
                                    chars.push(ch);
                                }
                            }
                        }
                    }
                    (
                        chars,
                        i.key_pressed(egui::Key::Backspace),
                        i.key_pressed(egui::Key::Enter),
                        i.key_pressed(egui::Key::Escape),
                    )
                });
                for ch in typed_chars {
                    self.fluid_authoring.numeric_input.push_char(ch);
                }
                if bksp {
                    self.fluid_authoring.numeric_input.pop_char();
                }
                if enter && !self.fluid_authoring.numeric_input.buffer.is_empty() {
                    if let Err(err) = self.fluid_authoring.numeric_input.parse_and_lock() {
                        self.fluid_authoring.numeric_input.last_error = Some(err);
                    }
                }
                if esc {
                    self.fluid_authoring.cancel_stroke();
                }
            }
            if response.hovered() {
                self.fluid_authoring.update_hover_preview(
                    bim_project,
                    crate::core::geom::P2(self.cursor_world_mm[0], self.cursor_world_mm[1]),
                    alt_held,
                    300.0,
                    500.0,
                    false,
                );
            }
        }

        // Quick-Focus (`F`) smoothly aims `spring_camera` and viewport camera at the BIM site
        if !ui.ctx().egui_wants_keyboard_input()
            && ui.input(|i| i.key_pressed(egui::Key::F) && !i.modifiers.ctrl && !i.modifiers.command)
        {
            self.fluid_authoring.spring_camera.target_pitch_deg = 32.0;
            self.fluid_authoring.spring_camera.target_yaw_deg = 35.0;
            self.fluid_authoring.spring_camera.target_zoom = 14.0;
            self.earth_world.camera.tilt_deg = 32.0;
            self.earth_world.camera.heading_deg = 35.0;
            self.earth_world.camera.angular_vel_lat = 0.0;
            self.earth_world.camera.angular_vel_lon = 0.0;
            self.status_message = Some(format!(
                "Camera focused on {} ({} cols, {} beams)",
                bim_project.project_name,
                bim_project.columns.len(),
                bim_project.runs.len()
            ));
        }

        // Fluid BIM Stage 3 (v1.0.2) + v1.0.3 (4/10): Dirty-region forwarding into WebGPU
        // mesh cache + dual-speed live Info View refresh & debounced exact CSR reconciliation.
        if self.fluid_authoring.dirty_tracker.is_dirty() {
            let dirty_elems: Vec<_> = self
                .fluid_authoring
                .dirty_tracker
                .dirty_elements
                .iter()
                .copied()
                .collect();
            if !dirty_elems.is_empty() {
                self.webgpu_earth
                    .bim_dirty_cache
                    .queue_dirty_elements(dirty_elems);
            }
            if self.fluid_authoring.dirty_tracker.full_rebuild_needed {
                self.webgpu_earth.bim_dirty_cache.invalidate_all();
            }
            self.fluid_authoring.reconcile_scheduler.mark_edited();
        }
        if self.fluid_authoring.reconcile_scheduler.tick(dt) {
            self.fluid_authoring.cached_info_view = None;
        }
        if self.fluid_authoring.info_view_mode != crate::core::FluidInfoViewMode::Off {
            let needs_refresh = self.fluid_authoring.cached_info_view.is_none()
                || self.fluid_authoring.dirty_tracker.is_dirty()
                || self
                    .fluid_authoring
                    .cached_info_view
                    .as_ref()
                    .is_some_and(|r| r.mode != self.fluid_authoring.info_view_mode);
            if needs_refresh {
                let report = crate::core::evaluate_live_info_view(
                    bim_project,
                    self.fluid_authoring.info_view_mode,
                    self.fluid_authoring.baseline_cost_idr,
                    self.fluid_authoring.baseline_carbon_kgco2e,
                );
                self.fluid_authoring.cached_info_view = Some(report);
                self.fluid_authoring.dirty_tracker.drain_dirty_count();
            }
        }
        if self.fluid_authoring.walkthrough.active {
            let (w_k, s_k, a_k, d_k) = ui.input(|i| {
                (
                    i.key_down(egui::Key::W),
                    i.key_down(egui::Key::S),
                    i.key_down(egui::Key::A),
                    i.key_down(egui::Key::D),
                )
            });
            let fwd = (w_k as i32 - s_k as i32) as f64;
            let strafe = (d_k as i32 - a_k as i32) as f64;
            if fwd != 0.0 || strafe != 0.0 {
                self.fluid_authoring.walkthrough.step_move(fwd, strafe, dt as f64);
            }
        }
        self.fluid_authoring.spring_camera.step(dt);

        // Right-drag, Middle-drag, Shift-drag, or Alt-drag orbits/tilts 3D Globe or pans 2D map in any tool
        if response.dragged_by(egui::PointerButton::Secondary)
            || response.dragged_by(egui::PointerButton::Middle)
            || (response.dragged() && (shift_held || alt_held))
        {
            let delta = response.drag_delta();
            if self.ortho_2d.is_active() {
                self.ortho_2d.pan_by_pixels(delta.x, delta.y);
            } else if self.globe_mode {
                let tilt_orbit = response.dragged_by(egui::PointerButton::Secondary)
                    || response.dragged_by(egui::PointerButton::Middle)
                    || alt_held;
                self.orbit_globe_by_pixels(rect, delta, tilt_orbit, dt);
            } else {
                self.world_map.pan_by_pixels(delta.x, delta.y);
            }
            return;
        }

        if self.measure_3d.active {
            if let Some(hover) = response.hover_pos() {
                if let Some((pt, snap_lbl)) = self.pick_3d_measure_point_enu(hover, rect, bim_project) {
                    self.measure_3d.hover_point_enu_m = Some(pt);
                    self.measure_3d.hover_snap_label = snap_lbl;
                } else {
                    self.measure_3d.hover_point_enu_m = None;
                    self.measure_3d.hover_snap_label = None;
                }
            }
            let (enter_key, backspace_key) = ui.input(|i| {
                (
                    i.key_pressed(egui::Key::Enter),
                    i.key_pressed(egui::Key::Backspace),
                )
            });
            if backspace_key {
                self.measure_3d.undo_last_point_or_pin();
                return;
            }
            if (response.double_clicked() || enter_key)
                && self.measure_3d.mode == SpatialMeasureMode::PolygonArea
            {
                if let Some(id) = self.measure_3d.finish_pending_polygon("") {
                    if let Some(ann) = self.measure_3d.pinned.iter().find(|a| a.id == id) {
                        self.status_message = Some(format!("Pinned #{id}: {}", ann.label));
                    }
                }
                return;
            }
            if response.clicked_by(egui::PointerButton::Primary) {
                if let Some(pos) = response.interact_pointer_pos() {
                    if let Some((pt, _)) = self.pick_3d_measure_point_enu(pos, rect, bim_project) {
                        if let Some(id) = self.measure_3d.push_point(pt) {
                            if let Some(ann) = self.measure_3d.pinned.iter().find(|a| a.id == id) {
                                self.status_message = Some(format!("Pinned #{id}: {}", ann.label));
                            }
                        }
                    }
                }
            }
            return;
        }

        if self.globe_mode && self.parcel_pick_active {
            let (esc_key, enter_key, bksp_key) = ui.input(|i| {
                (
                    i.key_pressed(egui::Key::Escape),
                    i.key_pressed(egui::Key::Enter),
                    i.key_pressed(egui::Key::Backspace),
                )
            });
            if esc_key {
                self.parcel_pick_active = false;
                self.parcel_draft_lat_lon.clear();
                self.status_message = Some("Cancelled site parcel selection".to_string());
                return;
            }
            if bksp_key {
                self.parcel_draft_lat_lon.pop();
                return;
            }
            if (enter_key || response.clicked_by(egui::PointerButton::Secondary))
                && self.parcel_draft_lat_lon.len() >= 3
            {
                let _ = self.commit_draft_site_parcel();
                return;
            }
            if response.dragged_by(egui::PointerButton::Primary) {
                let delta = response.drag_delta();
                if delta.length_sq() > 0.0 {
                    self.orbit_globe_by_pixels(rect, delta, alt_held, dt);
                }
                return;
            }
            if response.clicked_by(egui::PointerButton::Primary) {
                if let Some(pos) = response.interact_pointer_pos() {
                    if self.parcel_draft_lat_lon.len() >= 3 {
                        let first_ll = self.parcel_draft_lat_lon[0];
                        let first_px = if let Some(ref xf) = self.last_globe_xform {
                            xf.project_lat_lon_elev(first_ll.0, first_ll.1, 0.0)
                                .filter(|(_, _, vis)| *vis)
                                .map(|(p, _, _)| p)
                        } else {
                            Some(self.world_map.lat_lon_to_screen(first_ll.0, first_ll.1, rect))
                        };
                        if let Some(p0) = first_px {
                            if pos.distance(p0) <= 14.0 {
                                let _ = self.commit_draft_site_parcel();
                                return;
                            }
                        }
                    }
                    let (lat, lon, hit) = self.screen_to_lat_lon_with_hit(pos, rect);
                    if hit {
                        self.parcel_draft_lat_lon.push((lat, lon));
                        self.status_message = Some(format!(
                            "Parcel vertex P{} placed ({:.5}°, {:.5}°) — click P1 or Enter to close",
                            self.parcel_draft_lat_lon.len(),
                            lat,
                            lon
                        ));
                    }
                }
            }
            return;
        }

        if self.measure_active && response.clicked_by(egui::PointerButton::Primary) {
            if let Some(pos) = response.interact_pointer_pos() {
                let (lat, lon, hit) = self.screen_to_lat_lon_with_hit(pos, rect);
                if hit {
                    self.measure_points_lat_lon.push((lat, lon));
                }
            }
            return;
        }

        // Update v0.8.6.6 (6/10 -> v0.8.7): Live Interactive 3D Terrain & Water Sculpting (`IfcSite` Terraform)
        if !self.ortho_2d.is_active() {
            if let Some(sculpt_brush) = self.terrain_sculpt.active_brush {
            if let Some(hover) = response.hover_pos().or_else(|| response.interact_pointer_pos()) {
                let (lat, lon, hit) = self.screen_to_lat_lon_with_hit(hover, rect);
                if hit {
                    let mm = crate::core::gis::SlippyMapState::lat_lon_to_world_mm(
                        self.ground_origin_lat_lon,
                        lat,
                        lon,
                    );
                    self.terrain_sculpt_hover_enu =
                        Some([(mm[0] * 0.001) as f32, (mm[1] * 0.001) as f32]);
                } else {
                    self.terrain_sculpt_hover_enu = None;
                }
            } else {
                self.terrain_sculpt_hover_enu = None;
            }

            let stroke_start = response.drag_started_by(egui::PointerButton::Primary)
                || response.clicked_by(egui::PointerButton::Primary);
            let dragging = response.dragged_by(egui::PointerButton::Primary);
            if stroke_start || dragging {
                if let Some(pos) = response
                    .hover_pos()
                    .or_else(|| response.interact_pointer_pos())
                {
                    let (lat, lon, hit) = self.screen_to_lat_lon_with_hit(pos, rect);
                    if hit {
                        self.show_terrain_contours = true;
                        self.realistic_landscape_enabled = true;
                        self.ensure_site_tin_generated();
                        let mm = crate::core::gis::SlippyMapState::lat_lon_to_world_mm(
                            self.ground_origin_lat_lon,
                            lat,
                            lon,
                        );
                        let cx_m = (mm[0] * 0.001) as f32;
                        let cy_m = (mm[1] * 0.001) as f32;
                        self.terrain_sculpt_hover_enu = Some([cx_m, cy_m]);

                        if let Some(ref mut tin) = self.active_site_tin {
                            if stroke_start {
                                let snap: Vec<f32> = tin.points.iter().map(|p| p.z).collect();
                                self.terrain_sculpt_undo_stack.push(snap);
                                if self.terrain_sculpt_undo_stack.len() > 24 {
                                    self.terrain_sculpt_undo_stack.remove(0);
                                }
                                if sculpt_brush == crate::core::gis::TerrainSculptBrush::Flatten
                                    && self.terrain_sculpt.auto_sample_flatten
                                {
                                    self.terrain_sculpt.target_flatten_z_m =
                                        tin.sample_elevation_and_slope(cx_m, cy_m).0;
                                }
                            }
                            let eff_strength = if dragging && !stroke_start {
                                self.terrain_sculpt.brush_strength_m * 0.35
                            } else {
                                self.terrain_sculpt.brush_strength_m
                            };
                            let res = tin.apply_sculpt_brush(
                                cx_m,
                                cy_m,
                                sculpt_brush,
                                self.terrain_sculpt.brush_radius_m,
                                eff_strength,
                                self.terrain_sculpt.target_flatten_z_m,
                                self.sea_level_m,
                            );
                            if sculpt_brush == crate::core::gis::TerrainSculptBrush::CarveWater {
                                self.show_water_surface = true;
                            }
                            self.terrain_sculpt.total_cut_m3 += res.delta_cut_m3;
                            self.terrain_sculpt.total_fill_m3 += res.delta_fill_m3;
                            self.terrain_sculpt.stroke_count =
                                self.terrain_sculpt.stroke_count.saturating_add(1);
                            self.status_message = Some(format!(
                                "Sculpt {} @ (E{:+.0}m, N{:+.0}m) • Z={:+.1}m • Cut {:.0} m³ / Fill {:.0} m³ • Max Slope {:.1}°",
                                sculpt_brush.short_label(),
                                cx_m,
                                cy_m,
                                res.center_elev_after_m,
                                self.terrain_sculpt.total_cut_m3,
                                self.terrain_sculpt.total_fill_m3,
                                res.max_slope_deg_after
                            ));
                        }
                    }
                }
            }
            return;
        }
        self.terrain_sculpt_hover_enu = None;

        // Phase 43: Earth Terraforming Brushes & Planetary Megaproject Tools
        if let Some(brush) = self.active_tool.earth_brush_action() {
            let stroke_start = response.drag_started_by(egui::PointerButton::Primary)
                || response.clicked_by(egui::PointerButton::Primary);
            let dragging = response.dragged_by(egui::PointerButton::Primary);
            if stroke_start || dragging {
                if let Some(pos) = response
                    .hover_pos()
                    .or_else(|| response.interact_pointer_pos())
                {
                    let (lat, lon, hit) = self.screen_to_lat_lon_with_hit(pos, rect);
                    if hit {
                        let count = self.earth_world.apply_brush(lat, lon, brush, stroke_start);
                        if count > 0 || stroke_start {
                            let new_el = self.earth_world.effective_elevation_m(lat, lon);
                            self.status_message = Some(format!(
                                "{} @ {:.2}°, {:.2}° (Elev {:+.0}m • CO2 {:.0} ppm • Hab {:.0}/100)",
                                brush.label(),
                                lat,
                                lon,
                                new_el,
                                self.earth_world.vitals.co2_ppm,
                                self.earth_world.vitals.habitability_score,
                            ));
                        }
                    }
                }
            }
            return;
        }

        if let Some(kind) = self.active_tool.earth_megastructure_kind() {
            use crate::core::gis::MegastructureKind;
            if kind == MegastructureKind::ArcologyMegaTower {
                if response.clicked_by(egui::PointerButton::Primary) {
                    if let Some(pos) = response.interact_pointer_pos() {
                        let (lat, lon, hit) = self.screen_to_lat_lon_with_hit(pos, rect);
                        if hit {
                            let id = self.earth_world.add_megastructure(kind, (lat, lon), (lat, lon));
                            self.status_message = Some(format!(
                                "Constructed Mega-Tower #{id} at {:.2}°, {:.2}° (Habitability {:.0}/100)",
                                lat, lon, self.earth_world.vitals.habitability_score
                            ));
                        }
                    }
                }
                return;
            }
            if response.drag_started_by(egui::PointerButton::Primary) {
                if let Some(pos) = response
                    .hover_pos()
                    .or_else(|| response.interact_pointer_pos())
                {
                    let (lat, lon, hit) = self.screen_to_lat_lon_with_hit(pos, rect);
                    if hit {
                        self.pending_earth_arc_start = Some((lat, lon));
                    }
                }
            } else if response.drag_stopped_by(egui::PointerButton::Primary) {
                if let Some(start_ll) = self.pending_earth_arc_start.take() {
                    if let Some(pos) = response
                        .hover_pos()
                        .or_else(|| response.interact_pointer_pos())
                    {
                        let (lat, lon, hit) = self.screen_to_lat_lon_with_hit(pos, rect);
                        if hit {
                            let id = self.earth_world.add_megastructure(kind, start_ll, (lat, lon));
                            if let Some(m) = self.earth_world.megastructures.last() {
                                self.status_message = Some(format!(
                                    "Built {} (#{id}): {:.0} km (${:.1}B, {:.1} Mt/yr CO2)",
                                    m.name, m.length_km, m.cost_b_usd, m.carbon_delta_mt_yr
                                ));
                            }
                        }
                    }
                }
            } else if response.clicked_by(egui::PointerButton::Primary) {
                if let Some(pos) = response.interact_pointer_pos() {
                    let (lat, lon, hit) = self.screen_to_lat_lon_with_hit(pos, rect);
                    if hit {
                        if let Some(start_ll) = self.pending_earth_arc_start.take() {
                            let id = self.earth_world.add_megastructure(kind, start_ll, (lat, lon));
                            if let Some(m) = self.earth_world.megastructures.last() {
                                self.status_message = Some(format!(
                                    "Built {} (#{id}): {:.0} km",
                                    m.name, m.length_km
                                ));
                            }
                        } else {
                            self.pending_earth_arc_start = Some((lat, lon));
                            self.status_message = Some(format!(
                                "{} start anchored ({:.2}°, {:.2}°) — click or drag destination",
                                kind.label(),
                                lat,
                                lon
                            ));
                        }
                    }
                }
            }
            return;
        }
        }

        let world_map_snapshot = self.world_map.clone();
        let origin_lat_lon = self.ground_origin_lat_lon;
        let ortho_2d_snapshot = self.ortho_2d.is_active().then(|| self.ortho_2d.clone());
        let globe_xform_snapshot = if self.globe_mode {
            Some(
                self.last_globe_xform
                    .as_ref()
                    .filter(|x| x.rect == rect)
                    .cloned()
                    .unwrap_or_else(|| {
                        GlobeScreenTransform::from_view(
                            rect,
                            world_map_snapshot.center_lat_lon.0,
                            world_map_snapshot.center_lat_lon.1,
                            world_map_snapshot.zoom_level,
                            &self.earth_world.camera,
                        )
                    }),
            )
        } else {
            None
        };
        let to_world = |pos: Pos2| -> [f64; 2] {
            if let Some(ref ortho) = ortho_2d_snapshot {
                ortho.screen_to_world(rect, pos)
            } else if let Some(ref xf) = globe_xform_snapshot {
                let (lat, lon, _) = xf.screen_to_lat_lon(pos);
                SlippyMapState::lat_lon_to_world_mm(origin_lat_lon, lat, lon)
            } else {
                world_map_snapshot.screen_to_world_mm(origin_lat_lon, pos, rect)
            }
        };

        // Phase 57 & 59: Interactive "Place on Earth" Ghost Footprint mode + Vector Edge/Parcel OSNAP
        if self.globe_mode && self.placing_unlocated_rel_path.is_some() {
            let resolve_place_coord = |raw_lat: f64, raw_lon: f64, skip_snap: bool| -> ((f64, f64), Option<f64>) {
                if !skip_snap {
                    if let Some((sla, slo, az)) = self
                        .urban_vectors
                        .snap_lat_lon_to_vector_edge((raw_lat, raw_lon), 18.0)
                    {
                        return ((sla, slo), Some(az));
                    }
                }
                ((raw_lat, raw_lon), None)
            };
            if let Some(hover) = response.hover_pos() {
                let (lat, lon, hit) = self.screen_to_lat_lon_with_hit(hover, rect);
                if hit {
                    let ((pla, plo), az_opt) = resolve_place_coord(lat, lon, alt_held);
                    self.placing_hover_lat_lon = Some((pla, plo));
                    self.active_vector_snap_az_deg = az_opt;
                    self.cursor_lat_lon = (pla, plo);
                } else {
                    self.placing_hover_lat_lon = None;
                    self.active_vector_snap_az_deg = None;
                }
            }
            if ui.input(|i| i.key_pressed(egui::Key::Q)) {
                self.placing_heading_deg = (self.placing_heading_deg - 15.0).rem_euclid(360.0);
            }
            if ui.input(|i| i.key_pressed(egui::Key::E)) {
                self.placing_heading_deg = (self.placing_heading_deg + 15.0).rem_euclid(360.0);
            }
            if ui.input(|i| i.key_pressed(egui::Key::A)) {
                if let Some(az) = self.active_vector_snap_az_deg {
                    self.placing_heading_deg = az.rem_euclid(360.0);
                }
            }
            if response.secondary_clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                self.placing_unlocated_rel_path = None;
                self.placing_hover_lat_lon = None;
                self.active_vector_snap_az_deg = None;
                return;
            }
            if response.clicked_by(egui::PointerButton::Primary) {
                if let Some(pos) = response.interact_pointer_pos() {
                    let (lat, lon, hit) = self.screen_to_lat_lon_with_hit(pos, rect);
                    if hit {
                        let ((pla, plo), _) = resolve_place_coord(lat, lon, alt_held);
                        if let Some(rel) = self.placing_unlocated_rel_path.take() {
                            let hdg = self.placing_heading_deg;
                            self.world_index.pin_building_at(&rel, pla, plo, hdg);
                            if self.active_world_project_rel_path.as_deref() == Some(rel.as_str()) {
                                self.ground_origin_lat_lon = (pla, plo);
                                self.ground_origin_anchored = true;
                            }
                            self.pending_world_pin_event = Some((rel.clone(), pla, plo, hdg));
                            self.status_message = Some(format!(
                                "Pinned building '{}' onto Earth @ ({:.4}°, {:.4}°), heading {:.0}°",
                                rel.split('/').next_back().unwrap_or(&rel),
                                pla,
                                plo,
                                hdg
                            ));
                        }
                        self.placing_hover_lat_lon = None;
                        self.active_vector_snap_az_deg = None;
                    }
                }
            } else if response.dragged_by(egui::PointerButton::Primary) {
                let delta = response.drag_delta();
                self.orbit_globe_by_pixels(rect, delta, alt_held, dt);
            }
            return;
        }

        // Phase 55: Direct 3D BIM Placement (Column / Beam / Wall / Footing) straight onto Earth 3D surface
        if self.globe_mode && self.earth_bim_author.active_tool != EarthBimTool::None {
            let bim_snap = |uc: &Self, raw: [f64; 2], anchor_start: Option<[f64; 2]>| -> [f64; 2] {
                let (mut pt, _) = uc.snap_point_with_osnap(
                    raw,
                    anchor_start,
                    Some(bim_project),
                    uc.last_osnap_radius_mm.max(450.0),
                );
                if let Some(s) = anchor_start {
                    if uc.ortho_mode {
                        let dx = (pt[0] - s[0]).abs();
                        let dy = (pt[1] - s[1]).abs();
                        if dx >= dy {
                            pt[1] = s[1];
                        } else {
                            pt[0] = s[0];
                        }
                    }
                }
                pt
            };

            if let Some(hover) = response.hover_pos() {
                let snapped = bim_snap(self, to_world(hover), self.earth_bim_author.pending_start_mm);
                self.earth_bim_author.hover_snap_mm = Some(snapped);
                self.cursor_world_mm = snapped;
            } else {
                self.earth_bim_author.hover_snap_mm = None;
            }

            if response.secondary_clicked() {
                self.earth_bim_author.pending_start_mm = None;
            }

            if response.clicked_by(egui::PointerButton::Primary) {
                if let Some(pos) = response.interact_pointer_pos() {
                    let was_anchored = self.ground_origin_anchored;
                    self.ensure_ground_origin_at_screen(pos, rect);
                    let active_origin = self.ground_origin_lat_lon;
                    let raw = if matches!(
                        self.earth_bim_author.active_tool,
                        EarthBimTool::Column
                            | EarthBimTool::Beam
                            | EarthBimTool::Wall
                            | EarthBimTool::Slab
                            | EarthBimTool::Footing
                    ) && self.globe_mode
                    {
                        let (tlat, tlon, _, thit) = self.screen_to_lat_lon_on_terrain(pos, rect);
                        if thit {
                            SlippyMapState::lat_lon_to_world_mm(active_origin, tlat, tlon)
                        } else {
                            to_world(pos)
                        }
                    } else if !was_anchored {
                        if let Some(ref xf) = globe_xform_snapshot {
                            let (lat, lon, _) = xf.screen_to_lat_lon(pos);
                            SlippyMapState::lat_lon_to_world_mm(active_origin, lat, lon)
                        } else {
                            world_map_snapshot.screen_to_world_mm(active_origin, pos, rect)
                        }
                    } else {
                        to_world(pos)
                    };
                    let mut pt = bim_snap(self, raw, self.earth_bim_author.pending_start_mm);
                    // Phase 67: Road & Parcel Setback Snapping for BIM columns/walls/footings
                    let mut setback_warn_suffix = "";
                    if matches!(
                        self.earth_bim_author.active_tool,
                        EarthBimTool::Column
                            | EarthBimTool::Wall
                            | EarthBimTool::Footing
                            | EarthBimTool::Beam
                            | EarthBimTool::Slab
                    ) {
                        if let Some(ref parcel) = self.active_site_parcel {
                            if let Some(snapped_m) = crate::core::gis::snap_enu_to_parcel_buildable(
                                [pt[0] * 0.001, pt[1] * 0.001],
                                parcel,
                                1.2,
                            ) {
                                pt = [snapped_m[0] * 1000.0, snapped_m[1] * 1000.0];
                            }
                            let chk = crate::core::gis::check_point_against_parcel_enu(
                                [pt[0] * 0.001, pt[1] * 0.001],
                                parcel,
                            );
                            if !chk.inside_buildable {
                                self.last_parcel_setback_warning = Some(format!(
                                    "GSB Violation ({:.1}m from lot edge)",
                                    chk.clearance_to_boundary_m
                                ));
                                setback_warn_suffix = " • outside GSB setback";
                            } else {
                                self.last_parcel_setback_warning = None;
                            }
                        }
                    }
                    if matches!(
                        self.earth_bim_author.active_tool,
                        EarthBimTool::Column | EarthBimTool::Wall | EarthBimTool::Footing
                    ) {
                        if let Some(hit) = self
                            .city_scene
                            .snap_point_to_road_or_parcel([pt[0] * 0.001, pt[1] * 0.001], 3.5)
                        {
                            pt = [hit.snapped_enu_m[0] * 1000.0, hit.snapped_enu_m[1] * 1000.0];
                            self.active_vector_snap_az_deg = Some(hit.bearing_deg);
                        }
                    }
                    let _ = setback_warn_suffix;
                    let base_level_id = self.earth_bim_author.base_level_id.max(1);
                    let top_level_id = self.earth_bim_author.top_level_id.max(base_level_id);
                    let p2 = crate::core::P2(pt[0], pt[1]);

                    match self.earth_bim_author.active_tool {
                        EarthBimTool::Column if self.visibility_graphics.bim.lock_columns => {
                            self.status_message = Some(
                                "Placement blocked: Columns category is locked (unlock in Layers / VG)."
                                    .to_string(),
                            );
                        }
                        EarthBimTool::Footing if self.visibility_graphics.bim.lock_footings => {
                            self.status_message = Some(
                                "Placement blocked: Footings category is locked (unlock in Layers / VG)."
                                    .to_string(),
                            );
                        }
                        EarthBimTool::Wall if self.visibility_graphics.bim.lock_walls => {
                            self.status_message = Some(
                                "Placement blocked: Walls category is locked (unlock in Layers / VG)."
                                    .to_string(),
                            );
                        }
                        EarthBimTool::Beam if self.visibility_graphics.bim.lock_beams => {
                            self.status_message = Some(
                                "Placement blocked: Beams category is locked (unlock in Layers / VG)."
                                    .to_string(),
                            );
                        }
                        EarthBimTool::Slab if self.visibility_graphics.bim.lock_slabs => {
                            self.status_message = Some(
                                "Placement blocked: Slabs category is locked (unlock in Layers / VG)."
                                    .to_string(),
                            );
                        }
                        EarthBimTool::Column => {
                            let w = self.earth_bim_author.col_width_mm.clamp(150.0, 2000.0);
                            let d = self.earth_bim_author.col_depth_mm.clamp(150.0, 2000.0);
                            self.pending_earth_bim_commands.push(crate::core::BimCommand::AddColumn {
                                base_level_id,
                                top_level_id,
                                pos: p2,
                                width_mm: w,
                                depth_mm: d,
                                is_round: false,
                                profile_name: format!("C{:.0}x{:.0}", w, d),
                            });
                            self.status_message = Some(format!(
                                "Placed Column ({w:.0}x{d:.0}mm) on Earth 3D @ ({:.2}m, {:.2}m)",
                                pt[0] * 0.001,
                                pt[1] * 0.001
                            ));
                        }
                        EarthBimTool::Footing => {
                            let fs = self.earth_bim_author.footing_size_mm.clamp(400.0, 6000.0);
                            self.pending_earth_bim_commands.push(crate::core::BimCommand::AddFooting {
                                level_id: base_level_id,
                                pos: p2,
                                width_mm: fs,
                                length_mm: fs,
                                thickness_mm: 450.0,
                            });
                            self.status_message = Some(format!(
                                "Placed Footing ({fs:.0}mm) on Earth 3D @ ({:.2}m, {:.2}m)",
                                pt[0] * 0.001,
                                pt[1] * 0.001
                            ));
                        }
                        EarthBimTool::Wall | EarthBimTool::Beam => {
                            if let Some(s) = self.earth_bim_author.pending_start_mm.take() {
                                if (s[0] - pt[0]).hypot(s[1] - pt[1]) >= 200.0 {
                                    if self.earth_bim_author.active_tool == EarthBimTool::Wall {
                                        let wt = self.earth_bim_author.wall_thickness_mm.clamp(80.0, 1200.0);
                                        self.pending_earth_bim_commands.push(crate::core::BimCommand::AddWall {
                                            base_level_id,
                                            start: crate::core::P2(s[0], s[1]),
                                            end: p2,
                                            thickness_mm: wt,
                                            is_structural: true,
                                        });
                                        self.status_message = Some(format!(
                                            "Placed Wall ({wt:.0}mm) on Earth 3D (L={:.2}m)",
                                            (s[0] - pt[0]).hypot(s[1] - pt[1]) * 0.001
                                        ));
                                    } else {
                                        let bw = self.earth_bim_author.beam_width_mm.clamp(120.0, 1500.0);
                                        let bd = self.earth_bim_author.beam_depth_mm.clamp(150.0, 2500.0);
                                        self.pending_earth_bim_commands.push(crate::core::BimCommand::AddBeamRun {
                                            level_id: top_level_id,
                                            category: crate::core::RunCategory::StructuralBeam,
                                            start: crate::core::P2(s[0], s[1]),
                                            end: p2,
                                            width_mm: bw,
                                            depth_mm: bd,
                                            justify: crate::core::RunJustify::Top,
                                            profile_name: format!("B{:.0}x{:.0}", bw, bd),
                                        });
                                        self.status_message = Some(format!(
                                            "Placed Beam ({bw:.0}x{bd:.0}mm) on Earth 3D (L={:.2}m)",
                                            (s[0] - pt[0]).hypot(s[1] - pt[1]) * 0.001
                                        ));
                                    }
                                }
                            } else {
                                self.earth_bim_author.pending_start_mm = Some(pt);
                            }
                        }
                        EarthBimTool::Slab => {
                            if let Some(s) = self.earth_bim_author.pending_start_mm.take() {
                                let min_x = s[0].min(pt[0]);
                                let max_x = s[0].max(pt[0]);
                                let min_y = s[1].min(pt[1]);
                                let max_y = s[1].max(pt[1]);
                                if (max_x - min_x) >= 300.0 && (max_y - min_y) >= 300.0 {
                                    self.pending_earth_bim_commands.push(crate::core::BimCommand::AddSlab {
                                        level_id: base_level_id,
                                        boundary: vec![
                                            crate::core::P2(min_x, min_y),
                                            crate::core::P2(max_x, min_y),
                                            crate::core::P2(max_x, max_y),
                                            crate::core::P2(min_x, max_y),
                                        ],
                                        openings: Vec::new(),
                                        thickness_mm: 150.0,
                                        is_roof: false,
                                        roof_slope_deg: 0.0,
                                    });
                                    self.status_message = Some(format!(
                                        "Placed Slab ({:.2} x {:.2} m) on Earth 3D Level #{}",
                                        (max_x - min_x) * 0.001,
                                        (max_y - min_y) * 0.001,
                                        base_level_id
                                    ));
                                }
                            } else {
                                self.earth_bim_author.pending_start_mm = Some(pt);
                            }
                        }
                        EarthBimTool::Door | EarthBimTool::Window => {
                            let is_door = self.earth_bim_author.active_tool == EarthBimTool::Door;
                            let target_wall_id = self
                                .pick_bim_element_at_screen(pos, rect, bim_project)
                                .and_then(|(k, id)| {
                                    if k == crate::core::BimElementKind::Wall {
                                        Some(id)
                                    } else {
                                        None
                                    }
                                })
                                .or_else(|| {
                                    // Proximity fallback to closest wall segment in XY world mm
                                    bim_project
                                        .walls
                                        .iter()
                                        .filter_map(|w| {
                                            let ab_x = w.end.0 - w.start.0;
                                            let ab_y = w.end.1 - w.start.1;
                                            let l2 = ab_x * ab_x + ab_y * ab_y;
                                            if l2 < 1.0 {
                                                return None;
                                            }
                                            let t = (((raw[0] - w.start.0) * ab_x + (raw[1] - w.start.1) * ab_y) / l2).clamp(0.0, 1.0);
                                            let d = ((raw[0] - (w.start.0 + t * ab_x)).powi(2)
                                                + (raw[1] - (w.start.1 + t * ab_y)).powi(2))
                                            .sqrt();
                                            if d <= 1200.0 { Some((w.id, d)) } else { None }
                                        })
                                        .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
                                        .map(|(id, _)| id)
                                });
                            if let Some(wid) = target_wall_id {
                                if let Some(wall) = bim_project.walls.iter().find(|w| w.id == wid) {
                                    let wlen = wall.start.dist(wall.end).max(400.0);
                                    let ux = (wall.end.0 - wall.start.0) / wlen;
                                    let uy = (wall.end.1 - wall.start.1) / wlen;
                                    let proj_along = (raw[0] - wall.start.0) * ux + (raw[1] - wall.start.1) * uy;
                                    let (kind, width_mm, height_mm, sill_height_mm) = if is_door {
                                        (crate::core::bim::OpeningKind::SingleDoor, 900.0, 2100.0, 0.0)
                                    } else {
                                        (crate::core::bim::OpeningKind::CasementWindow, 1800.0, 1400.0, 900.0)
                                    };
                                    let offset_along_mm = (proj_along - width_mm * 0.5)
                                        .clamp(120.0, (wlen - width_mm - 120.0).max(120.0));
                                    self.pending_earth_bim_commands.push(crate::core::BimCommand::AddOpening {
                                        wall_id: wid,
                                        kind,
                                        offset_along_mm,
                                        width_mm,
                                        height_mm,
                                        sill_height_mm,
                                    });
                                    self.status_message = Some(format!(
                                        "Added {} to Wall #{} on Earth 3D",
                                        if is_door { "Door" } else { "Window" },
                                        wid
                                    ));
                                }
                            } else {
                                self.status_message = Some(format!(
                                    "Click near a 3D Wall on Earth 3D to insert a {}.",
                                    if is_door { "Door" } else { "Window" }
                                ));
                            }
                        }
                        EarthBimTool::Road | EarthBimTool::Bridge => {
                            let is_bridge = self.earth_bim_author.active_tool == EarthBimTool::Bridge;
                            let pt_m_raw = [pt[0] * 0.001, pt[1] * 0.001];
                            let snapped_m = self
                                .city_scene
                                .snap_road_endpoint(pt_m_raw, 12.0)
                                .unwrap_or(pt_m_raw);
                            let pt_snapped_mm = [snapped_m[0] * 1000.0, snapped_m[1] * 1000.0];
                            let kind = self.city_scene.active_road_kind;
                            let elev_off = self.earth_bim_author.road_elevation_offset_m;

                            if self.city_scene.road_draw_mode
                                == crate::core::gis::RoadDrawMode::CurvedSpline
                            {
                                if self.earth_bim_author.pending_start_mm.is_none() {
                                    self.earth_bim_author.pending_start_mm = Some(pt_snapped_mm);
                                    self.earth_bim_author.pending_road_control_mm = None;
                                    self.status_message = Some(
                                        "Spline Step 1/3 anchored — click 2nd point to bend curve"
                                            .to_string(),
                                    );
                                } else if self.earth_bim_author.pending_road_control_mm.is_none() {
                                    self.earth_bim_author.pending_road_control_mm =
                                        Some(pt_snapped_mm);
                                    self.status_message = Some(
                                        "Spline Step 2/3 bend set — click 3rd point to finish Road / Auto-Bridge"
                                            .to_string(),
                                    );
                                } else if let (Some(s_mm), Some(c_mm)) = (
                                    self.earth_bim_author.pending_start_mm.take(),
                                    self.earth_bim_author.pending_road_control_mm.take(),
                                ) {
                                    let start_m = [s_mm[0] * 0.001, s_mm[1] * 0.001];
                                    let ctrl_m = [c_mm[0] * 0.001, c_mm[1] * 0.001];
                                    if let Some(seg) = self.city_scene.add_curved_road_with_auto_bridge(
                                        start_m,
                                        Some(ctrl_m),
                                        snapped_m,
                                        kind,
                                        is_bridge,
                                        elev_off,
                                        self.active_site_tin.as_ref(),
                                        self.sea_level_m,
                                    ) {
                                        self.status_message = Some(format!(
                                            "Built Curved {} '{}' ({:.1} m, {:.1} m wide) as IFCX {}",
                                            if seg.is_bridge { "Auto-Bridge" } else { "Road" },
                                            seg.name,
                                            seg.length_m(),
                                            seg.width_m,
                                            if seg.is_bridge { "IfcBridge" } else { "IfcRoad" }
                                        ));
                                    }
                                }
                            } else if let Some(s_mm) = self.earth_bim_author.pending_start_mm.take() {
                                let start_m = [s_mm[0] * 0.001, s_mm[1] * 0.001];
                                self.earth_bim_author.pending_road_control_mm = None;
                                if let Some(seg) = self.city_scene.add_curved_road_with_auto_bridge(
                                    start_m,
                                    None,
                                    snapped_m,
                                    kind,
                                    is_bridge,
                                    elev_off,
                                    self.active_site_tin.as_ref(),
                                    self.sea_level_m,
                                ) {
                                    self.status_message = Some(format!(
                                        "Authored {} '{}' ({:.1} m, {:.1} m wide) as IFCX {}",
                                        if seg.is_bridge { "Bridge" } else { "Road" },
                                        seg.name,
                                        seg.length_m(),
                                        seg.width_m,
                                        if seg.is_bridge { "IfcBridge" } else { "IfcRoad" }
                                    ));
                                }
                            } else {
                                self.earth_bim_author.pending_start_mm = Some(pt_snapped_mm);
                                self.earth_bim_author.pending_road_control_mm = None;
                                self.status_message = Some(
                                    "Road Start anchored — click destination point".to_string(),
                                );
                            }
                        }
                        EarthBimTool::Zone => {
                            let raw_m = [pt[0] * 0.001, pt[1] * 0.001];
                            let snap_hit = self.city_scene.snap_point_to_road_or_parcel(raw_m, 22.0);
                            let center_m = snap_hit.map(|h| h.snapped_enu_m).unwrap_or(raw_m);
                            let bearing = snap_hit.map(|h| h.bearing_deg).unwrap_or(0.0);
                            let submerged = self.active_site_tin.as_ref().is_some_and(|t| {
                                t.sample_elevation_and_slope(center_m[0] as f32, center_m[1] as f32).0
                                    < self.sea_level_m + 0.3
                            });
                            if submerged {
                                self.status_message = Some(
                                    "Cannot zone submerged water — sculpt land or reclaim seabed first"
                                        .to_string(),
                                );
                            } else {
                                let kind = self.city_scene.active_zone_kind;
                                let (z_name, z_kind_lbl, floors_opt) = {
                                    let z = self.city_scene.add_zone(
                                        center_m,
                                        28.0,
                                        24.0,
                                        bearing,
                                        kind,
                                    );
                                    let fl = z.synthesize_procedural_building().map(|b| b.floors);
                                    (z.name.clone(), z.kind.label(), fl)
                                };
                                let metrics = self.city_scene.district_metrics();
                                let bldg_note = floors_opt
                                    .map(|fl| format!(" -> Spawned {fl}-story IfcBuilding"))
                                    .unwrap_or_else(|| " -> Greenery Park".to_string());
                                self.status_message = Some(format!(
                                    "Zoned '{}' ({}, 28x24 m @ {:.0}°){} | District: {} Bldgs • {:.0} m² GFA",
                                    z_name,
                                    z_kind_lbl,
                                    bearing,
                                    bldg_note,
                                    metrics.building_count,
                                    metrics.total_gfa_m2
                                ));
                            }
                        }
                        EarthBimTool::None => {}
                    }
                }
            } else if response.dragged_by(egui::PointerButton::Primary) {
                let delta = response.drag_delta();
                self.orbit_globe_by_pixels(rect, delta, alt_held, dt);
            }
            return;
        } else {
            self.earth_bim_author.hover_snap_mm = None;
        }

        if self.active_tool == UniversalCanvasTool::SelectPan {
            if self.globe_mode
                && self.world_map.zoom_level >= 8.5
                && !response.dragged()
            {
                if let Some(hover) = response.hover_pos() {
                    self.hovered_world_building_rel_path =
                        match self.pick_world_building_or_cluster_at_screen(hover, rect) {
                            Some(WorldPickOutcome::HydrateBuilding(rel)) => Some(rel),
                            _ => None,
                        };
                    if self.world_map.zoom_level >= 13.0 {
                        self.section_box_hovered_face =
                            self.hit_test_section_box_face(hover, rect);
                        self.gizmo_hovered_axis =
                            self.hit_test_3d_gizmo_axis(hover, rect, bim_project);
                        self.hovered_bim_element =
                            self.pick_bim_element_at_screen(hover, rect, bim_project);
                        self.hovered_force_station = if self.force_diagram_mode.is_active() {
                            self.pick_force_station_at_screen(hover, rect)
                        } else {
                            None
                        };
                    } else {
                        self.section_box_hovered_face = SectionBoxFaceHandle::None;
                        self.gizmo_hovered_axis = crate::views::webgpu_earth::GizmoAxis::None;
                        self.hovered_bim_element = None;
                        self.hovered_force_station = None;
                    }
                } else {
                    self.hovered_world_building_rel_path = None;
                    self.section_box_hovered_face = SectionBoxFaceHandle::None;
                    self.gizmo_hovered_axis = crate::views::webgpu_earth::GizmoAxis::None;
                    self.hovered_bim_element = None;
                    self.hovered_force_station = None;
                }
            } else if !response.dragged() {
                self.hovered_world_building_rel_path = None;
                self.section_box_hovered_face = SectionBoxFaceHandle::None;
                self.gizmo_hovered_axis = crate::views::webgpu_earth::GizmoAxis::None;
                self.hovered_bim_element = None;
                self.hovered_force_station = None;
            }
            if self.globe_mode
                && !ui.ctx().egui_wants_keyboard_input()
                && ui.input(|i| i.key_pressed(egui::Key::R))
            {
                if let Some(ref active_rel) = self.active_world_project_rel_path.clone() {
                    let step = if shift_held { -15.0 } else { 15.0 };
                    if let Some(b) = self.world_index.get(active_rel).cloned() {
                        let next_hdg = (b.heading_deg + step).rem_euclid(360.0);
                        self.world_index.update_heading(active_rel, next_hdg);
                        self.pending_world_pin_event = Some((active_rel.clone(), b.lat, b.lon, next_hdg));
                        self.status_message = Some(format!(
                            "Rotated '{}' True North heading -> {:.0}°",
                            b.name, next_hdg
                        ));
                    }
                }
            }
            if response.drag_started_by(egui::PointerButton::Primary) && self.globe_mode {
                if let Some(pos) = response.interact_pointer_pos() {
                    let sb_hit = self.hit_test_section_box_face(pos, rect);
                    let hit = if self.gizmo_enabled {
                        self.hit_test_3d_gizmo_axis(pos, rect, bim_project)
                    } else {
                        crate::views::webgpu_earth::GizmoAxis::None
                    };
                    if sb_hit != SectionBoxFaceHandle::None {
                        self.section_box_active_face = sb_hit;
                        self.section_box_drag_start_screen = Some(pos);
                        self.section_box_drag_start_bounds = self.section_box.normalized_bounds();
                    } else if hit != crate::views::webgpu_earth::GizmoAxis::None {
                        self.gizmo_active_axis = hit;
                        self.gizmo_drag_start_screen = Some(pos);
                        self.gizmo_drag_delta_mm = [0.0; 3];
                        self.gizmo_drag_angle_deg = 0.0;
                    } else if shift_held || self.box_select_mode {
                        self.marquee_start_screen = Some(pos);
                        self.marquee_current_screen = Some(pos);
                    }
                }
            } else if response.drag_started_by(egui::PointerButton::Primary)
                && self.ortho_2d.mode == Ortho2DViewMode::FloorPlan
            {
                if let Some(pos) = response.interact_pointer_pos() {
                    if self
                        .hit_test_ortho_section_line(pos, rect, bim_project)
                        .is_some()
                    {
                        self.ortho_2d.dragging_section_line = true;
                    }
                }
            }
            if response.dragged_by(egui::PointerButton::Primary) {
                if self.section_box_active_face != SectionBoxFaceHandle::None {
                    if let (Some(start_pos), Some(cur_pos)) = (
                        self.section_box_drag_start_screen,
                        response.interact_pointer_pos().or_else(|| ui.ctx().pointer_latest_pos()),
                    ) {
                        let drag_px = cur_pos - start_pos;
                        let delta_m = self.compute_section_box_face_drag_delta_m(
                            self.section_box_active_face,
                            drag_px,
                            rect,
                        );
                        let (smin, smax) = self.section_box_drag_start_bounds;
                        self.section_box.apply_face_drag(
                            self.section_box_active_face,
                            smin,
                            smax,
                            delta_m,
                            0.25,
                        );
                    }
                } else if self.gizmo_active_axis != crate::views::webgpu_earth::GizmoAxis::None {
                    if let (Some(start_pos), Some(cur_pos)) = (
                        self.gizmo_drag_start_screen,
                        response.interact_pointer_pos().or_else(|| ui.ctx().pointer_latest_pos()),
                    ) {
                        if self.gizmo_active_axis == crate::views::webgpu_earth::GizmoAxis::RotZ {
                            self.gizmo_drag_angle_deg = self.compute_gizmo_rotate_angle_deg(
                                start_pos,
                                cur_pos,
                                rect,
                                bim_project,
                                shift_held,
                            );
                        } else {
                            let drag_px = cur_pos - start_pos;
                            self.gizmo_drag_delta_mm = self.compute_gizmo_drag_delta_mm(
                                self.gizmo_active_axis,
                                drag_px,
                                rect,
                                bim_project,
                            );
                        }
                    }
                } else if self.marquee_start_screen.is_some() {
                    if let Some(cur_pos) =
                        response.interact_pointer_pos().or_else(|| ui.ctx().pointer_latest_pos())
                    {
                        self.marquee_current_screen = Some(cur_pos);
                    }
                } else if self.ortho_2d.dragging_section_line {
                    if let Some(cur_pos) =
                        response.interact_pointer_pos().or_else(|| ui.ctx().pointer_latest_pos())
                    {
                        let uv = self.ortho_2d.screen_to_world(rect, cur_pos);
                        let snap = if shift_held { 10.0 } else { 100.0 };
                        let raw_off = if self.ortho_2d.section_line_axis == Ortho2DViewMode::SectionY {
                            uv[0]
                        } else {
                            uv[1]
                        };
                        self.ortho_2d.section_cut_offset_mm = (raw_off / snap).round() * snap;
                        let lbl = if self.ortho_2d.section_line_axis == Ortho2DViewMode::SectionY {
                            "Y-Y"
                        } else {
                            "X-X"
                        };
                        self.status_message = Some(format!(
                            "Section {lbl} cut @ {:+.2} m (double-click handle to open)",
                            self.ortho_2d.section_cut_offset_mm * 0.001
                        ));
                    }
                } else {
                    let delta = response.drag_delta();
                    if self.ortho_2d.is_active() {
                        self.ortho_2d.pan_by_pixels(delta.x, delta.y);
                    } else if self.globe_mode {
                        self.orbit_globe_by_pixels(rect, delta, alt_held, dt);
                    } else {
                        self.world_map.pan_by_pixels(delta.x, delta.y);
                    }
                }
            } else if response.drag_stopped_by(egui::PointerButton::Primary)
                && self.ortho_2d.dragging_section_line
            {
                self.ortho_2d.dragging_section_line = false;
            } else if response.drag_stopped_by(egui::PointerButton::Primary)
                && self.section_box_active_face != SectionBoxFaceHandle::None
            {
                let face = self.section_box_active_face;
                let (lo, hi) = self.section_box.normalized_bounds();
                if let Some(ax) = face.axis_index() {
                    let val_m = if face.is_max() { hi[ax] } else { lo[ax] };
                    self.status_message = Some(format!(
                        "Section Box {} adjusted -> {:.2} m",
                        face.label(),
                        val_m
                    ));
                }
                self.section_box_active_face = SectionBoxFaceHandle::None;
                self.section_box_drag_start_screen = None;
            } else if response.drag_stopped_by(egui::PointerButton::Primary)
                && self.gizmo_active_axis != crate::views::webgpu_earth::GizmoAxis::None
            {
                let _ = self.commit_gizmo_drag_to_bim_commands(bim_project);
                self.gizmo_active_axis = crate::views::webgpu_earth::GizmoAxis::None;
                self.gizmo_drag_start_screen = None;
                self.gizmo_drag_delta_mm = [0.0; 3];
                self.gizmo_drag_angle_deg = 0.0;
            } else if response.drag_stopped_by(egui::PointerButton::Primary)
                && self.marquee_start_screen.is_some()
            {
                if let (Some(a), Some(b)) = (
                    self.marquee_start_screen.take(),
                    self.marquee_current_screen.take(),
                ) {
                    let sel_rect = Rect::from_two_pos(a, b);
                    if sel_rect.width() >= 6.0 && sel_rect.height() >= 6.0 {
                        let additive = shift_held && !self.box_select_mode;
                        let _ = self.select_bim_elements_in_screen_rect(
                            sel_rect,
                            rect,
                            bim_project,
                            additive,
                        );
                        self.spatial_pick_seq = self.spatial_pick_seq.wrapping_add(1);
                    }
                    self.box_select_mode = false;
                }
            } else if self.ortho_2d.mode == Ortho2DViewMode::FloorPlan
                && response.double_clicked_by(egui::PointerButton::Primary)
            {
                if let Some(pos) = response.interact_pointer_pos() {
                    if self
                        .hit_test_ortho_section_line(pos, rect, bim_project)
                        .is_some()
                    {
                        let target_mode =
                            if self.ortho_2d.section_line_axis == Ortho2DViewMode::SectionY {
                                Ortho2DViewMode::SectionY
                            } else {
                                Ortho2DViewMode::SectionX
                            };
                        self.set_ortho_2d_view(target_mode, bim_project);
                    }
                }
            } else if self.globe_mode
                && !self.parcel_pick_active
                && !self.measure_active
                && !self.measure_3d.active
                && response.double_clicked_by(egui::PointerButton::Primary)
            {
                if let Some(pos) = response.interact_pointer_pos() {
                    if self.pick_bim_element_at_screen(pos, rect, bim_project).is_none() {
                        let (lat, lon, _, hit) = self.screen_to_lat_lon_on_terrain(pos, rect);
                        if hit {
                            let dz = if shift_held { -1.8 } else { 1.8 };
                            let target_z = (self.world_map.zoom_level + dz).clamp(1.5, 19.0);
                            self.earth_world.start_fly_to(
                                &self.world_map,
                                lat,
                                lon,
                                target_z,
                                if shift_held { "Zoom Out" } else { "Zoom In" },
                            );
                        }
                    }
                }
            } else if response.clicked_by(egui::PointerButton::Primary) {
                if let Some(pos) = response.interact_pointer_pos() {
                    let bim_hit = if self.ortho_2d.is_active() {
                        let w2 = self.ortho_2d.screen_to_world(rect, pos);
                        let tol_mm = (8.0 / self.ortho_2d.px_per_mm.max(1e-4)).clamp(120.0, 900.0);
                        pick_bim_element_in_ortho_2d(
                            bim_project,
                            &self.ortho_2d,
                            w2,
                            tol_mm,
                            self.active_site_parcel.as_ref(),
                        )
                    } else {
                        self.pick_bim_element_at_screen(pos, rect, bim_project)
                    };
                    if let Some((kind, id)) = bim_hit {
                        if shift_held {
                            self.toggle_bim_selection((kind, id));
                        } else {
                            self.set_single_bim_selection(Some((kind, id)));
                        }
                        if self.force_diagram_mode.is_active() {
                            if let Some((_, t)) = self.pick_force_station_at_screen(pos, rect) {
                                self.force_station_ratio = t.clamp(0.0, 1.0);
                            }
                        }
                        self.last_picked_earth_lat_lon = None;
                        self.earth_osm_cache.clear_selection();
                        self.set_single_selection(None);
                        self.spatial_pick_seq = self.spatial_pick_seq.wrapping_add(1);
                    } else {
                        let w = to_world(pos);
                        let picked = self
                            .find_nearest_entity_idx(w, hit_radius_mm)
                            .and_then(|i| self.entities.get(i).map(|e| e.id));
                        self.set_single_selection(picked);
                        if !shift_held {
                            self.clear_bim_selection();
                        }
                        if picked.is_none() && !self.ortho_2d.is_active() {
                            if let Some(outcome) = self.pick_world_building_or_cluster_at_screen(pos, rect) {
                                self.earth_osm_cache.clear_selection();
                                match outcome {
                                    WorldPickOutcome::FlyToCluster { lat, lon, label } => {
                                        self.earth_world.start_fly_to(
                                            &self.world_map,
                                            lat,
                                            lon,
                                            13.5,
                                            &label,
                                        );
                                        self.last_picked_earth_lat_lon = Some((lat, lon));
                                    }
                                    WorldPickOutcome::HydrateBuilding(rel) => {
                                        self.clicked_world_building_rel_path = Some(rel);
                                        self.last_picked_earth_lat_lon = None;
                                    }
                                }
                            } else {
                                let (lat, lon, hit) = if self.globe_mode {
                                    let (la, lo, _, h) = self.screen_to_lat_lon_on_terrain(pos, rect);
                                    (la, lo, h)
                                } else {
                                    self.screen_to_lat_lon_with_hit(pos, rect)
                                };
                                if hit {
                                    if self.earth_osm_cache.enabled
                                        && self.world_map.zoom_level
                                            >= crate::core::gis::OSM_MIN_DISPLAY_ZOOM
                                    {
                                        if let Some(bldg) =
                                            self.earth_osm_cache.select_building_at_lat_lon(lat, lon)
                                        {
                                            self.last_picked_earth_lat_lon =
                                                Some(bldg.centroid_lat_lon);
                                            self.status_message = Some(format!(
                                                "Selected OSM: {} ({:.0} m², {}F · {:.1} m)",
                                                bldg.name,
                                                bldg.footprint_area_m2,
                                                bldg.levels,
                                                bldg.height_m
                                            ));
                                        } else {
                                            self.earth_osm_cache.clear_selection();
                                            self.last_picked_earth_lat_lon = Some((lat, lon));
                                        }
                                    } else {
                                        self.earth_osm_cache.clear_selection();
                                        self.last_picked_earth_lat_lon = Some((lat, lon));
                                    }
                                } else {
                                    self.earth_osm_cache.clear_selection();
                                    self.last_picked_earth_lat_lon = None;
                                }
                            }
                        } else {
                            self.earth_osm_cache.clear_selection();
                            self.last_picked_earth_lat_lon = None;
                        }
                        self.spatial_pick_seq = self.spatial_pick_seq.wrapping_add(1);
                    }
                }
            }
            return;
        }

        // Auto-anchor ground origin on first drawing stroke anywhere on Earth
        if self.active_tool != UniversalCanvasTool::Eraser
            && (response.drag_started_by(egui::PointerButton::Primary)
                || response.clicked_by(egui::PointerButton::Primary))
        {
            if let Some(pos) = response.interact_pointer_pos() {
                self.ensure_ground_origin_at_screen(pos, rect);
            }
        }

        self.handle_world_sketch_interaction(response, active_pillar, hit_radius_mm, &to_world);
    }

    /// Renders translucent Fluid BIM Stage 2 Ghost Preview, Smart Bulldoze safety badge, and
    /// compact 1-line Floating Cursor HUD Pill directly inside the unified viewport.
    pub fn render_fluid_authoring_overlay(
        &self,
        painter: &egui::Painter,
        rect: Rect,
        theme: &MacTheme,
        world_to_screen: &impl Fn([f64; 2]) -> Pos2,
    ) {
        if !self.fluid_authoring.active
            && !self.fluid_authoring.smart_bulldoze_active
            && self.fluid_authoring.info_view_mode == crate::core::FluidInfoViewMode::Off
            && !self.fluid_authoring.walkthrough.active
        {
            return;
        }
        let clip = painter.with_clip_rect(rect);

        // 0. Live Reactive Info Views (DCR / Load Path / Stability / SNI / Cost-Carbon / Clash)
        if self.fluid_authoring.info_view_mode != crate::core::FluidInfoViewMode::Off {
            if let Some(ref iv) = self.fluid_authoring.cached_info_view {
                for ms in &iv.member_scores {
                    let col = Color32::from_rgba_unmultiplied(ms.rgba[0], ms.rgba[1], ms.rgba[2], ms.rgba[3]);
                    if ms.element.kind == crate::core::BimElementKind::Column {
                        let pt = world_to_screen([ms.start.0, ms.start.1]);
                        if rect.expand(12.0).contains(pt) {
                            clip.circle_filled(pt, 5.5, col);
                            clip.circle_stroke(pt, 7.5, Stroke::new(1.2, Color32::WHITE.gamma_multiply(0.65)));
                        }
                    } else {
                        let a = world_to_screen([ms.start.0, ms.start.1]);
                        let b = world_to_screen([ms.end.0, ms.end.1]);
                        clip.line_segment([a, b], Stroke::new(4.0, col));
                    }
                }
                if !iv.summary_badge.is_empty() {
                    let pos = Pos2::new(rect.center().x, rect.bottom() - 28.0);
                    let w = (iv.summary_badge.len() as f32 * 6.5 + 24.0).min(rect.width() - 24.0);
                    let badge_rect = Rect::from_center_size(pos, Vec2::new(w, 24.0));
                    clip.rect_filled(badge_rect, 12.0, theme.bg_card.gamma_multiply(0.92));
                    clip.rect_stroke(badge_rect, 12.0, Stroke::new(1.2, theme.accent_orange), egui::StrokeKind::Inside);
                    clip.text(
                        badge_rect.center(),
                        Align2::CENTER_CENTER,
                        &iv.summary_badge,
                        egui::FontId::monospace(10.5),
                        theme.text_primary,
                    );
                }
            }
        }

        // 1. Translucent curved/straight Ghost Preview footprint & centerline
        if let Some(ref ghost) = self.fluid_authoring.ghost_preview {
            let rgba = ghost.tint.rgba();
            let stroke_col = Color32::from_rgba_unmultiplied(rgba[0], rgba[1], rgba[2], rgba[3]);
            let fill_col = Color32::from_rgba_unmultiplied(rgba[0], rgba[1], rgba[2], (rgba[3] / 4).max(28));
            if ghost.centerline_chords.len() >= 2 {
                let half_w = ghost.width_mm * 0.5;
                for w in ghost.centerline_chords.windows(2) {
                    let d = (w[1] - w[0]).unit();
                    if d.length() <= 1e-6 {
                        continue;
                    }
                    let n = d.perp() * half_w;
                    let quad = vec![
                        world_to_screen([w[0].0 - n.0, w[0].1 - n.1]),
                        world_to_screen([w[1].0 - n.0, w[1].1 - n.1]),
                        world_to_screen([w[1].0 + n.0, w[1].1 + n.1]),
                        world_to_screen([w[0].0 + n.0, w[0].1 + n.1]),
                    ];
                    clip.add(egui::Shape::convex_polygon(quad, fill_col, Stroke::NONE));
                }
            }
            if ghost.footprint_ring.len() >= 3 {
                let poly: Vec<Pos2> = ghost
                    .footprint_ring
                    .iter()
                    .map(|p| world_to_screen([p.0, p.1]))
                    .collect();
                clip.add(egui::Shape::closed_line(poly, Stroke::new(1.4, stroke_col)));
            }
            if ghost.centerline_chords.len() >= 2 {
                let cl: Vec<Pos2> = ghost
                    .centerline_chords
                    .iter()
                    .map(|p| world_to_screen([p.0, p.1]))
                    .collect();
                clip.add(egui::Shape::line(cl, Stroke::new(2.2, stroke_col)));
            }
        }

        // 2. Smart Bulldoze load-path dependency warning badge near top-center when hovering
        if let Some(ref warn) = self.fluid_authoring.bulldoze_preview {
            if let Some(ref msg) = warn.safety_warning {
                let pos = Pos2::new(rect.center().x, rect.top() + 56.0);
                let pill_rect = Rect::from_center_size(pos, Vec2::new((msg.len() as f32 * 6.8 + 24.0).min(rect.width() - 24.0), 26.0));
                clip.rect_filled(pill_rect, 13.0, Color32::from_rgba_unmultiplied(154, 52, 18, 225));
                clip.rect_stroke(pill_rect, 13.0, Stroke::new(1.2, Color32::from_rgb(251, 146, 60)), egui::StrokeKind::Inside);
                clip.text(
                    pill_rect.center(),
                    Align2::CENTER_CENTER,
                    msg,
                    egui::FontId::proportional(11.5),
                    Color32::WHITE,
                );
            }
        }

        // 3. Compact 1-line Floating Cursor HUD Pill (`L · θ · R · Z [SNAP]`) + numeric entry badge
        if let Some(ref pill) = self.fluid_authoring.cursor_pill {
            let line = pill.format_line();
            let cursor_pt = world_to_screen(self.cursor_world_mm);
            if rect.contains(cursor_pt) {
                let w = (line.len() as f32 * 6.6 + 20.0).min(rect.width() - 16.0);
                let anchor = Pos2::new(
                    (cursor_pt.x + 16.0).clamp(rect.left() + 8.0, rect.right() - w - 8.0),
                    (cursor_pt.y - 34.0).clamp(rect.top() + 8.0, rect.bottom() - 32.0),
                );
                let pill_rect = Rect::from_min_size(anchor, Vec2::new(w, 24.0));
                let rgba = pill.tint.rgba();
                let accent = Color32::from_rgba_unmultiplied(rgba[0], rgba[1], rgba[2], 235);
                clip.rect_filled(pill_rect, 12.0, theme.bg_card.gamma_multiply(0.92));
                clip.rect_stroke(pill_rect, 12.0, Stroke::new(1.2, accent), egui::StrokeKind::Inside);
                clip.text(
                    pill_rect.center(),
                    Align2::CENTER_CENTER,
                    line,
                    egui::FontId::monospace(11.0),
                    theme.text_primary,
                );
            }
        } else if let Some(hint) = self.fluid_authoring.numeric_input.format_hint() {
            let pos = Pos2::new(rect.center().x, rect.bottom() - 56.0);
            let w = (hint.len() as f32 * 7.2 + 24.0).min(rect.width() - 24.0);
            let pill_rect = Rect::from_center_size(pos, Vec2::new(w, 24.0));
            clip.rect_filled(pill_rect, 12.0, theme.bg_card.gamma_multiply(0.92));
            clip.rect_stroke(pill_rect, 12.0, Stroke::new(1.2, theme.accent_blue), egui::StrokeKind::Inside);
            clip.text(
                pill_rect.center(),
                Align2::CENTER_CENTER,
                hint,
                egui::FontId::monospace(11.0),
                theme.text_primary,
            );
        }

        // 4. Compact eye-level WASD Walkthrough telemetry chip when active
        if self.fluid_authoring.walkthrough.active {
            let wt = &self.fluid_authoring.walkthrough;
            let text = format!(
                "WALKTHROUGH (WASD) · Eye {:.2}m · Pos ({:.1}m, {:.1}m) · Yaw {:.0}°",
                wt.eye_height_mm * 1e-3,
                wt.eye_pos_mm[0] * 1e-3,
                wt.eye_pos_mm[1] * 1e-3,
                wt.yaw_deg,
            );
            let pos = Pos2::new(rect.center().x, rect.bottom() - 84.0);
            let w = (text.len() as f32 * 6.5 + 24.0).min(rect.width() - 24.0);
            let badge_rect = Rect::from_center_size(pos, Vec2::new(w, 24.0));
            clip.rect_filled(badge_rect, 12.0, theme.bg_card.gamma_multiply(0.92));
            clip.rect_stroke(badge_rect, 12.0, Stroke::new(1.2, theme.accent_green), egui::StrokeKind::Inside);
            clip.text(
                badge_rect.center(),
                Align2::CENTER_CENTER,
                text,
                egui::FontId::monospace(10.5),
                theme.text_primary,
            );
        }
    }

    /// Handles pointer interaction for the canvas-native top-right 3D Engineering ViewCube &
    /// `3D`/`2D` tilt pill. Returns `(pointer_in_nav_hud, viewcube_hovered, tilt_hovered)` with
    /// zero detached `egui::Area`.
    pub(super) fn interact_earth_nav_hud(&mut self, ui: &Ui, rect: Rect) -> (bool, bool, bool) {
        if !self.globe_mode || rect.width() < 280.0 || rect.height() < 220.0 {
            self.viewcube_hovered_target = None;
            return (false, false, false);
        }
        let (cube_rect, home_rect, tilt_rect) = earth_viewcube_rects(rect);
        let full_rect = cube_rect.union(home_rect);
        let cube_resp = ui.interact(
            full_rect,
            egui::Id::new("eg_earth_nav_viewcube"),
            egui::Sense::click_and_drag(),
        );
        let heading = self.earth_world.camera.heading_deg;
        let tilt = self.earth_world.camera.tilt_deg;
        let hover_pos = ui.ctx().pointer_latest_pos();
        self.viewcube_hovered_target =
            hover_pos.and_then(|p| hit_test_viewcube(p, cube_rect, home_rect, heading, tilt));

        if cube_resp.dragged() {
            let d = cube_resp.drag_delta();
            self.earth_world.camera.cancel_smooth_orientation();
            self.earth_world.camera.heading_deg = (heading + d.x * 0.60).rem_euclid(360.0);
            self.earth_world.camera.tilt_deg = (tilt - d.y * 0.45).clamp(0.0, 65.0);
        } else if cube_resp.clicked() {
            let click_pos = cube_resp.interact_pointer_pos().or(hover_pos);
            let target = click_pos
                .and_then(|p| hit_test_viewcube(p, cube_rect, home_rect, heading, tilt))
                .unwrap_or(ViewCubeHitTarget::CardinalNorth);
            if target == ViewCubeHitTarget::CardinalNorth {
                self.earth_world.camera.reset_north_smooth();
            } else {
                let (h_opt, t_opt) = target.target_orientation();
                self.earth_world.camera.set_orientation_smooth(h_opt, t_opt);
            }
            self.status_message = Some(target.status_label().to_string());
        }

        let tilt_resp = ui.interact(
            tilt_rect,
            egui::Id::new("eg_earth_nav_tilt_pill"),
            egui::Sense::click(),
        );
        if tilt_resp.clicked() {
            self.earth_world.camera.toggle_nadir_tilt_smooth();
            self.status_message = Some(if self.earth_world.camera.tilt_deg > 8.0 {
                "Top-down 2D nadir view".to_string()
            } else {
                "3D oblique Earth view".to_string()
            });
        }

        let cube_hov = cube_resp.hovered() || hover_pos.is_some_and(|p| full_rect.contains(p));
        let tilt_hov = tilt_resp.hovered() || hover_pos.is_some_and(|p| tilt_rect.contains(p));
        let pointer_in = cube_hov || tilt_hov || cube_resp.dragged();
        (pointer_in, cube_hov, tilt_hov)
    }

    /// Paints the canvas-native top-left Metric Scale Bar (+ Eye Altitude) and top-right
    /// interactive 3D Engineering ViewCube + `3D`/`2D` tilt pill directly onto the viewport painter.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn paint_earth_nav_hud(
        &self,
        painter: &egui::Painter,
        rect: Rect,
        theme: &MacTheme,
        xform: &GlobeScreenTransform,
        freeze_pill_rect: Rect,
        viewcube_hovered: bool,
        tilt_hovered: bool,
    ) {
        if !self.globe_mode || rect.width() < 280.0 || rect.height() < 220.0 {
            return;
        }
        let clip = painter.with_clip_rect(rect);
        let (cube_rect, home_rect, tilt_rect) = earth_viewcube_rects(rect);

        // 1. Top-Left Metric Scale Bar + Eye Altitude capsule
        let scale_x = if freeze_pill_rect.width() > 0.0 {
            freeze_pill_rect.right() + 10.0
        } else {
            rect.left() + 14.0
        };
        let scale_y = rect.top() + 14.0;
        let max_bar_px = if rect.width() < 460.0 { 72.0 } else { 116.0 };
        let (_, bar_px, scale_lbl) =
            crate::core::gis::nice_metric_scale_bar(xform.meters_per_pixel_at_center(), max_bar_px);
        let eye_m = xform.camera_eye_altitude_m();
        let eye_lbl = if eye_m >= 1000.0 {
            format!("Eye {:.1} km", eye_m / 1000.0)
        } else {
            format!("Eye {:.0} m", eye_m)
        };
        let show_eye = rect.width() >= 360.0;
        let text_w = (scale_lbl.len() as f32 * 5.8)
            + if show_eye {
                12.0 + eye_lbl.len() as f32 * 5.6
            } else {
                0.0
            };
        let right_reserve = cube_rect.width() + 28.0;
        let cap_w =
            (bar_px.max(text_w) + 18.0).min((rect.right() - scale_x - right_reserve).max(60.0));
        if cap_w >= 58.0 {
            let cap_rect = Rect::from_min_size(Pos2::new(scale_x, scale_y), Vec2::new(cap_w, 28.0));
            clip.rect_filled(
                cap_rect,
                CornerRadius::same(7),
                theme.bg_card.gamma_multiply(0.84),
            );
            clip.rect_stroke(
                cap_rect,
                CornerRadius::same(7),
                Stroke::new(1.0, theme.border_subtle.gamma_multiply(0.85)),
                egui::StrokeKind::Inside,
            );
            let line_x0 = cap_rect.left() + 9.0;
            let line_x1 = (line_x0 + bar_px).min(cap_rect.right() - 9.0);
            let line_y = cap_rect.bottom() - 7.0;
            let bar_col = theme.text_primary.gamma_multiply(0.92);
            clip.line_segment([Pos2::new(line_x0, line_y), Pos2::new(line_x1, line_y)], Stroke::new(1.6, bar_col));
            clip.line_segment([Pos2::new(line_x0, line_y - 3.5), Pos2::new(line_x0, line_y + 0.5)], Stroke::new(1.6, bar_col));
            clip.line_segment([Pos2::new(line_x1, line_y - 3.5), Pos2::new(line_x1, line_y + 0.5)], Stroke::new(1.6, bar_col));

            clip.text(
                Pos2::new(cap_rect.left() + 9.0, cap_rect.top() + 8.5),
                Align2::LEFT_CENTER,
                scale_lbl,
                egui::FontId::monospace(9.2),
                theme.text_primary,
            );
            if show_eye {
                clip.text(
                    Pos2::new(cap_rect.right() - 9.0, cap_rect.top() + 8.5),
                    Align2::RIGHT_CENTER,
                    eye_lbl,
                    egui::FontId::monospace(8.8),
                    theme.text_muted,
                );
            }
        }

        // 2. Top-Right Interactive 3D Engineering ViewCube
        let c_center = cube_rect.center();
        let disc_r = cube_rect.width() * 0.47;
        let cube_r = cube_rect.width() * 0.24;
        let heading = self.earth_world.camera.heading_deg;
        let tilt = self.earth_world.camera.tilt_deg;
        let hov = self.viewcube_hovered_target;

        // Frosted orbital base disc & cardinal ring
        clip.circle_filled(
            c_center,
            disc_r,
            if viewcube_hovered {
                theme.bg_card.gamma_multiply(0.90)
            } else {
                theme.bg_card.gamma_multiply(0.72)
            },
        );
        clip.circle_stroke(
            c_center,
            disc_r,
            Stroke::new(
                if viewcube_hovered { 1.3 } else { 0.9 },
                if viewcube_hovered {
                    theme.accent_blue.gamma_multiply(0.75)
                } else {
                    theme.border_subtle.gamma_multiply(0.8)
                },
            ),
        );
        let ring_r = cube_rect.width() * 0.43;
        clip.circle_stroke(
            c_center,
            ring_r - 2.0,
            Stroke::new(0.7, theme.border_subtle.gamma_multiply(0.42)),
        );

        // Orbiting Cardinal Badges (`N`, `E`, `S`, `W`)
        for (target, lbl, cp) in viewcube_cardinals(c_center, ring_r, heading) {
            let is_n = target == ViewCubeHitTarget::CardinalNorth;
            let is_hov = hov == Some(target);
            let badge_r = if is_n { 6.6 } else { 5.4 };
            let bg = if is_hov {
                theme.accent_blue
            } else if is_n {
                theme.accent_red
            } else {
                theme.bg_card.gamma_multiply(0.92)
            };
            let fg = if is_n || is_hov {
                Color32::WHITE
            } else {
                theme.text_secondary
            };
            clip.circle_filled(cp, badge_r, bg);
            clip.circle_stroke(
                cp,
                badge_r,
                Stroke::new(0.8, if is_n { theme.accent_red } else { theme.border_subtle }),
            );
            clip.text(
                cp,
                Align2::CENTER_CENTER,
                lbl,
                egui::FontId::monospace(if is_n { 7.6 } else { 6.6 }),
                fg,
            );
        }

        // Subtle soft drop shadow below the 3D cube
        clip.circle_filled(
            c_center + Vec2::new(0.0, cube_r * 0.55),
            cube_r * 0.85,
            Color32::from_rgba_unmultiplied(0, 0, 0, if theme.is_dark() { 64 } else { 28 }),
        );

        // Perspective depth-sorted 3D ViewCube faces
        let is_dark = theme.is_dark();
        for f in project_viewcube_faces(c_center, cube_r, heading, tilt) {
            let face_hov = hov == Some(ViewCubeHitTarget::Face(f.face));
            let base_l = if is_dark {
                (38.0 + f.shade_01 * 56.0) as u8
            } else {
                (206.0 + f.shade_01 * 42.0) as u8
            };
            let fill = if face_hov {
                theme.accent_blue.gamma_multiply(0.82)
            } else if f.face == ViewCubeFace::Top {
                if is_dark {
                    Color32::from_rgba_unmultiplied(base_l + 10, base_l + 18, base_l + 30, 238)
                } else {
                    Color32::from_rgba_unmultiplied(245, 248, 252, 242)
                }
            } else if is_dark {
                Color32::from_rgba_unmultiplied(base_l, base_l + 6, base_l + 16, 232)
            } else {
                Color32::from_rgba_unmultiplied(base_l - 8, base_l - 4, base_l + 4, 236)
            };
            let border = if face_hov {
                Color32::WHITE
            } else if is_dark {
                Color32::from_rgba_unmultiplied(148, 163, 184, 200)
            } else {
                Color32::from_rgba_unmultiplied(71, 85, 105, 195)
            };
            clip.add(egui::Shape::convex_polygon(
                f.corners.to_vec(),
                fill,
                Stroke::new(if face_hov { 1.5 } else { 1.05 }, border),
            ));
            let fg = if face_hov {
                Color32::WHITE
            } else if f.face == ViewCubeFace::Top {
                theme.accent_blue
            } else {
                theme.text_primary
            };
            clip.text(
                f.center,
                Align2::CENTER_CENTER,
                f.label,
                egui::FontId::monospace(if f.label.len() >= 3 { 7.6 } else { 8.6 }),
                fg,
            );
        }

        // Interactive upper isometric corner dots (`SW`, `SE`, `NE`, `NW`)
        if tilt > 5.0 {
            for (target, sp, depth) in viewcube_upper_corners(c_center, cube_r, heading, tilt) {
                if depth <= -0.25 {
                    continue;
                }
                let is_hov = hov == Some(target);
                clip.circle_filled(
                    sp,
                    if is_hov { 4.2 } else { 2.0 },
                    if is_hov {
                        theme.accent_blue
                    } else {
                        theme.text_muted.gamma_multiply(0.45)
                    },
                );
                if is_hov {
                    clip.circle_stroke(sp, 5.2, Stroke::new(1.0, Color32::WHITE));
                }
            }
        }

        // Compact `Home` reset icon pill (top-left corner of ViewCube frame)
        let home_hov = hov == Some(ViewCubeHitTarget::Home);
        clip.rect_filled(
            home_rect,
            CornerRadius::same(5),
            if home_hov {
                theme.accent_blue.gamma_multiply(0.88)
            } else {
                theme.bg_card.gamma_multiply(0.86)
            },
        );
        clip.rect_stroke(
            home_rect,
            CornerRadius::same(5),
            Stroke::new(
                1.0,
                if home_hov {
                    Color32::WHITE
                } else {
                    theme.border_subtle.gamma_multiply(0.9)
                },
            ),
            egui::StrokeKind::Inside,
        );
        let hc = home_rect.center();
        let hf = if home_hov {
            Color32::WHITE
        } else {
            theme.text_primary
        };
        let roof = vec![
            Pos2::new(hc.x, hc.y - 4.8),
            Pos2::new(hc.x - 4.8, hc.y - 0.3),
            Pos2::new(hc.x + 4.8, hc.y - 0.3),
        ];
        clip.add(egui::Shape::convex_polygon(roof, hf, Stroke::NONE));
        clip.rect_filled(
            Rect::from_center_size(Pos2::new(hc.x, hc.y + 2.3), Vec2::new(6.8, 5.2)),
            CornerRadius::ZERO,
            hf,
        );

        // 3. Compact `3D` / `2D` Tilt Pill right below ViewCube
        let is_3d = tilt > 8.0;
        let pill_border = if tilt_hovered {
            theme.accent_blue
        } else if is_3d {
            theme.accent_blue.gamma_multiply(0.75)
        } else {
            theme.border_subtle.gamma_multiply(0.9)
        };
        clip.rect_filled(
            tilt_rect,
            CornerRadius::same(5),
            if tilt_hovered {
                theme.bg_card.gamma_multiply(0.96)
            } else {
                theme.bg_card.gamma_multiply(0.84)
            },
        );
        clip.rect_stroke(
            tilt_rect,
            CornerRadius::same(5),
            Stroke::new(1.0, pill_border),
            egui::StrokeKind::Inside,
        );
        clip.text(
            tilt_rect.center(),
            Align2::CENTER_CENTER,
            if is_3d { "3D" } else { "2D" },
            egui::FontId::monospace(9.0),
            if is_3d {
                theme.accent_blue
            } else {
                theme.text_primary
            },
        );
    }

    /// Renders Real Earth `D8` drainage runoff streamlines, ponding sink rings, and placed
    /// geotechnical borehole (`BH-1..BH-n`) markers directly on the viewport painter.
    pub fn render_drainage_and_borehole_overlay(
        &self,
        painter: &egui::Painter,
        rect: Rect,
        theme: &MacTheme,
        lat_lon_to_screen: &impl Fn(f64, f64) -> Pos2,
    ) {
        let show_drain = self.show_drainage_overlay && self.cached_drainage_report.is_some();
        let show_bh = self.show_borehole_markers && !self.subsurface_ssi.site_boreholes.is_empty();
        if !show_drain && !show_bh {
            return;
        }
        let clip = painter.with_clip_rect(rect);
        let origin = if self.ground_origin_anchored {
            self.ground_origin_lat_lon
        } else {
            self.world_map.center_lat_lon
        };

        if show_drain {
            if let Some(ref dr) = self.cached_drainage_report {
                let flow_col = Color32::from_rgb(14, 165, 233);
                for fp in &dr.flow_paths {
                    let w = (1.5 + (fp.peak_accumulation_cells as f32 / 14.0).min(1.8)).clamp(1.5, 3.3);
                    let pts: Vec<Pos2> = fp
                        .points_enu_m
                        .iter()
                        .map(|p| {
                            let (la, lo) = SlippyMapState::world_mm_to_lat_lon(
                                origin,
                                [p[0] as f64 * 1000.0, p[1] as f64 * 1000.0],
                            );
                            lat_lon_to_screen(la, lo)
                        })
                        .collect();
                    for seg in pts.windows(2) {
                        if seg[0].x < -1e5 || seg[1].x < -1e5 {
                            continue;
                        }
                        if !rect.expand(18.0).contains(seg[0]) && !rect.expand(18.0).contains(seg[1]) {
                            continue;
                        }
                        clip.line_segment(
                            [seg[0], seg[1]],
                            Stroke::new(w, flow_col.gamma_multiply(0.86)),
                        );
                    }
                    if pts.len() >= 2 {
                        let p_end = pts[pts.len() - 1];
                        let p_prev = pts[pts.len() - 2];
                        let dv = p_end - p_prev;
                        if p_end.x > -1e5 && dv.length() >= 4.0 && rect.expand(12.0).contains(p_end) {
                            let dir = dv.normalized();
                            let n = Vec2::new(-dir.y, dir.x);
                            let tri = vec![
                                p_end,
                                p_end - dir * 7.5 + n * 3.8,
                                p_end - dir * 7.5 - n * 3.8,
                            ];
                            clip.add(egui::Shape::convex_polygon(tri, flow_col, Stroke::NONE));
                        }
                    }
                }
                for sink in &dr.ponding_sinks {
                    let (la, lo) = SlippyMapState::world_mm_to_lat_lon(
                        origin,
                        [
                            sink.pos_enu_m[0] as f64 * 1000.0,
                            sink.pos_enu_m[1] as f64 * 1000.0,
                        ],
                    );
                    let sp = lat_lon_to_screen(la, lo);
                    if sp.x < -1e5 || !rect.expand(16.0).contains(sp) {
                        continue;
                    }
                    let scol = if sink.severity == "HIGH" {
                        theme.accent_red
                    } else {
                        theme.accent_orange
                    };
                    clip.circle_filled(sp, 7.0, scol.gamma_multiply(0.28));
                    clip.circle_stroke(sp, 7.0, Stroke::new(1.4, scol));
                    clip.circle_stroke(sp, 12.0, Stroke::new(0.9, scol.gamma_multiply(0.65)));
                    clip.text(
                        sp + Vec2::new(0.0, -14.0),
                        Align2::CENTER_BOTTOM,
                        format!("POND {:.0}m²", sink.contributing_area_m2),
                        egui::FontId::monospace(8.2),
                        scol,
                    );
                }
            }
        }

        if show_bh {
            for bh in &self.subsurface_ssi.site_boreholes {
                let (la, lo) = SlippyMapState::world_mm_to_lat_lon(
                    origin,
                    [bh.pos_enu_m[0] * 1000.0, bh.pos_enu_m[1] * 1000.0],
                );
                let bp = lat_lon_to_screen(la, lo);
                if bp.x < -1e5 || !rect.expand(20.0).contains(bp) {
                    continue;
                }
                let col = if bh.allowable_bearing_kpa < 120.0 {
                    theme.accent_red
                } else if bh.allowable_bearing_kpa < 220.0 {
                    theme.accent_orange
                } else {
                    theme.accent_green
                };
                clip.line_segment(
                    [bp, bp + Vec2::new(0.0, -18.0)],
                    Stroke::new(1.8, col),
                );
                clip.circle_filled(bp, 4.2, col);
                clip.circle_stroke(bp, 4.2, Stroke::new(1.1, Color32::WHITE));
                clip.text(
                    bp + Vec2::new(0.0, -21.0),
                    Align2::CENTER_BOTTOM,
                    format!("{} · {:.0} kPa", bh.label, bh.allowable_bearing_kpa),
                    egui::FontId::monospace(8.2),
                    theme.text_primary,
                );
            }
        }
    }

    /// Renders live DEM topographic contours, SNI 8460 slope hazard cells, and cut/fill terrain
    /// elevation section profile directly onto the viewport painter (zero detached pop-ups).
    pub fn render_live_terrain_analysis_overlay(
        &self,
        painter: &egui::Painter,
        rect: Rect,
        theme: &MacTheme,
        lat_lon_to_screen: &impl Fn(f64, f64) -> Pos2,
    ) {
        if !self.live_slope_hazard_enabled
            && !self.live_dem_contours_enabled
            && !self.terrain_profile_enabled
        {
            return;
        }
        let clip = painter.with_clip_rect(rect);

        // 1. SNI 8460 Slope-Steepness Hazard Quads
        if self.live_slope_hazard_enabled {
            if let Some(ref grid) = self.cached_slope_hazard {
                for cell in &grid.cells {
                    let pts: Vec<Pos2> = cell
                        .corners_lat_lon
                        .iter()
                        .map(|&(la, lo)| lat_lon_to_screen(la, lo))
                        .collect();
                    if pts.iter().any(|p| p.x < -1e5) {
                        continue;
                    }
                    if !pts.iter().any(|p| rect.expand(24.0).contains(*p)) {
                        continue;
                    }
                    let (fill_col, stroke_opt) = match cell.class {
                        crate::core::gis::SlopeHazardClass::FlatSafe => {
                            (theme.accent_green.gamma_multiply(0.14), None)
                        }
                        crate::core::gis::SlopeHazardClass::ModerateCaution => {
                            (theme.accent_orange.gamma_multiply(0.28), None)
                        }
                        crate::core::gis::SlopeHazardClass::SteepHazard => (
                            theme.accent_red.gamma_multiply(0.42),
                            Some(Stroke::new(1.0, theme.accent_red.gamma_multiply(0.75))),
                        ),
                    };
                    if let Some(mesh) = crate::core::gis::map_widget::ear_clip_polygon(&pts, fill_col) {
                        clip.add(egui::Shape::mesh(mesh));
                    }
                    if let Some(st) = stroke_opt {
                        for i in 0..pts.len() {
                            clip.line_segment([pts[i], pts[(i + 1) % pts.len()]], st);
                        }
                    }
                }
            }
        }

        // 2. Live Iso-Elevation Contours (Marching Squares)
        if self.live_dem_contours_enabled {
            if let Some(ref cset) = self.cached_live_contours {
                let minor_stroke = Stroke::new(1.0, theme.accent_green.gamma_multiply(0.50));
                let major_stroke = Stroke::new(1.8, theme.accent_orange.gamma_multiply(0.88));
                let inner_rect = rect.shrink(32.0);
                let mut major_seen = 0usize;
                for seg in &cset.segments {
                    let pa = lat_lon_to_screen(seg.a_lat_lon.0, seg.a_lat_lon.1);
                    let pb = lat_lon_to_screen(seg.b_lat_lon.0, seg.b_lat_lon.1);
                    if pa.x < -1e5 || pb.x < -1e5 {
                        continue;
                    }
                    if !rect.expand(12.0).contains(pa) && !rect.expand(12.0).contains(pb) {
                        continue;
                    }
                    clip.line_segment(
                        [pa, pb],
                        if seg.is_major { major_stroke } else { minor_stroke },
                    );
                    if seg.is_major {
                        major_seen += 1;
                        if major_seen % 18 == 1 {
                            let mid = Pos2::new(0.5 * (pa.x + pb.x), 0.5 * (pa.y + pb.y));
                            if inner_rect.contains(mid) {
                                clip.text(
                                    mid + Vec2::new(0.0, -3.0),
                                    Align2::CENTER_BOTTOM,
                                    format!("{:+.0}m", seg.elev_m),
                                    egui::FontId::monospace(8.5),
                                    theme.accent_orange,
                                );
                            }
                        }
                    }
                }
            }
        }

        // Top-left compact legends (below metric scale bar at y ~ 50)
        let mut cursor_y = rect.top() + 50.0;
        if self.live_slope_hazard_enabled {
            if let Some(ref grid) = self.cached_slope_hazard {
                let txt = format!(
                    "SNI 8460 Slope · <15° {:.0}% · 15-30° {:.0}% · >30° {:.0}% (Max {:.1}°)",
                    grid.pct_flat, grid.pct_moderate, grid.pct_steep, grid.max_slope_deg
                );
                let pill_w = (txt.len() as f32 * 5.2 + 16.0).min((rect.width() - 28.0).max(160.0));
                let pill_r = Rect::from_min_size(
                    Pos2::new(rect.left() + 14.0, cursor_y),
                    Vec2::new(pill_w, 20.0),
                );
                clip.rect_filled(pill_r, CornerRadius::same(5), theme.bg_card.gamma_multiply(0.90));
                clip.rect_stroke(
                    pill_r,
                    CornerRadius::same(5),
                    Stroke::new(1.0, theme.accent_orange.gamma_multiply(0.70)),
                    egui::StrokeKind::Inside,
                );
                clip.text(
                    pill_r.center(),
                    Align2::CENTER_CENTER,
                    txt,
                    egui::FontId::monospace(8.8),
                    theme.text_primary,
                );
                cursor_y += 26.0;
            }
        }

        // 3. Cut/Fill Terrain Section Profile Transect & Pure-Vector Plot
        if self.terrain_profile_enabled {
            if let Some(ref prof) = self.active_terrain_profile {
                let pa = lat_lon_to_screen(prof.start_lat_lon.0, prof.start_lat_lon.1);
                let pb = lat_lon_to_screen(prof.end_lat_lon.0, prof.end_lat_lon.1);
                if pa.x > -1e5 && pb.x > -1e5 {
                    clip.line_segment([pa, pb], Stroke::new(2.2, theme.accent_blue));
                    for (p, lbl) in [(pa, "A"), (pb, "B")] {
                        if rect.expand(16.0).contains(p) {
                            clip.circle_filled(p, 7.0, theme.accent_blue);
                            clip.circle_stroke(p, 7.0, Stroke::new(1.4, Color32::WHITE));
                            clip.text(
                                p,
                                Align2::CENTER_CENTER,
                                lbl,
                                egui::FontId::monospace(8.8),
                                Color32::WHITE,
                            );
                        }
                    }
                }

                let card_w = (rect.width() - 28.0).clamp(180.0, 290.0);
                let card_h = 94.0;
                if rect.height() > cursor_y - rect.top() + card_h + 120.0 {
                    let card_r = Rect::from_min_size(
                        Pos2::new(rect.left() + 14.0, cursor_y),
                        Vec2::new(card_w, card_h),
                    );
                    clip.rect_filled(card_r, CornerRadius::same(7), theme.bg_card.gamma_multiply(0.92));
                    clip.rect_stroke(
                        card_r,
                        CornerRadius::same(7),
                        Stroke::new(1.0, theme.accent_blue.gamma_multiply(0.70)),
                        egui::StrokeKind::Inside,
                    );
                    let hdr = format!(
                        "{} ({:.0}m) · {:.0}..{:.0}m · Max {:.1}°",
                        prof.label, prof.total_length_m, prof.min_elev_m, prof.max_elev_m, prof.max_slope_deg
                    );
                    clip.text(
                        Pos2::new(card_r.left() + 8.0, card_r.top() + 10.0),
                        Align2::LEFT_CENTER,
                        hdr,
                        egui::FontId::monospace(8.3),
                        theme.text_primary,
                    );

                    let plot_r = Rect::from_min_max(
                        Pos2::new(card_r.left() + 8.0, card_r.top() + 22.0),
                        Pos2::new(card_r.right() - 8.0, card_r.bottom() - 20.0),
                    );
                    clip.rect_filled(plot_r, CornerRadius::same(4), theme.bg_sidebar.gamma_multiply(0.65));

                    let e_span = (prof.max_elev_m - prof.min_elev_m).max(2.0);
                    let to_plot = |d_m: f64, e_m: f32| -> Pos2 {
                        let tx = (d_m / prof.total_length_m.max(1.0)).clamp(0.0, 1.0) as f32;
                        let ty = ((e_m - prof.min_elev_m) / e_span).clamp(0.0, 1.0);
                        Pos2::new(
                            plot_r.left() + 4.0 + tx * (plot_r.width() - 8.0),
                            plot_r.bottom() - 4.0 - ty * (plot_r.height() - 8.0),
                        )
                    };

                    if prof.samples.len() >= 2 {
                        // Subtle cut/fill vertical bars
                        for s in &prof.samples {
                            if s.cut_fill_delta_m.abs() > 0.05 {
                                let pn = to_plot(s.distance_m, s.natural_elev_m);
                                let pg = to_plot(s.distance_m, s.graded_elev_m);
                                let col = if s.cut_fill_delta_m < 0.0 {
                                    theme.accent_red.gamma_multiply(0.45)
                                } else {
                                    theme.accent_blue.gamma_multiply(0.45)
                                };
                                clip.line_segment([pn, pg], Stroke::new(2.0, col));
                            }
                        }

                        // Natural DEM line
                        let nat_pts: Vec<Pos2> = prof
                            .samples
                            .iter()
                            .map(|s| to_plot(s.distance_m, s.natural_elev_m))
                            .collect();
                        for w in nat_pts.windows(2) {
                            clip.line_segment(
                                [w[0], w[1]],
                                Stroke::new(1.3, theme.accent_orange.gamma_multiply(0.85)),
                            );
                        }

                        // Graded line
                        let grd_pts: Vec<Pos2> = prof
                            .samples
                            .iter()
                            .map(|s| to_plot(s.distance_m, s.graded_elev_m))
                            .collect();
                        for w in grd_pts.windows(2) {
                            clip.line_segment([w[0], w[1]], Stroke::new(1.9, theme.accent_green));
                        }
                    }

                    let footer = if prof.cut_area_m2 + prof.fill_area_m2 > 0.1 {
                        format!(
                            "Cut {:.1} m² · Fill {:.1} m² (Green=Graded, Orange=DEM)",
                            prof.cut_area_m2, prof.fill_area_m2
                        )
                    } else {
                        format!(
                            "Natural relief {:.1} m · A -> B",
                            (prof.max_elev_m - prof.min_elev_m).max(0.0)
                        )
                    };
                    clip.text(
                        Pos2::new(card_r.left() + 8.0, card_r.bottom() - 10.0),
                        Align2::LEFT_CENTER,
                        footer,
                        egui::FontId::monospace(8.0),
                        theme.text_secondary,
                    );
                }
            }
        }
    }

    /// Renders active committed `SiteParcelBoundary` and live click-to-trace draft polygon on Earth.
    pub fn render_site_parcel_overlay(
        &self,
        painter: &egui::Painter,
        rect: Rect,
        theme: &MacTheme,
        lat_lon_to_screen: &impl Fn(f64, f64) -> Pos2,
    ) {
        if !self.parcel_pick_active
            && self.active_site_parcel.is_none()
            && self.earth_osm_cache.selected_way_id.is_none()
        {
            return;
        }
        let clip = painter.with_clip_rect(rect);

        // Highlight directly clicked 3D OSM building footprint with glowing cyan outline + compact pill
        if let Some(bldg) = self
            .earth_osm_cache
            .selected_way_id
            .and_then(|id| self.earth_osm_cache.building_by_way_id(id))
        {
            let bldg_pts: Vec<Pos2> = bldg
                .footprint_lat_lon
                .iter()
                .map(|&(lat, lon)| lat_lon_to_screen(lat, lon))
                .filter(|p| p.x > -1e5)
                .collect();
            if bldg_pts.len() >= 3 {
                if let Some(mesh) = crate::core::gis::map_widget::ear_clip_polygon(
                    &bldg_pts,
                    theme.accent_blue.gamma_multiply(0.16),
                ) {
                    clip.add(egui::Shape::mesh(mesh));
                }
                for i in 0..bldg_pts.len() {
                    let a = bldg_pts[i];
                    let b = bldg_pts[(i + 1) % bldg_pts.len()];
                    clip.line_segment([a, b], Stroke::new(2.4, theme.accent_blue));
                }
                let center = lat_lon_to_screen(bldg.centroid_lat_lon.0, bldg.centroid_lat_lon.1);
                if rect.expand(24.0).contains(center) {
                    let label = format!(
                        "{} • {:.0} m² • {}F ({:.0}m)",
                        bldg.name, bldg.footprint_area_m2, bldg.levels, bldg.height_m
                    );
                    let lw = (label.len() as f32 * 5.6 + 14.0).min(rect.width() - 28.0);
                    let lr = Rect::from_center_size(center, Vec2::new(lw, 20.0));
                    clip.rect_filled(lr, CornerRadius::same(5), theme.bg_card.gamma_multiply(0.92));
                    clip.rect_stroke(
                        lr,
                        CornerRadius::same(5),
                        Stroke::new(1.1, theme.accent_blue.gamma_multiply(0.85)),
                        egui::StrokeKind::Inside,
                    );
                    clip.text(
                        lr.center(),
                        Align2::CENTER_CENTER,
                        label,
                        egui::FontId::monospace(9.2),
                        theme.accent_blue,
                    );
                }
            }
        }

        if let Some(ref parcel) = self.active_site_parcel {
            let pts: Vec<Pos2> = parcel
                .polygon_lat_lon
                .iter()
                .map(|&(lat, lon)| lat_lon_to_screen(lat, lon))
                .collect();
            let visible_pts: Vec<Pos2> = pts.iter().copied().filter(|p| p.x > -1e5).collect();
            if visible_pts.len() >= 3 {
                if let Some(mesh) = crate::core::gis::map_widget::ear_clip_polygon(
                    &visible_pts,
                    theme.accent_green.gamma_multiply(0.14),
                ) {
                    clip.add(egui::Shape::mesh(mesh));
                }
                for i in 0..visible_pts.len() {
                    let a = visible_pts[i];
                    let b = visible_pts[(i + 1) % visible_pts.len()];
                    clip.line_segment([a, b], Stroke::new(2.2, theme.accent_green));
                }

                // Setback / buildable envelope ring in amber
                if parcel.buildable_polygon_lat_lon.len() >= 3 {
                    let sb_pts: Vec<Pos2> = parcel
                        .buildable_polygon_lat_lon
                        .iter()
                        .map(|&(lat, lon)| lat_lon_to_screen(lat, lon))
                        .filter(|p| p.x > -1e5)
                        .collect();
                    if sb_pts.len() >= 3 {
                        for i in 0..sb_pts.len() {
                            let a = sb_pts[i];
                            let b = sb_pts[(i + 1) % sb_pts.len()];
                            clip.line_segment(
                                [a, b],
                                Stroke::new(1.3, theme.accent_orange.gamma_multiply(0.88)),
                            );
                        }
                    }
                }

                let show_edge_dims = self.world_map.zoom_level >= 15.5;
                for (i, &p) in visible_pts.iter().enumerate() {
                    clip.circle_filled(p, 4.0, theme.accent_green);
                    clip.circle_stroke(p, 4.0, Stroke::new(1.3, Color32::WHITE));
                    if show_edge_dims {
                        clip.text(
                            p + Vec2::new(6.0, -6.0),
                            Align2::LEFT_BOTTOM,
                            format!("P{}", i + 1),
                            egui::FontId::monospace(9.0),
                            Color32::WHITE,
                        );
                        let j = (i + 1) % parcel.polygon_lat_lon.len();
                        if j < visible_pts.len() {
                            let len_m = crate::core::gis::SlippyMapState::geodetic_distance_m(
                                parcel.polygon_lat_lon[i],
                                parcel.polygon_lat_lon[j],
                            );
                            let mid = Pos2::new(
                                0.5 * (p.x + visible_pts[j].x),
                                0.5 * (p.y + visible_pts[j].y),
                            );
                            clip.text(
                                mid + Vec2::new(0.0, -4.0),
                                Align2::CENTER_BOTTOM,
                                format!("{len_m:.1} m"),
                                egui::FontId::monospace(9.0),
                                theme.accent_green,
                            );
                        }
                    }
                }

                let center = lat_lon_to_screen(parcel.anchor_lat_lon.0, parcel.anchor_lat_lon.1);
                if rect.expand(24.0).contains(center) {
                    let tag = if let Some(ref g) = parcel.grading_report {
                        format!("{} • {:.0} m² • Pad {:+.1}m", parcel.name, parcel.area_m2, g.pad_elevation_m)
                    } else {
                        format!("{} • {:.0} m²", parcel.name, parcel.area_m2)
                    };
                    let tag_w = (tag.len() as f32 * 5.8 + 14.0).min(rect.width() - 28.0);
                    let tag_rect = Rect::from_center_size(center, Vec2::new(tag_w, 20.0));
                    clip.rect_filled(tag_rect, CornerRadius::same(5), theme.bg_card.gamma_multiply(0.90));
                    clip.rect_stroke(
                        tag_rect,
                        CornerRadius::same(5),
                        Stroke::new(1.0, theme.accent_green.gamma_multiply(0.75)),
                        egui::StrokeKind::Inside,
                    );
                    clip.text(
                        tag_rect.center(),
                        Align2::CENTER_CENTER,
                        tag,
                        egui::FontId::monospace(9.5),
                        theme.accent_green,
                    );
                }
            }
        }

        if self.parcel_pick_active {
            let draft_pts: Vec<Pos2> = self
                .parcel_draft_lat_lon
                .iter()
                .map(|&(lat, lon)| lat_lon_to_screen(lat, lon))
                .filter(|p| p.x > -1e5)
                .collect();
            for win in draft_pts.windows(2) {
                clip.line_segment([win[0], win[1]], Stroke::new(2.2, theme.accent_green));
            }
            if let Some(&last) = draft_pts.last() {
                let cursor_px = lat_lon_to_screen(self.cursor_lat_lon.0, self.cursor_lat_lon.1);
                if cursor_px.x > -1e5 {
                    clip.line_segment(
                        [last, cursor_px],
                        Stroke::new(1.6, theme.accent_green.gamma_multiply(0.75)),
                    );
                    if draft_pts.len() >= 3 {
                        clip.line_segment(
                            [cursor_px, draft_pts[0]],
                            Stroke::new(1.2, theme.accent_orange.gamma_multiply(0.65)),
                        );
                    }
                }
            }
            for (i, &p) in draft_pts.iter().enumerate() {
                let r = if i == 0 && draft_pts.len() >= 3 { 6.5 } else { 4.5 };
                clip.circle_filled(p, r, if i == 0 { theme.accent_orange } else { theme.accent_green });
                clip.circle_stroke(p, r, Stroke::new(1.5, Color32::WHITE));
                clip.text(
                    p + Vec2::new(7.0, -7.0),
                    Align2::LEFT_BOTTOM,
                    format!("P{}", i + 1),
                    egui::FontId::monospace(9.5),
                    Color32::WHITE,
                );
            }
            let chip_txt = if draft_pts.len() < 3 {
                format!(
                    "Pick Site Active ({} pts): Click at least 3 corners on Earth • Esc cancel",
                    draft_pts.len()
                )
            } else {
                format!(
                    "Pick Site Active ({} pts): Click P1 / Enter / Right-click to close • Backspace undo",
                    draft_pts.len()
                )
            };
            let chip_pos = Pos2::new(rect.left() + 14.0, rect.bottom() - 52.0);
            clip.rect_filled(
                Rect::from_min_size(
                    chip_pos,
                    Vec2::new((chip_txt.len() as f32 * 6.0 + 18.0).min(rect.width() - 28.0), 22.0),
                ),
                CornerRadius::same(6),
                theme.bg_card.gamma_multiply(0.92),
            );
            clip.text(
                chip_pos + Vec2::new(8.0, 11.0),
                Align2::LEFT_CENTER,
                chip_txt,
                egui::FontId::monospace(10.0),
                theme.accent_green,
            );
        }
    }

    /// Renders interactive WGS84 geodesic polyline/parcel area measurement overlay across 2D & 3D World canvases.
    pub fn render_geodetic_measure_overlay(
        &self,
        painter: &egui::Painter,
        rect: Rect,
        theme: &MacTheme,
        lat_lon_to_screen: &impl Fn(f64, f64) -> Pos2,
    ) {
        if self.measure_points_lat_lon.is_empty() && !self.measure_active {
            return;
        }
        let clip = painter.with_clip_rect(rect);
        let pts: Vec<Pos2> = self
            .measure_points_lat_lon
            .iter()
            .map(|&(lat, lon)| lat_lon_to_screen(lat, lon))
            .collect();

        if self.measure_area_mode && pts.len() >= 3 {
            clip.add(egui::Shape::convex_polygon(
                pts.clone(),
                theme.accent_orange.gamma_multiply(0.16),
                Stroke::new(2.0, theme.accent_orange),
            ));
        } else if pts.len() >= 2 {
            for win in pts.windows(2) {
                clip.line_segment([win[0], win[1]], Stroke::new(2.4, theme.accent_orange));
            }
        }

        for (idx, p) in pts.iter().enumerate() {
            clip.circle_filled(*p, 4.5, theme.accent_orange);
            clip.circle_stroke(*p, 4.5, Stroke::new(1.5, Color32::WHITE));
            if idx > 0 {
                let seg_m = crate::core::gis::SlippyMapState::geodetic_distance_m(
                    self.measure_points_lat_lon[idx - 1],
                    self.measure_points_lat_lon[idx],
                );
                let mid = Pos2::new(0.5 * (pts[idx - 1].x + p.x), 0.5 * (pts[idx - 1].y + p.y));
                let lbl = if seg_m >= 1000.0 {
                    format!("{:.2} km", seg_m / 1000.0)
                } else {
                    format!("{:.1} m", seg_m)
                };
                clip.text(
                    mid + Vec2::new(0.0, -8.0),
                    Align2::CENTER_BOTTOM,
                    lbl,
                    egui::FontId::monospace(10.0),
                    theme.accent_orange,
                );
            }
        }

        let total_m = crate::core::gis::SlippyMapState::geodetic_polyline_length_m(&self.measure_points_lat_lon);
        let summary = if self.measure_points_lat_lon.is_empty() {
            "Geodesic Measure Active: Click points on Earth ground".to_string()
        } else if self.measure_area_mode && self.measure_points_lat_lon.len() >= 3 {
            let area_m2 = crate::core::gis::SlippyMapState::geodetic_polygon_area_m2(
                &self.measure_points_lat_lon,
            );
            format!(
                "Parcel Area: {:.1} m² ({:.3} ha) • Perimeter {:.1} m ({} pts)",
                area_m2,
                area_m2 / 10_000.0,
                total_m,
                self.measure_points_lat_lon.len()
            )
        } else if total_m >= 1000.0 {
            format!(
                "Geodesic Distance: {:.3} km ({:.0} m) • {} pts",
                total_m / 1000.0,
                total_m,
                self.measure_points_lat_lon.len()
            )
        } else {
            format!(
                "Geodesic Distance: {:.2} m • {} pts",
                total_m,
                self.measure_points_lat_lon.len()
            )
        };

        let chip_pos = Pos2::new(rect.left() + 14.0, rect.bottom() - 26.0);
        clip.rect_filled(
            Rect::from_min_size(chip_pos, Vec2::new((summary.len() as f32 * 6.4 + 20.0).min(rect.width() - 28.0), 22.0)),
            CornerRadius::same(6),
            theme.bg_card.gamma_multiply(0.90),
        );
        clip.text(
            chip_pos + Vec2::new(8.0, 11.0),
            Align2::LEFT_CENTER,
            summary,
            egui::FontId::monospace(10.5),
            theme.accent_orange,
        );
    }

    /// Interactive drawing & erasing handler for synchronized Universal Canvas shapes using any 2D/3D ground projection.
    pub fn handle_world_sketch_interaction(
        &mut self,
        response: &egui::Response,
        active_pillar: NavigationPillar,
        hit_radius_mm: f64,
        screen_to_world: &impl Fn(Pos2) -> [f64; 2],
    ) {
        self.last_osnap_radius_mm = hit_radius_mm.clamp(250.0, 2500.0);
        if let Some(hover) = response.hover_pos() {
            let (snapped, kind) = self.snap_point_with_osnap(
                screen_to_world(hover),
                self.pending_start_mm,
                None,
                self.last_osnap_radius_mm,
            );
            self.cursor_world_mm = snapped;
            self.last_osnap_kind = kind;
        }

        let badge = active_pillar.badge().to_string();
        let pname = active_pillar.clean_name().to_string();
        let stroke_width = self.stroke_width;

        match self.active_tool {
            UniversalCanvasTool::SelectPan => {
                if response.clicked_by(egui::PointerButton::Primary) {
                    if let Some(pos) = response.interact_pointer_pos() {
                        let w = screen_to_world(pos);
                        let picked = self
                            .find_nearest_entity_idx(w, hit_radius_mm)
                            .and_then(|i| self.entities.get(i).map(|e| e.id));
                        self.set_single_selection(picked);
                    }
                }
            }
            UniversalCanvasTool::BoxSelect => {
                if response.drag_started_by(egui::PointerButton::Primary) {
                    if let Some(pos) = response.interact_pointer_pos() {
                        let w = screen_to_world(pos);
                        self.marquee_anchor_mm = Some(w);
                        self.marquee_current_mm = Some(w);
                    }
                }
                if response.dragged_by(egui::PointerButton::Primary) {
                    if let Some(pos) = response.interact_pointer_pos() {
                        self.marquee_current_mm = Some(screen_to_world(pos));
                    }
                }
                if response.drag_stopped_by(egui::PointerButton::Primary) {
                    if let (Some(anchor), Some(pos)) =
                        (self.marquee_anchor_mm.take(), response.interact_pointer_pos())
                    {
                        let end_mm = screen_to_world(pos);
                        let count = self.select_marquee(anchor, end_mm);
                        let mode = if end_mm[0] >= anchor[0] { "Window" } else { "Crossing" };
                        self.status_message = Some(format!(
                            "{mode} marquee selected {count} entities"
                        ));
                    }
                    self.marquee_current_mm = None;
                } else if response.clicked_by(egui::PointerButton::Primary) {
                    if let Some(pos) = response.interact_pointer_pos() {
                        let w = screen_to_world(pos);
                        let picked = self
                            .find_nearest_entity_idx(w, hit_radius_mm)
                            .and_then(|i| self.entities.get(i).map(|e| e.id));
                        self.set_single_selection(picked);
                    }
                }
            }
            UniversalCanvasTool::Freehand => {
                if response.drag_started_by(egui::PointerButton::Primary) {
                    if let Some(pos) = response.interact_pointer_pos() {
                        self.active_freehand_mm.clear();
                        self.active_freehand_mm.push(screen_to_world(pos));
                    }
                }
                if response.dragged_by(egui::PointerButton::Primary) {
                    if let Some(pos) = response.interact_pointer_pos() {
                        let pt = screen_to_world(pos);
                        let push_it = self
                            .active_freehand_mm
                            .last()
                            .is_none_or(|last| (last[0] - pt[0]).hypot(last[1] - pt[1]) >= 40.0);
                        if push_it {
                            self.active_freehand_mm.push(pt);
                        }
                    }
                }
                if response.drag_stopped_by(egui::PointerButton::Primary)
                    && self.active_freehand_mm.len() >= 2
                {
                    let pts = std::mem::take(&mut self.active_freehand_mm);
                    if self.visibility_graphics.is_active_cad_layer_locked() {
                        self.status_message = Some(
                            "Active 2D CAD layer is locked — unlock or switch layer in Layers / VG."
                                .to_string(),
                        );
                    } else {
                        self.push_undo();
                        let id = self.next_entity_id;
                        self.next_entity_id += 1;
                        self.entities.push(CanvasEntity {
                            id,
                            pillar_badge: badge,
                            pillar_name: pname,
                            kind: CanvasShapeKind::Freehand { points_mm: pts },
                            color_rgb: self.visibility_graphics.active_cad_layer_color_rgb(),
                            stroke_width,
                            layer_id: self.visibility_graphics.active_cad_layer_id.clone(),
                        });
                    }
                }
            }
            UniversalCanvasTool::Line
            | UniversalCanvasTool::CenterLine
            | UniversalCanvasTool::BreakLine
            | UniversalCanvasTool::SlopeArrow
            | UniversalCanvasTool::MatchLine
            | UniversalCanvasTool::DoorSwing
            | UniversalCanvasTool::StairRun
            | UniversalCanvasTool::InsulationBatt
            | UniversalCanvasTool::XLine
            | UniversalCanvasTool::Ray
            | UniversalCanvasTool::Donut
            | UniversalCanvasTool::Wipeout
            | UniversalCanvasTool::SectionMark
            | UniversalCanvasTool::RadialDim
            | UniversalCanvasTool::LeaderNote
            | UniversalCanvasTool::Rectangle
            | UniversalCanvasTool::DetailCallout
            | UniversalCanvasTool::Polygon
            | UniversalCanvasTool::Circle
            | UniversalCanvasTool::Ellipse
            | UniversalCanvasTool::HatchRegion
            | UniversalCanvasTool::RevisionCloud
            | UniversalCanvasTool::Dimension => {
                if response.drag_started_by(egui::PointerButton::Primary) {
                    if let Some(pos) = response.interact_pointer_pos() {
                        self.pending_start_mm = Some(self.snap_point(screen_to_world(pos)));
                    }
                }
                if response.drag_stopped_by(egui::PointerButton::Primary) {
                    if let (Some(start), Some(pos)) =
                        (self.pending_start_mm.take(), response.interact_pointer_pos())
                    {
                        let raw_end = self.snap_point(screen_to_world(pos));
                        let end = if matches!(
                            self.active_tool,
                            UniversalCanvasTool::Line
                                | UniversalCanvasTool::CenterLine
                                | UniversalCanvasTool::BreakLine
                                | UniversalCanvasTool::MatchLine
                                | UniversalCanvasTool::SectionMark
                                | UniversalCanvasTool::Dimension
                        ) {
                            self.apply_ortho(start, raw_end)
                        } else {
                            raw_end
                        };
                        let dist = (end[0] - start[0]).hypot(end[1] - start[1]);
                        if dist >= 50.0 {
                            if self.visibility_graphics.is_active_cad_layer_locked() {
                                self.status_message = Some(
                                    "Active 2D CAD layer is locked — unlock or switch layer in Layers / VG."
                                        .to_string(),
                                );
                            } else {
                                let min_mm = [start[0].min(end[0]), start[1].min(end[1])];
                                let max_mm = [start[0].max(end[0]), start[1].max(end[1])];
                                let kind = match self.active_tool {
                                    UniversalCanvasTool::Line => CanvasShapeKind::Line {
                                        start_mm: start,
                                        end_mm: end,
                                    },
                                    UniversalCanvasTool::CenterLine => {
                                        CanvasShapeKind::CenterLine {
                                            start_mm: start,
                                            end_mm: end,
                                        }
                                    }
                                    UniversalCanvasTool::BreakLine => CanvasShapeKind::BreakLine {
                                        start_mm: start,
                                        end_mm: end,
                                    },
                                    UniversalCanvasTool::SlopeArrow => {
                                        CanvasShapeKind::SlopeArrow {
                                            start_mm: start,
                                            end_mm: end,
                                            slope_pct: self.active_slope_pct,
                                        }
                                    }
                                    UniversalCanvasTool::MatchLine => CanvasShapeKind::MatchLine {
                                        start_mm: start,
                                        end_mm: end,
                                    },
                                    UniversalCanvasTool::DoorSwing => CanvasShapeKind::DoorSwing {
                                        hinge_mm: start,
                                        latch_mm: end,
                                    },
                                    UniversalCanvasTool::StairRun => CanvasShapeKind::StairRun {
                                        start_mm: start,
                                        end_mm: end,
                                    },
                                    UniversalCanvasTool::InsulationBatt => {
                                        CanvasShapeKind::InsulationBatt {
                                            start_mm: start,
                                            end_mm: end,
                                        }
                                    }
                                    UniversalCanvasTool::XLine => CanvasShapeKind::XLine {
                                        base_mm: start,
                                        dir_mm: end,
                                    },
                                    UniversalCanvasTool::Ray => CanvasShapeKind::Ray {
                                        start_mm: start,
                                        through_mm: end,
                                    },
                                    UniversalCanvasTool::Donut => CanvasShapeKind::Donut {
                                        center_mm: start,
                                        inner_r_mm: (dist * 0.55).max(50.0),
                                        outer_r_mm: dist.max(120.0),
                                    },
                                    UniversalCanvasTool::Wipeout => CanvasShapeKind::Wipeout {
                                        min_mm,
                                        max_mm,
                                    },
                                    UniversalCanvasTool::DetailCallout => {
                                        let idx = self.active_detail_counter;
                                        self.active_detail_counter += 1;
                                        CanvasShapeKind::DetailCallout {
                                            min_mm,
                                            max_mm,
                                            ref_label: format!("D{idx}/S-204"),
                                        }
                                    }
                                    UniversalCanvasTool::SectionMark => {
                                        let ch = (b'A' + (self.active_section_counter % 26) as u8)
                                            as char;
                                        self.active_section_counter += 1;
                                        CanvasShapeKind::SectionMark {
                                            start_mm: start,
                                            end_mm: end,
                                            label: format!("{ch}-{ch}"),
                                        }
                                    }
                                    UniversalCanvasTool::RadialDim => CanvasShapeKind::RadialDim {
                                        center_mm: start,
                                        edge_mm: end,
                                    },
                                    UniversalCanvasTool::LeaderNote => {
                                        CanvasShapeKind::LeaderNote {
                                            tip_mm: start,
                                            tail_mm: end,
                                            text: if self.callout_draft.trim().is_empty() {
                                                format!("{} Detail", active_pillar.badge())
                                            } else {
                                                self.callout_draft.trim().to_string()
                                            },
                                        }
                                    }
                                    UniversalCanvasTool::Dimension => CanvasShapeKind::Dimension {
                                        start_mm: start,
                                        end_mm: end,
                                    },
                                    UniversalCanvasTool::Rectangle => {
                                        CanvasShapeKind::Rectangle { min_mm, max_mm }
                                    }
                                    UniversalCanvasTool::Polygon => CanvasShapeKind::Polygon {
                                        center_mm: start,
                                        radius_mm: dist,
                                        sides: self.active_polygon_sides.clamp(3, 12),
                                    },
                                    UniversalCanvasTool::Circle => CanvasShapeKind::Circle {
                                        center_mm: start,
                                        radius_mm: dist,
                                    },
                                    UniversalCanvasTool::Ellipse => CanvasShapeKind::Ellipse {
                                        center_mm: [
                                            0.5 * (start[0] + end[0]),
                                            0.5 * (start[1] + end[1]),
                                        ],
                                        rx_mm: (0.5 * (end[0] - start[0])).abs().max(50.0),
                                        ry_mm: (0.5 * (end[1] - start[1])).abs().max(50.0),
                                    },
                                    UniversalCanvasTool::HatchRegion => {
                                        CanvasShapeKind::HatchRegion {
                                            min_mm,
                                            max_mm,
                                            pattern: self.active_hatch_pattern,
                                        }
                                    }
                                    UniversalCanvasTool::RevisionCloud => {
                                        CanvasShapeKind::RevisionCloud {
                                            min_mm,
                                            max_mm,
                                            note: if self.callout_draft.trim().is_empty() {
                                                "Rev 1".to_string()
                                            } else {
                                                self.callout_draft.trim().to_string()
                                            },
                                        }
                                    }
                                    _ => unreachable!(),
                                };
                                self.push_undo();
                                let id = self.next_entity_id;
                                self.next_entity_id += 1;
                                self.set_single_selection(Some(id));
                                self.entities.push(CanvasEntity {
                                    id,
                                    pillar_badge: badge,
                                    pillar_name: pname,
                                    kind,
                                    color_rgb: self.visibility_graphics.active_cad_layer_color_rgb(),
                                    stroke_width,
                                    layer_id: self.visibility_graphics.active_cad_layer_id.clone(),
                                });
                            }
                        }
                    } else {
                        self.pending_start_mm = None;
                    }
                }
            }
            UniversalCanvasTool::Arc => {
                // 3-click Revit Arc: Start -> End -> Bulge Midpoint
                if response.clicked_by(egui::PointerButton::Secondary)
                    || response.ctx.input(|i| i.key_pressed(egui::Key::Escape))
                {
                    self.pending_start_mm = None;
                    self.active_arc_end_mm = None;
                } else if response.clicked_by(egui::PointerButton::Primary) {
                    if let Some(pos) = response.interact_pointer_pos() {
                        let w = self.snap_point(screen_to_world(pos));
                        match (self.pending_start_mm, self.active_arc_end_mm) {
                            (None, _) => {
                                self.pending_start_mm = Some(w);
                                self.active_arc_end_mm = None;
                            }
                            (Some(_), None) => {
                                self.active_arc_end_mm = Some(w);
                            }
                            (Some(start_mm), Some(end_mm)) => {
                                self.pending_start_mm = None;
                                self.active_arc_end_mm = None;
                                if self.visibility_graphics.is_active_cad_layer_locked() {
                                    self.status_message = Some(
                                        "Active 2D CAD layer is locked — unlock or switch layer in Layers / VG."
                                            .to_string(),
                                    );
                                } else {
                                    self.push_undo();
                                    let id = self.next_entity_id;
                                    self.next_entity_id += 1;
                                    self.set_single_selection(Some(id));
                                    self.entities.push(CanvasEntity {
                                        id,
                                        pillar_badge: badge,
                                        pillar_name: pname,
                                        kind: CanvasShapeKind::Arc {
                                            start_mm,
                                            mid_mm: w,
                                            end_mm,
                                        },
                                        color_rgb: self
                                            .visibility_graphics
                                            .active_cad_layer_color_rgb(),
                                        stroke_width,
                                        layer_id: self
                                            .visibility_graphics
                                            .active_cad_layer_id
                                            .clone(),
                                    });
                                }
                            }
                        }
                    }
                }
            }
            UniversalCanvasTool::Polyline | UniversalCanvasTool::Spline => {
                // Multi-click chain: Enter/Right-click finishes open, C closes Polyline, Esc cancels
                let esc = response.ctx.input(|i| i.key_pressed(egui::Key::Escape));
                let enter = response.ctx.input(|i| i.key_pressed(egui::Key::Enter))
                    || response.clicked_by(egui::PointerButton::Secondary);
                let close_key = self.active_tool == UniversalCanvasTool::Polyline
                    && response.ctx.input(|i| i.key_pressed(egui::Key::C));
                if esc {
                    self.active_chain_pts_mm.clear();
                } else if (enter || close_key) && self.active_chain_pts_mm.len() >= 2 {
                    let pts = std::mem::take(&mut self.active_chain_pts_mm);
                    if self.visibility_graphics.is_active_cad_layer_locked() {
                        self.status_message = Some(
                            "Active 2D CAD layer is locked — unlock or switch layer in Layers / VG."
                                .to_string(),
                        );
                    } else {
                        let kind = if self.active_tool == UniversalCanvasTool::Polyline {
                            CanvasShapeKind::Polyline {
                                points_mm: pts,
                                closed: close_key,
                            }
                        } else {
                            CanvasShapeKind::Spline { control_pts_mm: pts }
                        };
                        self.push_undo();
                        let id = self.next_entity_id;
                        self.next_entity_id += 1;
                        self.set_single_selection(Some(id));
                        self.entities.push(CanvasEntity {
                            id,
                            pillar_badge: badge,
                            pillar_name: pname,
                            kind,
                            color_rgb: self.visibility_graphics.active_cad_layer_color_rgb(),
                            stroke_width,
                            layer_id: self.visibility_graphics.active_cad_layer_id.clone(),
                        });
                    }
                } else if response.clicked_by(egui::PointerButton::Primary) {
                    if let Some(pos) = response.interact_pointer_pos() {
                        let raw = self.snap_point(screen_to_world(pos));
                        let pt = if self.active_tool == UniversalCanvasTool::Polyline {
                            if let Some(&prev) = self.active_chain_pts_mm.last() {
                                self.apply_ortho(prev, raw)
                            } else {
                                raw
                            }
                        } else {
                            raw
                        };
                        self.active_chain_pts_mm.push(pt);
                    }
                }
            }
            UniversalCanvasTool::AngularDim => {
                // 3-click Revit Angular Dimension: Vertex -> Arm 1 -> Arm 2
                if response.clicked_by(egui::PointerButton::Secondary)
                    || response.ctx.input(|i| i.key_pressed(egui::Key::Escape))
                {
                    self.pending_start_mm = None;
                    self.active_angle_arm1_mm = None;
                } else if response.clicked_by(egui::PointerButton::Primary) {
                    if let Some(pos) = response.interact_pointer_pos() {
                        let w = self.snap_point(screen_to_world(pos));
                        match (self.pending_start_mm, self.active_angle_arm1_mm) {
                            (None, _) => {
                                self.pending_start_mm = Some(w);
                                self.active_angle_arm1_mm = None;
                            }
                            (Some(_), None) => {
                                self.active_angle_arm1_mm = Some(w);
                            }
                            (Some(vertex_mm), Some(arm1_mm)) => {
                                self.pending_start_mm = None;
                                self.active_angle_arm1_mm = None;
                                if !self.visibility_graphics.is_active_cad_layer_locked() {
                                    self.push_undo();
                                    let id = self.next_entity_id;
                                    self.next_entity_id += 1;
                                    self.set_single_selection(Some(id));
                                    self.entities.push(CanvasEntity {
                                        id,
                                        pillar_badge: badge,
                                        pillar_name: pname,
                                        kind: CanvasShapeKind::AngularDim {
                                            vertex_mm,
                                            arm1_mm,
                                            arm2_mm: w,
                                        },
                                        color_rgb: self
                                            .visibility_graphics
                                            .active_cad_layer_color_rgb(),
                                        stroke_width,
                                        layer_id: self
                                            .visibility_graphics
                                            .active_cad_layer_id
                                            .clone(),
                                    });
                                }
                            }
                        }
                    }
                }
            }
            UniversalCanvasTool::ElevationMark
            | UniversalCanvasTool::NorthArrow
            | UniversalCanvasTool::RoomTag
            | UniversalCanvasTool::NodePoint
            | UniversalCanvasTool::MText => {
                if response.clicked_by(egui::PointerButton::Primary) {
                    if !self.visibility_graphics.is_active_cad_layer_locked() {
                        if let Some(pos) = response.interact_pointer_pos() {
                            let w = self.snap_point(screen_to_world(pos));
                            let kind = match self.active_tool {
                                UniversalCanvasTool::NorthArrow => CanvasShapeKind::NorthArrow {
                                    pos_mm: w,
                                    rotation_deg: 0.0,
                                },
                                UniversalCanvasTool::NodePoint => {
                                    CanvasShapeKind::NodePoint { pos_mm: w }
                                }
                                UniversalCanvasTool::MText => CanvasShapeKind::MText {
                                    pos_mm: w,
                                    text: if self.callout_draft.trim().is_empty() {
                                        "TYP. NOTE".to_string()
                                    } else {
                                        self.callout_draft.trim().to_string()
                                    },
                                },
                                UniversalCanvasTool::RoomTag => {
                                    let num = format!("R{:02}", self.active_room_counter);
                                    self.active_room_counter += 1;
                                    let name = if self.callout_draft.trim().is_empty() {
                                        "Room".to_string()
                                    } else {
                                        self.callout_draft.trim().to_string()
                                    };
                                    CanvasShapeKind::RoomTag {
                                        pos_mm: w,
                                        name,
                                        number: num,
                                        area_m2: self.active_room_area_m2,
                                    }
                                }
                                _ => {
                                    let label = if self.callout_draft.trim().is_empty() {
                                        "EL-1".to_string()
                                    } else {
                                        self.callout_draft.trim().to_string()
                                    };
                                    CanvasShapeKind::ElevationMark {
                                        pos_mm: w,
                                        label,
                                        dir_deg: 0.0,
                                    }
                                }
                            };
                            self.push_undo();
                            let id = self.next_entity_id;
                            self.next_entity_id += 1;
                            self.set_single_selection(Some(id));
                            self.entities.push(CanvasEntity {
                                id,
                                pillar_badge: badge,
                                pillar_name: pname,
                                kind,
                                color_rgb: self.visibility_graphics.active_cad_layer_color_rgb(),
                                stroke_width,
                                layer_id: self.visibility_graphics.active_cad_layer_id.clone(),
                            });
                        }
                    }
                }
            }
            UniversalCanvasTool::SpotElevation => {
                if response.clicked_by(egui::PointerButton::Primary) {
                    if self.visibility_graphics.is_active_cad_layer_locked() {
                        self.status_message = Some(
                            "Active 2D CAD layer is locked — unlock or switch layer in Layers / VG."
                                .to_string(),
                        );
                    } else if let Some(pos) = response.interact_pointer_pos() {
                        let w = self.snap_point(screen_to_world(pos));
                        self.push_undo();
                        let id = self.next_entity_id;
                        self.next_entity_id += 1;
                        self.set_single_selection(Some(id));
                        self.entities.push(CanvasEntity {
                            id,
                            pillar_badge: badge,
                            pillar_name: pname,
                            kind: CanvasShapeKind::SpotElevation {
                                pos_mm: w,
                                elev_m: self.active_spot_elev_m,
                            },
                            color_rgb: self.visibility_graphics.active_cad_layer_color_rgb(),
                            stroke_width,
                            layer_id: self.visibility_graphics.active_cad_layer_id.clone(),
                        });
                    }
                }
            }
            UniversalCanvasTool::Callout => {
                if response.clicked_by(egui::PointerButton::Primary) {
                    if self.visibility_graphics.is_active_cad_layer_locked() {
                        self.status_message = Some(
                            "Active 2D CAD layer is locked — unlock or switch layer in Layers / VG."
                                .to_string(),
                        );
                    } else if let Some(pos) = response.interact_pointer_pos() {
                        let w = self.snap_point(screen_to_world(pos));
                        let note = if self.callout_draft.trim().is_empty() {
                            format!("{} Note", active_pillar.badge())
                        } else {
                            self.callout_draft.trim().to_string()
                        };
                        self.push_undo();
                        let id = self.next_entity_id;
                        self.next_entity_id += 1;
                        self.entities.push(CanvasEntity {
                            id,
                            pillar_badge: badge,
                            pillar_name: pname,
                            kind: CanvasShapeKind::Callout {
                                pos_mm: w,
                                text: note,
                            },
                            color_rgb: self.visibility_graphics.active_cad_layer_color_rgb(),
                            stroke_width,
                            layer_id: self.visibility_graphics.active_cad_layer_id.clone(),
                        });
                    }
                }
            }
            UniversalCanvasTool::Eraser => {
                if response.clicked_by(egui::PointerButton::Primary)
                    || response.dragged_by(egui::PointerButton::Primary)
                {
                    if let Some(pos) = response.interact_pointer_pos() {
                        let w = screen_to_world(pos);
                        if let Some(idx) = self.find_nearest_entity_idx(w, hit_radius_mm) {
                            let eid = self.entities[idx].id;
                            if self
                                .visibility_graphics
                                .is_cad_layer_locked(&self.entities[idx].layer_id)
                                || self.pinned_entity_ids.contains(&eid)
                            {
                                self.status_message = Some(
                                    "Cannot erase pinned entity or locked CAD layer.".to_string(),
                                );
                            } else {
                                self.push_undo();
                                self.entities.remove(idx);
                            }
                        }
                    }
                }
            }
            UniversalCanvasTool::EarthUplift
            | UniversalCanvasTool::EarthCarve
            | UniversalCanvasTool::EarthReclaim
            | UniversalCanvasTool::EarthForest
            | UniversalCanvasTool::EarthSolar
            | UniversalCanvasTool::EarthLake
            | UniversalCanvasTool::EarthSeawall
            | UniversalCanvasTool::EarthBridge
            | UniversalCanvasTool::EarthTower
            | UniversalCanvasTool::EarthCorridor => {}
        }
    }

    pub(super) fn find_nearest_entity_idx(&self, pt_mm: [f64; 2], max_dist_mm: f64) -> Option<usize> {
        let mut best: Option<(usize, f64)> = None;
        for (idx, ent) in self.entities.iter().enumerate() {
            if !self.visibility_graphics.is_cad_layer_visible(&ent.layer_id) {
                continue;
            }
            let d = match &ent.kind {
                CanvasShapeKind::Line { start_mm, end_mm }
                | CanvasShapeKind::CenterLine { start_mm, end_mm }
                | CanvasShapeKind::BreakLine { start_mm, end_mm }
                | CanvasShapeKind::SlopeArrow { start_mm, end_mm, .. }
                | CanvasShapeKind::MatchLine { start_mm, end_mm }
                | CanvasShapeKind::DoorSwing { hinge_mm: start_mm, latch_mm: end_mm }
                | CanvasShapeKind::StairRun { start_mm, end_mm }
                | CanvasShapeKind::InsulationBatt { start_mm, end_mm }
                | CanvasShapeKind::XLine { base_mm: start_mm, dir_mm: end_mm }
                | CanvasShapeKind::Ray { start_mm, through_mm: end_mm }
                | CanvasShapeKind::SectionMark { start_mm, end_mm, .. }
                | CanvasShapeKind::Dimension { start_mm, end_mm }
                | CanvasShapeKind::RadialDim {
                    center_mm: start_mm,
                    edge_mm: end_mm,
                }
                | CanvasShapeKind::LeaderNote {
                    tip_mm: start_mm,
                    tail_mm: end_mm,
                    ..
                } => point_to_segment_dist(pt_mm, *start_mm, *end_mm),
                CanvasShapeKind::AngularDim {
                    vertex_mm,
                    arm1_mm,
                    arm2_mm,
                } => point_to_segment_dist(pt_mm, *vertex_mm, *arm1_mm)
                    .min(point_to_segment_dist(pt_mm, *vertex_mm, *arm2_mm)),
                CanvasShapeKind::Rectangle { min_mm, max_mm }
                | CanvasShapeKind::HatchRegion { min_mm, max_mm, .. }
                | CanvasShapeKind::DetailCallout { min_mm, max_mm, .. }
                | CanvasShapeKind::Wipeout { min_mm, max_mm }
                | CanvasShapeKind::RevisionCloud { min_mm, max_mm, .. } => {
                    let c0 = *min_mm;
                    let c1 = [max_mm[0], min_mm[1]];
                    let c2 = *max_mm;
                    let c3 = [min_mm[0], max_mm[1]];
                    point_to_segment_dist(pt_mm, c0, c1)
                        .min(point_to_segment_dist(pt_mm, c1, c2))
                        .min(point_to_segment_dist(pt_mm, c2, c3))
                        .min(point_to_segment_dist(pt_mm, c3, c0))
                }
                CanvasShapeKind::Circle {
                    center_mm,
                    radius_mm,
                }
                | CanvasShapeKind::Donut {
                    center_mm,
                    outer_r_mm: radius_mm,
                    ..
                } => ((pt_mm[0] - center_mm[0]).hypot(pt_mm[1] - center_mm[1]) - radius_mm).abs(),
                CanvasShapeKind::Polygon { center_mm, radius_mm, sides } => {
                    let pts = super::cad_ops::regular_polygon_points(*center_mm, *radius_mm, *sides);
                    let mut md = f64::MAX;
                    for i in 0..pts.len() {
                        md = md.min(point_to_segment_dist(pt_mm, pts[i], pts[(i + 1) % pts.len()]));
                    }
                    md
                }
                CanvasShapeKind::Ellipse { center_mm, rx_mm, ry_mm } => {
                    let nx = (pt_mm[0] - center_mm[0]) / rx_mm.max(1.0);
                    let ny = (pt_mm[1] - center_mm[1]) / ry_mm.max(1.0);
                    ((nx.hypot(ny) - 1.0).abs()) * rx_mm.min(*ry_mm)
                }
                CanvasShapeKind::Arc { start_mm, mid_mm, end_mm } => {
                    let pts = super::cad_ops::circumcircle_arc_points(*start_mm, *mid_mm, *end_mm, 18);
                    pts.windows(2)
                        .map(|w| point_to_segment_dist(pt_mm, w[0], w[1]))
                        .fold(f64::MAX, f64::min)
                }
                CanvasShapeKind::Freehand { points_mm } => points_mm
                    .windows(2)
                    .map(|w| point_to_segment_dist(pt_mm, w[0], w[1]))
                    .fold(f64::MAX, f64::min),
                CanvasShapeKind::Polyline { points_mm, closed } => {
                    let mut md = points_mm
                        .windows(2)
                        .map(|w| point_to_segment_dist(pt_mm, w[0], w[1]))
                        .fold(f64::MAX, f64::min);
                    if *closed && points_mm.len() >= 3 {
                        md = md.min(point_to_segment_dist(
                            pt_mm,
                            points_mm[points_mm.len() - 1],
                            points_mm[0],
                        ));
                    }
                    md
                }
                CanvasShapeKind::Spline { control_pts_mm } => {
                    let pts = super::cad_ops::catmull_rom_spline_points(control_pts_mm, 8);
                    pts.windows(2)
                        .map(|w| point_to_segment_dist(pt_mm, w[0], w[1]))
                        .fold(f64::MAX, f64::min)
                }
                CanvasShapeKind::Callout { pos_mm, .. }
                | CanvasShapeKind::SpotElevation { pos_mm, .. }
                | CanvasShapeKind::ElevationMark { pos_mm, .. }
                | CanvasShapeKind::NorthArrow { pos_mm, .. }
                | CanvasShapeKind::RoomTag { pos_mm, .. }
                | CanvasShapeKind::NodePoint { pos_mm }
                | CanvasShapeKind::MText { pos_mm, .. } => {
                    (pt_mm[0] - pos_mm[0]).hypot(pt_mm[1] - pos_mm[1])
                }
            };
            if d <= max_dist_mm && best.is_none_or(|(_, bd)| d < bd) {
                best = Some((idx, d));
            }
        }
        best.map(|(i, _)| i)
    }
    /// Screen-space hit-testing against projected BIM Columns, Beams/Runs, Walls, Slabs, and Footings
    /// across both tilted 3D Earth projections and orthographic ground projections.
    pub fn pick_bim_element_at_screen(
        &self,
        pos: Pos2,
        rect: Rect,
        bim_project: &BimProject,
    ) -> Option<(crate::core::BimElementKind, usize)> {
        if bim_project.is_empty() || !rect.contains(pos) {
            return None;
        }
        let seg_dist = |p: Pos2, a: Pos2, b: Pos2| -> f32 {
            let ab = b - a;
            let len_sq = ab.length_sq();
            if len_sq <= 1e-4 {
                return p.distance(a);
            }
            let t = ((p - a).dot(ab) / len_sq).clamp(0.0, 1.0);
            p.distance(a + ab * t)
        };
        let point_in_poly = |pt: Pos2, poly: &[Pos2]| -> bool {
            if poly.len() < 3 {
                return false;
            }
            let mut inside = false;
            let mut j = poly.len() - 1;
            for i in 0..poly.len() {
                let pi = poly[i];
                let pj = poly[j];
                if ((pi.y > pt.y) != (pj.y > pt.y))
                    && (pt.x < (pj.x - pi.x) * (pt.y - pi.y) / ((pj.y - pi.y) + 1e-6) + pi.x)
                {
                    inside = !inside;
                }
                j = i;
            }
            inside
        };

        // Height-aware 3D Earth Globe picking when rendering in Earth 3D
        if self.globe_mode && self.ground_origin_anchored {
            if let Some(ref xf) = self.last_globe_xform {
                let lift_scale = if self.world_map.zoom_level < 14.5 { 8.0 } else { 1.0 };
                let proj_mm = |x_mm: f64, y_mm: f64, elev_m: f64| -> Option<Pos2> {
                    self.project_active_bim_mm(xf, x_mm, y_mm, elev_m, lift_scale)
                };

                let isolate = self.earth_bim_author.isolate_active_story;
                let active_lvl_id = self.earth_bim_author.base_level_id.max(1);
                let active_top_id = self.earth_bim_author.top_level_id.max(active_lvl_id);

                // 1. Columns (3D vertical shaft)
                let mut best_col: Option<(f32, usize)> = None;
                for c in &bim_project.columns {
                    if !self.visibility_graphics.bim.show_columns {
                        continue;
                    }
                    if isolate && c.base_level_id != active_lvl_id && c.top_level_id != active_lvl_id {
                        continue;
                    }
                    let z0 = bim_project.level_elevation(c.base_level_id) * 0.001;
                    let z1 = bim_project.level_elevation(c.top_level_id) * 0.001;
                    if let (Some(p0), Some(p1)) = (proj_mm(c.pos.0, c.pos.1, z0), proj_mm(c.pos.0, c.pos.1, z1)) {
                        let d = seg_dist(pos, p0, p1);
                        if d <= 18.0 && best_col.is_none_or(|(bd, _)| d < bd) {
                            best_col = Some((d, c.id));
                        }
                    }
                }
                if let Some((_, id)) = best_col {
                    return Some((crate::core::BimElementKind::Column, id));
                }

                // 2. Beams / Runs (at elevated storey height)
                let mut best_run: Option<(f32, usize)> = None;
                for r in &bim_project.runs {
                    if !self.visibility_graphics.bim.show_beams {
                        continue;
                    }
                    if isolate && r.level_id != active_lvl_id && r.level_id != active_top_id {
                        continue;
                    }
                    let z = bim_project.level_elevation(r.level_id) * 0.001;
                    if let (Some(p0), Some(p1)) = (proj_mm(r.start.0, r.start.1, z), proj_mm(r.end.0, r.end.1, z)) {
                        let d = seg_dist(pos, p0, p1);
                        if d <= 14.0 && best_run.is_none_or(|(bd, _)| d < bd) {
                            best_run = Some((d, r.id));
                        }
                    }
                }
                if let Some((_, id)) = best_run {
                    return Some((crate::core::BimElementKind::Run, id));
                }

                // 3. Walls (3D extruded face quad or chords)
                for w in bim_project.walls.iter().rev() {
                    if !self.visibility_graphics.bim.show_walls {
                        continue;
                    }
                    if isolate && w.base_level_id != active_lvl_id {
                        continue;
                    }
                    let z0 = bim_project.level_elevation(w.base_level_id) * 0.001;
                    let z1 = w
                        .top_level_id
                        .map(|tid| bim_project.level_elevation(tid))
                        .unwrap_or_else(|| bim_project.level_elevation(w.base_level_id) + w.unconnected_height_mm)
                        * 0.001;
                    if let (Some(b0), Some(b1), Some(t1), Some(t0)) = (
                        proj_mm(w.start.0, w.start.1, z0),
                        proj_mm(w.end.0, w.end.1, z0),
                        proj_mm(w.end.0, w.end.1, z1),
                        proj_mm(w.start.0, w.start.1, z1),
                    ) {
                        let quad = [b0, b1, t1, t0];
                        if point_in_poly(pos, &quad)
                            || seg_dist(pos, b0, b1) <= 10.0
                            || seg_dist(pos, t0, t1) <= 10.0
                        {
                            return Some((crate::core::BimElementKind::Wall, w.id));
                        }
                    }
                }

                // 4. Footings
                for f in &bim_project.footings {
                    if !self.visibility_graphics.bim.show_footings {
                        continue;
                    }
                    if isolate && active_lvl_id > 1 && f.level_id != active_lvl_id {
                        continue;
                    }
                    let z = bim_project.level_elevation(f.level_id) * 0.001;
                    if let Some(sp) = proj_mm(f.pos.0, f.pos.1, z) {
                        if pos.distance(sp) <= 18.0 {
                            return Some((crate::core::BimElementKind::Footing, f.id));
                        }
                    }
                }

                // 5. Slabs / Roofs (elevated 3D polygon)
                for sl in bim_project.slabs.iter().rev() {
                    if !self.visibility_graphics.bim.show_slabs {
                        continue;
                    }
                    if isolate && sl.level_id != active_lvl_id && sl.level_id != active_top_id {
                        continue;
                    }
                    let z = bim_project.level_elevation(sl.level_id) * 0.001;
                    let pts: Vec<Pos2> = sl
                        .boundary
                        .iter()
                        .filter_map(|p| proj_mm(p.0, p.1, z))
                        .collect();
                    if point_in_poly(pos, &pts) {
                        return Some((crate::core::BimElementKind::Slab, sl.id));
                    }
                }
            }
        }

        // Orthographic fallback picking
        // 1. Columns (highest priority at grid intersections)
        let mut best_col: Option<(f32, usize)> = None;
        for c in &bim_project.columns {
            if !self.visibility_graphics.bim.show_columns {
                continue;
            }
            let sp = self.world_to_screen(rect, [c.pos.0, c.pos.1]);
            if !rect.expand(24.0).contains(sp) {
                continue;
            }
            let d = pos.distance(sp);
            if d <= 16.0 && best_col.is_none_or(|(bd, _)| d < bd) {
                best_col = Some((d, c.id));
            }
        }
        if let Some((_, id)) = best_col {
            return Some((crate::core::BimElementKind::Column, id));
        }

        // 2. Beams / Structural Runs
        let mut best_run: Option<(f32, usize)> = None;
        for r in &bim_project.runs {
            if !self.visibility_graphics.bim.show_beams {
                continue;
            }
            let s0 = self.world_to_screen(rect, [r.start.0, r.start.1]);
            let s1 = self.world_to_screen(rect, [r.end.0, r.end.1]);
            if !rect.expand(30.0).contains(s0) && !rect.expand(30.0).contains(s1) {
                continue;
            }
            let d = seg_dist(pos, s0, s1);
            if d <= 11.0 && best_run.is_none_or(|(bd, _)| d < bd) {
                best_run = Some((d, r.id));
            }
        }
        if let Some((_, id)) = best_run {
            return Some((crate::core::BimElementKind::Run, id));
        }

        // 3. Walls
        let mut best_wall: Option<(f32, usize)> = None;
        for w in &bim_project.walls {
            if !self.visibility_graphics.bim.show_walls {
                continue;
            }
            let s0 = self.world_to_screen(rect, [w.start.0, w.start.1]);
            let s1 = self.world_to_screen(rect, [w.end.0, w.end.1]);
            if !rect.expand(30.0).contains(s0) && !rect.expand(30.0).contains(s1) {
                continue;
            }
            let d = seg_dist(pos, s0, s1);
            if d <= 12.0 && best_wall.is_none_or(|(bd, _)| d < bd) {
                best_wall = Some((d, w.id));
            }
        }
        if let Some((_, id)) = best_wall {
            return Some((crate::core::BimElementKind::Wall, id));
        }

        // 4. Isolated Footings
        let mut best_ft: Option<(f32, usize)> = None;
        for f in &bim_project.footings {
            if !self.visibility_graphics.bim.show_footings {
                continue;
            }
            let sp = self.world_to_screen(rect, [f.pos.0, f.pos.1]);
            if !rect.expand(24.0).contains(sp) {
                continue;
            }
            let d = pos.distance(sp);
            if d <= 16.0 && best_ft.is_none_or(|(bd, _)| d < bd) {
                best_ft = Some((d, f.id));
            }
        }
        if let Some((_, id)) = best_ft {
            return Some((crate::core::BimElementKind::Footing, id));
        }

        // 5. Floor Slabs / Roofs (reverse order prefers top-most/latest slab)
        for sl in bim_project.slabs.iter().rev() {
            if !self.visibility_graphics.bim.show_slabs || sl.boundary.len() < 3 {
                continue;
            }
            let pts: Vec<Pos2> = sl
                .boundary
                .iter()
                .map(|p| self.world_to_screen(rect, [p.0, p.1]))
                .collect();
            if point_in_poly(pos, &pts) {
                return Some((crate::core::BimElementKind::Slab, sl.id));
            }
        }
        None
    }

    /// Projects local active-building `(x_mm, y_mm, elev_m)` onto Earth 3D applying active heading rotation cleanly.
    pub fn project_active_bim_mm(
        &self,
        xf: &GlobeScreenTransform,
        x_mm: f64,
        y_mm: f64,
        elev_m: f64,
        lift_scale: f64,
    ) -> Option<Pos2> {
        let heading = self
            .active_world_project_rel_path
            .as_deref()
            .and_then(|r| self.world_index.get(r))
            .map(|b| b.heading_deg)
            .unwrap_or(0.0);
        let (rx_mm, ry_mm) = if heading.abs() > 1e-3 {
            let rad = heading.to_radians();
            let (s, c) = (rad.sin(), rad.cos());
            (x_mm * c - y_mm * s, x_mm * s + y_mm * c)
        } else {
            (x_mm, y_mm)
        };
        let ll = SlippyMapState::world_mm_to_lat_lon(self.ground_origin_lat_lon, [rx_mm, ry_mm]);
        let relief = self.local_site_relief_m(ll.0, ll.1);
        xf.project_lat_lon_elev(ll.0, ll.1, relief + elev_m * lift_scale)
            .and_then(|(p, _, vis)| if vis { Some(p) } else { None })
    }

    /// Computes conservative `(min_lat, max_lat, min_lon, max_lon)` visible across `xform.rect`.
    pub fn visible_geo_bbox(&self, xform: &GlobeScreenTransform) -> (f64, f64, f64, f64) {
        if self.world_map.zoom_level < 4.5 {
            return (-85.0, 85.0, -180.0, 180.0);
        }
        let mut min_lat = 85.0_f64;
        let mut max_lat = -85.0_f64;
        let mut min_lon = 180.0_f64;
        let mut max_lon = -180.0_f64;
        let mut hits = 0usize;
        for gy in 0..=4 {
            let fy = gy as f32 * 0.25;
            for gx in 0..=4 {
                let fx = gx as f32 * 0.25;
                let sp = Pos2::new(
                    xform.rect.min.x + xform.rect.width() * fx,
                    xform.rect.min.y + xform.rect.height() * fy,
                );
                let (la, lo, hit) = xform.screen_to_lat_lon(sp);
                if hit {
                    hits += 1;
                    min_lat = min_lat.min(la);
                    max_lat = max_lat.max(la);
                    min_lon = min_lon.min(lo);
                    max_lon = max_lon.max(lo);
                }
            }
        }
        if hits < 6 || (max_lon - min_lon) > 160.0 {
            return (-85.0, 85.0, -180.0, 180.0);
        }
        let pad = if self.world_map.zoom_level < 10.0 { 0.35 } else { 0.04 };
        (
            (min_lat - pad).clamp(-85.0, 85.0),
            (max_lat + pad).clamp(-85.0, 85.0),
            min_lon - pad,
            max_lon + pad,
        )
    }

    pub fn pick_world_building_or_cluster_at_screen(
        &self,
        pos: Pos2,
        rect: Rect,
    ) -> Option<WorldPickOutcome> {
        if self.world_index.buildings.is_empty() || !rect.contains(pos) {
            return None;
        }
        let xf = self.last_globe_xform.as_ref()?;
        let (min_lat, max_lat, min_lon, max_lon) = self.visible_geo_bbox(xf);

        if self.world_map.zoom_level < 8.5 {
            let clusters = self.world_index.query_clusters(
                min_lat,
                max_lat,
                min_lon,
                max_lon,
                self.world_map.zoom_level,
            );
            for cl in clusters {
                if let Some((sp, _, true)) = xf.project_lat_lon_elev(cl.lat, cl.lon, 0.0) {
                    if pos.distance(sp) <= 20.0 {
                        if cl.count == 1 {
                            return Some(WorldPickOutcome::HydrateBuilding(cl.primary_rel_path));
                        } else {
                            return Some(WorldPickOutcome::FlyToCluster {
                                lat: cl.lat,
                                lon: cl.lon,
                                label: cl.label,
                            });
                        }
                    }
                }
            }
            return None;
        }

        let lift_scale = if self.world_map.zoom_level < 14.5 { 6.0 } else { 1.0 };
        let point_in_poly = |pt: Pos2, poly: &[Pos2]| -> bool {
            if poly.len() < 3 {
                return false;
            }
            let mut inside = false;
            let mut j = poly.len() - 1;
            for i in 0..poly.len() {
                let pi = poly[i];
                let pj = poly[j];
                if ((pi.y > pt.y) != (pj.y > pt.y))
                    && (pt.x < (pj.x - pi.x) * (pt.y - pi.y) / ((pj.y - pi.y) + 1e-6) + pi.x)
                {
                    inside = !inside;
                }
                j = i;
            }
            inside
        };

        let visible = self.world_index.query_visible_indices(
            min_lat,
            max_lat,
            min_lon,
            max_lon,
            xf.center_lat_deg,
            xf.center_lon_deg,
            450,
        );
        for idx in visible {
            let b = &self.world_index.buildings[idx];
            if self.active_world_project_rel_path.as_deref() == Some(b.rel_path.as_str()) {
                continue;
            }
            let hull_mm = b.rotated_footprint_world_mm();
            let mut base_pts = Vec::with_capacity(hull_mm.len());
            let mut roof_pts = Vec::with_capacity(hull_mm.len());
            let base_elev = self.local_site_relief_m(b.lat, b.lon);
            let top_elev = base_elev + b.total_height_m * lift_scale;
            let mut ok = true;
            for pt_mm in &hull_mm {
                let ll = SlippyMapState::world_mm_to_lat_lon((b.lat, b.lon), *pt_mm);
                if let (Some((bp, _, true)), Some((tp, _, true))) = (
                    xf.project_lat_lon_elev(ll.0, ll.1, base_elev),
                    xf.project_lat_lon_elev(ll.0, ll.1, top_elev),
                ) {
                    base_pts.push(bp);
                    roof_pts.push(tp);
                } else {
                    ok = false;
                    break;
                }
            }
            if !ok || roof_pts.len() < 3 {
                continue;
            }
            if point_in_poly(pos, &roof_pts) {
                return Some(WorldPickOutcome::HydrateBuilding(b.rel_path.clone()));
            }
            for i in 0..base_pts.len() {
                let ni = (i + 1) % base_pts.len();
                if point_in_poly(pos, &[base_pts[i], base_pts[ni], roof_pts[ni], roof_pts[i]]) {
                    return Some(WorldPickOutcome::HydrateBuilding(b.rel_path.clone()));
                }
            }
        }
        None
    }

}
