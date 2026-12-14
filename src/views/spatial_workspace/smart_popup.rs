//! Embedded Smart Element Inspector, KPI strips, 2D RC/SBE/Footing/Slab previews, and colorbar legend.

use super::*;
use egui::{Align, Color32, CornerRadius, Frame, Layout, Margin, Rect, RichText, Stroke, Ui, Vec2};

use crate::core::{
    compute_site_environmental_coupling, BimCommand, BimElementKind, BimProject,
};
use crate::icons::{self, AppIcon};
use crate::models::{DatabaseComponent, NavigationPillar, ProjectItem, StructuralMember};
use crate::theme::MacTheme;
use crate::views::{AiAssistantView, BuildView, UniversalCanvasState};

impl SpatialWorkspaceState {
    /// Renders the Smart Element Inspector directly INSIDE the unified Dynamic Island
    /// using the shared Layer-2 frosted tray frame (`theme.ribbon_tray_fill()`, flush to `cap_w`).
    #[allow(clippy::too_many_arguments)]
    #[allow(dead_code)]
    pub(super) fn render_embedded_smart_inspector_in_island(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        target: SmartSelectionTarget,
        cap_w: f32,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
        ai_assistant: &mut AiAssistantView,
        members: &[StructuralMember],
        projects: &[ProjectItem],
        db_components: &mut Vec<DatabaseComponent>,
    ) -> SpatialHudActions {
        let deck_w = cap_w.max(165.0);
        let iw = (deck_w - 17.6).max(145.0);
        Self::layer2_frosted_tray_frame(theme)
            .show(ui, |ui| {
                self.render_embedded_smart_inspector_contents(
                    ui,
                    theme,
                    target,
                    iw,
                    universal_canvas,
                    build_view,
                    ai_assistant,
                    members,
                    projects,
                    db_components,
                )
            })
            .inner
    }

    /// Frameless inner body of the Smart Element Inspector for embedding inside either
    /// `render_embedded_smart_inspector_in_island` or the `Properties` split pane without double borders.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_embedded_smart_inspector_contents(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        target: SmartSelectionTarget,
        inner_w: f32,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
        ai_assistant: &mut AiAssistantView,
        members: &[StructuralMember],
        projects: &[ProjectItem],
        db_components: &mut Vec<DatabaseComponent>,
    ) -> SpatialHudActions {
        let mut actions = SpatialHudActions::default();

        // Sync editable draft inputs lazily when selection changes
        if self.last_loaded_target != Some(target) {
            self.sync_edit_draft_from_target(target, &build_view.bim_bus.project);
            if let SmartSelectionTarget::SketchEntity(eid) = target {
                if let Some((_, _, _, _, _, col, sw)) = universal_canvas.entity_summary(eid) {
                    self.sketch_edit_color = col;
                    self.sketch_edit_width = sw;
                }
            }
            self.last_loaded_target = Some(target);
        }

        let mut close_popup = false;
        let iw = inner_w.max(145.0);
        ui.set_width(iw);
        ui.set_max_width(iw);
        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);

        // Header bar with element identity, Pin toggle, and Close button (Layer-2 Liquid Glass chrome)
        let (title, subtitle, elem_icon) =
            Self::describe_target(target, &build_view.bim_bus.project);
        ui.horizontal(|ui| {
            ui.set_width(iw);
            ui.set_max_width(iw);
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
            icons::icon_label(
                ui,
                elem_icon,
                14.0,
                theme.accent_blue,
                &title,
                12.0,
                theme.text_primary,
                true,
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if Self::glass_icon_button(
                    ui,
                    theme,
                    AppIcon::Close,
                    false,
                    theme.text_secondary,
                    "Close inspector (Esc)",
                )
                .clicked()
                {
                    close_popup = true;
                }
                if Self::glass_pill_button(
                    ui,
                    theme,
                    Some(AppIcon::MapPin),
                    if self.popup_pinned { "Pinned" } else { "Pin" },
                    self.popup_pinned,
                    theme.accent_blue,
                    "Pin inspector open inside Dynamic Island across canvas clicks",
                )
                .clicked()
                {
                    self.popup_pinned = !self.popup_pinned;
                }
            });
        });
        ui.label(RichText::new(subtitle).size(10.2).color(theme.text_secondary));
        ui.add_space(4.0);

        // Context Tab Switcher (Props | Calc | 5D/6D | Ask AI) using Layer-2 Liquid Glass pills
        if !matches!(
            target,
            SmartSelectionTarget::EarthSite { .. } | SmartSelectionTarget::SketchEntity(_)
        ) {
            ui.horizontal_wrapped(|ui| {
                for tab in [
                    SmartPopupTab::Properties,
                    SmartPopupTab::Calculations,
                    SmartPopupTab::Lifecycle5D6D,
                    SmartPopupTab::AskAi,
                ] {
                    let active = self.popup_tab == tab;
                    if Self::glass_pill_button(
                        ui,
                        theme,
                        None,
                        tab.label(),
                        active,
                        theme.accent_blue,
                        &format!("Switch Smart Inspector tab to {}", tab.label()),
                    )
                    .clicked()
                    {
                        self.popup_tab = tab;
                    }
                }
            });
            ui.add_space(4.0);
        }

        ui.separator();
        ui.add_space(4.0);

        let locked_bim_kind = match target {
            SmartSelectionTarget::Column(_) => Some(BimElementKind::Column),
            SmartSelectionTarget::Beam(_) => Some(BimElementKind::Run),
            SmartSelectionTarget::Wall(_) => Some(BimElementKind::Wall),
            SmartSelectionTarget::Slab(_) => Some(BimElementKind::Slab),
            SmartSelectionTarget::Footing(_) => Some(BimElementKind::Footing),
            _ => None,
        };
        let locked_cad_layer = match target {
            SmartSelectionTarget::SketchEntity(eid) => universal_canvas
                .entities
                .iter()
                .find(|e| e.id == eid)
                .map(|e| e.layer_id.clone()),
            _ => None,
        };
        let is_locked = locked_bim_kind
            .is_some_and(|k| universal_canvas.visibility_graphics.bim.is_bim_kind_locked(k))
            || locked_cad_layer
                .as_deref()
                .is_some_and(|lid| universal_canvas.visibility_graphics.is_cad_layer_locked(lid));
        if is_locked {
            Frame::new()
                .fill(theme.accent_orange.gamma_multiply(0.16))
                .corner_radius(CornerRadius::same(7))
                .stroke(Stroke::new(1.0, theme.accent_orange.gamma_multiply(0.45)))
                .inner_margin(Margin::symmetric(8, 4))
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        icons::icon_label(
                            ui,
                            AppIcon::Lock,
                            12.0,
                            theme.accent_orange,
                            "Locked Layer / Category — resize & delete disabled",
                            9.5,
                            theme.text_primary,
                            true,
                        );
                        if Self::glass_pill_button(
                            ui,
                            theme,
                            Some(AppIcon::Unlock),
                            "Unlock",
                            false,
                            theme.accent_orange,
                            "Unlock this category / layer in Layers / VG",
                        )
                        .clicked()
                        {
                            if let Some(k) = locked_bim_kind {
                                universal_canvas
                                    .visibility_graphics
                                    .bim
                                    .set_bim_kind_locked(k, false);
                            }
                            if let Some(ref lid) = locked_cad_layer {
                                universal_canvas
                                    .visibility_graphics
                                    .set_cad_layer_locked(lid, false);
                            }
                        }
                    });
                });
            ui.add_space(4.0);
        }

        let lock_edits = is_locked
            && (self.popup_tab == SmartPopupTab::Properties
                || matches!(target, SmartSelectionTarget::SketchEntity(_)));
        let body_actions = ui
            .add_enabled_ui(!lock_edits, |ui| {
                self.render_smart_popup_body(
                    ui,
                    theme,
                    target,
                    universal_canvas,
                    build_view,
                    ai_assistant,
                    members,
                    projects,
                    db_components,
                )
            })
            .inner;
        actions.merge(body_actions);

        if close_popup {
            self.selected_target = None;
            self.popup_pinned = false;
            universal_canvas.highlighted_bim_element = None;
            universal_canvas.last_picked_earth_lat_lon = None;
        }

        actions
    }

    pub(super) fn sync_edit_draft_from_target(&mut self, target: SmartSelectionTarget, project: &BimProject) {
        match target {
            SmartSelectionTarget::Column(id) => {
                if let Some(c) = project.columns.iter().find(|c| c.id == id) {
                    self.edit_width_mm = c.width_mm;
                    self.edit_depth_mm = c.depth_mm;
                    self.edit_rot_deg = c.rotation_deg;
                    self.edit_profile_name = c.profile_name.clone();
                }
            }
            SmartSelectionTarget::Beam(id) => {
                if let Some(r) = project.runs.iter().find(|r| r.id == id) {
                    self.edit_width_mm = r.width_mm;
                    self.edit_depth_mm = r.depth_mm;
                    self.edit_profile_name = r.profile_name.clone();
                }
            }
            SmartSelectionTarget::Footing(id) => {
                if let Some(f) = project.footings.iter().find(|f| f.id == id) {
                    self.edit_width_mm = f.width_mm;
                    self.edit_length_mm = f.length_mm;
                    self.edit_thickness_mm = f.thickness_mm;
                }
            }
            SmartSelectionTarget::Wall(id) => {
                if let Some(w) = project.walls.iter().find(|w| w.id == id) {
                    self.edit_thickness_mm = w.thickness_mm;
                    self.edit_is_structural = w.is_structural;
                }
            }
            _ => {}
        }
    }

    pub(super) fn describe_target(
        target: SmartSelectionTarget,
        project: &BimProject,
    ) -> (String, String, AppIcon) {
        match target {
            SmartSelectionTarget::Column(id) => {
                if let Some(c) = project.columns.iter().find(|c| c.id == id) {
                    let z0 = project.level_elevation(c.base_level_id) / 1000.0;
                    let z1 = project.level_elevation(c.top_level_id) / 1000.0;
                    (
                        c.name.clone(),
                        format!(
                            "Column • {:.0}x{:.0} mm • Elev {:.1}m -> {:.1}m",
                            c.width_mm, c.depth_mm, z0, z1
                        ),
                        AppIcon::Column,
                    )
                } else {
                    (format!("Column #{id}"), "Removed or missing".to_string(), AppIcon::Column)
                }
            }
            SmartSelectionTarget::Beam(id) => {
                if let Some(r) = project.runs.iter().find(|r| r.id == id) {
                    (
                        r.name.clone(),
                        format!(
                            "Beam/Run • L={:.2}m • {:.0}x{:.0} mm",
                            r.start.dist(r.end) * 0.001,
                            r.width_mm,
                            r.depth_mm
                        ),
                        AppIcon::Beam,
                    )
                } else {
                    (format!("Beam #{id}"), "Removed or missing".to_string(), AppIcon::Beam)
                }
            }
            SmartSelectionTarget::Wall(id) => {
                if let Some(w) = project.walls.iter().find(|w| w.id == id) {
                    (
                        w.name.clone(),
                        format!(
                            "Wall • L={:.2}m • t={:.0} mm • {} opening(s)",
                            w.length_mm() * 0.001,
                            w.thickness_mm,
                            w.openings.len()
                        ),
                        AppIcon::Wall,
                    )
                } else {
                    (format!("Wall #{id}"), "Removed or missing".to_string(), AppIcon::Wall)
                }
            }
            SmartSelectionTarget::Footing(id) => {
                if let Some(f) = project.footings.iter().find(|f| f.id == id) {
                    (
                        f.name.clone(),
                        format!(
                            "Isolated Footing • {:.0}x{:.0}x{:.0} mm",
                            f.width_mm, f.length_mm, f.thickness_mm
                        ),
                        AppIcon::Slab,
                    )
                } else {
                    (format!("Footing #{id}"), "Removed or missing".to_string(), AppIcon::Slab)
                }
            }
            SmartSelectionTarget::Slab(id) => {
                if let Some(s) = project.slabs.iter().find(|s| s.id == id) {
                    (
                        s.name.clone(),
                        format!(
                            "Structural {} • t={:.0} mm • {} opening(s)",
                            if s.is_roof { "Roof" } else { "Slab" },
                            s.thickness_mm,
                            s.openings.len()
                        ),
                        AppIcon::Slab,
                    )
                } else {
                    (format!("Slab #{id}"), "Removed or missing".to_string(), AppIcon::Slab)
                }
            }
            SmartSelectionTarget::SketchEntity(id) => (
                format!("CAD Sketch #{id}"),
                "2D Vector Annotation Entity".to_string(),
                AppIcon::Pencil,
            ),
            SmartSelectionTarget::EarthSite { lat, lon } => (
                "Earth Site Location".to_string(),
                format!("WGS84 Lat {:.4}°, Lon {:.4}°", lat, lon),
                AppIcon::Globe,
            ),
        }
    }

    /// Renders the interactive Earth Site Location inspector & build actions cleanly inside Dynamic Island
    /// using the shared Layer-2 frosted tray frame flush to `panel_w`.
    #[allow(clippy::too_many_arguments)]
    #[allow(dead_code)]
    pub(super) fn render_earth_site_inspector_strip(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        lat: f64,
        lon: f64,
        panel_w: f32,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
    ) -> SpatialHudActions {
        let deck_w = panel_w.max(165.0);
        let sw = (deck_w - 17.6).max(145.0);
        Self::layer2_frosted_tray_frame(theme)
            .show(ui, |ui| {
                self.render_earth_site_inspector_inner(
                    ui,
                    theme,
                    lat,
                    lon,
                    sw,
                    universal_canvas,
                    build_view,
                )
            })
            .inner
    }

    /// Frameless inner Earth Site Location inspector body for embedding inside `Properties`.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_earth_site_inspector_inner(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        lat: f64,
        lon: f64,
        inner_w: f32,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
    ) -> SpatialHudActions {
        let mut actions = SpatialHudActions::default();
        let picked_site =
            compute_site_environmental_coupling(lat, lon, &universal_canvas.earth_world);

        let sw = inner_w.max(145.0);
        ui.set_width(sw);
        ui.set_max_width(sw);
        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
        ui.horizontal(|ui| {
            ui.set_width(sw);
            ui.set_max_width(sw);
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
            icons::icon_label(
                ui,
                AppIcon::Globe,
                13.0,
                theme.accent_blue,
                format!("Earth Site Location ({lat:.4}°, {lon:.4}°)"),
                11.0,
                theme.text_primary,
                true,
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if Self::glass_icon_button(
                    ui,
                    theme,
                    AppIcon::Close,
                    false,
                    theme.text_secondary,
                    "Dismiss Earth Site Location",
                )
                .clicked()
                {
                    self.selected_target = None;
                    universal_canvas.last_picked_earth_lat_lon = None;
                }
            });
        });
        ui.add_space(3.0);
        ui.horizontal_wrapped(|ui| {
            icons::pill_badge(
                ui,
                AppIcon::MapPin,
                format!("Elev {:+.1} m", picked_site.elevation_m),
                theme.accent_blue,
            );
            icons::pill_badge(
                ui,
                AppIcon::Bolt,
                format!(
                    "Ss {:.2}g / S1 {:.2}g",
                    picked_site.seismic_pga_ss_g, picked_site.seismic_pga_s1_g
                ),
                theme.accent_orange,
            );
            icons::pill_badge(
                ui,
                AppIcon::Globe,
                format!("Wind {:.1} m/s", picked_site.design_wind_ms),
                theme.accent_blue,
            );
            icons::pill_badge(
                ui,
                AppIcon::AlertTriangle,
                format!("Flood {:.0}%", picked_site.flood_risk_index * 100.0),
                if picked_site.flood_risk_index > 0.55 {
                    theme.accent_red
                } else {
                    theme.accent_green
                },
            );
            ui.label(
                RichText::new(&picked_site.recommended_soil_class)
                    .size(9.8)
                    .color(theme.text_secondary),
            );
        });
        ui.label(
            RichText::new(picked_site.foundation_advisory)
                .size(9.6)
                .color(theme.text_muted),
        );
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            if icons::icon_button(
                ui,
                AppIcon::MapPin,
                "Anchor Site Here",
                9.8,
                Color32::WHITE,
                theme.accent_blue,
                Stroke::NONE,
                CornerRadius::same(7),
                Vec2::new(0.0, 22.0),
            )
            .clicked()
            {
                universal_canvas.ground_origin_lat_lon = (lat, lon);
                universal_canvas.ground_origin_anchored = true;
                universal_canvas
                    .earth_world
                    .start_fly_to(&universal_canvas.world_map, lat, lon, 16.5, "Anchored Site");
                self.push_trace(format!("Site anchored @ {lat:.3}°, {lon:.3}°"), true);
            }
            if icons::icon_button(
                ui,
                AppIcon::Column,
                "Build Here (Earth 3D)",
                9.8,
                Color32::WHITE,
                theme.accent_green,
                Stroke::NONE,
                CornerRadius::same(7),
                Vec2::new(0.0, 22.0),
            )
            .clicked()
            {
                universal_canvas.ground_origin_lat_lon = (lat, lon);
                universal_canvas.ground_origin_anchored = true;
                let _ = SpatialManualTool::Column.apply(self, universal_canvas, build_view);
                actions.anchor_and_build_site = Some((lat, lon));
                self.push_trace(format!("Anchored & Ready on Earth 3D @ {lat:.3}°, {lon:.3}°"), true);
            }
            if icons::icon_button(
                ui,
                AppIcon::Grid,
                "Build 3x2 Portal",
                9.8,
                Color32::WHITE,
                theme.accent_orange,
                Stroke::NONE,
                CornerRadius::same(7),
                Vec2::new(0.0, 22.0),
            )
            .clicked()
            {
                universal_canvas.ground_origin_lat_lon = (lat, lon);
                universal_canvas.ground_origin_anchored = true;
                if let Ok(msg) = build_view
                    .bim_bus
                    .execute_natural_language("portal 3x2 @6m 2floors")
                {
                    self.active_canvas_mode = SpatialCanvasMode::EarthGlobe;
                    universal_canvas.globe_mode = true;
                    universal_canvas.earth_world.camera.tilt_deg = 42.0;
                    universal_canvas.earth_world.start_fly_to(
                        &universal_canvas.world_map,
                        lat,
                        lon,
                        18.2,
                        "Earth 3D Portal",
                    );
                    actions.sync_fem_and_earth = true;
                    actions.fit_camera = true;
                    self.push_trace(msg, true);
                }
            }
            if !build_view.bim_bus.project.is_empty()
                && icons::icon_button(
                    ui,
                    AppIcon::ZoomFit,
                    "Focus Building",
                    9.8,
                    Color32::WHITE,
                    theme.accent_blue,
                    Stroke::NONE,
                    CornerRadius::same(7),
                    Vec2::new(0.0, 22.0),
                )
                .clicked()
            {
                universal_canvas.earth_world.camera.tilt_deg = 42.0;
                universal_canvas.earth_world.start_fly_to(
                    &universal_canvas.world_map,
                    universal_canvas.ground_origin_lat_lon.0,
                    universal_canvas.ground_origin_lat_lon.1,
                    18.2,
                    "Site Focus",
                );
                actions.fit_camera = true;
                self.push_trace("Focused Earth 3D Building Site", true);
            }
            if icons::icon_button(
                ui,
                AppIcon::Bolt,
                "Sync Site Seismic",
                9.8,
                theme.accent_orange,
                theme.bg_card,
                Stroke::new(0.9, theme.accent_orange.gamma_multiply(0.45)),
                CornerRadius::same(7),
                Vec2::new(0.0, 22.0),
            )
            .clicked()
            {
                universal_canvas.ground_origin_lat_lon = (lat, lon);
                universal_canvas.ground_origin_anchored = true;
                actions.apply_site_seismic = true;
                self.push_trace(
                    format!("Synced Earth Site Ss={:.2}g, Wind={:.0} m/s", picked_site.seismic_pga_ss_g, picked_site.design_wind_ms),
                    true,
                );
            }
        });
        actions
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_smart_popup_body(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        target: SmartSelectionTarget,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
        ai_assistant: &mut AiAssistantView,
        members: &[StructuralMember],
        projects: &[ProjectItem],
        db_components: &mut Vec<DatabaseComponent>,
    ) -> SpatialHudActions {
        let mut actions = SpatialHudActions::default();
        let site = universal_canvas.active_site_coupling();

        match target {
            SmartSelectionTarget::EarthSite { lat, lon } => {
                let picked_site =
                    compute_site_environmental_coupling(lat, lon, &universal_canvas.earth_world);
                Self::render_kv_row(
                    ui,
                    theme,
                    "Ground Elevation",
                    &format!("{:+.1} m ASL", picked_site.elevation_m),
                    theme.text_primary,
                );
                Self::render_kv_row(
                    ui,
                    theme,
                    "Seismic Hazard (Ss / S1)",
                    &format!(
                        "{:.2}g / {:.2}g",
                        picked_site.seismic_pga_ss_g, picked_site.seismic_pga_s1_g
                    ),
                    theme.accent_orange,
                );
                Self::render_kv_row(
                    ui,
                    theme,
                    "Design Wind Speed",
                    &format!("{:.1} m/s", picked_site.design_wind_ms),
                    theme.accent_blue,
                );
                Self::render_kv_row(
                    ui,
                    theme,
                    "Flood Risk Index",
                    &format!("{:.0}%", picked_site.flood_risk_index * 100.0),
                    if picked_site.flood_risk_index > 0.55 {
                        theme.accent_red
                    } else {
                        theme.accent_green
                    },
                );
                Self::render_kv_row(
                    ui,
                    theme,
                    "Soil / Foundation",
                    &picked_site.recommended_soil_class,
                    theme.text_secondary,
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new(picked_site.foundation_advisory)
                        .size(10.0)
                        .color(theme.text_muted),
                );
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    if icons::icon_button(
                        ui,
                        AppIcon::MapPin,
                        "Anchor Site Here",
                        10.5,
                        Color32::WHITE,
                        theme.accent_blue,
                        Stroke::NONE,
                        CornerRadius::same(7),
                        Vec2::new(0.0, 26.0),
                    )
                    .clicked()
                    {
                        universal_canvas.ground_origin_lat_lon = (lat, lon);
                        universal_canvas.ground_origin_anchored = true;
                        universal_canvas
                            .earth_world
                            .start_fly_to(&universal_canvas.world_map, lat, lon, 16.5, "Anchored Site");
                        self.push_trace(format!("Site anchored @ {lat:.3}°, {lon:.3}°"), true);
                    }
                    if icons::icon_button(
                        ui,
                        AppIcon::Column,
                        "Build Here (Earth 3D)",
                        10.5,
                        Color32::WHITE,
                        theme.accent_green,
                        Stroke::NONE,
                        CornerRadius::same(7),
                        Vec2::new(0.0, 26.0),
                    )
                    .on_hover_text("Anchor BIM Origin at this Earth site and build directly on Earth 3D")
                    .clicked()
                    {
                        universal_canvas.ground_origin_lat_lon = (lat, lon);
                        universal_canvas.ground_origin_anchored = true;
                        let _ = SpatialManualTool::Column.apply(self, universal_canvas, build_view);
                        actions.anchor_and_build_site = Some((lat, lon));
                        self.push_trace(
                            format!("Anchored & Ready on Earth 3D @ {lat:.3}°, {lon:.3}°"),
                            true,
                        );
                    }
                    if icons::icon_button(
                        ui,
                        AppIcon::Grid,
                        "Build 3x2 Portal",
                        10.5,
                        Color32::WHITE,
                        theme.accent_orange,
                        Stroke::NONE,
                        CornerRadius::same(7),
                        Vec2::new(0.0, 26.0),
                    )
                    .clicked()
                    {
                        universal_canvas.ground_origin_lat_lon = (lat, lon);
                        universal_canvas.ground_origin_anchored = true;
                        if let Ok(msg) = build_view
                            .bim_bus
                            .execute_natural_language("portal 3x2 @6m 2floors")
                        {
                            self.active_canvas_mode = SpatialCanvasMode::EarthGlobe;
                            universal_canvas.globe_mode = true;
                            universal_canvas.earth_world.camera.tilt_deg = 42.0;
                            universal_canvas.earth_world.start_fly_to(
                                &universal_canvas.world_map,
                                lat,
                                lon,
                                18.2,
                                "Earth 3D Portal",
                            );
                            actions.sync_fem_and_earth = true;
                            actions.fit_camera = true;
                            self.push_trace(msg, true);
                        }
                    }
                    if !build_view.bim_bus.project.is_empty()
                        && icons::icon_button(
                            ui,
                            AppIcon::ZoomFit,
                            "Focus Building",
                            10.5,
                            Color32::WHITE,
                            theme.accent_blue,
                            Stroke::NONE,
                            CornerRadius::same(7),
                            Vec2::new(0.0, 26.0),
                        )
                        .on_hover_text("Focus Earth 3D camera onto active structural model")
                        .clicked()
                    {
                        universal_canvas.earth_world.camera.tilt_deg = 42.0;
                        universal_canvas.earth_world.start_fly_to(
                            &universal_canvas.world_map,
                            universal_canvas.ground_origin_lat_lon.0,
                            universal_canvas.ground_origin_lat_lon.1,
                            18.2,
                            "Site Focus",
                        );
                        actions.fit_camera = true;
                        self.push_trace("Focused Earth 3D Building Site", true);
                    }
                    if icons::icon_button(
                        ui,
                        AppIcon::Bolt,
                        "Sync Site Seismic",
                        10.5,
                        theme.accent_orange,
                        theme.bg_card,
                        Stroke::new(1.0, theme.accent_orange.gamma_multiply(0.45)),
                        CornerRadius::same(7),
                        Vec2::new(0.0, 26.0),
                    )
                    .on_hover_text("Apply local seismic Ss/S1 & design wind speed from this coordinate to FEM design")
                    .clicked()
                    {
                        universal_canvas.ground_origin_lat_lon = (lat, lon);
                        universal_canvas.ground_origin_anchored = true;
                        actions.apply_site_seismic = true;
                        self.push_trace(
                            format!("Synced Earth Site Ss={:.2}g, Wind={:.0} m/s", picked_site.seismic_pga_ss_g, picked_site.design_wind_ms),
                            true,
                        );
                    }
                });
            }
            SmartSelectionTarget::SketchEntity(id) => {
                if let Some((kind_lbl, len_m, area_m2, rad_m, detail, _, _)) =
                    universal_canvas.entity_summary(id)
                {
                    Self::render_kv_row(ui, theme, "Entity Type", kind_lbl, theme.accent_blue);
                    Self::render_kv_row(ui, theme, "Geometry", &detail, theme.text_primary);
                    let cur_layer = universal_canvas
                        .entities
                        .iter()
                        .find(|e| e.id == id)
                        .map(|e| {
                            if e.layer_id.trim().is_empty() {
                                "0-Sketch".to_string()
                            } else {
                                e.layer_id.trim().to_string()
                            }
                        })
                        .unwrap_or_else(|| "0-Sketch".to_string());
                    Self::render_kv_row(ui, theme, "CAD Layer", &cur_layer, theme.accent_green);
                    let layer_choices: Vec<(String, String, [u8; 3])> = universal_canvas
                        .visibility_graphics
                        .cad_layers
                        .iter()
                        .filter(|l| !l.locked || l.id == cur_layer)
                        .map(|l| (l.id.clone(), l.name.clone(), l.color_rgb))
                        .collect();
                    let mut move_to_layer: Option<String> = None;
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("Layer:").size(10.0).color(theme.text_secondary));
                        for (lid, lname, rgb) in layer_choices {
                            let is_cur = lid == cur_layer;
                            let sw = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                            if ui
                                .add(
                                    egui::Button::new(RichText::new(&lname).size(9.5).color(if is_cur {
                                        Color32::WHITE
                                    } else {
                                        theme.text_primary
                                    }))
                                    .min_size(Vec2::new(0.0, 20.0))
                                    .fill(if is_cur {
                                        theme.accent_green
                                    } else {
                                        theme.bg_card
                                    })
                                    .stroke(Stroke::new(1.0, sw.gamma_multiply(0.85)))
                                    .corner_radius(CornerRadius::same(6)),
                                )
                                .clicked()
                                && !is_cur
                            {
                                move_to_layer = Some(lid);
                            }
                        }
                    });
                    if let Some(target_lid) = move_to_layer {
                        if universal_canvas.reassign_entity_layer(id, &target_lid) {
                            self.push_trace(format!("Moved CAD #{id} -> {target_lid}"), true);
                        }
                    }
                    if len_m > 0.001 {
                        Self::render_kv_row(
                            ui,
                            theme,
                            "Length / Perimeter",
                            &format!("{len_m:.3} m"),
                            theme.accent_green,
                        );
                    }
                    if area_m2 > 0.0001 {
                        Self::render_kv_row(
                            ui,
                            theme,
                            "Enclosed Area",
                            &format!("{area_m2:.2} m²"),
                            theme.accent_orange,
                        );
                    }
                    if rad_m > 0.0001 {
                        Self::render_kv_row(
                            ui,
                            theme,
                            "Radius",
                            &format!("{rad_m:.3} m"),
                            theme.text_secondary,
                        );
                    }
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Stroke (px):").size(10.5).color(theme.text_secondary));
                        ui.add(
                            egui::DragValue::new(&mut self.sketch_edit_width)
                                .range(0.8..=12.0)
                                .speed(0.1),
                        );
                    });
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("Color:").size(10.5).color(theme.text_secondary));
                        for (lbl, rgb) in [
                            ("Blue", [59, 130, 246]),
                            ("Green", [16, 185, 129]),
                            ("Orange", [249, 115, 22]),
                            ("Violet", [168, 85, 247]),
                        ] {
                            let active_c = self.sketch_edit_color == rgb;
                            let sw_col = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new(lbl).size(9.5).color(Color32::WHITE),
                                    )
                                    .min_size(Vec2::new(0.0, 21.0))
                                    .fill(sw_col)
                                    .stroke(if active_c {
                                        Stroke::new(1.5, Color32::WHITE)
                                    } else {
                                        Stroke::NONE
                                    })
                                    .corner_radius(CornerRadius::same(6)),
                                )
                                .clicked()
                            {
                                self.sketch_edit_color = rgb;
                            }
                        }
                    });
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        if icons::icon_button(
                            ui,
                            AppIcon::CheckCircle,
                            "Apply Style",
                            10.0,
                            Color32::WHITE,
                            theme.accent_green,
                            Stroke::NONE,
                            CornerRadius::same(7),
                            Vec2::new(0.0, 24.0),
                        )
                        .clicked()
                        && universal_canvas.update_entity_style(
                            id,
                            self.sketch_edit_color,
                            self.sketch_edit_width,
                        )
                        {
                            self.push_trace(format!("Updated 2D CAD #{id} style"), true);
                        }
                        if icons::icon_button(
                            ui,
                            AppIcon::Layers,
                            "Duplicate (+500mm)",
                            10.0,
                            theme.text_primary,
                            theme.bg_card,
                            Stroke::new(0.9, theme.border_subtle),
                            CornerRadius::same(7),
                            Vec2::new(0.0, 24.0),
                        )
                        .clicked()
                        {
                            if let Some(new_id) =
                                universal_canvas.duplicate_offset_entity(id, 500.0, 500.0)
                            {
                                self.selected_target = Some(SmartSelectionTarget::SketchEntity(new_id));
                                self.push_trace(format!("Duplicated CAD #{id} -> #{new_id}"), true);
                            }
                        }
                        if icons::icon_button(
                            ui,
                            AppIcon::Building,
                            "Promote to 3D BIM",
                            10.0,
                            Color32::WHITE,
                            theme.accent_blue,
                            Stroke::NONE,
                            CornerRadius::same(7),
                            Vec2::new(0.0, 24.0),
                        )
                        .clicked()
                        {
                            let (w, r, s) =
                                universal_canvas.promote_selection_to_bim(&mut build_view.bim_bus.project);
                            if w + r + s > 0 {
                                actions.sync_fem_and_earth = true;
                                self.push_trace(format!("Promoted +{w}W +{r}B +{s}S to BIM"), true);
                            }
                        }
                    });
                    ui.add_space(4.0);
                    if icons::icon_button(
                        ui,
                        AppIcon::Trash,
                        "Delete Entity (Undoable)",
                        10.0,
                        theme.accent_red,
                        theme.accent_red.gamma_multiply(0.12),
                        Stroke::new(0.9, theme.accent_red.gamma_multiply(0.45)),
                        CornerRadius::same(7),
                        Vec2::new(ui.available_width(), 24.0),
                    )
                    .clicked()
                    && universal_canvas.delete_entity_by_id(id)
                    {
                        self.selected_target = None;
                        self.push_trace(format!("Deleted 2D CAD entity #{id}"), true);
                    }
                } else {
                    Self::render_kv_row(
                        ui,
                        theme,
                        "Entity ID",
                        &format!("#{id} (Removed)"),
                        theme.text_muted,
                    );
                }
            }
            SmartSelectionTarget::Column(col_id) => {
                let col_opt = build_view
                    .bim_bus
                    .project
                    .columns
                    .iter()
                    .find(|c| c.id == col_id)
                    .cloned();
                let Some(col) = col_opt else {
                    ui.label("Column not found in active model.");
                    return actions;
                };
                let fem_id = universal_canvas
                    .earth_fem_cache
                    .fem_id(BimElementKind::Column, col_id)
                    .or_else(|| {
                        build_view
                            .bim_bus
                            .project
                            .fem_id_for_bim_element(BimElementKind::Column, col_id)
                    });
                let fem_member = fem_id.and_then(|fid| members.iter().find(|m| m.id == fid));
                let height_m = ((build_view.bim_bus.project.level_elevation(col.top_level_id)
                    - build_view.bim_bus.project.level_elevation(col.base_level_id))
                .abs()
                .max(3000.0))
                    * 0.001;

                self.render_structural_kpi_strip(ui, theme, fem_member);
                ui.add_space(4.0);
                Self::render_hosted_rc_section_preview(
                    ui,
                    theme,
                    &build_view.bim_bus.project,
                    col_id,
                    col.width_mm,
                    col.depth_mm,
                    true,
                    fem_member,
                );
                ui.add_space(6.0);

                match self.popup_tab {
                    SmartPopupTab::Properties => {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Width (mm):").size(11.0).color(theme.text_secondary));
                            ui.add(
                                egui::DragValue::new(&mut self.edit_width_mm)
                                    .range(150.0..=2000.0)
                                    .speed(10.0),
                            );
                        });
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Depth (mm):").size(11.0).color(theme.text_secondary));
                            ui.add(
                                egui::DragValue::new(&mut self.edit_depth_mm)
                                    .range(150.0..=2000.0)
                                    .speed(10.0),
                            );
                        });
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Rotation (°):").size(11.0).color(theme.text_secondary));
                            ui.add(
                                egui::DragValue::new(&mut self.edit_rot_deg)
                                    .range(-180.0..=180.0)
                                    .speed(5.0),
                            );
                        });
                        ui.add_space(4.0);
                        ui.horizontal_wrapped(|ui| {
                            for (lbl, w, d) in [
                                ("350x350", 350.0, 350.0),
                                ("400x400", 400.0, 400.0),
                                ("500x500", 500.0, 500.0),
                                ("600x600", 600.0, 600.0),
                            ] {
                                if ui
                                    .add(
                                        egui::Button::new(RichText::new(lbl).size(10.0))
                                            .corner_radius(CornerRadius::same(6)),
                                    )
                                    .clicked()
                                {
                                    self.edit_width_mm = w;
                                    self.edit_depth_mm = d;
                                    self.edit_profile_name = format!("RC {w:.0}x{d:.0}");
                                }
                            }
                        });
                        ui.add_space(6.0);
                        if icons::icon_button(
                            ui,
                            AppIcon::CheckCircle,
                            "Apply Column Resize",
                            11.0,
                            Color32::WHITE,
                            theme.accent_blue,
                            Stroke::NONE,
                            CornerRadius::same(8),
                            Vec2::new(ui.available_width(), 28.0),
                        )
                        .clicked()
                        {
                            let new_prof = format!("RC {:.0}x{:.0}", self.edit_width_mm, self.edit_depth_mm);
                            if let Ok(msg) = build_view.bim_bus.execute(BimCommand::ResizeColumn {
                                column_id: col_id,
                                width_mm: self.edit_width_mm,
                                depth_mm: self.edit_depth_mm,
                                rotation_deg: self.edit_rot_deg,
                                profile_name: new_prof,
                            }) {
                                actions.sync_fem_and_earth = true;
                                self.push_trace(msg, true);
                            }
                        }
                        ui.add_space(4.0);
                        if icons::icon_button(
                            ui,
                            AppIcon::Wrench,
                            "Auto-Size Element (DCR ≤ 85%)",
                            10.5,
                            theme.accent_green,
                            theme.accent_green.gamma_multiply(0.14),
                            Stroke::new(0.9, theme.accent_green.gamma_multiply(0.55)),
                            CornerRadius::same(8),
                            Vec2::new(ui.available_width(), 26.0),
                        )
                        .clicked()
                            && self.auto_size_selected_element(build_view).is_ok()
                        {
                            actions.sync_fem_and_earth = true;
                        }
                        ui.add_space(4.0);
                        if icons::icon_button(
                            ui,
                            AppIcon::Bolt,
                            "Simulate Failure (EigenFlow)",
                            10.5,
                            theme.accent_orange,
                            theme.accent_orange.gamma_multiply(0.14),
                            Stroke::new(0.9, theme.accent_orange.gamma_multiply(0.55)),
                            CornerRadius::same(8),
                            Vec2::new(ui.available_width(), 26.0),
                        )
                        .clicked()
                        {
                            actions.eigenflow_select_element = fem_id;
                            actions.run_eigenflow_studio = true;
                            universal_canvas.eigenflow_overlay_visible = true;
                            self.open_eigenflow_drawer(2);
                            self.push_trace(
                                format!("Simulating EigenFlow cascade on Column #{col_id}"),
                                true,
                            );
                        }
                        ui.add_space(4.0);
                        if universal_canvas.force_diagram_mode.is_active() {
                            self.render_member_force_station_inspector_card(
                                ui,
                                theme,
                                BimElementKind::Column,
                                col_id,
                                fem_id,
                                universal_canvas,
                                build_view,
                                &mut actions,
                            );
                            ui.add_space(4.0);
                        }
                        self.render_eigen_fusion_quick_retrofit_card(
                            ui,
                            theme,
                            BimElementKind::Column,
                            col_id,
                            universal_canvas,
                            build_view,
                            &mut actions,
                        );
                        self.render_3d_gizmo_nudge_controls(
                            ui,
                            theme,
                            col_id,
                            universal_canvas,
                            build_view,
                            &mut actions,
                        );
                        ui.add_space(4.0);
                        if icons::icon_button(
                            ui,
                            AppIcon::Trash,
                            "Delete Column (Undoable)",
                            10.5,
                            theme.accent_red,
                            theme.accent_red.gamma_multiply(0.12),
                            Stroke::new(0.9, theme.accent_red.gamma_multiply(0.45)),
                            CornerRadius::same(8),
                            Vec2::new(ui.available_width(), 26.0),
                        )
                        .clicked()
                        {
                            if let Ok(msg) = build_view.bim_bus.execute(BimCommand::DeleteElement {
                                element_id: col_id,
                            }) {
                                actions.sync_fem_and_earth = true;
                                self.selected_target = None;
                                universal_canvas.highlighted_bim_element = None;
                                self.push_trace(msg, true);
                            }
                        }
                    }
                    SmartPopupTab::Calculations => {
                        let force_kn = fem_member.map(|m| m.force_kn).unwrap_or(-420.0);
                        let cap_kn = fem_member.map(|m| m.capacity_kn).unwrap_or(1450.0);
                        let my_knm = fem_member.map(|m| m.moment_my_knm).unwrap_or(0.0);
                        let mz_knm = fem_member.map(|m| m.moment_mz_knm).unwrap_or(0.0);
                        let vy_kn = fem_member.map(|m| m.shear_vy_kn).unwrap_or(0.0);
                        let util = fem_member.map(|m| m.utilization).unwrap_or(0.29);
                        let dcr_pmv = fem_member.map(|m| m.dcr_interaction).unwrap_or(util);
                        let eigengate = fem_member.map(|m| m.eigengate).unwrap_or(0.90);
                        let ci = fem_member.map(|m| m.ci).unwrap_or(0.10);
                        let svd_m = fem_member.map(|m| m.svd_margin).unwrap_or(0.95);
                        let r_min_mm = (col.width_mm.min(col.depth_mm) * 0.289).max(1.0);
                        let slenderness = (height_m * 1000.0) / r_min_mm;

                        Self::render_kv_row(
                            ui,
                            theme,
                            "Axial Load (Pu)",
                            &format!("{:.1} kN", force_kn),
                            theme.accent_blue,
                        );
                        Self::render_kv_row(
                            ui,
                            theme,
                            "6-DOF Moment (My / Mz)",
                            &format!("{:.1} / {:.1} kNm", my_knm, mz_knm),
                            theme.text_primary,
                        );
                        Self::render_kv_row(
                            ui,
                            theme,
                            "6-DOF Shear (Vu) / ϕPn",
                            &format!("{:.1} kN / {:.0} kN", vy_kn, cap_kn),
                            theme.text_secondary,
                        );
                        Self::render_kv_row(
                            ui,
                            theme,
                            "LRFD Utilization (DCR)",
                            &format!("{:.1}%", util * 100.0),
                            if util > 0.85 { theme.accent_red } else { theme.accent_green },
                        );
                        Self::render_kv_row(
                            ui,
                            theme,
                            "P-M-V Second-Order DCR",
                            &format!("{:.3}", dcr_pmv),
                            theme.text_secondary,
                        );
                        Self::render_kv_row(
                            ui,
                            theme,
                            "Redundancy Index (EigenGate / CI)",
                            &format!("{:.3} / {:.3}", eigengate, ci),
                            if eigengate >= 0.70 { theme.accent_green } else { theme.accent_orange },
                        );
                        Self::render_kv_row(
                            ui,
                            theme,
                            "SVD Kinematic Margin",
                            &format!("{:.3}", svd_m),
                            theme.text_secondary,
                        );
                        Self::render_kv_row(
                            ui,
                            theme,
                            "Slenderness (kLu/r)",
                            &format!("{:.1} (Site Ss={:.2}g)", slenderness, site.seismic_pga_ss_g),
                            theme.text_muted,
                        );
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            if let Some(fid) = fem_id {
                                let elim = build_view.simulated_eliminated_ids.contains(&fid);
                                if icons::icon_button(
                                    ui,
                                    AppIcon::Bolt,
                                    if elim { "Restore N-1" } else { "Simulate N-1" },
                                    10.0,
                                    Color32::WHITE,
                                    if elim { theme.accent_green } else { theme.accent_red },
                                    Stroke::NONE,
                                    CornerRadius::same(7),
                                    Vec2::new(0.0, 24.0),
                                )
                                .clicked()
                                {
                                    actions.toggle_n1_member = Some(fid);
                                    self.push_trace(
                                        format!("Toggled N-1 on {}", col.name),
                                        true,
                                    );
                                }
                            }
                            if icons::icon_button(
                                ui,
                                AppIcon::Plus,
                                "Upsize +50mm",
                                10.0,
                                Color32::WHITE,
                                theme.accent_blue,
                                Stroke::NONE,
                                CornerRadius::same(7),
                                Vec2::new(0.0, 24.0),
                            )
                            .clicked()
                            {
                                let nw = col.width_mm + 50.0;
                                let nd = col.depth_mm + 50.0;
                                self.edit_width_mm = nw;
                                self.edit_depth_mm = nd;
                                if let Ok(msg) = build_view.bim_bus.execute(BimCommand::ResizeColumn {
                                    column_id: col_id,
                                    width_mm: nw,
                                    depth_mm: nd,
                                    rotation_deg: col.rotation_deg,
                                    profile_name: format!("RC {nw:.0}x{nd:.0}"),
                                }) {
                                    actions.sync_fem_and_earth = true;
                                    self.push_trace(msg, true);
                                }
                            }
                            if icons::icon_button(
                                ui,
                                AppIcon::Rebar,
                                "Auto-Rebar",
                                10.0,
                                theme.text_primary,
                                theme.bg_card,
                                Stroke::new(1.0, theme.border_subtle),
                                CornerRadius::same(7),
                                Vec2::new(0.0, 24.0),
                            )
                            .clicked()
                            {
                                if let Ok(msg) = build_view.bim_bus.execute(BimCommand::ReinforceHost {
                                    host_id: col_id,
                                    preset: Default::default(),
                                }) {
                                    self.push_trace(msg, true);
                                }
                            }
                        });
                        ui.add_space(6.0);
                        self.render_member_force_station_inspector_card(
                            ui,
                            theme,
                            BimElementKind::Column,
                            col_id,
                            fem_id,
                            universal_canvas,
                            build_view,
                            &mut actions,
                        );
                    }
                    SmartPopupTab::Lifecycle5D6D => {
                        let vol_m3 = (col.width_mm * 0.001) * (col.depth_mm * 0.001) * height_m;
                        let rebar_kg = vol_m3 * 145.0;
                        let co2_kg = vol_m3 * 340.0 + rebar_kg * 1.15;
                        let cost_idr = (vol_m3 * 1_650_000.0 + rebar_kg * 18_500.0)
                            * site.remote_logistics_multiplier as f64;
                        Self::render_kv_row(
                            ui,
                            theme,
                            "Concrete Volume",
                            &format!("{vol_m3:.3} m³"),
                            theme.text_primary,
                        );
                        Self::render_kv_row(
                            ui,
                            theme,
                            "Est. Reinforcement",
                            &format!("{rebar_kg:.1} kg (ρ≈1.8%)"),
                            theme.accent_blue,
                        );
                        Self::render_kv_row(
                            ui,
                            theme,
                            "Embodied Carbon (A1–A3)",
                            &format!("{co2_kg:.1} kgCO₂e"),
                            theme.accent_green,
                        );
                        Self::render_kv_row(
                            ui,
                            theme,
                            "Est. Element Cost",
                            &format!("Rp {}", crate::core::cost::CostEngine::format_idr(cost_idr)),
                            theme.accent_orange,
                        );
                    }
                    SmartPopupTab::AskAi => {
                        self.render_popup_ai_actions(
                            ui,
                            theme,
                            &col.name,
                            ai_assistant,
                            members,
                            projects,
                            db_components,
                        );
                    }
                }
            }
            SmartSelectionTarget::Beam(run_id) => {
                let run_opt = build_view
                    .bim_bus
                    .project
                    .runs
                    .iter()
                    .find(|r| r.id == run_id)
                    .cloned();
                let Some(run) = run_opt else {
                    ui.label("Beam/Run not found in active model.");
                    return actions;
                };
                let fem_id = universal_canvas
                    .earth_fem_cache
                    .fem_id(BimElementKind::Run, run_id)
                    .or_else(|| {
                        build_view
                            .bim_bus
                            .project
                            .fem_id_for_bim_element(BimElementKind::Run, run_id)
                    });
                let fem_member = fem_id.and_then(|fid| members.iter().find(|m| m.id == fid));
                let len_m = run.start.dist(run.end) * 0.001;

                self.render_structural_kpi_strip(ui, theme, fem_member);
                ui.add_space(4.0);
                Self::render_hosted_rc_section_preview(
                    ui,
                    theme,
                    &build_view.bim_bus.project,
                    run_id,
                    run.width_mm,
                    run.depth_mm,
                    false,
                    fem_member,
                );
                ui.add_space(6.0);

                match self.popup_tab {
                    SmartPopupTab::Properties => {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Width (mm):").size(11.0).color(theme.text_secondary));
                            ui.add(
                                egui::DragValue::new(&mut self.edit_width_mm)
                                    .range(100.0..=1500.0)
                                    .speed(10.0),
                            );
                        });
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Depth (mm):").size(11.0).color(theme.text_secondary));
                            ui.add(
                                egui::DragValue::new(&mut self.edit_depth_mm)
                                    .range(150.0..=2500.0)
                                    .speed(10.0),
                            );
                        });
                        ui.add_space(6.0);
                        if icons::icon_button(
                            ui,
                            AppIcon::CheckCircle,
                            "Apply Beam Resize",
                            11.0,
                            Color32::WHITE,
                            theme.accent_blue,
                            Stroke::NONE,
                            CornerRadius::same(8),
                            Vec2::new(ui.available_width(), 28.0),
                        )
                        .clicked()
                        {
                            let new_prof = format!("RC {:.0}x{:.0}", self.edit_width_mm, self.edit_depth_mm);
                            if let Ok(msg) = build_view.bim_bus.execute(BimCommand::ResizeRun {
                                run_id,
                                width_mm: self.edit_width_mm,
                                depth_mm: self.edit_depth_mm,
                                profile_name: new_prof,
                            }) {
                                actions.sync_fem_and_earth = true;
                                self.push_trace(msg, true);
                            }
                        }
                        ui.add_space(4.0);
                        if icons::icon_button(
                            ui,
                            AppIcon::Wrench,
                            "Auto-Size Element (DCR ≤ 85%)",
                            10.5,
                            theme.accent_green,
                            theme.accent_green.gamma_multiply(0.14),
                            Stroke::new(0.9, theme.accent_green.gamma_multiply(0.55)),
                            CornerRadius::same(8),
                            Vec2::new(ui.available_width(), 26.0),
                        )
                        .clicked()
                            && self.auto_size_selected_element(build_view).is_ok()
                        {
                            actions.sync_fem_and_earth = true;
                        }
                        ui.add_space(4.0);
                        if icons::icon_button(
                            ui,
                            AppIcon::Bolt,
                            "Simulate Failure (EigenFlow)",
                            10.5,
                            theme.accent_orange,
                            theme.accent_orange.gamma_multiply(0.14),
                            Stroke::new(0.9, theme.accent_orange.gamma_multiply(0.55)),
                            CornerRadius::same(8),
                            Vec2::new(ui.available_width(), 26.0),
                        )
                        .clicked()
                        {
                            actions.eigenflow_select_element = fem_id;
                            actions.run_eigenflow_studio = true;
                            universal_canvas.eigenflow_overlay_visible = true;
                            self.open_eigenflow_drawer(2);
                            self.push_trace(
                                format!("Simulating EigenFlow cascade on Beam #{run_id}"),
                                true,
                            );
                        }
                        ui.add_space(4.0);
                        if universal_canvas.force_diagram_mode.is_active() {
                            self.render_member_force_station_inspector_card(
                                ui,
                                theme,
                                BimElementKind::Run,
                                run_id,
                                fem_id,
                                universal_canvas,
                                build_view,
                                &mut actions,
                            );
                            ui.add_space(4.0);
                        }
                        self.render_eigen_fusion_quick_retrofit_card(
                            ui,
                            theme,
                            BimElementKind::Run,
                            run_id,
                            universal_canvas,
                            build_view,
                            &mut actions,
                        );
                        self.render_3d_gizmo_nudge_controls(
                            ui,
                            theme,
                            run_id,
                            universal_canvas,
                            build_view,
                            &mut actions,
                        );
                        ui.add_space(4.0);
                        if icons::icon_button(
                            ui,
                            AppIcon::Trash,
                            "Delete Beam (Undoable)",
                            10.5,
                            theme.accent_red,
                            theme.accent_red.gamma_multiply(0.12),
                            Stroke::new(0.9, theme.accent_red.gamma_multiply(0.45)),
                            CornerRadius::same(8),
                            Vec2::new(ui.available_width(), 26.0),
                        )
                        .clicked()
                        {
                            if let Ok(msg) = build_view.bim_bus.execute(BimCommand::DeleteElement {
                                element_id: run_id,
                            }) {
                                actions.sync_fem_and_earth = true;
                                self.selected_target = None;
                                universal_canvas.highlighted_bim_element = None;
                                self.push_trace(msg, true);
                            }
                        }
                    }
                    SmartPopupTab::Calculations => {
                        let force_kn = fem_member.map(|m| m.force_kn).unwrap_or(0.0);
                        let cap_kn = fem_member.map(|m| m.capacity_kn).unwrap_or(520.0);
                        let my_knm = fem_member.map(|m| m.moment_my_knm).unwrap_or(0.0);
                        let mz_knm = fem_member.map(|m| m.moment_mz_knm).unwrap_or(0.0);
                        let vy_kn = fem_member.map(|m| m.shear_vy_kn).unwrap_or(0.0);
                        let util = fem_member.map(|m| m.utilization).unwrap_or(0.36);
                        let eigengate = fem_member.map(|m| m.eigengate).unwrap_or(0.88);
                        let span_depth = (len_m * 1000.0) / run.depth_mm.max(100.0);

                        Self::render_kv_row(ui, theme, "Clear Span (L) / L/h", &format!("{len_m:.2} m / {span_depth:.1}"), theme.text_primary);
                        Self::render_kv_row(ui, theme, "6-DOF Moment (My / Mz)", &format!("{my_knm:.1} / {mz_knm:.1} kNm"), theme.accent_blue);
                        Self::render_kv_row(ui, theme, "6-DOF Shear (Vu) / Axial", &format!("{vy_kn:.1} kN / {force_kn:.1} kN"), theme.text_secondary);
                        Self::render_kv_row(
                            ui,
                            theme,
                            "P-M-V DCR / EigenGate / ϕPn",
                            &format!("{:.1}% / {:.3} / {:.0}kN", util * 100.0, eigengate, cap_kn),
                            if util > 0.85 { theme.accent_red } else { theme.accent_green },
                        );
                        if let Some(fid) = fem_id {
                            ui.add_space(6.0);
                            let elim = universal_canvas
                                .earth_fem_cache
                                .is_n1_removed(BimElementKind::Run, run_id)
                                || build_view.simulated_eliminated_ids.contains(&fid);
                            if icons::icon_button(
                                ui,
                                AppIcon::Bolt,
                                if elim { "Restore N-1 Beam" } else { "Simulate N-1 Removal" },
                                10.0,
                                Color32::WHITE,
                                if elim { theme.accent_green } else { theme.accent_red },
                                Stroke::NONE,
                                CornerRadius::same(7),
                                Vec2::new(ui.available_width(), 24.0),
                            )
                            .clicked()
                            {
                                actions.toggle_n1_member = Some(fid);
                            }
                        }
                        ui.add_space(6.0);
                        self.render_member_force_station_inspector_card(
                            ui,
                            theme,
                            BimElementKind::Run,
                            run_id,
                            fem_id,
                            universal_canvas,
                            build_view,
                            &mut actions,
                        );
                    }
                    SmartPopupTab::Lifecycle5D6D => {
                        let vol_m3 = len_m * (run.width_mm * 0.001) * (run.depth_mm * 0.001);
                        let rebar_kg = vol_m3 * 125.0;
                        let co2_kg = vol_m3 * 335.0 + rebar_kg * 1.15;
                        let cost_idr = (vol_m3 * 1_620_000.0 + rebar_kg * 18_500.0)
                            * site.remote_logistics_multiplier as f64;
                        Self::render_kv_row(ui, theme, "Concrete Volume", &format!("{vol_m3:.3} m³"), theme.text_primary);
                        Self::render_kv_row(ui, theme, "Est. Reinforcement", &format!("{rebar_kg:.1} kg"), theme.accent_blue);
                        Self::render_kv_row(ui, theme, "Embodied Carbon", &format!("{co2_kg:.1} kgCO₂e"), theme.accent_green);
                        Self::render_kv_row(
                            ui,
                            theme,
                            "Est. Element Cost",
                            &format!("Rp {}", crate::core::cost::CostEngine::format_idr(cost_idr)),
                            theme.accent_orange,
                        );
                    }
                    SmartPopupTab::AskAi => {
                        self.render_popup_ai_actions(
                            ui,
                            theme,
                            &run.name,
                            ai_assistant,
                            members,
                            projects,
                            db_components,
                        );
                    }
                }
            }
            SmartSelectionTarget::Wall(wall_id) => {
                let wall_opt = build_view
                    .bim_bus
                    .project
                    .walls
                    .iter()
                    .find(|w| w.id == wall_id)
                    .cloned();
                let Some(wall) = wall_opt else {
                    ui.label("Wall not found.");
                    return actions;
                };
                let len_m = wall.length_mm() * 0.001;
                let h_m = wall.unconnected_height_mm * 0.001;
                let vol_m3 = len_m * h_m * (wall.thickness_mm * 0.001);

                Self::render_wall_sbe_section_preview(ui, theme, &wall);
                ui.add_space(6.0);

                match self.popup_tab {
                    SmartPopupTab::Properties => {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Thickness (mm):").size(11.0).color(theme.text_secondary));
                            ui.add(
                                egui::DragValue::new(&mut self.edit_thickness_mm)
                                    .range(80.0..=1000.0)
                                    .speed(10.0),
                            );
                        });
                        ui.checkbox(&mut self.edit_is_structural, "Structural Shear Wall");
                        ui.add_space(4.0);
                        ui.horizontal_wrapped(|ui| {
                            if ui
                                .small_button("+ Door (900x2100)")
                                .on_hover_text("Insert CSG Single Door opening centered along this wall")
                                .clicked()
                            {
                                let off = (wall.length_mm() * 0.5 - 450.0).max(200.0);
                                if let Ok(msg) = build_view.bim_bus.execute(BimCommand::AddOpening {
                                    wall_id,
                                    kind: crate::core::OpeningKind::SingleDoor,
                                    offset_along_mm: off,
                                    width_mm: 900.0,
                                    height_mm: 2100.0,
                                    sill_height_mm: 0.0,
                                }) {
                                    actions.sync_fem_and_earth = true;
                                    self.push_trace(msg, true);
                                }
                            }
                            if ui
                                .small_button("+ Window (1800x1400)")
                                .on_hover_text("Insert CSG Casement Window opening centered along this wall")
                                .clicked()
                            {
                                let off = (wall.length_mm() * 0.5 - 900.0).max(200.0);
                                if let Ok(msg) = build_view.bim_bus.execute(BimCommand::AddOpening {
                                    wall_id,
                                    kind: crate::core::OpeningKind::CasementWindow,
                                    offset_along_mm: off,
                                    width_mm: 1800.0,
                                    height_mm: 1400.0,
                                    sill_height_mm: 900.0,
                                }) {
                                    actions.sync_fem_and_earth = true;
                                    self.push_trace(msg, true);
                                }
                            }
                        });
                        ui.add_space(6.0);
                        if icons::icon_button(
                            ui,
                            AppIcon::CheckCircle,
                            "Apply Wall Update",
                            11.0,
                            Color32::WHITE,
                            theme.accent_blue,
                            Stroke::NONE,
                            CornerRadius::same(8),
                            Vec2::new(ui.available_width(), 28.0),
                        )
                        .clicked()
                        {
                            if let Ok(msg) = build_view.bim_bus.execute(BimCommand::ResizeWall {
                                wall_id,
                                thickness_mm: self.edit_thickness_mm,
                                is_structural: self.edit_is_structural,
                            }) {
                                actions.sync_fem_and_earth = true;
                                self.push_trace(msg, true);
                            }
                        }
                        ui.add_space(4.0);
                        if icons::icon_button(
                            ui,
                            AppIcon::Wrench,
                            "Auto-Size Shear Wall",
                            10.5,
                            theme.accent_green,
                            theme.accent_green.gamma_multiply(0.14),
                            Stroke::new(0.9, theme.accent_green.gamma_multiply(0.55)),
                            CornerRadius::same(8),
                            Vec2::new(ui.available_width(), 26.0),
                        )
                        .clicked()
                            && self.auto_size_selected_element(build_view).is_ok()
                        {
                            actions.sync_fem_and_earth = true;
                        }
                        ui.add_space(4.0);
                        self.render_3d_gizmo_nudge_controls(
                            ui,
                            theme,
                            wall_id,
                            universal_canvas,
                            build_view,
                            &mut actions,
                        );
                        ui.add_space(4.0);
                        if icons::icon_button(
                            ui,
                            AppIcon::Trash,
                            "Delete Wall (Undoable)",
                            10.5,
                            theme.accent_red,
                            theme.accent_red.gamma_multiply(0.12),
                            Stroke::new(0.9, theme.accent_red.gamma_multiply(0.45)),
                            CornerRadius::same(8),
                            Vec2::new(ui.available_width(), 26.0),
                        )
                        .clicked()
                        {
                            if let Ok(msg) = build_view.bim_bus.execute(BimCommand::DeleteElement {
                                element_id: wall_id,
                            }) {
                                actions.sync_fem_and_earth = true;
                                self.selected_target = None;
                                universal_canvas.highlighted_bim_element = None;
                                self.push_trace(msg, true);
                            }
                        }
                    }
                    SmartPopupTab::Calculations => {
                        let wall_fem_id = universal_canvas
                            .earth_fem_cache
                            .fem_id(BimElementKind::Wall, wall_id);
                        let wall_member =
                            wall_fem_id.and_then(|fid| members.iter().find(|m| m.id == fid));
                        Self::render_kv_row(ui, theme, "Length x Height", &format!("{len_m:.2}m x {h_m:.2}m"), theme.text_primary);
                        Self::render_kv_row(ui, theme, "Structural Shear Role", if wall.is_structural { "Active Shear Wall" } else { "Architectural Partition" }, theme.accent_blue);
                        Self::render_kv_row(ui, theme, "Compound Layers", &format!("{} plies", wall.layers.len()), theme.text_secondary);
                        if let Some(m) = wall_member {
                            Self::render_kv_row(
                                ui,
                                theme,
                                "Shear Strut DCR / EigenGate",
                                &format!("{:.1}% / {:.3}", m.utilization * 100.0, m.eigengate),
                                if m.utilization > 0.85 { theme.accent_red } else { theme.accent_green },
                            );
                        }
                        if let Some(fid) = wall_fem_id {
                            if wall.is_structural {
                                ui.add_space(6.0);
                                let elim = universal_canvas
                                    .earth_fem_cache
                                    .is_n1_removed(BimElementKind::Wall, wall_id)
                                    || build_view.simulated_eliminated_ids.contains(&fid);
                                if icons::icon_button(
                                    ui,
                                    AppIcon::Bolt,
                                    if elim { "Restore N-1 Wall" } else { "Simulate N-1 Removal" },
                                    10.0,
                                    Color32::WHITE,
                                    if elim { theme.accent_green } else { theme.accent_red },
                                    Stroke::NONE,
                                    CornerRadius::same(7),
                                    Vec2::new(ui.available_width(), 24.0),
                                )
                                .clicked()
                                {
                                    actions.toggle_n1_member = Some(fid);
                                }
                            }
                        }
                    }
                    SmartPopupTab::Lifecycle5D6D => {
                        let co2_kg = vol_m3 * 290.0;
                        Self::render_kv_row(ui, theme, "Wall Volume", &format!("{vol_m3:.2} m³"), theme.text_primary);
                        Self::render_kv_row(ui, theme, "Embodied Carbon", &format!("{co2_kg:.1} kgCO₂e"), theme.accent_green);
                    }
                    SmartPopupTab::AskAi => {
                        self.render_popup_ai_actions(
                            ui,
                            theme,
                            &wall.name,
                            ai_assistant,
                            members,
                            projects,
                            db_components,
                        );
                    }
                }
            }
            SmartSelectionTarget::Footing(foot_id) => {
                let ft_opt = build_view
                    .bim_bus
                    .project
                    .footings
                    .iter()
                    .find(|f| f.id == foot_id)
                    .cloned();
                let Some(ft) = ft_opt else {
                    ui.label("Footing not found.");
                    return actions;
                };
                let area_m2 = (ft.width_mm * 0.001) * (ft.length_mm * 0.001);
                let vol_m3 = area_m2 * (ft.thickness_mm * 0.001);
                let qa_kpa = if site.recommended_soil_class.contains("SC") {
                    240.0
                } else if site.recommended_soil_class.contains("SD") {
                    175.0
                } else {
                    125.0
                };
                let est_bearing_kpa = 640.0 / area_m2.max(0.25);

                Self::render_footing_punching_and_pile_preview(ui, theme, &ft, est_bearing_kpa, qa_kpa);
                ui.add_space(6.0);

                match self.popup_tab {
                    SmartPopupTab::Properties => {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Width B (mm):").size(11.0).color(theme.text_secondary));
                            ui.add(egui::DragValue::new(&mut self.edit_width_mm).range(600.0..=6000.0).speed(50.0));
                        });
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Length L (mm):").size(11.0).color(theme.text_secondary));
                            ui.add(egui::DragValue::new(&mut self.edit_length_mm).range(600.0..=6000.0).speed(50.0));
                        });
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Thick h (mm):").size(11.0).color(theme.text_secondary));
                            ui.add(egui::DragValue::new(&mut self.edit_thickness_mm).range(250.0..=2000.0).speed(25.0));
                        });
                        ui.add_space(6.0);
                        if icons::icon_button(
                            ui,
                            AppIcon::CheckCircle,
                            "Apply Footing Resize",
                            11.0,
                            Color32::WHITE,
                            theme.accent_blue,
                            Stroke::NONE,
                            CornerRadius::same(8),
                            Vec2::new(ui.available_width(), 28.0),
                        )
                        .clicked()
                        {
                            if let Ok(msg) = build_view.bim_bus.execute(BimCommand::ResizeFooting {
                                footing_id: foot_id,
                                width_mm: self.edit_width_mm,
                                length_mm: self.edit_length_mm,
                                thickness_mm: self.edit_thickness_mm,
                            }) {
                                actions.sync_fem_and_earth = true;
                                self.push_trace(msg, true);
                            }
                        }
                        ui.add_space(4.0);
                        if icons::icon_button(
                            ui,
                            AppIcon::Wrench,
                            "Auto-Size Footing (qa Check)",
                            10.5,
                            theme.accent_green,
                            theme.accent_green.gamma_multiply(0.14),
                            Stroke::new(0.9, theme.accent_green.gamma_multiply(0.55)),
                            CornerRadius::same(8),
                            Vec2::new(ui.available_width(), 26.0),
                        )
                        .clicked()
                            && self.auto_size_selected_element(build_view).is_ok()
                        {
                            actions.sync_fem_and_earth = true;
                        }
                        ui.add_space(4.0);
                        self.render_3d_gizmo_nudge_controls(
                            ui,
                            theme,
                            foot_id,
                            universal_canvas,
                            build_view,
                            &mut actions,
                        );
                        ui.add_space(4.0);
                        if icons::icon_button(
                            ui,
                            AppIcon::Trash,
                            "Delete Footing (Undoable)",
                            10.5,
                            theme.accent_red,
                            theme.accent_red.gamma_multiply(0.12),
                            Stroke::new(0.9, theme.accent_red.gamma_multiply(0.45)),
                            CornerRadius::same(8),
                            Vec2::new(ui.available_width(), 26.0),
                        )
                        .clicked()
                        {
                            if let Ok(msg) = build_view.bim_bus.execute(BimCommand::DeleteElement {
                                element_id: foot_id,
                            }) {
                                actions.sync_fem_and_earth = true;
                                self.selected_target = None;
                                universal_canvas.highlighted_bim_element = None;
                                self.push_trace(msg, true);
                            }
                        }
                    }
                    SmartPopupTab::Calculations => {
                        Self::render_kv_row(ui, theme, "Bearing Area", &format!("{area_m2:.2} m²"), theme.text_primary);
                        Self::render_kv_row(ui, theme, "Site Allowable qa", &format!("{qa_kpa:.0} kPa ({})", site.recommended_soil_class), theme.accent_blue);
                        Self::render_kv_row(
                            ui,
                            theme,
                            "Site Hazard (Ss / Wind)",
                            &format!("{:.2}g / {:.0} m/s", site.seismic_pga_ss_g, site.design_wind_ms),
                            theme.accent_orange,
                        );
                        Self::render_kv_row(
                            ui,
                            theme,
                            "Est. Soil Pressure",
                            &format!("{est_bearing_kpa:.0} kPa ({:.0}%)", (est_bearing_kpa / qa_kpa) * 100.0),
                            if est_bearing_kpa > qa_kpa { theme.accent_red } else { theme.accent_green },
                        );
                    }
                    SmartPopupTab::Lifecycle5D6D => {
                        let rebar_kg = vol_m3 * 105.0;
                        let co2_kg = vol_m3 * 315.0 + rebar_kg * 1.15;
                        Self::render_kv_row(ui, theme, "Concrete Volume", &format!("{vol_m3:.3} m³"), theme.text_primary);
                        Self::render_kv_row(ui, theme, "Est. Rebar", &format!("{rebar_kg:.1} kg"), theme.accent_blue);
                        Self::render_kv_row(ui, theme, "Embodied Carbon", &format!("{co2_kg:.1} kgCO₂e"), theme.accent_green);
                    }
                    SmartPopupTab::AskAi => {
                        self.render_popup_ai_actions(
                            ui,
                            theme,
                            &ft.name,
                            ai_assistant,
                            members,
                            projects,
                            db_components,
                        );
                    }
                }
            }
            SmartSelectionTarget::Slab(slab_id) => {
                let slab_opt = build_view
                    .bim_bus
                    .project
                    .slabs
                    .iter()
                    .find(|s| s.id == slab_id)
                    .cloned();
                let Some(slab) = slab_opt else {
                    ui.label("Slab/Roof not found in active model.");
                    return actions;
                };
                let area_mm2 = {
                    let n = slab.boundary.len();
                    let mut sum = 0.0_f64;
                    for i in 0..n {
                        let a = slab.boundary[i];
                        let b = slab.boundary[(i + 1) % n];
                        sum += a.0 * b.1 - b.0 * a.1;
                    }
                    0.5 * sum.abs()
                };
                let area_m2 = area_mm2 * 1e-6;
                let vol_m3 = area_m2 * (slab.thickness_mm * 0.001);
                let elev_m = build_view.bim_bus.project.level_elevation(slab.level_id) * 0.001;

                Self::render_slab_twoway_preview(ui, theme, &slab, area_m2);
                ui.add_space(6.0);

                match self.popup_tab {
                    SmartPopupTab::Properties => {
                        Self::render_kv_row(ui, theme, "Level Elevation", &format!("{elev_m:.2} m"), theme.text_primary);
                        Self::render_kv_row(ui, theme, "Thickness", &format!("{:.0} mm", slab.thickness_mm), theme.accent_blue);
                        Self::render_kv_row(ui, theme, "Footprint Area", &format!("{area_m2:.2} m²"), theme.accent_green);
                        Self::render_kv_row(ui, theme, "Shaft Openings", &format!("{}", slab.openings.len()), theme.text_secondary);
                        ui.add_space(6.0);
                        self.render_3d_gizmo_nudge_controls(
                            ui,
                            theme,
                            slab_id,
                            universal_canvas,
                            build_view,
                            &mut actions,
                        );
                        ui.add_space(6.0);
                        if icons::icon_button(
                            ui,
                            AppIcon::Trash,
                            "Delete Slab (Undoable)",
                            10.5,
                            theme.accent_red,
                            theme.accent_red.gamma_multiply(0.12),
                            Stroke::new(0.9, theme.accent_red.gamma_multiply(0.45)),
                            CornerRadius::same(8),
                            Vec2::new(ui.available_width(), 26.0),
                        )
                        .clicked()
                        {
                            if let Ok(msg) = build_view.bim_bus.execute(BimCommand::DeleteElement {
                                element_id: slab_id,
                            }) {
                                actions.sync_fem_and_earth = true;
                                self.selected_target = None;
                                universal_canvas.highlighted_bim_element = None;
                                self.push_trace(msg, true);
                            }
                        }
                    }
                    SmartPopupTab::Calculations => {
                        let sw_kpa = 24.0 * (slab.thickness_mm * 0.001);
                        let est_factored_kpa = 1.2 * (sw_kpa + 1.5) + 1.6 * 2.5;
                        Self::render_kv_row(ui, theme, "Self-Weight (DL)", &format!("{sw_kpa:.2} kPa"), theme.text_primary);
                        Self::render_kv_row(ui, theme, "Factored Qu (1.2D+1.6L)", &format!("{est_factored_kpa:.2} kPa"), theme.accent_orange);
                    }
                    SmartPopupTab::Lifecycle5D6D => {
                        let co2_kg = vol_m3 * 305.0;
                        Self::render_kv_row(ui, theme, "Concrete Volume", &format!("{vol_m3:.2} m³"), theme.text_primary);
                        Self::render_kv_row(ui, theme, "Embodied Carbon", &format!("{co2_kg:.1} kgCO₂e"), theme.accent_green);
                    }
                    SmartPopupTab::AskAi => {
                        self.render_popup_ai_actions(
                            ui,
                            theme,
                            &slab.name,
                            ai_assistant,
                            members,
                            projects,
                            db_components,
                        );
                    }
                }
            }
        }

        actions
    }

    /// Renders an interactive pure-vector internal force diagram (`BMD`/`SFD`/`AFD`) card
    /// with draggable station probe (`x/L`) and quick element-scoped custom load controls.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_member_force_station_inspector_card(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        kind: BimElementKind,
        element_id: usize,
        fem_id: Option<usize>,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
        actions: &mut SpatialHudActions,
    ) {
        use crate::core::{BimCustomLoadKind, ForceDiagramKind};

        let Some(fid) = fem_id else {
            return;
        };
        let member_opt = universal_canvas
            .ensure_force_diagram_snapshot(&build_view.bim_bus.project)
            .and_then(|snap| snap.members.iter().find(|m| m.element_id == fid).cloned());
        let combo_label = universal_canvas.force_diagram_combo.short_label();

        Frame::new()
            .fill(theme.bg_card)
            .corner_radius(CornerRadius::same(8))
            .stroke(Stroke::new(1.0, theme.border_subtle))
            .inner_margin(Margin::same(8))
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new("Force Station")
                            .size(10.5)
                            .strong()
                            .color(theme.text_primary),
                    );
                    ui.label(
                        RichText::new(format!("[{combo_label}]"))
                            .size(9.5)
                            .monospace()
                            .color(theme.accent_orange),
                    );
                    for (mode, lbl) in [
                        (ForceDiagramKind::BendingMoment, "BMD"),
                        (ForceDiagramKind::ShearForce, "SFD"),
                        (ForceDiagramKind::AxialForce, "AFD"),
                    ] {
                        let active = universal_canvas.force_diagram_mode == mode;
                        if ui
                            .add(
                                egui::Button::new(RichText::new(lbl).size(9.0).color(if active {
                                    Color32::WHITE
                                } else {
                                    theme.text_secondary
                                }))
                                .fill(if active {
                                    theme.accent_blue
                                } else {
                                    theme.bg_card_hover
                                })
                                .corner_radius(CornerRadius::same(5)),
                            )
                            .clicked()
                        {
                            universal_canvas.force_diagram_mode = if active {
                                ForceDiagramKind::Off
                            } else {
                                mode
                            };
                        }
                    }
                    let loads_on = universal_canvas.show_load_arrows;
                    if ui
                        .add(
                            egui::Button::new(RichText::new("Loads").size(9.0).color(if loads_on {
                                Color32::WHITE
                            } else {
                                theme.text_secondary
                            }))
                            .fill(if loads_on {
                                theme.accent_orange
                            } else {
                                theme.bg_card_hover
                            })
                            .corner_radius(CornerRadius::same(5)),
                        )
                        .clicked()
                    {
                        universal_canvas.show_load_arrows = !loads_on;
                    }
                });

                let Some(member) = member_opt else {
                    ui.label(
                        RichText::new("No solved member force profile available.")
                            .size(9.8)
                            .color(theme.text_muted),
                    );
                    return;
                };

                let plot_mode = match universal_canvas.force_diagram_mode {
                    ForceDiagramKind::ShearForce => ForceDiagramKind::ShearForce,
                    ForceDiagramKind::AxialForce => ForceDiagramKind::AxialForce,
                    _ => ForceDiagramKind::BendingMoment,
                };
                let stations = member.sample_stations(16);
                let val_for = |st: &crate::core::MemberForceStation| -> f64 {
                    match plot_mode {
                        ForceDiagramKind::ShearForce => st.shear_kn,
                        ForceDiagramKind::AxialForce => st.axial_kn,
                        _ => st.moment_knm,
                    }
                };
                let max_abs = stations
                    .iter()
                    .map(|s| val_for(s).abs())
                    .fold(1.0_f64, f64::max);

                ui.add_space(4.0);
                let chart_w = ui.available_width().max(140.0);
                let (chart_rect, chart_resp) =
                    ui.allocate_exact_size(Vec2::new(chart_w, 68.0), egui::Sense::click_and_drag());
                if chart_resp.dragged() || chart_resp.clicked() {
                    if let Some(pos) = chart_resp.interact_pointer_pos() {
                        let t = ((pos.x - chart_rect.left()) / chart_rect.width().max(1.0))
                            .clamp(0.0, 1.0);
                        universal_canvas.force_station_ratio = t;
                    }
                }

                let p = ui.painter_at(chart_rect);
                p.rect(
                    chart_rect,
                    CornerRadius::same(6),
                    theme.chart_surface_fill(),
                    Stroke::new(1.0, theme.border_subtle),
                    egui::StrokeKind::Inside,
                );
                let pad_x = 8.0_f32;
                let pad_y = 8.0_f32;
                let inner_w = (chart_rect.width() - pad_x * 2.0).max(20.0);
                let mid_y = chart_rect.center().y;
                let half_h = ((chart_rect.height() - pad_y * 2.0) * 0.5).max(8.0);
                p.line_segment(
                    [
                        egui::Pos2::new(chart_rect.left() + pad_x, mid_y),
                        egui::Pos2::new(chart_rect.right() - pad_x, mid_y),
                    ],
                    Stroke::new(1.0, theme.text_muted.gamma_multiply(0.45)),
                );

                let pos_col = Color32::from_rgb(56, 189, 248);
                let neg_col = Color32::from_rgb(249, 115, 22);
                let mut curve_pts = Vec::with_capacity(stations.len());
                for st in &stations {
                    let x = chart_rect.left() + pad_x + (st.ratio as f32) * inner_w;
                    let norm = (val_for(st) / max_abs).clamp(-1.0, 1.0) as f32;
                    let y = mid_y - norm * half_h;
                    curve_pts.push(egui::Pos2::new(x, y));
                }
                for w in curve_pts.windows(2) {
                    let mid_val_y = 0.5 * (w[0].y + w[1].y);
                    let fill = if mid_val_y <= mid_y {
                        pos_col.gamma_multiply(0.28)
                    } else {
                        neg_col.gamma_multiply(0.28)
                    };
                    let stroke_col = if mid_val_y <= mid_y { pos_col } else { neg_col };
                    p.add(egui::Shape::convex_polygon(
                        vec![
                            egui::Pos2::new(w[0].x, mid_y),
                            w[0],
                            w[1],
                            egui::Pos2::new(w[1].x, mid_y),
                        ],
                        fill,
                        Stroke::NONE,
                    ));
                    p.line_segment([w[0], w[1]], Stroke::new(1.8, stroke_col));
                }

                let cur_t = universal_canvas.force_station_ratio.clamp(0.0, 1.0);
                let cur_st = member.evaluate_station(cur_t as f64);
                let probe_x = chart_rect.left() + pad_x + cur_t * inner_w;
                let probe_y =
                    mid_y - ((val_for(&cur_st) / max_abs).clamp(-1.0, 1.0) as f32) * half_h;
                let probe_col = Color32::from_rgb(250, 173, 36);
                p.line_segment(
                    [
                        egui::Pos2::new(probe_x, chart_rect.top() + 3.0),
                        egui::Pos2::new(probe_x, chart_rect.bottom() - 3.0),
                    ],
                    Stroke::new(1.2, probe_col),
                );
                p.circle_filled(egui::Pos2::new(probe_x, probe_y), 3.5, probe_col);

                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("x/L:").size(9.8).color(theme.text_secondary));
                    ui.add(
                        egui::Slider::new(&mut universal_canvas.force_station_ratio, 0.0..=1.0)
                            .show_value(false),
                    );
                    for (lbl, r_val) in [("0%", 0.0_f32), ("50%", 0.5), ("100%", 1.0)] {
                        if ui
                            .add(
                                egui::Button::new(RichText::new(lbl).size(8.8))
                                    .corner_radius(CornerRadius::same(4)),
                            )
                            .clicked()
                        {
                            universal_canvas.force_station_ratio = r_val;
                        }
                    }
                    if ui
                        .add(
                            egui::Button::new(RichText::new("Peak").size(8.8))
                                .corner_radius(CornerRadius::same(4)),
                        )
                        .clicked()
                    {
                        universal_canvas.force_station_ratio =
                            member.governing_moment_station().ratio as f32;
                    }
                });

                let cur_st = member.evaluate_station(universal_canvas.force_station_ratio as f64);
                ui.label(
                    RichText::new(format!(
                        "x={:.2}m/{:.2}m | M={:+.2} kN·m · V={:+.2} kN · N={:+.2} kN",
                        cur_st.distance_m,
                        cur_st.length_m,
                        cur_st.moment_knm,
                        cur_st.shear_kn,
                        cur_st.axial_kn
                    ))
                    .size(9.5)
                    .monospace()
                    .color(theme.text_primary),
                );

                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    match kind {
                        BimElementKind::Run => {
                            if let Some(run) =
                                build_view.bim_bus.project.runs.iter().find(|r| r.id == element_id).cloned()
                            {
                                if ui
                                    .add(
                                        egui::Button::new(RichText::new("+15 kN/m UDL").size(9.4))
                                            .corner_radius(CornerRadius::same(5)),
                                    )
                                    .clicked()
                                {
                                    let mid = crate::core::P2(
                                        (run.start.0 + run.end.0) * 0.5,
                                        (run.start.1 + run.end.1) * 0.5,
                                    );
                                    if let Ok(msg) = build_view.bim_bus.execute(BimCommand::AddCustomLoad {
                                        name: format!("UDL {}", run.name),
                                        kind: BimCustomLoadKind::LineDistributed,
                                        level_id: run.level_id,
                                        target_element_id: Some(element_id),
                                        pos_mm: mid,
                                        fx_kn: 0.0,
                                        fy_kn: -15.0,
                                        fz_kn: 0.0,
                                    }) {
                                        universal_canvas.show_load_arrows = true;
                                        actions.sync_fem_and_earth = true;
                                        universal_canvas.ensure_force_diagram_snapshot(&build_view.bim_bus.project);
                                        self.push_trace(msg, true);
                                    }
                                }
                            }
                        }
                        BimElementKind::Column => {
                            if let Some(col) = build_view
                                .bim_bus
                                .project
                                .columns
                                .iter()
                                .find(|c| c.id == element_id)
                                .cloned()
                            {
                                if ui
                                    .add(
                                        egui::Button::new(RichText::new("-100 kN Point").size(9.4))
                                            .corner_radius(CornerRadius::same(5)),
                                    )
                                    .clicked()
                                {
                                    if let Ok(msg) = build_view.bim_bus.execute(BimCommand::AddCustomLoad {
                                        name: format!("Pt {}", col.name),
                                        kind: BimCustomLoadKind::PointNodal,
                                        level_id: col.top_level_id,
                                        target_element_id: Some(element_id),
                                        pos_mm: col.pos,
                                        fx_kn: 0.0,
                                        fy_kn: -100.0,
                                        fz_kn: 0.0,
                                    }) {
                                        universal_canvas.show_load_arrows = true;
                                        actions.sync_fem_and_earth = true;
                                        universal_canvas.ensure_force_diagram_snapshot(&build_view.bim_bus.project);
                                        self.push_trace(msg, true);
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                    if !build_view.bim_bus.project.custom_loads.is_empty()
                        && ui
                            .add(
                                egui::Button::new(
                                    RichText::new(format!(
                                        "Clear Loads ({})",
                                        build_view.bim_bus.project.custom_loads.len()
                                    ))
                                    .size(9.4)
                                    .color(theme.accent_red),
                                )
                                .corner_radius(CornerRadius::same(5)),
                            )
                            .clicked()
                    {
                        if let Ok(msg) = build_view.bim_bus.execute(BimCommand::ClearCustomLoads) {
                            actions.sync_fem_and_earth = true;
                            universal_canvas
                                .ensure_force_diagram_snapshot(&build_view.bim_bus.project);
                            self.push_trace(msg, true);
                        }
                    }
                });
            });
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_eigen_fusion_quick_retrofit_card(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        kind: BimElementKind,
        element_id: usize,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
        actions: &mut SpatialHudActions,
    ) {
        let Some(ref fusion_rep) = universal_canvas.last_eigen_fusion_report else {
            return;
        };
        let fem_id_opt = build_view
            .bim_bus
            .project
            .fem_id_for_bim_element(kind, element_id);
        let candidate = fusion_rep
            .sensitivity_report
            .as_ref()
            .and_then(|sr| {
                sr.candidates
                    .iter()
                    .find(|c| fem_id_opt == Some(c.member_id) || c.member_id == element_id)
            });
        let is_bottleneck = fusion_rep.bottleneck_member_ids.contains(&element_id)
            || fem_id_opt.is_some_and(|fid| fusion_rep.bottleneck_member_ids.contains(&fid));
        if !is_bottleneck && candidate.is_none() {
            return;
        }

        let strategy = candidate
            .map(|c| c.strategy)
            .unwrap_or(crate::core::RetrofitStrategyKind::SectionUpgrade25Pct);
        let eff_str = candidate
            .map(|c| {
                format!(
                    "{} | +{:.3} ΔARI | {:.2} ΔARI/t | +{:.0}kg",
                    strategy.label(),
                    c.delta_system_ari,
                    c.efficiency_ari_per_ton,
                    c.added_mass_kg
                )
            })
            .unwrap_or_else(|| format!("Recommended: {}", strategy.label()));
        let target_fem_id = candidate
            .map(|c| c.member_id)
            .or(fem_id_opt)
            .unwrap_or(element_id);

        ui.add_space(4.0);
        Frame::new()
            .fill(theme.accent_orange.gamma_multiply(0.14))
            .stroke(Stroke::new(1.0, theme.accent_orange.gamma_multiply(0.65)))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(Margin::symmetric(8, 6))
            .show(ui, |ui| {
                ui.set_max_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    icons::icon_label(
                        ui,
                        AppIcon::Bolt,
                        12.0,
                        theme.accent_orange,
                        "EIGEN-FUSION BOTTLENECK",
                        9.8,
                        theme.accent_orange,
                        true,
                    );
                });
                ui.label(
                    RichText::new(eff_str)
                        .size(9.5)
                        .color(theme.text_secondary),
                );
                ui.add_space(4.0);
                if icons::icon_button(
                    ui,
                    AppIcon::CheckCircle,
                    "Apply 1-Click Retrofit",
                    10.0,
                    Color32::WHITE,
                    theme.accent_orange,
                    Stroke::NONE,
                    CornerRadius::same(7),
                    Vec2::new(ui.available_width(), 24.0),
                )
                .clicked()
                {
                    let snap = build_view.bim_bus.project.clone();
                    build_view.bim_bus.undo_stack.push(snap);
                    build_view.bim_bus.redo_stack.clear();
                    build_view.bim_bus.revision = build_view.bim_bus.revision.wrapping_add(1);
                    let msg = crate::core::apply_eigengate_retrofit_to_bim(
                        &mut build_view.bim_bus.project,
                        target_fem_id,
                        strategy,
                    );
                    build_view.bim_bus.log.push(msg.clone());
                    self.push_trace(msg, true);
                    actions.sync_fem_and_earth = true;
                    actions.run_eigen_fusion_audit = true;
                }
            });
    }

    pub(super) fn render_3d_gizmo_nudge_controls(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        element_id: usize,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
        actions: &mut SpatialHudActions,
    ) {
        ui.add_space(4.0);
        Frame::new()
            .fill(theme.ribbon_tray_fill())
            .stroke(Stroke::new(0.9, theme.border_subtle))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(Margin::symmetric(8, 6))
            .show(ui, |ui| {
                ui.set_max_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    let g_on = universal_canvas.gizmo_enabled;
                    if icons::icon_button(
                        ui,
                        AppIcon::Target,
                        if g_on { "3D Gizmo: ON" } else { "3D Gizmo: OFF" },
                        9.6,
                        if g_on { Color32::WHITE } else { theme.text_primary },
                        if g_on { theme.accent_blue } else { theme.bg_card },
                        Stroke::new(
                            0.9,
                            if g_on { theme.accent_blue } else { theme.border_subtle },
                        ),
                        CornerRadius::same(6),
                        Vec2::new(0.0, 21.0),
                    )
                    .clicked()
                    {
                        universal_canvas.gizmo_enabled = !g_on;
                    }
                    let xr_on = universal_canvas.concrete_xray_mode;
                    if icons::icon_button(
                        ui,
                        AppIcon::Layers,
                        if xr_on { "X-Ray RC: ON" } else { "X-Ray RC" },
                        9.6,
                        if xr_on { Color32::WHITE } else { theme.text_primary },
                        if xr_on { theme.accent_orange } else { theme.bg_card },
                        Stroke::new(
                            0.9,
                            if xr_on { theme.accent_orange } else { theme.border_subtle },
                        ),
                        CornerRadius::same(6),
                        Vec2::new(0.0, 21.0),
                    )
                    .clicked()
                    {
                        universal_canvas.concrete_xray_mode = !xr_on;
                        if universal_canvas.concrete_xray_mode {
                            universal_canvas.rebar_3d_visible = true;
                            if build_view.bim_bus.project.rebars.is_empty() {
                                let _ = build_view.bim_bus.execute(
                                    crate::core::BimCommand::ReinforceAllConcrete {
                                        preset: crate::core::RebarPreset::default(),
                                    },
                                );
                            }
                            actions.sync_fem_and_earth = true;
                        }
                    }
                    for step in [100.0_f64, 250.0, 500.0, 1000.0] {
                        let active = (universal_canvas.gizmo_snap_step_mm - step).abs() < 1.0;
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(format!("{step:.0}mm"))
                                        .size(9.2)
                                        .color(if active { Color32::WHITE } else { theme.text_secondary }),
                                )
                                .fill(if active { theme.accent_blue } else { theme.bg_card })
                                .corner_radius(CornerRadius::same(5))
                                .min_size(Vec2::new(0.0, 20.0)),
                            )
                            .clicked()
                        {
                            universal_canvas.gizmo_snap_step_mm = step;
                        }
                    }
                });
                ui.add_space(4.0);
                let multi_cnt = universal_canvas.selected_bim_elements.len();
                if multi_cnt > 1 {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new(format!("{multi_cnt} Selected (Batch)"))
                                .size(9.6)
                                .strong()
                                .color(theme.accent_orange),
                        );
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new("Clear").size(9.0).color(theme.text_secondary),
                                )
                                .fill(theme.bg_card)
                                .stroke(Stroke::new(0.8, theme.border_subtle))
                                .corner_radius(CornerRadius::same(5))
                                .min_size(Vec2::new(40.0, 19.0)),
                            )
                            .clicked()
                        {
                            universal_canvas.clear_bim_selection();
                            self.selected_target = None;
                        }
                    });
                    ui.add_space(3.0);
                }
                let step_mm = universal_canvas.gizmo_snap_step_mm.clamp(50.0, 2000.0);
                let batch_targets = universal_canvas.active_bim_selection_list();
                ui.horizontal_wrapped(|ui| {
                    for (lbl, dx, dy) in [
                        ("-X", -step_mm, 0.0),
                        ("+X", step_mm, 0.0),
                        ("-Y", 0.0, -step_mm),
                        ("+Y", 0.0, step_mm),
                    ] {
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(lbl).size(9.6).strong().color(theme.text_primary),
                                )
                                .fill(theme.bg_card)
                                .stroke(Stroke::new(0.9, theme.border_subtle))
                                .corner_radius(CornerRadius::same(5))
                                .min_size(Vec2::new(36.0, 21.0)),
                            )
                            .clicked()
                        {
                            let cmd = if batch_targets.len() > 1 {
                                BimCommand::MoveElementsBatch {
                                    targets: batch_targets.clone(),
                                    delta: crate::core::P2(dx, dy),
                                }
                            } else {
                                BimCommand::MoveElement {
                                    element_id,
                                    delta: crate::core::P2(dx, dy),
                                }
                            };
                            if let Ok(msg) = build_view.bim_bus.execute(cmd) {
                                actions.sync_fem_and_earth = true;
                                self.push_trace(msg, true);
                            }
                        }
                    }
                    if !batch_targets.is_empty() {
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new("+Copy")
                                        .size(9.2)
                                        .strong()
                                        .color(theme.accent_blue),
                                )
                                .fill(theme.bg_card)
                                .stroke(Stroke::new(0.9, theme.accent_blue.gamma_multiply(0.55)))
                                .corner_radius(CornerRadius::same(5))
                                .min_size(Vec2::new(46.0, 21.0)),
                            )
                            .on_hover_text("Copy selected elements +4m along X (1-turn Undo)")
                            .clicked()
                        {
                            if let Ok(msg) = build_view.bim_bus.execute(
                                BimCommand::CopyElementsOffset {
                                    targets: batch_targets.clone(),
                                    delta: crate::core::P2((step_mm * 4.0).max(2000.0), 0.0),
                                },
                            ) {
                                actions.sync_fem_and_earth = true;
                                self.push_trace(msg, true);
                            }
                        }
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new("Array 3x1")
                                        .size(9.2)
                                        .strong()
                                        .color(theme.accent_green),
                                )
                                .fill(theme.bg_card)
                                .stroke(Stroke::new(0.9, theme.accent_green.gamma_multiply(0.55)))
                                .corner_radius(CornerRadius::same(5))
                                .min_size(Vec2::new(56.0, 21.0)),
                            )
                            .on_hover_text("Parametric linear array 3x1 at 4000mm X spacing")
                            .clicked()
                        {
                            if let Ok(msg) = build_view.bim_bus.execute(BimCommand::ArrayElements {
                                targets: batch_targets.clone(),
                                count_x: 3,
                                spacing_x_mm: 4000.0,
                                count_y: 1,
                                spacing_y_mm: 0.0,
                                story_copies: 0,
                            }) {
                                actions.sync_fem_and_earth = true;
                                self.push_trace(msg, true);
                            }
                        }
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new("Copy Up")
                                        .size(9.2)
                                        .strong()
                                        .color(theme.accent_orange),
                                )
                                .fill(theme.bg_card)
                                .stroke(Stroke::new(0.9, theme.accent_orange.gamma_multiply(0.55)))
                                .corner_radius(CornerRadius::same(5))
                                .min_size(Vec2::new(52.0, 21.0)),
                            )
                            .on_hover_text("Duplicate selected elements to next upper story (+3.5m)")
                            .clicked()
                        {
                            if let Ok(msg) = build_view.bim_bus.execute(BimCommand::ArrayElements {
                                targets: batch_targets.clone(),
                                count_x: 1,
                                spacing_x_mm: 0.0,
                                count_y: 1,
                                spacing_y_mm: 0.0,
                                story_copies: 1,
                            }) {
                                actions.sync_fem_and_earth = true;
                                self.push_trace(msg, true);
                            }
                        }
                        if batch_targets.len() > 1
                            && ui
                                .add(
                                    egui::Button::new(
                                        RichText::new(format!("Del ({})", batch_targets.len()))
                                            .size(9.2)
                                            .strong()
                                            .color(theme.accent_red),
                                    )
                                    .fill(theme.bg_card)
                                    .stroke(Stroke::new(0.9, theme.accent_red.gamma_multiply(0.55)))
                                    .corner_radius(CornerRadius::same(5))
                                    .min_size(Vec2::new(48.0, 21.0)),
                                )
                                .on_hover_text("Delete all selected BIM elements (1-turn Undo)")
                                .clicked()
                        {
                            if let Ok(msg) = build_view.bim_bus.execute(
                                BimCommand::DeleteElementsBatch {
                                    targets: batch_targets.clone(),
                                },
                            ) {
                                universal_canvas.clear_bim_selection();
                                self.selected_target = None;
                                actions.sync_fem_and_earth = true;
                                self.push_trace(msg, true);
                            }
                        }
                    }
                });
                if !batch_targets.is_empty() {
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        for (lbl, ang) in [
                            ("Rot -15°", -15.0_f64),
                            ("Rot +15°", 15.0_f64),
                            ("Rot 90°", 90.0_f64),
                        ] {
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new(lbl)
                                            .size(9.0)
                                            .strong()
                                            .color(theme.accent_orange),
                                    )
                                    .fill(theme.bg_card)
                                    .stroke(Stroke::new(
                                        0.9,
                                        theme.accent_orange.gamma_multiply(0.55),
                                    ))
                                    .corner_radius(CornerRadius::same(5))
                                    .min_size(Vec2::new(0.0, 20.0)),
                                )
                                .on_hover_text("Rotate selected BIM elements around centroid")
                                .clicked()
                            {
                                if let Ok(msg) =
                                    build_view.bim_bus.execute(BimCommand::RotateElementsBatch {
                                        targets: batch_targets.clone(),
                                        angle_deg: ang,
                                        pivot_mm: None,
                                    })
                                {
                                    actions.sync_fem_and_earth = true;
                                    self.push_trace(msg, true);
                                }
                            }
                        }
                        for (lbl, is_x_axis) in [("Mirror X", true), ("Mirror Y", false)] {
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new(lbl)
                                            .size(9.0)
                                            .strong()
                                            .color(theme.accent_blue),
                                    )
                                    .fill(theme.bg_card)
                                    .stroke(Stroke::new(
                                        0.9,
                                        theme.accent_blue.gamma_multiply(0.55),
                                    ))
                                    .corner_radius(CornerRadius::same(5))
                                    .min_size(Vec2::new(0.0, 20.0)),
                                )
                                .on_hover_text("Mirror-copy selected elements across centroid axis")
                                .clicked()
                            {
                                let c = build_view
                                    .bim_bus
                                    .project
                                    .selection_centroid_mm(&batch_targets)
                                    .unwrap_or(crate::core::P2(0.0, 0.0));
                                let (axis_a, axis_b) = if is_x_axis {
                                    (c, crate::core::P2(c.0, c.1 + 1000.0))
                                } else {
                                    (c, crate::core::P2(c.0 + 1000.0, c.1))
                                };
                                if let Ok(msg) =
                                    build_view.bim_bus.execute(BimCommand::MirrorElementsBatch {
                                        targets: batch_targets.clone(),
                                        axis_a,
                                        axis_b,
                                        copy: true,
                                    })
                                {
                                    actions.sync_fem_and_earth = true;
                                    self.push_trace(msg, true);
                                }
                            }
                        }
                        if let Some(SmartSelectionTarget::Beam(run_id)) = self.selected_target {
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("Split 50%")
                                            .size(9.0)
                                            .strong()
                                            .color(theme.accent_green),
                                    )
                                    .fill(theme.bg_card)
                                    .stroke(Stroke::new(
                                        0.9,
                                        theme.accent_green.gamma_multiply(0.55),
                                    ))
                                    .corner_radius(CornerRadius::same(5))
                                    .min_size(Vec2::new(0.0, 20.0)),
                                )
                                .on_hover_text("Split selected beam/run cleanly at 50% midpoint")
                                .clicked()
                            {
                                if let Ok(msg) = build_view.bim_bus.execute(BimCommand::SplitBeamRun {
                                    run_id,
                                    ratio: 0.5,
                                }) {
                                    actions.sync_fem_and_earth = true;
                                    self.push_trace(msg, true);
                                }
                            }
                        }
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new("+X-Brace")
                                        .size(9.0)
                                        .strong()
                                        .color(theme.accent_orange),
                                )
                                .fill(theme.bg_card)
                                .stroke(Stroke::new(
                                    0.9,
                                    theme.accent_orange.gamma_multiply(0.55),
                                ))
                                .corner_radius(CornerRadius::same(5))
                                .min_size(Vec2::new(0.0, 20.0)),
                            )
                            .on_hover_text("Add structural diagonal X-brace on active perimeter bay")
                            .clicked()
                        {
                            let pref_lvl = universal_canvas.earth_bim_author.base_level_id.max(1);
                            if let Some((b_id, t_id, s_mm, e_mm)) =
                                build_view.bim_bus.project.default_bracing_bay(pref_lvl, 0)
                            {
                                if let Ok(msg) =
                                    build_view.bim_bus.execute(BimCommand::AddDiagonalBrace {
                                        base_level_id: b_id,
                                        top_level_id: t_id,
                                        start_mm: s_mm,
                                        end_mm: e_mm,
                                        x_brace: true,
                                        profile_name: "W150x24".to_string(),
                                        width_mm: 150.0,
                                        depth_mm: 150.0,
                                    })
                                {
                                    actions.sync_fem_and_earth = true;
                                    self.push_trace(msg, true);
                                }
                            }
                        }
                    });
                }
                if let Some(audit) = build_view
                    .bim_bus
                    .project
                    .compute_rebar_bbs_report()
                    .member_audits
                    .into_iter()
                    .find(|m| m.host_id == element_id)
                {
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        let rho_col = if !audit.sni_compliant {
                            theme.accent_red
                        } else if audit.congested {
                            theme.accent_orange
                        } else {
                            theme.accent_green
                        };
                        ui.label(
                            RichText::new(format!(
                                "Rebar: {}L+{}S • {:.1}kg • ρ {:.2}%",
                                audit.longitudinal_count,
                                audit.stirrup_count,
                                audit.total_weight_kg,
                                audit.rho_pct
                            ))
                            .size(9.4)
                            .color(rho_col),
                        );
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new("BBS S-120").size(9.2).color(theme.accent_blue),
                                )
                                .fill(theme.bg_card)
                                .stroke(Stroke::new(0.8, theme.accent_blue.gamma_multiply(0.5)))
                                .corner_radius(CornerRadius::same(5))
                                .min_size(Vec2::new(0.0, 19.0)),
                            )
                            .clicked()
                        {
                            actions.export_rebar_bbs_s120 = true;
                        }
                    });
                }
            });
    }

    pub(super) fn render_structural_kpi_strip(
        &self,
        ui: &mut Ui,
        theme: &MacTheme,
        fem_member: Option<&StructuralMember>,
    ) {
        let dcr = fem_member.map(|m| m.utilization * 100.0).unwrap_or(42.0);
        let eigengate = fem_member.map(|m| m.eigengate).unwrap_or(0.89);
        let force = fem_member.map(|m| m.force_kn).unwrap_or(-420.0);
        let dcr_col = if dcr > 85.0 {
            theme.accent_red
        } else if dcr > 65.0 {
            theme.accent_orange
        } else {
            theme.accent_green
        };
        let eigengate_col = if eigengate >= 0.70 {
            theme.accent_green
        } else {
            theme.accent_orange
        };

        ui.columns(3, |cols| {
            Self::kpi_chip(&mut cols[0], theme, "DCR", &format!("{dcr:.1}%"), dcr_col);
            Self::kpi_chip(&mut cols[1], theme, "EigenGate", &format!("{eigengate:.3}"), eigengate_col);
            Self::kpi_chip(&mut cols[2], theme, "FORCE", &format!("{force:.0}kN"), theme.accent_blue);
        });
    }

    pub(super) fn kpi_chip(ui: &mut Ui, theme: &MacTheme, label: &str, val: &str, col: Color32) {
        Frame::new()
            .fill(theme.bg_card)
            .corner_radius(CornerRadius::same(8))
            .stroke(Stroke::new(1.0, theme.border_subtle))
            .inner_margin(Margin::symmetric(8, 5))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new(label).size(9.0).color(theme.text_muted));
                    ui.label(RichText::new(val).size(12.0).strong().color(col));
                });
            });
    }

    pub(super) fn render_kv_row(ui: &mut Ui, theme: &MacTheme, k: &str, v: &str, col: Color32) {
        ui.horizontal(|ui| {
            ui.label(RichText::new(k).size(10.8).color(theme.text_secondary));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(RichText::new(v).size(10.8).strong().color(col));
            });
        });
        ui.add_space(2.0);
    }

    /// Resolves hosted longitudinal rebars for a column or beam and draws the 2D RC section preview.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_hosted_rc_section_preview(
        ui: &mut Ui,
        theme: &MacTheme,
        project: &BimProject,
        host_id: usize,
        width_mm: f64,
        depth_mm: f64,
        is_column: bool,
        fem_member: Option<&StructuralMember>,
    ) {
        let hosted_rebars: Vec<_> = project
            .rebars
            .iter()
            .filter(|rb| rb.host_id == host_id && !rb.closed_stirrup)
            .collect();
        let rebar_bars = if hosted_rebars.is_empty() {
            if is_column { 8 } else { 6 }
        } else {
            hosted_rebars.iter().map(|rb| rb.count.max(1)).sum()
        };
        let bar_dia_mm = hosted_rebars
            .first()
            .map(|rb| rb.diameter_mm)
            .unwrap_or(if is_column { 19.0 } else { 16.0 });
        let default_util = if is_column { 0.42 } else { 0.36 };
        let default_eigengate = if is_column { 0.89 } else { 0.88 };
        Self::render_rc_cross_section_preview(
            ui,
            theme,
            width_mm,
            depth_mm,
            is_column,
            rebar_bars,
            bar_dia_mm,
            fem_member.map(|m| m.utilization).unwrap_or(default_util),
            fem_member.map(|m| m.eigengate).unwrap_or(default_eigengate),
        );
    }

    /// Renders a live 2D reinforced-concrete cross-section & rebar cage mini-canvas alongside
    /// LRFD DCR% and EigenGate redundancy gauges inside the Smart Element Pop-Up.
    #[allow(clippy::too_many_arguments)]
    pub fn render_rc_cross_section_preview(
        ui: &mut Ui,
        theme: &MacTheme,
        width_mm: f64,
        depth_mm: f64,
        is_column: bool,
        rebar_bars: usize,
        bar_dia_mm: f64,
        util_ratio: f64,
        eigengate_score: f64,
    ) {
        let avail_w = ui.available_width().max(150.0);
        Frame::new()
            .fill(theme.bg_sidebar)
            .corner_radius(CornerRadius::same(8))
            .stroke(Stroke::new(0.8, theme.border_subtle))
            .inner_margin(Margin::same(6))
            .show(ui, |ui| {
                ui.set_max_width((avail_w - 4.0).max(140.0));
                ui.horizontal(|ui| {
                    let (canvas_rect, _) =
                        ui.allocate_exact_size(Vec2::new(68.0, 68.0), egui::Sense::hover());
                    let painter = ui.painter_at(canvas_rect);
                    let max_dim = (width_mm.max(depth_mm) as f32).max(100.0);
                    let scale = 52.0 / max_dim;
                    let bw = (width_mm as f32 * scale).clamp(18.0, 52.0);
                    let bh = (depth_mm as f32 * scale).clamp(18.0, 52.0);
                    let sec_rect = Rect::from_center_size(canvas_rect.center(), Vec2::new(bw, bh));

                    painter.rect_filled(
                        sec_rect,
                        CornerRadius::same(2),
                        if theme.is_dark() {
                            Color32::from_rgba_unmultiplied(113, 113, 122, 92)
                        } else {
                            Color32::from_rgba_unmultiplied(113, 113, 122, 72)
                        },
                    );
                    painter.rect_stroke(
                        sec_rect,
                        CornerRadius::same(2),
                        Stroke::new(1.2, theme.text_secondary),
                        egui::StrokeKind::Inside,
                    );

                    // 40 mm concrete cover stirrup hoop inset
                    let hoop_rect = sec_rect.shrink(4.5);
                    if hoop_rect.width() > 6.0 && hoop_rect.height() > 6.0 {
                        painter.rect_stroke(
                            hoop_rect,
                            CornerRadius::same(2),
                            Stroke::new(1.1, theme.accent_orange.gamma_multiply(0.9)),
                            egui::StrokeKind::Inside,
                        );
                        let n_bars = rebar_bars.clamp(4, 16);
                        let mut bar_pts = vec![
                            hoop_rect.left_top(),
                            hoop_rect.right_top(),
                            hoop_rect.right_bottom(),
                            hoop_rect.left_bottom(),
                        ];
                        let extra = n_bars.saturating_sub(4);
                        if extra > 0 {
                            if is_column {
                                for k in 0..extra {
                                    let side = k % 4;
                                    let slot = (k / 4) + 1;
                                    let per_side = (extra / 4) + usize::from(side < extra % 4);
                                    let t = (slot as f32) / ((per_side + 1) as f32);
                                    let pt = match side {
                                        0 => egui::pos2(
                                            egui::lerp(hoop_rect.left()..=hoop_rect.right(), t),
                                            hoop_rect.top(),
                                        ),
                                        1 => egui::pos2(
                                            hoop_rect.right(),
                                            egui::lerp(hoop_rect.top()..=hoop_rect.bottom(), t),
                                        ),
                                        2 => egui::pos2(
                                            egui::lerp(hoop_rect.left()..=hoop_rect.right(), t),
                                            hoop_rect.bottom(),
                                        ),
                                        _ => egui::pos2(
                                            hoop_rect.left(),
                                            egui::lerp(hoop_rect.top()..=hoop_rect.bottom(), t),
                                        ),
                                    };
                                    bar_pts.push(pt);
                                }
                            } else {
                                let top_n = extra / 2;
                                let bot_n = extra - top_n;
                                for i in 0..top_n {
                                    let t = ((i + 1) as f32) / ((top_n + 1) as f32);
                                    bar_pts.push(egui::pos2(
                                        egui::lerp(hoop_rect.left()..=hoop_rect.right(), t),
                                        hoop_rect.top(),
                                    ));
                                }
                                for i in 0..bot_n {
                                    let t = ((i + 1) as f32) / ((bot_n + 1) as f32);
                                    bar_pts.push(egui::pos2(
                                        egui::lerp(hoop_rect.left()..=hoop_rect.right(), t),
                                        hoop_rect.bottom(),
                                    ));
                                }
                            }
                        }
                        let bar_col = Color32::from_rgb(56, 189, 248);
                        for pt in bar_pts {
                            painter.circle_filled(pt, 2.2, bar_col);
                        }
                    }

                    ui.vertical(|ui| {
                        let gauge_w = ui.available_width().clamp(72.0, 210.0);
                        ui.label(
                            RichText::new(format!(
                                "{:.0}×{:.0} mm • {}-D{:.0}",
                                width_mm, depth_mm, rebar_bars, bar_dia_mm
                            ))
                            .size(9.8)
                            .monospace()
                            .strong()
                            .color(theme.text_primary),
                        );
                        ui.add_space(3.0);

                        let dcr_frac = (util_ratio as f32).clamp(0.0, 1.0);
                        let dcr_col = if util_ratio > 0.85 {
                            theme.accent_red
                        } else if util_ratio > 0.65 {
                            theme.accent_orange
                        } else {
                            theme.accent_green
                        };
                        ui.label(
                            RichText::new(format!("LRFD DCR: {:.1}%", util_ratio * 100.0))
                                .size(9.2)
                                .monospace()
                                .color(dcr_col),
                        );
                        let (dcr_bar, _) =
                            ui.allocate_exact_size(Vec2::new(gauge_w, 7.0), egui::Sense::hover());
                        ui.painter().rect_filled(dcr_bar, CornerRadius::same(3), theme.bg_card);
                        let dcr_fill = Rect::from_min_size(
                            dcr_bar.min,
                            Vec2::new((dcr_bar.width() * dcr_frac).max(2.0), dcr_bar.height()),
                        );
                        ui.painter().rect_filled(dcr_fill, CornerRadius::same(3), dcr_col);

                        ui.add_space(3.0);
                        let eigengate_frac = (eigengate_score as f32).clamp(0.0, 1.0);
                        let eigengate_col = if eigengate_score >= 0.70 {
                            theme.accent_green
                        } else if eigengate_score >= 0.60 {
                            theme.accent_orange
                        } else {
                            theme.accent_red
                        };
                        ui.label(
                            RichText::new(format!("EigenGate: {:.3} (Target ≥ 0.70)", eigengate_score))
                                .size(9.2)
                                .monospace()
                                .color(eigengate_col),
                        );
                        let (eigengate_bar, _) =
                            ui.allocate_exact_size(Vec2::new(gauge_w, 7.0), egui::Sense::hover());
                        ui.painter().rect_filled(eigengate_bar, CornerRadius::same(3), theme.bg_card);
                        let eigengate_fill = Rect::from_min_size(
                            eigengate_bar.min,
                            Vec2::new((eigengate_bar.width() * eigengate_frac).max(2.0), eigengate_bar.height()),
                        );
                        ui.painter().rect_filled(eigengate_fill, CornerRadius::same(3), eigengate_col);
                        let target_x = eigengate_bar.left() + eigengate_bar.width() * 0.70;
                        ui.painter().line_segment(
                            [
                                egui::pos2(target_x, eigengate_bar.top() - 1.0),
                                egui::pos2(target_x, eigengate_bar.bottom() + 1.0),
                            ],
                            Stroke::new(1.3, Color32::WHITE),
                        );
                    });
                });
            });
    }

    /// Renders a live 2D Shear-Wall Special Boundary Element (SBE) confinement & web rebar
    /// horizontal section preview inside the Smart Element Pop-Up.
    pub fn render_wall_sbe_section_preview(
        ui: &mut Ui,
        theme: &MacTheme,
        wall: &crate::core::bim::BimWall,
    ) {
        let avail_w = ui.available_width().max(150.0);
        Frame::new()
            .fill(theme.bg_sidebar)
            .corner_radius(CornerRadius::same(8))
            .stroke(Stroke::new(0.8, theme.border_subtle))
            .inner_margin(Margin::same(6))
            .show(ui, |ui| {
                ui.set_max_width((avail_w - 4.0).max(140.0));
                ui.horizontal(|ui| {
                    let (canvas_rect, _) =
                        ui.allocate_exact_size(Vec2::new(82.0, 48.0), egui::Sense::hover());
                    let painter = ui.painter_at(canvas_rect);
                    let w_px = 72.0_f32;
                    let h_px = ((wall.thickness_mm as f32 / wall.length_mm().max(600.0) as f32) * w_px)
                        .clamp(12.0, 26.0);
                    let body = Rect::from_center_size(canvas_rect.center(), Vec2::new(w_px, h_px));
                    painter.rect_filled(
                        body,
                        CornerRadius::same(2),
                        theme.accent_blue.gamma_multiply(0.28),
                    );
                    painter.rect_stroke(
                        body,
                        CornerRadius::same(2),
                        Stroke::new(1.1, theme.text_secondary),
                        egui::StrokeKind::Inside,
                    );
                    let sbe_w = (w_px * 0.16).max(8.0);
                    for sbe_x in [body.left(), body.right() - sbe_w] {
                        let sbe_rect = Rect::from_min_size(
                            egui::pos2(sbe_x, body.top()),
                            Vec2::new(sbe_w, h_px),
                        )
                        .shrink(1.8);
                        painter.rect_stroke(
                            sbe_rect,
                            CornerRadius::same(1),
                            Stroke::new(1.1, theme.accent_orange),
                            egui::StrokeKind::Inside,
                        );
                        for pt in [
                            sbe_rect.left_top(),
                            sbe_rect.right_top(),
                            sbe_rect.right_bottom(),
                            sbe_rect.left_bottom(),
                        ] {
                            painter.circle_filled(pt, 1.8, theme.accent_blue);
                        }
                    }
                    // Double-curtain web rebar dots along wall centerline
                    for i in 1..=3 {
                        let t = i as f32 / 4.0;
                        let wx = egui::lerp((body.left() + sbe_w)..=(body.right() - sbe_w), t);
                        painter.circle_filled(
                            egui::pos2(wx, body.top() + 3.0),
                            1.4,
                            theme.accent_green,
                        );
                        painter.circle_filled(
                            egui::pos2(wx, body.bottom() - 3.0),
                            1.4,
                            theme.accent_green,
                        );
                    }
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(format!(
                                "Wall L={:.2}m × t={:.0}mm",
                                wall.length_mm() * 0.001,
                                wall.thickness_mm
                            ))
                            .size(9.8)
                            .monospace()
                            .strong()
                            .color(theme.text_primary),
                        );
                        ui.label(
                            RichText::new(format!(
                                "{} • {} openings • SBE {}",
                                if wall.is_structural { "Shear Wall" } else { "Partition" },
                                wall.openings.len(),
                                if wall.is_structural { "Confined" } else { "Min" }
                            ))
                            .size(9.0)
                            .color(theme.accent_blue),
                        );
                    });
                });
            });
    }

    /// Renders a live 2D Foundation Footing plan with critical `d/2` punching-shear perimeter `b0`,
    /// 4 corner subsurface pile seats, and soil bearing utilization gauge inside the Smart Pop-Up.
    pub fn render_footing_punching_and_pile_preview(
        ui: &mut Ui,
        theme: &MacTheme,
        ft: &crate::core::bim::BimFooting,
        est_bearing_kpa: f64,
        qa_kpa: f64,
    ) {
        let avail_w = ui.available_width().max(150.0);
        Frame::new()
            .fill(theme.bg_sidebar)
            .corner_radius(CornerRadius::same(8))
            .stroke(Stroke::new(0.8, theme.border_subtle))
            .inner_margin(Margin::same(6))
            .show(ui, |ui| {
                ui.set_max_width((avail_w - 4.0).max(140.0));
                ui.horizontal(|ui| {
                    let (canvas_rect, _) =
                        ui.allocate_exact_size(Vec2::new(66.0, 66.0), egui::Sense::hover());
                    let painter = ui.painter_at(canvas_rect);
                    let max_d = ft.width_mm.max(ft.length_mm).max(400.0) as f32;
                    let sc = 50.0 / max_d;
                    let fw = (ft.width_mm as f32 * sc).clamp(24.0, 52.0);
                    let fl = (ft.length_mm as f32 * sc).clamp(24.0, 52.0);
                    let f_rect = Rect::from_center_size(canvas_rect.center(), Vec2::new(fw, fl));
                    painter.rect_filled(
                        f_rect,
                        CornerRadius::same(3),
                        theme.accent_orange.gamma_multiply(0.24),
                    );
                    painter.rect_stroke(
                        f_rect,
                        CornerRadius::same(3),
                        Stroke::new(1.2, theme.accent_orange),
                        egui::StrokeKind::Inside,
                    );
                    // 4 deep pile locations
                    let p_in = f_rect.shrink(6.0);
                    for corner in [
                        p_in.left_top(),
                        p_in.right_top(),
                        p_in.right_bottom(),
                        p_in.left_bottom(),
                    ] {
                        painter.circle_stroke(corner, 3.2, Stroke::new(1.2, theme.accent_blue));
                    }
                    // d/2 critical punching-shear perimeter & central column stub
                    let punch_rect = Rect::from_center_size(
                        canvas_rect.center(),
                        Vec2::new(fw * 0.48, fl * 0.48),
                    );
                    painter.rect_stroke(
                        punch_rect,
                        CornerRadius::same(2),
                        Stroke::new(1.1, theme.accent_green),
                        egui::StrokeKind::Inside,
                    );
                    let col_stub = Rect::from_center_size(
                        canvas_rect.center(),
                        Vec2::new((fw * 0.24).max(8.0), (fl * 0.24).max(8.0)),
                    );
                    painter.rect_filled(col_stub, CornerRadius::same(1), theme.text_secondary);

                    ui.vertical(|ui| {
                        let gauge_w = ui.available_width().clamp(72.0, 200.0);
                        ui.label(
                            RichText::new(format!(
                                "{:.0}×{:.0}×{:.0} mm",
                                ft.width_mm, ft.length_mm, ft.thickness_mm
                            ))
                            .size(9.8)
                            .monospace()
                            .strong()
                            .color(theme.text_primary),
                        );
                        let ratio = (est_bearing_kpa / qa_kpa.max(1.0)) as f32;
                        let col = if ratio > 0.95 {
                            theme.accent_red
                        } else if ratio > 0.75 {
                            theme.accent_orange
                        } else {
                            theme.accent_green
                        };
                        ui.label(
                            RichText::new(format!(
                                "qu/qa: {:.0}/{:.0} kPa ({:.0}%)",
                                est_bearing_kpa,
                                qa_kpa,
                                ratio * 100.0
                            ))
                            .size(9.0)
                            .monospace()
                            .color(col),
                        );
                        let (bar, _) =
                            ui.allocate_exact_size(Vec2::new(gauge_w, 7.0), egui::Sense::hover());
                        ui.painter().rect_filled(bar, CornerRadius::same(3), theme.bg_card);
                        ui.painter().rect_filled(
                            Rect::from_min_size(
                                bar.min,
                                Vec2::new((bar.width() * ratio.clamp(0.0, 1.0)).max(2.0), bar.height()),
                            ),
                            CornerRadius::same(3),
                            col,
                        );
                    });
                });
            });
    }

    /// Renders a live 2D Two-Way Slab reinforcement mesh & thickness summary diagram inside the Smart Pop-Up.
    pub fn render_slab_twoway_preview(
        ui: &mut Ui,
        theme: &MacTheme,
        slab: &crate::core::bim::BimSlab,
        area_m2: f64,
    ) {
        let avail_w = ui.available_width().max(150.0);
        Frame::new()
            .fill(theme.bg_sidebar)
            .corner_radius(CornerRadius::same(8))
            .stroke(Stroke::new(0.8, theme.border_subtle))
            .inner_margin(Margin::same(6))
            .show(ui, |ui| {
                ui.set_max_width((avail_w - 4.0).max(140.0));
                ui.horizontal(|ui| {
                    let (canvas_rect, _) =
                        ui.allocate_exact_size(Vec2::new(66.0, 54.0), egui::Sense::hover());
                    let painter = ui.painter_at(canvas_rect);
                    let panel = Rect::from_center_size(canvas_rect.center(), Vec2::new(54.0, 42.0));
                    painter.rect_filled(
                        panel,
                        CornerRadius::same(3),
                        theme.accent_blue.gamma_multiply(0.22),
                    );
                    painter.rect_stroke(
                        panel,
                        CornerRadius::same(3),
                        Stroke::new(1.1, theme.text_secondary),
                        egui::StrokeKind::Inside,
                    );
                    for k in 1..=3 {
                        let f = k as f32 / 4.0;
                        let gx = egui::lerp(panel.left()..=panel.right(), f);
                        let gy = egui::lerp(panel.top()..=panel.bottom(), f);
                        painter.line_segment(
                            [egui::pos2(gx, panel.top() + 3.0), egui::pos2(gx, panel.bottom() - 3.0)],
                            Stroke::new(0.9, theme.accent_green.gamma_multiply(0.8)),
                        );
                        painter.line_segment(
                            [egui::pos2(panel.left() + 3.0, gy), egui::pos2(panel.right() - 3.0, gy)],
                            Stroke::new(0.9, theme.accent_blue.gamma_multiply(0.85)),
                        );
                    }
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(format!(
                                "{} • h={:.0}mm",
                                if slab.is_roof { "Roof Slab" } else { "2-Way Slab" },
                                slab.thickness_mm
                            ))
                            .size(9.8)
                            .monospace()
                            .strong()
                            .color(theme.text_primary),
                        );
                        ui.label(
                            RichText::new(format!(
                                "Area {:.1} m² • {} shafts",
                                area_m2,
                                slab.openings.len()
                            ))
                            .size(9.0)
                            .color(theme.accent_blue),
                        );
                    });
                });
            });
    }

    /// Renders a compact lens colorbar legend inside Dynamic Island whenever a structural
    /// visualization lens (`DCR%`, `EigenGate`, `Moment/Force`, `Deformed`, `Modal`, `4D`) is active.
    pub(super) fn render_active_lens_colorbar_strip(
        &self,
        ui: &mut Ui,
        theme: &MacTheme,
        max_dcr: f64,
        min_eigengate: f64,
        fem_cache: &crate::views::universal_canvas::EarthStructuralRenderCache,
        active_modal_mode: usize,
        panel_w: f32,
    ) {
        if self.active_lens == SpatialLens::Clean {
            return;
        }
        let strip_w = (panel_w - 8.0).max(160.0);
        Frame::new()
            .fill(theme.bg_sidebar.gamma_multiply(0.85))
            .corner_radius(CornerRadius::same(8))
            .stroke(Stroke::new(0.8, theme.border_subtle))
            .inner_margin(Margin::symmetric(8, 3))
            .show(ui, |ui| {
                ui.set_max_width(strip_w);
                ui.horizontal_wrapped(|ui| {
                    match self.active_lens {
                        SpatialLens::DcrHeatmap => {
                            ui.label(
                                RichText::new("DCR% Legend:")
                                    .size(9.3)
                                    .strong()
                                    .color(theme.text_secondary),
                            );
                            for (lbl, col) in [
                                ("<50% Optimal", theme.accent_green),
                                ("50–70% Mod", Color32::from_rgb(56, 189, 248)),
                                ("70–85% High", theme.accent_orange),
                                (">85% Crit", theme.accent_red),
                            ] {
                                ui.colored_label(col, RichText::new(format!("■ {lbl}")).size(9.2));
                            }
                            ui.label(
                                RichText::new(format!("Peak {max_dcr:.0}%"))
                                    .size(9.3)
                                    .monospace()
                                    .color(theme.text_primary),
                            );
                        }
                        SpatialLens::EigenGateRedundancy => {
                            ui.label(
                                RichText::new("EigenGate Legend:")
                                    .size(9.3)
                                    .strong()
                                    .color(theme.text_secondary),
                            );
                            for (lbl, col) in [
                                ("<0.60 Fragile", theme.accent_red),
                                ("0.60–0.70 Warn", theme.accent_orange),
                                ("0.70–0.85 Good", Color32::from_rgb(56, 189, 248)),
                                (">0.85 Redundant", theme.accent_green),
                            ] {
                                ui.colored_label(col, RichText::new(format!("■ {lbl}")).size(9.2));
                            }
                            ui.label(
                                RichText::new(format!("Min {min_eigengate:.2}"))
                                    .size(9.3)
                                    .monospace()
                                    .color(theme.text_primary),
                            );
                        }
                        SpatialLens::AxialForce
                        | SpatialLens::ShearForce
                        | SpatialLens::BendingMoment => {
                            ui.label(
                                RichText::new("Force Diagrams:")
                                    .size(9.3)
                                    .strong()
                                    .color(theme.text_secondary),
                            );
                            ui.colored_label(
                                Color32::from_rgb(244, 63, 94),
                                RichText::new("■ Beam 3D BMD (kNm)").size(9.2),
                            );
                            ui.colored_label(
                                Color32::from_rgb(192, 132, 252),
                                RichText::new("■ Col Moment/Shear Fin").size(9.2),
                            );
                            ui.label(
                                RichText::new("3D Force Ribbon Active (kNm / kN)")
                                    .size(9.2)
                                    .monospace()
                                    .color(theme.text_primary),
                            );
                        }
                        SpatialLens::DeformedShape => {
                            ui.label(
                                RichText::new("6-DOF Deformed:")
                                    .size(9.3)
                                    .strong()
                                    .color(theme.text_secondary),
                            );
                            for (lbl, col) in [
                                ("Low", Color32::from_rgb(208, 235, 225)),
                                ("Mid", Color32::from_rgb(91, 146, 165)),
                                ("High", Color32::from_rgb(245, 158, 11)),
                                ("Peak Sway", Color32::from_rgb(244, 63, 94)),
                            ] {
                                ui.colored_label(col, RichText::new(format!("■ {lbl}")).size(9.2));
                            }
                            ui.label(
                                RichText::new(format!(
                                    "Δmax {:.1}mm • Drift {:.2}%",
                                    fem_cache.max_disp_mm,
                                    fem_cache.max_story_drift_ratio * 100.0
                                ))
                                .size(9.2)
                                .monospace()
                                .color(theme.text_primary),
                            );
                        }
                        SpatialLens::ModalVibration => {
                            ui.label(
                                RichText::new("Modal Eigenmode:")
                                    .size(9.3)
                                    .strong()
                                    .color(theme.text_secondary),
                            );
                            for (lbl, col) in [
                                ("Node Base", Color32::from_rgb(208, 235, 225)),
                                ("Mid Amp", Color32::from_rgb(91, 146, 165)),
                                ("Peak Mode", Color32::from_rgb(244, 63, 94)),
                            ] {
                                ui.colored_label(col, RichText::new(format!("■ {lbl}")).size(9.2));
                            }
                            let slot = active_modal_mode.min(fem_cache.modal_modes.len().saturating_sub(1));
                            if let Some(m) = fem_cache.modal_modes.get(slot) {
                                ui.label(
                                    RichText::new(format!(
                                        "M{} • T={:.2}s • f={:.2}Hz",
                                        m.mode_number, m.period_s, m.frequency_hz
                                    ))
                                    .size(9.2)
                                    .monospace()
                                    .color(theme.text_primary),
                                );
                            }
                        }
                        SpatialLens::TimeHistoryReplay => {
                            ui.label(
                                RichText::new("EQ Plastic Hinges:")
                                    .size(9.3)
                                    .strong()
                                    .color(theme.text_secondary),
                            );
                            for (lbl, col) in [
                                ("Elastic", Color32::from_rgb(91, 146, 165)),
                                ("IO", Color32::from_rgb(10, 132, 255)),
                                ("LS", Color32::from_rgb(255, 159, 10)),
                                ("CP", Color32::from_rgb(255, 69, 58)),
                                ("Mech", Color32::from_rgb(191, 90, 242)),
                            ] {
                                ui.colored_label(col, RichText::new(format!("■ {lbl}")).size(9.2));
                            }
                        }
                        SpatialLens::ShmDigitalTwin => {
                            ui.label(
                                RichText::new("SHM Stiffness Retention:")
                                    .size(9.3)
                                    .strong()
                                    .color(theme.text_secondary),
                            );
                            for (lbl, col) in [
                                ("Intact >=88%", Color32::from_rgb(34, 197, 94)),
                                ("Warning 72-88%", Color32::from_rgb(245, 158, 11)),
                                ("Severe <72%", Color32::from_rgb(239, 68, 68)),
                            ] {
                                ui.colored_label(col, RichText::new(format!("■ {lbl}")).size(9.2));
                            }
                        }
                        SpatialLens::Erection4D => {
                            ui.label(
                                RichText::new("4D Erection:")
                                    .size(9.3)
                                    .strong()
                                    .color(theme.text_secondary),
                            );
                            for (lbl, col) in [
                                ("Ground", Color32::from_rgb(16, 185, 129)),
                                ("Mid Levels", Color32::from_rgb(56, 189, 248)),
                                ("Upper / Roof", Color32::from_rgb(251, 191, 36)),
                            ] {
                                ui.colored_label(col, RichText::new(format!("■ {lbl}")).size(9.2));
                            }
                            ui.label(
                                RichText::new(format!("Day {} Timeline", self.active_4d_day))
                                    .size(9.3)
                                    .monospace()
                                    .color(theme.text_primary),
                            );
                        }
                        SpatialLens::Clean => {}
                    }
                });
            });
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_popup_ai_actions(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        elem_name: &str,
        ai_assistant: &mut AiAssistantView,
        members: &[StructuralMember],
        projects: &[ProjectItem],
        db_components: &mut Vec<DatabaseComponent>,
    ) {
        let prompts = [
            (
                format!("Audit @{elem_name} DCR & EigenGate"),
                format!("screen eigengate and p-m-v interaction for @{elem_name}"),
            ),
            (
                format!("Check N-1 Collapse Risk"),
                format!("n-2 cascading disruption check around @{elem_name}"),
            ),
            (
                format!("Recommend Bracing / Repair"),
                "recommend eigengate bracing".to_string(),
            ),
        ];
        for (btn_lbl, query) in prompts {
            if icons::icon_button(
                ui,
                AppIcon::Sparkles,
                btn_lbl,
                10.5,
                theme.text_primary,
                theme.bg_card,
                Stroke::new(1.0, theme.border_subtle),
                CornerRadius::same(8),
                Vec2::new(ui.available_width(), 26.0),
            )
            .clicked()
            {
                self.attach_context(AiContextAttachment::SelectedElement);
                self.command_bar_expanded = true;
                ai_assistant.execute_prompt(
                    &query,
                    NavigationPillar::AnalysisSimulation,
                    members,
                    projects,
                    db_components,
                );
                self.push_trace(format!("EigenAI audited @{elem_name}"), true);
            }
            ui.add_space(4.0);
        }
        if icons::icon_button(
            ui,
            AppIcon::Bot,
            format!("Add @{elem_name} to Antigravity AI Context"),
            10.5,
            Color32::WHITE,
            theme.accent_blue,
            Stroke::NONE,
            CornerRadius::same(8),
            Vec2::new(ui.available_width(), 26.0),
        )
        .clicked()
        {
            self.attach_context(AiContextAttachment::SelectedElement);
            self.command_bar_expanded = true;
            self.request_focus_command = true;
        }
    }

}
