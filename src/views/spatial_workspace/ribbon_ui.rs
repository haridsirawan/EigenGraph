//! ribbon_ui.rs — Update `v0.8.9.2` (`2/10` -> `v0.9.0`):
//! Smart Layered 10-Category AEC Engineering Lifecycle Ribbon & Layer-2 Focus Breadcrumb Header.
//!
//! Renders:
//! - Layer 1: Unified Row A (`Vault`, `Save`, `Undo`, `Redo`, `3D`, `Project Browser`, `Properties`,
//!   10 icon-only AEC category tabs `Planning` .. `Industrialization`, and right utilities) +
//!   horizontal grouped Icon-Above-Caption tool tiles with soft-pill bottom group footers.
//! - Layer 2: Compact breadcrumb header (`<- Ribbon | Active Focus Layer | x`) when any overlay,
//!   Project Browser, drawer, inspector, or chat is active so layers swap in-place cleanly.

use super::*;
use egui::{
    Align, Align2, Color32, CornerRadius, CursorIcon, FontId, Frame, Layout, Margin, Pos2, Rect,
    Response, ScrollArea, Sense, Stroke, Ui, Vec2,
};

use crate::icons::{self, AppIcon};
use crate::models::{NavigationPillar, StructuralMember};
use crate::theme::MacTheme;
use crate::views::build::Ground3DAuthorTool;
use crate::views::universal_canvas::UniversalCanvasTool;
use crate::views::{BuildView, UniversalCanvasState};

impl SpatialWorkspaceState {
    /// Renders a Revit-inspired ribbon tool tile: centered vector icon on top,
    /// concise English caption underneath, arranged horizontally within its group.
    pub(crate) fn ribbon_tool_tile(
        ui: &mut Ui,
        theme: &MacTheme,
        icon: AppIcon,
        label: &str,
        active: bool,
        accent: Color32,
        tooltip: &str,
    ) -> Response {
        let font = FontId::proportional(9.8);
        let text_w = ui.fonts_mut(|f| {
            f.layout_no_wrap(label.to_string(), font.clone(), Color32::WHITE)
                .size()
                .x
        });
        let w = (text_w + 16.0).clamp(52.0, 96.0);
        let size = Vec2::new(w, 50.0);
        let (rect, resp) = ui.allocate_exact_size(size, Sense::click());

        let hovered = resp.hovered();
        if hovered {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }

        let fill = if active {
            accent.gamma_multiply(if theme.is_dark() { 0.24 } else { 0.16 })
        } else if hovered {
            theme.text_primary.gamma_multiply(0.08)
        } else {
            Color32::TRANSPARENT
        };
        let stroke = if active {
            Stroke::new(1.1, accent.gamma_multiply(0.78))
        } else if hovered {
            Stroke::new(0.8, theme.border_subtle.gamma_multiply(0.85))
        } else {
            Stroke::NONE
        };

        let painter = ui.painter();
        if fill != Color32::TRANSPARENT || stroke != Stroke::NONE {
            painter.rect(rect, CornerRadius::same(7), fill, stroke, egui::StrokeKind::Inside);
        }

        let fg = theme.text_primary;
        let icon_rect = Rect::from_center_size(
            Pos2::new(rect.center().x, rect.top() + 17.5),
            Vec2::splat(19.0),
        );
        icons::paint_icon(painter, icon_rect, icon, fg);

        painter.text(
            Pos2::new(rect.center().x, rect.bottom() - 10.0),
            Align2::CENTER_CENTER,
            label,
            font,
            fg,
        );

        if tooltip.is_empty() {
            resp
        } else {
            resp.on_hover_text(tooltip)
        }
    }

    /// Renders a horizontal cluster of ribbon tool tiles with a centered bottom category pill
    /// and a subtle vertical divider on the right edge.
    pub(crate) fn ribbon_group(
        ui: &mut Ui,
        theme: &MacTheme,
        group_label: &str,
        add_tiles: impl FnOnce(&mut Ui),
    ) {
        let footer_bg = theme.ribbon_group_footer_fill();
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            let tiles_resp = ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 3.0;
                add_tiles(ui);
            });
            let footer_font = FontId::proportional(8.8);
            let label_w = ui.fonts_mut(|f| {
                f.layout_no_wrap(group_label.to_string(), footer_font.clone(), Color32::WHITE)
                    .size()
                    .x
            });
            let footer_w = tiles_resp.response.rect.width().max(label_w + 16.0);
            let (footer_rect, _) = ui.allocate_exact_size(Vec2::new(footer_w, 15.5), Sense::hover());
            ui.painter().rect_filled(footer_rect, CornerRadius::same(4), footer_bg);
            ui.painter().text(
                footer_rect.center(),
                Align2::CENTER_CENTER,
                group_label,
                footer_font,
                theme.text_muted,
            );
        });

        let (sep_rect, _) = ui.allocate_exact_size(Vec2::new(6.0, 64.0), Sense::hover());
        let x = sep_rect.center().x;
        ui.painter().line_segment(
            [
                Pos2::new(x, sep_rect.top() + 4.0),
                Pos2::new(x, sep_rect.bottom() - 4.0),
            ],
            Stroke::new(1.0, theme.border_subtle.gamma_multiply(0.55)),
        );
    }

    /// Shared pixel-identical Row A header bar for every Layer 2..5 Dynamic Island Ribbon Deck:
    /// `[< Back] | <Orange Icon> <Breadcrumb> ... [× Done] [⚙] [↓]`.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn render_ribbon_deck_row_a_header(
        ui: &mut Ui,
        theme: &MacTheme,
        cap_w: f32,
        icon: AppIcon,
        title: &str,
        back_tooltip: &str,
        done_tooltip: &str,
        settings_active: bool,
    ) -> RibbonHeaderOutcome {
        let mut out = RibbonHeaderOutcome::default();
        let row_w = cap_w.max(165.0);
        ui.set_max_width(row_w);
        ui.horizontal(|ui| {
            ui.set_width(row_w);
            ui.set_max_width(row_w);
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
            ui.spacing_mut().item_spacing.x = 6.0;
            if Self::glass_pill_button(
                ui,
                theme,
                Some(AppIcon::ChevronLeft),
                "Back",
                false,
                theme.accent_blue,
                back_tooltip,
            )
            .clicked()
            {
                out.back_clicked = true;
            }
            ui.separator();
            let max_label_w = (row_w - 226.0).max(48.0);
            let title_font = FontId::proportional(11.0);
            let mut display_title = title.to_string();
            let measure_w = |s: &str| -> f32 {
                ui.fonts_mut(|f| {
                    f.layout_no_wrap(s.to_string(), title_font.clone(), Color32::WHITE)
                        .size()
                        .x
                }) + 18.0
            };
            if measure_w(&display_title) > max_label_w {
                let mut chars: Vec<char> = title.chars().collect();
                while chars.len() > 4 {
                    chars.pop();
                    let cand: String = chars.iter().collect::<String>() + "…";
                    if measure_w(&cand) <= max_label_w {
                        display_title = cand;
                        break;
                    }
                    display_title = cand;
                }
            }
            icons::icon_label(
                ui,
                icon,
                13.0,
                theme.accent_orange,
                &display_title,
                11.0,
                theme.text_primary,
                true,
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                if Self::glass_icon_button(
                    ui,
                    theme,
                    AppIcon::ChevronDown,
                    false,
                    theme.text_secondary,
                    "Minimize",
                )
                .clicked()
                {
                    out.minimize_clicked = true;
                }
                if Self::glass_icon_button(
                    ui,
                    theme,
                    AppIcon::SettingsGear,
                    settings_active,
                    if settings_active {
                        theme.accent_orange
                    } else {
                        theme.text_secondary
                    },
                    if settings_active {
                        "Close settings"
                    } else {
                        "Settings"
                    },
                )
                .clicked()
                {
                    out.settings_clicked = true;
                }
                if Self::glass_pill_button(
                    ui,
                    theme,
                    Some(AppIcon::Close),
                    "Done",
                    false,
                    theme.text_secondary,
                    done_tooltip,
                )
                .clicked()
                {
                    out.done_clicked = true;
                }
            });
        });
        ui.add_space(3.0);
        out
    }

    /// Renders the unified Layer 2 breadcrumb header (`[< Back] | <Icon> Title ... [× Done] [⚙] [↓]`)
    /// above remaining specialized Studio Drawers, Slash Palette, and AI Chat.
    pub(super) fn render_smart_layer2_header(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        title: &str,
        icon: AppIcon,
        cap_w: f32,
        mut close_embedded: Option<&mut bool>,
        open_settings: Option<&mut bool>,
    ) -> bool {
        let mut returned_to_ribbon = false;
        let hdr = Self::render_ribbon_deck_row_a_header(
            ui,
            theme,
            cap_w,
            icon,
            title,
            "Back (Esc)",
            "Close (Esc)",
            false,
        );
        if hdr.back_clicked || ui.ctx().input(|i| i.key_pressed(egui::Key::Escape)) {
            self.close_focus_layer_return_to_ribbon();
            if let Some(flag) = close_embedded.as_deref_mut() {
                *flag = true;
            }
            returned_to_ribbon = true;
        } else if hdr.done_clicked {
            self.close_focus_layer_return_to_ribbon();
            if let Some(flag) = close_embedded.as_deref_mut() {
                *flag = true;
            }
        } else if hdr.minimize_clicked {
            if let Some(flag) = close_embedded.as_deref_mut() {
                *flag = true;
            }
            self.collapse_dynamic_island();
        } else if hdr.settings_clicked {
            if let Some(os) = open_settings {
                *os = true;
            }
        }
        ui.separator();
        returned_to_ribbon
    }

    #[allow(clippy::too_many_arguments, dead_code)]
    fn render_ribbon_row_a_left_and_tabs(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        _build_view: &mut BuildView,
        vault_connected: bool,
        vault_name: &str,
        _proj_name: &str,
        story_lbl: &str,
        can_undo: bool,
        can_redo: bool,
        actions: &mut SpatialHudActions,
    ) {
        if vault_connected {
            if Self::glass_icon_button(
                ui,
                theme,
                AppIcon::Folder,
                self.vault_drawer_open,
                theme.accent_green,
                &format!("Vault · {vault_name}"),
            )
            .clicked()
            {
                self.toggle_exclusive_drawer("vault");
            }
        } else if Self::glass_icon_button(
            ui,
            theme,
            AppIcon::Folder,
            false,
            theme.accent_blue,
            "Vault",
        )
        .clicked()
        {
            self.toggle_exclusive_drawer("vault");
        }
        if Self::glass_icon_button(
            ui,
            theme,
            AppIcon::SaveDisk,
            false,
            theme.accent_blue,
            "Save workspace",
        )
        .clicked()
        {
            actions.export_archive = true;
        }
        ui.separator();
        if Self::glass_icon_button(
            ui,
            theme,
            AppIcon::Undo,
            false,
            theme.accent_blue,
            "Undo",
        )
        .clicked()
            && can_undo
        {
            actions.undo = true;
        }
        if Self::glass_icon_button(
            ui,
            theme,
            AppIcon::Redo,
            false,
            theme.accent_blue,
            "Redo",
        )
        .clicked()
            && can_redo
        {
            actions.redo = true;
        }
        ui.separator();
        let view_btn_resp = Self::glass_icon_button(
            ui,
            theme,
            self.active_view_mode.icon(),
            self.view_mode_menu_open || self.active_view_mode != ViewportViewMode::Isometric3D,
            theme.accent_blue,
            &format!("View · {}", self.active_view_mode.label()),
        );
        if view_btn_resp.clicked() {
            self.toggle_exclusive_drawer("view_modes");
        }

        let vg_filtered = !universal_canvas.visibility_graphics.bim.is_all_visible()
            || universal_canvas.visibility_graphics.bim.any_locked();
        let browser_accent = if vg_filtered {
            theme.accent_orange
        } else {
            theme.accent_blue
        };
        let prop_tip = match self.selected_target {
            Some(SmartSelectionTarget::Column(id)) => format!("Properties · C{id}"),
            Some(SmartSelectionTarget::Beam(id)) => format!("Properties · B{id}"),
            Some(SmartSelectionTarget::Wall(id)) => format!("Properties · W{id}"),
            Some(SmartSelectionTarget::Footing(id)) => format!("Properties · F{id}"),
            Some(SmartSelectionTarget::Slab(id)) => format!("Properties · S{id}"),
            Some(SmartSelectionTarget::SketchEntity(id)) => format!("Properties · 2D#{id}"),
            Some(SmartSelectionTarget::EarthSite { .. }) => "Properties · Site".to_string(),
            None => "Properties".to_string(),
        };
        if Self::glass_icon_button(
            ui,
            theme,
            AppIcon::Layers,
            self.project_browser_drawer_open || vg_filtered,
            browser_accent,
            &format!("Browser · {story_lbl}"),
        )
        .clicked()
        {
            self.toggle_exclusive_drawer("project_browser");
        }
        if Self::glass_icon_button(
            ui,
            theme,
            AppIcon::SlidersPanel,
            self.properties_drawer_open || self.selected_target.is_some(),
            theme.accent_green,
            &prop_tip,
        )
        .clicked()
        {
            if self.selected_target.is_some() && !self.properties_drawer_open {
                self.selected_target = None;
            } else {
                self.toggle_exclusive_drawer("properties");
            }
        }

        ui.separator();

        // Icon-only Workspace Profile switcher (Core / Architect / Resilience / Full).
        let prof_accent = match self.workspace_profile {
            WorkspaceProfile::CoreStructural => theme.accent_blue,
            WorkspaceProfile::ArchitectAndUrban => theme.accent_green,
            WorkspaceProfile::ResilienceAndResearch => theme.accent_orange,
            WorkspaceProfile::FullAecSuite => theme.text_secondary,
        };
        let prof_tip = format!("{} · Switch profile", self.workspace_profile.label());
        if Self::glass_icon_button(
            ui,
            theme,
            self.workspace_profile.icon(),
            self.workspace_profile_picker_open,
            prof_accent,
            &prof_tip,
        )
        .clicked()
        {
            self.toggle_exclusive_drawer("workspace_profile");
        }

        // Visible AEC lifecycle category tabs for the active WorkspaceProfile
        // (default Core Structural shows 4/11 tabs to cut visual clutter by ~64%).
        for &tab in self.workspace_profile.visible_tabs() {
            if Self::glass_icon_button(
                ui,
                theme,
                tab.icon(),
                self.active_ribbon_tab == tab,
                theme.accent_blue,
                tab.label(),
            )
            .clicked()
            {
                self.active_ribbon_tab = tab;
            }
        }
    }

    /// Switches the active [`WorkspaceProfile`] and moves `active_ribbon_tab` to the profile's
    /// default tab if the current tab is hidden by the new profile.
    pub fn set_workspace_profile(&mut self, profile: WorkspaceProfile) {
        self.workspace_profile = profile;
        if !profile.includes_tab(self.active_ribbon_tab) {
            self.active_ribbon_tab = profile.default_tab();
        }
        self.push_trace(
            format!(
                "Workspace Profile -> {} ({}/11 ribbon tabs; `/` accesses all studios)",
                profile.label(),
                profile.visible_tabs().len()
            ),
            true,
        );
    }

    /// Switches the active [`WorkspaceProfile`] and persists the selection locally on Web & Native.
    pub fn set_workspace_profile_persisted(&mut self, profile: WorkspaceProfile) {
        self.set_workspace_profile(profile);
        crate::core::web_bridge::save_workspace_profile_key(profile.as_key());
    }

    fn render_ribbon_row_a_utilities(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        actions: &mut SpatialHudActions,
        reversed: bool,
    ) {
        let order: [usize; 3] = if reversed { [0, 1, 2] } else { [2, 1, 0] };
        for idx in order {
            match idx {
                0 => {
                    if Self::glass_icon_button(
                        ui,
                        theme,
                        AppIcon::ChevronDown,
                        false,
                        theme.text_secondary,
                        "Minimize",
                    )
                    .clicked()
                    {
                        self.collapse_dynamic_island();
                    }
                }
                1 => {
                    if Self::glass_icon_button(
                        ui,
                        theme,
                        AppIcon::SettingsGear,
                        false,
                        theme.text_secondary,
                        "Settings",
                    )
                    .clicked()
                    {
                        actions.open_settings = true;
                    }
                }
                _ => {
                    if Self::glass_icon_button(
                        ui,
                        theme,
                        AppIcon::Clock,
                        self.history_popover_open,
                        theme.accent_blue,
                        "History",
                    )
                    .clicked()
                    {
                        self.toggle_exclusive_drawer("history");
                    }
                }
            }
        }
    }

    /// Shared vertical Layer-2 frosted tray frame matching `render_ribbon_tray_frame`
    /// (`theme.ribbon_tray_fill()`, 10px radius, 0.8px subtle border, flush to `cap_w`).
    pub(super) fn layer2_frosted_tray_frame(theme: &MacTheme) -> Frame {
        Frame::new()
            .fill(theme.ribbon_tray_fill())
            .corner_radius(CornerRadius::same(10))
            .stroke(Stroke::new(0.8, theme.border_subtle.gamma_multiply(0.7)))
            .inner_margin(Margin {
                left: 8,
                right: 8,
                top: 6,
                bottom: 6,
            })
    }

    /// Shared vertical Layer-2 frosted tray wrapper matching `layer2_frosted_tray_frame`
    /// (`theme.ribbon_tray_fill()`, 10px radius, 0.8px subtle border, flush `cap_w - 17.6` inner width).
    pub(super) fn render_layer2_frosted_drawer_tray<R>(
        ui: &mut Ui,
        theme: &MacTheme,
        cap_w: f32,
        add_contents: impl FnOnce(&mut Ui, f32) -> R,
    ) -> R {
        let deck_w = cap_w.max(165.0);
        let inner_w = (deck_w - 17.6).max(145.0);
        Self::layer2_frosted_tray_frame(theme)
            .show(ui, |ui| {
                ui.set_width(inner_w);
                ui.set_max_width(inner_w);
                add_contents(ui, inner_w)
            })
            .inner
    }

    /// Shared frosted Ribbon Tray container used identically across Layer 1 Main Ribbon,
    /// Layer 2 `View Modes`, and Layer 2 Contextual Active Tool decks so every tray edge stays flush with `cap_w`.
    pub(crate) fn render_ribbon_tray_frame(
        ui: &mut Ui,
        theme: &MacTheme,
        cap_w: f32,
        max_h: f32,
        id_salt: impl std::hash::Hash + std::fmt::Debug,
        add_contents: impl FnOnce(&mut Ui),
    ) {
        let deck_w = cap_w.max(165.0);
        Frame::new()
            .fill(theme.ribbon_tray_fill())
            .corner_radius(CornerRadius::same(10))
            .stroke(Stroke::new(0.8, theme.border_subtle.gamma_multiply(0.7)))
            .inner_margin(Margin {
                left: 8,
                right: 8,
                top: 5,
                bottom: 4,
            })
            .show(ui, |ui| {
                let inner_w = (deck_w - 17.6).max(145.0);
                ui.set_width(inner_w);
                ui.set_max_width(inner_w);
                let mut scroll_style = egui::style::ScrollStyle::solid();
                scroll_style.bar_width = 5.0;
                scroll_style.bar_inner_margin = 5.0;
                scroll_style.bar_outer_margin = 1.5;
                ui.style_mut().spacing.scroll = scroll_style;
                ScrollArea::horizontal()
                    .id_salt(id_salt)
                    .max_width(inner_w)
                    .max_height(max_h)
                    .auto_shrink([false, true])
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
                    .show(ui, |ui| {
                        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                        ui.horizontal_top(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            add_contents(ui);
                        });
                    });
            });
    }

    /// Renders Layer-2 `View Modes` inside the exact same Frosted Ribbon Tray style as Layer 1 (`Camera Views` + `Inspection & Fit`).
    pub(super) fn render_view_modes_layer2_deck(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
        actions: &mut SpatialHudActions,
        cap_w: f32,
    ) {
        Self::render_ribbon_tray_frame(
            ui,
            theme,
            cap_w,
            106.0,
            "layer2_view_modes_tray",
            |ui| {
                Self::ribbon_group(ui, theme, "Camera Views", |ui| {
                    for &mode in ViewportViewMode::CAMERA_PRESETS {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            mode.icon(),
                            mode.label(),
                            self.active_view_mode == mode,
                            theme.accent_blue,
                            &format!("Switch camera to {}", mode.label()),
                        )
                        .clicked()
                        {
                            self.apply_viewport_view_mode(
                                mode,
                                build_view,
                                universal_canvas,
                                actions,
                            );
                        }
                    }
                });
                Self::ribbon_group(ui, theme, "2D Sheets", |ui| {
                    for mode in crate::views::universal_canvas::Ortho2DViewMode::ALL_2D {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Layers,
                            mode.short_label(),
                            universal_canvas.ortho_2d.mode == mode,
                            theme.accent_green,
                            &format!("Open dedicated pure-vector {}", mode.display_name()),
                        )
                        .clicked()
                        {
                            universal_canvas
                                .set_ortho_2d_view(mode, &build_view.bim_bus.project);
                            self.view_mode_menu_open = false;
                        }
                    }
                });
                Self::ribbon_group(ui, theme, "Inspection & Fit", |ui| {
                    for &mode in ViewportViewMode::INSPECTION_MODES {
                        let active = match mode {
                            ViewportViewMode::ConcreteXRay => universal_canvas.concrete_xray_mode,
                            ViewportViewMode::SectionCutView => universal_canvas.section_box.enabled,
                            _ => self.active_view_mode == mode,
                        };
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            mode.icon(),
                            mode.label(),
                            active,
                            theme.accent_orange,
                            &format!("Activate {} inspection mode", mode.label()),
                        )
                        .clicked()
                        {
                            self.apply_viewport_view_mode(
                                mode,
                                build_view,
                                universal_canvas,
                                actions,
                            );
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::ChartLine,
                        universal_canvas.force_diagram_mode.short_label(),
                        universal_canvas.force_diagram_mode.is_active(),
                        theme.accent_blue,
                        &format!(
                            "Cycle 3D WebGPU Force Diagrams (Current: {} | Combo: {})",
                            universal_canvas.force_diagram_mode.label(),
                            universal_canvas.force_diagram_combo.label()
                        ),
                    )
                    .clicked()
                    {
                        universal_canvas.force_diagram_mode =
                            universal_canvas.force_diagram_mode.next();
                        if universal_canvas.force_diagram_mode.is_active() {
                            universal_canvas.ensure_force_diagram_snapshot(&build_view.bim_bus.project);
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Sun,
                        "Shadows",
                        universal_canvas.hardware_shadows_enabled,
                        theme.accent_orange,
                        "Toggle Hardware WebGPU 2048px PCF Soft Self-Shadows (/shadows)",
                    )
                    .clicked()
                    {
                        universal_canvas.hardware_shadows_enabled =
                            !universal_canvas.hardware_shadows_enabled;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Target,
                        "Fit Model",
                        false,
                        theme.accent_green,
                        "Fit camera extents cleanly around active structure",
                    )
                    .clicked()
                    {
                        actions.fit_camera = true;
                        self.view_mode_menu_open = false;
                    }
                });
                Self::ribbon_group(ui, theme, "Sun & Sky PBR", |ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(4.0, 3.0);
                        ui.horizontal(|ui| {
                            let mut az = universal_canvas.earth_world.camera.sun_azimuth_deg;
                            let mut alt = universal_canvas.earth_world.camera.sun_altitude_deg;
                            ui.label(
                                egui::RichText::new(format!("Az {:.0}°", az))
                                    .size(8.6)
                                    .color(theme.text_secondary),
                            );
                            let az_chg = ui
                                .add_sized(
                                    [56.0, 16.0],
                                    egui::Slider::new(&mut az, 0.0..=360.0).show_value(false),
                                )
                                .on_hover_text("Sun Azimuth in degrees (0° N, 90° E, 180° S, 270° W)")
                                .changed();
                            ui.label(
                                egui::RichText::new(format!("Alt {:.0}°", alt))
                                    .size(8.6)
                                    .color(theme.text_secondary),
                            );
                            let alt_chg = ui
                                .add_sized(
                                    [48.0, 16.0],
                                    egui::Slider::new(&mut alt, -10.0..=89.0).show_value(false),
                                )
                                .on_hover_text("Sun Altitude above horizon in degrees (-10°..=89°)")
                                .changed();
                            if az_chg || alt_chg {
                                universal_canvas
                                    .earth_world
                                    .camera
                                    .set_sun_angles(az, alt);
                            }
                            if universal_canvas.earth_world.camera.sun_manual_override
                                && Self::glass_pill_button(
                                    ui,
                                    theme,
                                    None,
                                    "Auto",
                                    false,
                                    theme.accent_blue,
                                    "Return sun lighting to local solar-clock auto mode",
                                )
                                .clicked()
                            {
                                universal_canvas.earth_world.camera.reset_sun_auto();
                            }
                        });
                        ui.horizontal(|ui| {
                            let mut refl = universal_canvas.earth_world.camera.glazing_reflectivity;
                            let mut sky = universal_canvas.earth_world.camera.sky_dome_intensity;
                            ui.label(
                                egui::RichText::new(format!("Glaze {:.2}x", refl))
                                    .size(8.6)
                                    .color(theme.text_secondary),
                            );
                            let r_chg = ui
                                .add_sized(
                                    [52.0, 16.0],
                                    egui::Slider::new(&mut refl, 0.2..=2.0).show_value(false),
                                )
                                .on_hover_text("WebGPU PBR Fresnel glazing reflection intensity")
                                .changed();
                            ui.label(
                                egui::RichText::new(format!("Sky {:.2}x", sky))
                                    .size(8.6)
                                    .color(theme.text_secondary),
                            );
                            let s_chg = ui
                                .add_sized(
                                    [48.0, 16.0],
                                    egui::Slider::new(&mut sky, 0.35..=1.8).show_value(false),
                                )
                                .on_hover_text("WebGPU sky dome IBL and horizon backdrop brightness")
                                .changed();
                            if r_chg || s_chg {
                                universal_canvas
                                    .earth_world
                                    .camera
                                    .set_glazing_and_sky(refl, sky);
                            }
                        });
                        ui.horizontal(|ui| {
                            let mut edge_s = universal_canvas.earth_world.camera.edge_outline_strength;
                            ui.label(
                                egui::RichText::new(format!("Edges {:.0}%", edge_s * 100.0))
                                    .size(8.6)
                                    .color(theme.text_secondary),
                            );
                            if ui
                                .add_sized(
                                    [48.0, 16.0],
                                    egui::Slider::new(&mut edge_s, 0.0..=1.0).show_value(false),
                                )
                                .on_hover_text("Crisp WebGPU architectural edge & crease outlines")
                                .changed()
                            {
                                universal_canvas
                                    .earth_world
                                    .camera
                                    .set_edge_outline_strength(edge_s);
                            }
                            let playing = universal_canvas.earth_world.camera.sun_timelapse_playing;
                            let hr = universal_canvas.earth_world.camera.sun_time_of_day;
                            let tl_lbl = if playing {
                                format!("Stop {:02}:{:02}", hr.floor() as u32 % 24, ((hr.fract()) * 60.0) as u32 % 60)
                            } else {
                                "Timelapse".to_string()
                            };
                            if Self::glass_pill_button(
                                ui,
                                theme,
                                Some(if playing { AppIcon::Pause } else { AppIcon::Play }),
                                &tl_lbl,
                                playing,
                                theme.accent_orange,
                                "Animate 06:00-18:00 solar timelapse with 2048px PCF shadows (/timelapse)",
                            )
                            .clicked()
                            {
                                universal_canvas
                                    .earth_world
                                    .camera
                                    .set_sun_timelapse(!playing, None);
                            }
                        });
                    });
                });
                Self::ribbon_group(ui, theme, "Saved Views", |ui| {
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::SaveDisk,
                        "+ Save",
                        false,
                        theme.accent_green,
                        "Save current 3D camera angle, sun-angle & glazing preset (/cam save)",
                    )
                    .clicked()
                    {
                        let preset = universal_canvas.capture_camera_preset("");
                        self.push_trace(
                            format!("Saved 3D Camera View '{}' (#{})", preset.name, preset.id),
                            true,
                        );
                    }
                    let tour_on = universal_canvas.camera_tour_playing;
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        if tour_on { AppIcon::Pause } else { AppIcon::Play },
                        if tour_on { "Stop Tour" } else { "Tour" },
                        tour_on,
                        theme.accent_orange,
                        "Smoothly fly through saved camera viewpoints (/tour)",
                    )
                    .clicked()
                    {
                        if tour_on {
                            universal_canvas.stop_camera_tour();
                            self.push_trace("Stopped 3D Camera Flythrough Tour", true);
                        } else {
                            let msg = universal_canvas.start_camera_tour(None);
                            self.push_trace(msg, true);
                        }
                    }
                    let presets = universal_canvas.saved_camera_presets.clone();
                    for preset in &presets {
                        let active = universal_canvas.active_saved_camera_id == Some(preset.id);
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Compass,
                            &preset.name,
                            active,
                            theme.accent_blue,
                            &format!(
                                "Recall '{}' (Zoom {:.1} · Tilt {:.0}° · Az {:.0}°/Alt {:.0}°)",
                                preset.name,
                                preset.zoom_level,
                                preset.tilt_deg,
                                preset.sun_azimuth_deg,
                                preset.sun_altitude_deg,
                            ),
                        )
                        .clicked()
                        {
                            self.recall_saved_camera_preset(
                                build_view,
                                universal_canvas,
                                &preset.id.to_string(),
                            );
                        }
                    }
                });
            },
        );
    }

    /// Renders Layer-2 Contextual Active Tool Deck inside the same Row A Header + Frosted Ribbon Tray format as Layer 1,
    /// replacing the main toolbox cleanly whenever `Line`, `Rect`, `Wall`, `Column`, `Beam`, `Measure`, or `Terraform` is active.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_contextual_tool_layer2_deck(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
        actions: &mut SpatialHudActions,
        cap_w: f32,
        tool_title: &str,
        tool_icon: AppIcon,
    ) {
        if ui.ctx().input(|i| i.key_pressed(egui::Key::Escape)) {
            self.reset_manual_tools_to_orbit(build_view, universal_canvas);
            return;
        }
        let deck_w = cap_w.max(165.0);
        ui.set_width(deck_w);
        ui.set_max_width(deck_w);

        let (_, _, story_lbl, _) = self.active_base_and_top_levels(&build_view.bim_bus.project);
        let subtitle = if let Some(b) = universal_canvas.terrain_sculpt.active_brush {
            b.label().to_string()
        } else if matches!(
            universal_canvas.active_tool,
            UniversalCanvasTool::Line | UniversalCanvasTool::Rectangle | UniversalCanvasTool::Circle
        ) {
            universal_canvas
                .visibility_graphics
                .active_cad_layer()
                .map_or_else(|| "0-Sketch".to_string(), |l| l.name.clone())
        } else if universal_canvas.measure_3d.active {
            format!(
                "{} • {} pins",
                universal_canvas.measure_3d.mode.short_label(),
                universal_canvas.measure_3d.pinned.len()
            )
        } else if universal_canvas.measure_active {
            format!("{} pts", universal_canvas.measure_points_lat_lon.len())
        } else {
            story_lbl.clone()
        };

        // Row A: [<- Back] | Icon ToolTitle (Subtitle)     [Done (Esc)] [⚙] [v]
        let mut exit_tool = false;
        ui.horizontal(|ui| {
            ui.set_width(deck_w);
            ui.set_max_width(deck_w);
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
            ui.spacing_mut().item_spacing.x = 6.0;
            if Self::glass_pill_button(
                ui,
                theme,
                Some(AppIcon::ChevronLeft),
                "Back",
                false,
                theme.accent_blue,
                "Exit active tool and return to main Toolbox",
            )
            .clicked()
            {
                exit_tool = true;
            }
            ui.separator();
            icons::icon_label(
                ui,
                tool_icon,
                13.0,
                theme.accent_orange,
                &format!("{tool_title} · {subtitle}"),
                11.0,
                theme.text_primary,
                true,
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                if Self::glass_icon_button(
                    ui,
                    theme,
                    AppIcon::ChevronDown,
                    false,
                    theme.text_secondary,
                    "Minimize Dynamic Island",
                )
                .clicked()
                {
                    self.collapse_dynamic_island();
                }
                if Self::glass_icon_button(
                    ui,
                    theme,
                    AppIcon::SettingsGear,
                    false,
                    theme.text_secondary,
                    "Open Workspace Settings",
                )
                .clicked()
                {
                    actions.open_settings = true;
                }
                if Self::glass_pill_button(
                    ui,
                    theme,
                    Some(AppIcon::Close),
                    "Done",
                    false,
                    theme.text_secondary,
                    "Exit active tool (Esc)",
                )
                .clicked()
                {
                    exit_tool = true;
                }
            });
        });

        ui.add_space(3.0);

        let salt_key: u8 = if universal_canvas.terrain_sculpt.active_brush.is_some() {
            1
        } else if universal_canvas.measure_3d.active || universal_canvas.measure_active {
            2
        } else if matches!(
            universal_canvas.active_tool,
            UniversalCanvasTool::Line | UniversalCanvasTool::Rectangle | UniversalCanvasTool::Circle
        ) {
            3
        } else {
            4
        };

        Self::render_ribbon_tray_frame(
            ui,
            theme,
            deck_w,
            106.0,
            ("layer2_ctx_tool_tray", salt_key, tool_title),
            |ui| {
                match salt_key {
                    1 | 2 => self.render_ctx_measure_and_terraform_groups(
                        ui,
                        theme,
                        universal_canvas,
                        build_view,
                        &mut exit_tool,
                    ),
                    3 => self.render_ctx_2d_groups(
                        ui,
                        theme,
                        universal_canvas,
                        build_view,
                        actions,
                        &mut exit_tool,
                    ),
                    _ => self.render_ctx_3d_bim_groups(
                        ui,
                        theme,
                        universal_canvas,
                        build_view,
                        actions,
                        &mut exit_tool,
                    ),
                }
            },
        );

        if exit_tool {
            self.reset_manual_tools_to_orbit(build_view, universal_canvas);
        }
    }

    fn render_ctx_2d_groups(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
        actions: &mut SpatialHudActions,
        exit_tool: &mut bool,
    ) {
        Self::ribbon_group(ui, theme, "Draw Mode", |ui| {
            for tool in [
                UniversalCanvasTool::Line,
                UniversalCanvasTool::Rectangle,
                UniversalCanvasTool::Circle,
            ] {
                if Self::ribbon_tool_tile(
                    ui,
                    theme,
                    tool.app_icon(),
                    tool.short_label(),
                    universal_canvas.active_tool == tool
                        && !universal_canvas.measure_active
                        && !universal_canvas.measure_3d.active,
                    theme.accent_blue,
                    &format!("Switch to {} tool", tool.short_label()),
                )
                .clicked()
                {
                    universal_canvas.active_tool = tool;
                    universal_canvas.measure_active = false;
                    universal_canvas.measure_3d.active = false;
                    universal_canvas.measure_3d.clear_pending();
                }
            }
            if Self::ribbon_tool_tile(
                ui,
                theme,
                AppIcon::DimensionRuler,
                "Measure",
                universal_canvas.measure_3d.active || universal_canvas.measure_active,
                theme.accent_green,
                "Switch to 3D Measurement & Annotation tool",
            )
            .clicked()
            {
                universal_canvas.active_tool = UniversalCanvasTool::SelectPan;
                universal_canvas.measure_active = true;
                universal_canvas.measure_3d.active = true;
            }
        });

        Self::ribbon_group(ui, theme, "Parameters", |ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    match universal_canvas.active_tool {
                        UniversalCanvasTool::Line => {
                            ui.label(egui::RichText::new("Len:").size(9.5).color(theme.text_muted));
                            ui.add(
                                egui::DragValue::new(&mut self.draw_2d_len_m)
                                    .range(0.1..=250.0)
                                    .speed(0.25)
                                    .suffix(" m"),
                            );
                            ui.label(egui::RichText::new("Ang:").size(9.5).color(theme.text_muted));
                            ui.add(
                                egui::DragValue::new(&mut self.draw_2d_deg)
                                    .range(-180.0..=180.0)
                                    .speed(1.0)
                                    .suffix("°"),
                            );
                            if Self::glass_pill_button(
                                ui,
                                theme,
                                Some(AppIcon::Plus),
                                "Add Line",
                                true,
                                theme.accent_green,
                                "Commit exact parametric 2D Line segment",
                            )
                            .clicked()
                            {
                                let eid = universal_canvas.commit_parametric_2d_line(
                                    self.draw_2d_len_m,
                                    self.draw_2d_deg,
                                    "2D",
                                    "Drafting",
                                );
                                self.selected_target = Some(SmartSelectionTarget::SketchEntity(eid));
                                self.push_trace(
                                    format!(
                                        "Added 2D Line {:.2}m @ {:.0}°",
                                        self.draw_2d_len_m, self.draw_2d_deg
                                    ),
                                    true,
                                );
                            }
                        }
                        UniversalCanvasTool::Rectangle => {
                            ui.label(egui::RichText::new("W:").size(9.5).color(theme.text_muted));
                            ui.add(
                                egui::DragValue::new(&mut self.draw_2d_rect_w_m)
                                    .range(0.2..=250.0)
                                    .speed(0.25)
                                    .suffix(" m"),
                            );
                            ui.label(egui::RichText::new("H:").size(9.5).color(theme.text_muted));
                            ui.add(
                                egui::DragValue::new(&mut self.draw_2d_rect_h_m)
                                    .range(0.2..=250.0)
                                    .speed(0.25)
                                    .suffix(" m"),
                            );
                            if Self::glass_pill_button(
                                ui,
                                theme,
                                Some(AppIcon::Plus),
                                "Add Rect",
                                true,
                                theme.accent_green,
                                "Commit exact parametric 2D Rectangle",
                            )
                            .clicked()
                            {
                                let eid = universal_canvas.commit_parametric_2d_rect(
                                    self.draw_2d_rect_w_m,
                                    self.draw_2d_rect_h_m,
                                    "2D",
                                    "Drafting",
                                );
                                self.selected_target = Some(SmartSelectionTarget::SketchEntity(eid));
                                self.push_trace(
                                    format!(
                                        "Added 2D Rect {:.2}x{:.2}m",
                                        self.draw_2d_rect_w_m, self.draw_2d_rect_h_m
                                    ),
                                    true,
                                );
                            }
                        }
                        _ => {
                            ui.label(egui::RichText::new("Radius:").size(9.5).color(theme.text_muted));
                            ui.add(
                                egui::DragValue::new(&mut self.draw_2d_radius_m)
                                    .range(0.1..=150.0)
                                    .speed(0.2)
                                    .suffix(" m"),
                            );
                            if Self::glass_pill_button(
                                ui,
                                theme,
                                Some(AppIcon::Plus),
                                "Add Circle",
                                true,
                                theme.accent_green,
                                "Commit exact parametric 2D Circle",
                            )
                            .clicked()
                            {
                                let eid = universal_canvas.commit_parametric_2d_circle(
                                    self.draw_2d_radius_m,
                                    "2D",
                                    "Drafting",
                                );
                                self.selected_target = Some(SmartSelectionTarget::SketchEntity(eid));
                                self.push_trace(
                                    format!("Added 2D Circle R={:.2}m", self.draw_2d_radius_m),
                                    true,
                                );
                            }
                        }
                    }
                });
                ui.label(
                    egui::RichText::new(format!(
                        "Click/drag on Earth 3D canvas or enter values above · Cursor ({:.4}°, {:.4}°)",
                        universal_canvas.cursor_lat_lon.0, universal_canvas.cursor_lat_lon.1
                    ))
                    .size(9.2)
                    .color(theme.text_secondary),
                );
            });
        });

        Self::ribbon_group(ui, theme, "Layer & Style", |ui| {
            let act_layer = universal_canvas
                .visibility_graphics
                .active_cad_layer()
                .cloned();
            let layer_lbl = act_layer
                .as_ref()
                .map_or_else(|| "0-Sketch".to_string(), |l| l.name.clone());
            let layer_locked = act_layer.as_ref().is_some_and(|l| l.locked);
            let layer_col = act_layer.as_ref().map_or(theme.accent_blue, |l| {
                Color32::from_rgb(l.color_rgb[0], l.color_rgb[1], l.color_rgb[2])
            });
            if Self::ribbon_tool_tile(
                ui,
                theme,
                AppIcon::Layers,
                &layer_lbl,
                true,
                layer_col,
                "Cycle active CAD drafting layer",
            )
            .clicked()
            {
                universal_canvas.visibility_graphics.cycle_active_cad_layer();
            }
            if Self::ribbon_tool_tile(
                ui,
                theme,
                if layer_locked {
                    AppIcon::Lock
                } else {
                    AppIcon::Unlock
                },
                if layer_locked { "Locked" } else { "Lock" },
                layer_locked,
                theme.accent_orange,
                "Lock / unlock active 2D CAD drafting layer",
            )
            .clicked()
            {
                let id = universal_canvas
                    .visibility_graphics
                    .active_cad_layer_id
                    .clone();
                universal_canvas
                    .visibility_graphics
                    .set_cad_layer_locked(&id, !layer_locked);
            }
            if Self::ribbon_tool_tile(
                ui,
                theme,
                AppIcon::SlidersPanel,
                "ByLayer",
                universal_canvas.visibility_graphics.color_by_layer,
                theme.accent_blue,
                "Toggle ByLayer color override",
            )
            .clicked()
            {
                universal_canvas.visibility_graphics.color_by_layer =
                    !universal_canvas.visibility_graphics.color_by_layer;
            }
            if Self::ribbon_tool_tile(
                ui,
                theme,
                AppIcon::Folder,
                "VG / Layers",
                false,
                theme.accent_blue,
                "Open Project Browser Layers / VG tab",
            )
            .clicked()
            {
                self.open_project_browser_drawer(1);
            }
        });

        self.render_ctx_action_group(ui, theme, universal_canvas, build_view, actions, exit_tool);
    }

    fn render_ctx_3d_bim_groups(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
        actions: &mut SpatialHudActions,
        exit_tool: &mut bool,
    ) {
        use crate::views::universal_canvas::EarthBimTool;
        let cur_g = build_view.ground_author_tool;
        let cur_e = universal_canvas.earth_bim_author.active_tool;

        Self::ribbon_group(ui, theme, "Author Tool", |ui| {
            for (g_tool, lbl, ic) in [
                (Ground3DAuthorTool::Column, "Column", AppIcon::Column),
                (Ground3DAuthorTool::Beam, "Beam", AppIcon::Beam),
                (Ground3DAuthorTool::Wall, "Wall", AppIcon::Wall),
                (Ground3DAuthorTool::Footing, "Footing", AppIcon::SolidBox),
            ] {
                if Self::ribbon_tool_tile(
                    ui,
                    theme,
                    ic,
                    lbl,
                    cur_g == g_tool && cur_e == EarthBimTool::None,
                    theme.accent_orange,
                    &format!("Switch to {lbl} 3D authoring"),
                )
                .clicked()
                {
                    universal_canvas.earth_bim_author.active_tool = EarthBimTool::None;
                    build_view.ground_author_tool = g_tool;
                    build_view.pending_3d_start_mm = None;
                }
            }
            for (e_tool, lbl, ic) in [
                (EarthBimTool::Slab, "Slab", AppIcon::Slab),
                (EarthBimTool::Door, "Door", AppIcon::Door),
                (EarthBimTool::Window, "Window", AppIcon::Window),
            ] {
                if Self::ribbon_tool_tile(
                    ui,
                    theme,
                    ic,
                    lbl,
                    cur_e == e_tool,
                    theme.accent_blue,
                    &format!("Switch to {lbl} 3D authoring"),
                )
                .clicked()
                {
                    build_view.ground_author_tool = Ground3DAuthorTool::Orbit;
                    build_view.pending_3d_start_mm = None;
                    universal_canvas.earth_bim_author.active_tool = e_tool;
                }
            }
        });

        Self::ribbon_group(ui, theme, "Parameters", |ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    if cur_e != EarthBimTool::None {
                        match cur_e {
                            EarthBimTool::Road | EarthBimTool::Bridge => {
                                if Self::glass_pill_button(
                                    ui,
                                    theme,
                                    None,
                                    universal_canvas.city_scene.active_road_kind.label(),
                                    false,
                                    theme.accent_blue,
                                    "Cycle roadway class",
                                )
                                .clicked()
                                {
                                    universal_canvas.city_scene.active_road_kind =
                                        universal_canvas.city_scene.active_road_kind.cycle_next();
                                }
                                ui.label(egui::RichText::new("Elev:").size(9.5).color(theme.text_muted));
                                ui.add(
                                    egui::DragValue::new(
                                        &mut universal_canvas.earth_bim_author.road_elevation_offset_m,
                                    )
                                    .range(0.0..=24.0)
                                    .speed(0.5)
                                    .suffix(" m"),
                                );
                                if Self::glass_pill_button(
                                    ui,
                                    theme,
                                    None,
                                    "Auto-Bridge",
                                    universal_canvas.city_scene.auto_bridge_enabled,
                                    theme.accent_green,
                                    "Toggle cable-stayed auto-bridges over water",
                                )
                                .clicked()
                                {
                                    universal_canvas.city_scene.auto_bridge_enabled =
                                        !universal_canvas.city_scene.auto_bridge_enabled;
                                }
                                if Self::glass_pill_button(
                                    ui,
                                    theme,
                                    Some(AppIcon::Sparkles),
                                    "Demo Hwy",
                                    false,
                                    theme.accent_orange,
                                    "Generate curved coastal arterial boulevard + auto-bridge",
                                )
                                .clicked()
                                {
                                    universal_canvas.synthesize_demo_coastal_highway();
                                }
                            }
                            EarthBimTool::Zone => {
                                if Self::glass_pill_button(
                                    ui,
                                    theme,
                                    None,
                                    universal_canvas.city_scene.active_zone_density.label(),
                                    false,
                                    theme.accent_blue,
                                    "Cycle zone density tier",
                                )
                                .clicked()
                                {
                                    universal_canvas.city_scene.active_zone_density =
                                        universal_canvas.city_scene.active_zone_density.cycle_next();
                                }
                                if Self::glass_pill_button(
                                    ui,
                                    theme,
                                    None,
                                    "Auto-Towers",
                                    universal_canvas.city_scene.synthesize_zone_towers,
                                    theme.accent_green,
                                    "Auto-spawn procedural buildings inside new zones",
                                )
                                .clicked()
                                {
                                    universal_canvas.city_scene.synthesize_zone_towers =
                                        !universal_canvas.city_scene.synthesize_zone_towers;
                                }
                                if Self::glass_pill_button(
                                    ui,
                                    theme,
                                    Some(AppIcon::Sparkles),
                                    "Auto-Zone",
                                    false,
                                    theme.accent_orange,
                                    "Generate parcels along all roads",
                                )
                                .clicked()
                                {
                                    universal_canvas.auto_populate_road_parcels();
                                }
                            }
                            _ => {
                                let hint = match cur_e {
                                    EarthBimTool::Slab => "Click 2 diagonal corners on Earth 3D to place Floor Slab.",
                                    EarthBimTool::Door => "Click any 3D structural wall to cut & insert Door (900x2100mm).",
                                    EarthBimTool::Window => "Click any 3D wall to cut & insert Fresnel Window (1800x1400mm).",
                                    _ => "Click on Earth 3D viewport to author element.",
                                };
                                ui.label(egui::RichText::new(hint).size(9.8).color(theme.text_primary));
                            }
                        }
                    } else {
                        match cur_g {
                            Ground3DAuthorTool::Column => {
                                ui.label(egui::RichText::new("W:").size(9.5).color(theme.text_muted));
                                ui.add(
                                    egui::DragValue::new(&mut build_view.author_col_width_mm)
                                        .range(150.0..=2000.0)
                                        .speed(25.0)
                                        .suffix("mm"),
                                );
                                ui.label(egui::RichText::new("D:").size(9.5).color(theme.text_muted));
                                ui.add(
                                    egui::DragValue::new(&mut build_view.author_col_depth_mm)
                                        .range(150.0..=2000.0)
                                        .speed(25.0)
                                        .suffix("mm"),
                                );
                                ui.label(egui::RichText::new("X:").size(9.5).color(theme.text_muted));
                                ui.add(
                                    egui::DragValue::new(&mut self.manual_place_x_mm)
                                        .speed(100.0)
                                        .suffix("mm"),
                                );
                                ui.label(egui::RichText::new("Y:").size(9.5).color(theme.text_muted));
                                ui.add(
                                    egui::DragValue::new(&mut self.manual_place_y_mm)
                                        .speed(100.0)
                                        .suffix("mm"),
                                );
                                if Self::glass_pill_button(
                                    ui,
                                    theme,
                                    Some(AppIcon::Plus),
                                    "Place @(X,Y)",
                                    true,
                                    theme.accent_green,
                                    "Place column at exact (X, Y) mm coordinates",
                                )
                                .clicked()
                                {
                                    let (base_id, top_id, _, _) =
                                        self.active_base_and_top_levels(&build_view.bim_bus.project);
                                    let w = build_view.author_col_width_mm.clamp(150.0, 2000.0);
                                    let d = build_view.author_col_depth_mm.clamp(150.0, 2000.0);
                                    if let Ok(msg) = build_view.bim_bus.execute(
                                        crate::core::BimCommand::AddColumn {
                                            base_level_id: base_id,
                                            top_level_id: top_id,
                                            pos: crate::core::P2(
                                                self.manual_place_x_mm,
                                                self.manual_place_y_mm,
                                            ),
                                            width_mm: w,
                                            depth_mm: d,
                                            is_round: false,
                                            profile_name: format!("C{:.0}x{:.0}", w, d),
                                        },
                                    ) {
                                        universal_canvas.ground_origin_anchored = true;
                                        actions.sync_fem_and_earth = true;
                                        self.push_trace(msg, true);
                                    }
                                }
                            }
                            Ground3DAuthorTool::Beam => {
                                ui.label(egui::RichText::new("b:").size(9.5).color(theme.text_muted));
                                ui.add(
                                    egui::DragValue::new(&mut build_view.author_beam_width_mm)
                                        .range(120.0..=1500.0)
                                        .speed(25.0)
                                        .suffix("mm"),
                                );
                                ui.label(egui::RichText::new("h:").size(9.5).color(theme.text_muted));
                                ui.add(
                                    egui::DragValue::new(&mut build_view.author_beam_depth_mm)
                                        .range(150.0..=2500.0)
                                        .speed(25.0)
                                        .suffix("mm"),
                                );
                                if let Some(start_mm) = build_view.pending_3d_start_mm {
                                    ui.label(egui::RichText::new("L:").size(9.5).color(theme.text_muted));
                                    ui.add(
                                        egui::DragValue::new(&mut self.manual_polar_len_m)
                                            .range(0.5..=60.0)
                                            .speed(0.25)
                                            .suffix("m"),
                                    );
                                    ui.label(egui::RichText::new("∠:").size(9.5).color(theme.text_muted));
                                    ui.add(
                                        egui::DragValue::new(&mut self.manual_polar_deg)
                                            .range(-180.0..=180.0)
                                            .speed(5.0)
                                            .suffix("°"),
                                    );
                                    if Self::glass_pill_button(
                                        ui,
                                        theme,
                                        Some(AppIcon::Plus),
                                        "Commit Span",
                                        true,
                                        theme.accent_green,
                                        "Commit beam span from pending start point",
                                    )
                                    .clicked()
                                    {
                                        let rad = self.manual_polar_deg.to_radians();
                                        let end_x =
                                            start_mm[0] + self.manual_polar_len_m * 1000.0 * rad.cos();
                                        let end_y =
                                            start_mm[1] + self.manual_polar_len_m * 1000.0 * rad.sin();
                                        let (base_id, _, _, _) =
                                            self.active_base_and_top_levels(&build_view.bim_bus.project);
                                        let bw = build_view.author_beam_width_mm.clamp(120.0, 1500.0);
                                        let bd = build_view.author_beam_depth_mm.clamp(150.0, 2500.0);
                                        if let Ok(msg) = build_view.bim_bus.execute(
                                            crate::core::BimCommand::AddBeamRun {
                                                level_id: base_id,
                                                category: crate::core::RunCategory::StructuralBeam,
                                                start: crate::core::P2(start_mm[0], start_mm[1]),
                                                end: crate::core::P2(end_x, end_y),
                                                width_mm: bw,
                                                depth_mm: bd,
                                                justify: crate::core::RunJustify::Top,
                                                profile_name: format!("B{bw:.0}x{bd:.0}"),
                                            },
                                        ) {
                                            build_view.pending_3d_start_mm = None;
                                            actions.sync_fem_and_earth = true;
                                            self.push_trace(msg, true);
                                        }
                                    }
                                }
                            }
                            Ground3DAuthorTool::Wall => {
                                ui.label(egui::RichText::new("t:").size(9.5).color(theme.text_muted));
                                ui.add(
                                    egui::DragValue::new(&mut build_view.author_wall_thickness_mm)
                                        .range(80.0..=1200.0)
                                        .speed(10.0)
                                        .suffix("mm"),
                                );
                                if let Some(start_mm) = build_view.pending_3d_start_mm {
                                    ui.label(egui::RichText::new("L:").size(9.5).color(theme.text_muted));
                                    ui.add(
                                        egui::DragValue::new(&mut self.manual_polar_len_m)
                                            .range(0.5..=60.0)
                                            .speed(0.25)
                                            .suffix("m"),
                                    );
                                    ui.label(egui::RichText::new("∠:").size(9.5).color(theme.text_muted));
                                    ui.add(
                                        egui::DragValue::new(&mut self.manual_polar_deg)
                                            .range(-180.0..=180.0)
                                            .speed(5.0)
                                            .suffix("°"),
                                    );
                                    if Self::glass_pill_button(
                                        ui,
                                        theme,
                                        Some(AppIcon::Plus),
                                        "Commit Wall",
                                        true,
                                        theme.accent_green,
                                        "Commit structural wall from pending start point",
                                    )
                                    .clicked()
                                    {
                                        let rad = self.manual_polar_deg.to_radians();
                                        let end_x =
                                            start_mm[0] + self.manual_polar_len_m * 1000.0 * rad.cos();
                                        let end_y =
                                            start_mm[1] + self.manual_polar_len_m * 1000.0 * rad.sin();
                                        let (base_id, _, _, _) =
                                            self.active_base_and_top_levels(&build_view.bim_bus.project);
                                        let wt =
                                            build_view.author_wall_thickness_mm.clamp(80.0, 1200.0);
                                        if let Ok(msg) = build_view.bim_bus.execute(
                                            crate::core::BimCommand::AddWall {
                                                base_level_id: base_id,
                                                start: crate::core::P2(start_mm[0], start_mm[1]),
                                                end: crate::core::P2(end_x, end_y),
                                                thickness_mm: wt,
                                                is_structural: true,
                                            },
                                        ) {
                                            build_view.pending_3d_start_mm = None;
                                            actions.sync_fem_and_earth = true;
                                            self.push_trace(msg, true);
                                        }
                                    }
                                }
                            }
                            Ground3DAuthorTool::Footing => {
                                ui.label(egui::RichText::new("Size:").size(9.5).color(theme.text_muted));
                                ui.add(
                                    egui::DragValue::new(&mut build_view.author_footing_size_mm)
                                        .range(400.0..=6000.0)
                                        .speed(50.0)
                                        .suffix("mm"),
                                );
                                ui.label(egui::RichText::new("X:").size(9.5).color(theme.text_muted));
                                ui.add(
                                    egui::DragValue::new(&mut self.manual_place_x_mm)
                                        .speed(100.0)
                                        .suffix("mm"),
                                );
                                ui.label(egui::RichText::new("Y:").size(9.5).color(theme.text_muted));
                                ui.add(
                                    egui::DragValue::new(&mut self.manual_place_y_mm)
                                        .speed(100.0)
                                        .suffix("mm"),
                                );
                                if Self::glass_pill_button(
                                    ui,
                                    theme,
                                    Some(AppIcon::Plus),
                                    "Place @(X,Y)",
                                    true,
                                    theme.accent_green,
                                    "Place isolated footing at exact (X, Y) mm coordinates",
                                )
                                .clicked()
                                {
                                    let (base_id, _, _, _) =
                                        self.active_base_and_top_levels(&build_view.bim_bus.project);
                                    let fs = build_view.author_footing_size_mm.clamp(400.0, 6000.0);
                                    if let Ok(msg) = build_view.bim_bus.execute(
                                        crate::core::BimCommand::AddFooting {
                                            level_id: base_id,
                                            pos: crate::core::P2(
                                                self.manual_place_x_mm,
                                                self.manual_place_y_mm,
                                            ),
                                            width_mm: fs,
                                            length_mm: fs,
                                            thickness_mm: 450.0,
                                        },
                                    ) {
                                        universal_canvas.ground_origin_anchored = true;
                                        actions.sync_fem_and_earth = true;
                                        self.push_trace(msg, true);
                                    }
                                }
                            }
                            Ground3DAuthorTool::Orbit => {}
                        }
                    }
                });
                let snap_txt = build_view
                    .hover_3d_ground_snap_mm
                    .map(|[hx, hy]| format!("Snap ({:.2}, {:.2}) m", hx * 0.001, hy * 0.001))
                    .unwrap_or_else(|| "Click viewport to place/span on Earth 3D".to_string());
                ui.label(egui::RichText::new(snap_txt).size(9.2).color(theme.accent_blue));
            });
        });

        Self::ribbon_group(ui, theme, "Story & Level", |ui| {
            let (_, _, story_lbl, lvl_cnt) =
                self.active_base_and_top_levels(&build_view.bim_bus.project);
            if Self::ribbon_tool_tile(
                ui,
                theme,
                AppIcon::Layers,
                &story_lbl,
                false,
                theme.accent_blue,
                "Cycle active base level",
            )
            .clicked()
            {
                self.active_story_idx = (self.active_story_idx + 1) % lvl_cnt.max(1);
            }
            if Self::ribbon_tool_tile(
                ui,
                theme,
                AppIcon::Plus,
                "+ Story",
                false,
                theme.accent_green,
                "Add upper floor story (+3.5m)",
            )
            .clicked()
                && self.add_story_above_top(build_view).is_ok()
            {
                actions.sync_fem_and_earth = true;
                actions.fit_camera = true;
            }
            if Self::ribbon_tool_tile(
                ui,
                theme,
                AppIcon::Slab,
                "+ Slab",
                false,
                theme.accent_green,
                "Add concrete floor slab on active level",
            )
            .clicked()
                && self.add_slab_at_active_story(build_view).is_ok()
            {
                actions.sync_fem_and_earth = true;
            }
        });

        self.render_ctx_action_group(ui, theme, universal_canvas, build_view, actions, exit_tool);
    }

    fn render_ctx_measure_and_terraform_groups(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
        exit_tool: &mut bool,
    ) {
        if let Some(active_brush) = universal_canvas.terrain_sculpt.active_brush {
            Self::ribbon_group(ui, theme, "Sculpt Brush", |ui| {
                for (b, ic, col) in [
                    (crate::core::gis::TerrainSculptBrush::Raise, AppIcon::Mountain, theme.accent_orange),
                    (crate::core::gis::TerrainSculptBrush::Lower, AppIcon::ArrowDown, theme.accent_red),
                    (crate::core::gis::TerrainSculptBrush::Flatten, AppIcon::Slab, theme.accent_green),
                    (crate::core::gis::TerrainSculptBrush::Smooth, AppIcon::Sparkles, theme.accent_blue),
                ] {
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        ic,
                        b.label(),
                        active_brush == b,
                        col,
                        &format!("Switch terrain brush to {}", b.label()),
                    )
                    .clicked()
                    {
                        universal_canvas.set_terrain_sculpt_brush(Some(b));
                    }
                }
            });
            Self::ribbon_group(ui, theme, "Parameters", |ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 5.0;
                        ui.label(egui::RichText::new("R:").size(9.5).color(theme.text_muted));
                        ui.add(
                            egui::DragValue::new(&mut universal_canvas.terrain_sculpt.brush_radius_m)
                                .range(10.0..=180.0)
                                .speed(1.5)
                                .suffix(" m"),
                        );
                        ui.label(egui::RichText::new("Pow:").size(9.5).color(theme.text_muted));
                        ui.add(
                            egui::DragValue::new(&mut universal_canvas.terrain_sculpt.brush_strength_m)
                                .range(0.5..=12.0)
                                .speed(0.2)
                                .suffix(" m"),
                        );
                        ui.label(egui::RichText::new("Sea:").size(9.5).color(theme.text_muted));
                        ui.add(
                            egui::DragValue::new(&mut universal_canvas.sea_level_m)
                                .range(-8.0..=12.0)
                                .speed(0.25)
                                .suffix(" m"),
                        );
                    });
                    ui.label(
                        egui::RichText::new(format!(
                            "Cut {:.0} / Fill {:.0} m³",
                            universal_canvas.terrain_sculpt.total_cut_m3,
                            universal_canvas.terrain_sculpt.total_fill_m3
                        ))
                        .size(9.4)
                        .color(theme.text_secondary),
                    );
                });
            });
            Self::ribbon_group(ui, theme, "Actions", |ui| {
                if Self::ribbon_tool_tile(
                    ui,
                    theme,
                    AppIcon::SaveDisk,
                    "IFCX",
                    false,
                    theme.accent_green,
                    "Export sculpted IfcSite topography & cut/fill balance to .ifcx",
                )
                .clicked()
                {
                    let _ = universal_canvas.export_site_terraform_ifcx(&build_view.bim_bus.project);
                }
                if Self::ribbon_tool_tile(
                    ui,
                    theme,
                    AppIcon::Close,
                    "Done",
                    false,
                    theme.text_secondary,
                    "Exit terrain sculpt mode (Esc)",
                )
                .clicked()
                {
                    *exit_tool = true;
                }
            });
        } else {
            use crate::views::universal_canvas::SpatialMeasureMode;
            Self::ribbon_group(ui, theme, "Measure Mode", |ui| {
                for (mode, lbl, tip) in [
                    (
                        SpatialMeasureMode::Distance3D,
                        "3D Dist",
                        "3D point-to-point distance with ΔXY / ΔZ slope breakdown",
                    ),
                    (
                        SpatialMeasureMode::ClearHeight,
                        "Clear H",
                        "Vertical clearance & elevation difference between 2 picked points",
                    ),
                    (
                        SpatialMeasureMode::PolygonArea,
                        "Area 3D",
                        "3D planar polygon area & perimeter (close loop or Finish Poly)",
                    ),
                ] {
                    let active = universal_canvas.measure_3d.active
                        && universal_canvas.measure_3d.mode == mode;
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::DimensionRuler,
                        lbl,
                        active,
                        theme.accent_blue,
                        tip,
                    )
                    .clicked()
                    {
                        universal_canvas.measure_active = true;
                        universal_canvas.measure_3d.active = true;
                        universal_canvas.measure_3d.mode = mode;
                        universal_canvas.measure_3d.clear_pending();
                    }
                }
                let geo_active =
                    universal_canvas.measure_active && !universal_canvas.measure_3d.active;
                if Self::ribbon_tool_tile(
                    ui,
                    theme,
                    AppIcon::Globe,
                    "Geodesic",
                    geo_active,
                    theme.accent_orange,
                    "WGS84 ellipsoid geodesic polyline & parcel area on Earth surface",
                )
                .clicked()
                {
                    universal_canvas.measure_active = true;
                    universal_canvas.measure_3d.active = false;
                    universal_canvas.measure_3d.clear_pending();
                }
            });

            let measure_lbl = if universal_canvas.measure_3d.active {
                if let Some(last) = universal_canvas.measure_3d.pinned.last() {
                    format!(
                        "#{} {} ({} pins)",
                        last.id,
                        last.label,
                        universal_canvas.measure_3d.pinned.len()
                    )
                } else if !universal_canvas.measure_3d.pending_points_enu_m.is_empty() {
                    format!(
                        "{}: {} pending pt(s) — click next point",
                        universal_canvas.measure_3d.mode.short_label(),
                        universal_canvas.measure_3d.pending_points_enu_m.len()
                    )
                } else {
                    format!(
                        "{} Ready — click BIM vertices or Earth ground points.",
                        universal_canvas.measure_3d.mode.label()
                    )
                }
            } else {
                let (dist_m, area_opt, pts_n) = universal_canvas.geodesic_measure_summary();
                if let Some(area_m2) = area_opt {
                    format!(
                        "Area: {:.0} m² ({:.2} ha) • Perimeter: {:.1} m",
                        area_m2,
                        area_m2 / 10_000.0,
                        dist_m
                    )
                } else if pts_n >= 2 {
                    if dist_m >= 1000.0 {
                        format!("Distance: {:.2} km ({pts_n} pts)", dist_m / 1000.0)
                    } else {
                        format!("Distance: {dist_m:.1} m ({pts_n} pts)")
                    }
                } else {
                    "Click points on Earth 3D to measure geodesic distance & polygon area."
                        .to_string()
                }
            };
            let sub_lbl = if universal_canvas.measure_3d.active {
                if let Some(ref snap) = universal_canvas.measure_3d.hover_snap_label {
                    format!(
                        "Snap: {snap} | BIM Snap {}",
                        if universal_canvas.measure_3d.snap_to_bim_vertices {
                            "ON"
                        } else {
                            "OFF"
                        }
                    )
                } else {
                    format!(
                        "Cursor @ {:.4}°, {:.4}° | BIM Snap {}",
                        universal_canvas.cursor_lat_lon.0,
                        universal_canvas.cursor_lat_lon.1,
                        if universal_canvas.measure_3d.snap_to_bim_vertices {
                            "ON"
                        } else {
                            "OFF"
                        }
                    )
                }
            } else {
                format!(
                    "Cursor @ {:.4}°, {:.4}°",
                    universal_canvas.cursor_lat_lon.0, universal_canvas.cursor_lat_lon.1
                )
            };
            Self::ribbon_group(ui, theme, "Measurement", |ui| {
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new(measure_lbl).size(10.0).color(theme.text_primary));
                    ui.label(egui::RichText::new(sub_lbl).size(9.2).color(theme.text_secondary));
                });
            });
            Self::ribbon_group(ui, theme, "Actions", |ui| {
                if universal_canvas.measure_3d.active {
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::MagnetSnap,
                        "BIM Snap",
                        universal_canvas.measure_3d.snap_to_bim_vertices,
                        theme.accent_blue,
                        "Snap 3D measurement picks to column/beam/wall/slab BIM vertices",
                    )
                    .clicked()
                    {
                        universal_canvas.measure_3d.snap_to_bim_vertices =
                            !universal_canvas.measure_3d.snap_to_bim_vertices;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::MapPin,
                        "Pins",
                        universal_canvas.measure_3d.show_annotations,
                        theme.accent_green,
                        "Toggle visibility of pinned 3D measurement annotations",
                    )
                    .clicked()
                    {
                        universal_canvas.measure_3d.show_annotations =
                            !universal_canvas.measure_3d.show_annotations;
                    }
                    if universal_canvas.measure_3d.mode == SpatialMeasureMode::PolygonArea
                        && universal_canvas.measure_3d.pending_points_enu_m.len() >= 3
                        && Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::CheckCircle,
                            "Finish Poly",
                            false,
                            theme.accent_green,
                            "Commit pending 3D polygon measurement pin",
                        )
                        .clicked()
                    {
                        let _ = universal_canvas.measure_3d.finish_pending_polygon("");
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Undo,
                        "Undo Pt",
                        false,
                        theme.accent_blue,
                        "Undo last picked point or pinned 3D measurement",
                    )
                    .clicked()
                    {
                        universal_canvas.measure_3d.undo_last_point_or_pin();
                    }
                }
                if Self::ribbon_tool_tile(
                    ui,
                    theme,
                    AppIcon::Trash,
                    "Clear All",
                    false,
                    theme.accent_orange,
                    "Clear all 3D & geodesic measurement points and pins",
                )
                .clicked()
                {
                    universal_canvas.clear_measure();
                    self.push_trace("Cleared all 3D & geodesic measurements", true);
                }
                if Self::ribbon_tool_tile(
                    ui,
                    theme,
                    AppIcon::Close,
                    "Done",
                    false,
                    theme.text_secondary,
                    "Exit measure mode (Esc)",
                )
                .clicked()
                {
                    *exit_tool = true;
                }
            });
        }
    }

    fn render_ctx_action_group(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
        actions: &mut SpatialHudActions,
        exit_tool: &mut bool,
    ) {
        let can_undo =
            !build_view.bim_bus.undo_stack.is_empty() || !universal_canvas.undo_stack.is_empty();
        let can_redo =
            !build_view.bim_bus.redo_stack.is_empty() || !universal_canvas.redo_stack.is_empty();
        Self::ribbon_group(ui, theme, "Actions", |ui| {
            if Self::ribbon_tool_tile(
                ui,
                theme,
                AppIcon::Undo,
                "Undo",
                false,
                theme.accent_blue,
                "Undo last action",
            )
            .clicked()
                && can_undo
            {
                actions.undo = true;
            }
            if Self::ribbon_tool_tile(
                ui,
                theme,
                AppIcon::Redo,
                "Redo",
                false,
                theme.accent_blue,
                "Redo last undone action",
            )
            .clicked()
                && can_redo
            {
                actions.redo = true;
            }
            if Self::ribbon_tool_tile(
                ui,
                theme,
                AppIcon::Close,
                "Done",
                false,
                theme.text_secondary,
                "Exit active tool and return to main Toolbox (Esc)",
            )
            .clicked()
            {
                *exit_tool = true;
            }
        });
    }

    /// Renders Layer 1 of the Smart Dynamic Island:
    /// Quick-Access Top Bar + 11 Icon-Only AEC & Export Category Tabs beside Properties +
    /// Horizontal Grouped Icon-Above-Caption Ribbon Strip.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_categorized_ribbon_deck(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
        members: &[StructuralMember],
        vault_connected: bool,
        vault_name: &str,
        actions: &mut SpatialHudActions,
        cap_w: f32,
        _is_mobile: bool,
    ) {
        let deck_w = cap_w.max(165.0);
        ui.set_width(deck_w);
        ui.set_max_width(deck_w);

        let can_undo =
            !build_view.bim_bus.undo_stack.is_empty() || !universal_canvas.undo_stack.is_empty();
        let can_redo =
            !build_view.bim_bus.redo_stack.is_empty() || !universal_canvas.redo_stack.is_empty();
        let (_, _, story_lbl, _) = self.active_base_and_top_levels(&build_view.bim_bus.project);
        let lvl_cnt = build_view.bim_bus.project.levels.len().max(1);
        let proj_name = if build_view.bim_bus.project.project_name.trim().is_empty() {
            "EigenGraph Model".to_string()
        } else {
            build_view.bim_bus.project.project_name.clone()
        };

        // Esc unwinds cleanly: Domain -> Hub -> Layer 0 (Resting Capsule)
        if ui.ctx().input(|i| i.key_pressed(egui::Key::Escape))
            && !ui.ctx().egui_wants_keyboard_input()
        {
            if self.active_domain_layer != WorkspaceDomainLayer::Hub {
                self.active_domain_layer = WorkspaceDomainLayer::Hub;
            } else {
                self.collapse_dynamic_island();
            }
        }

        let in_hub = self.active_domain_layer == WorkspaceDomainLayer::Hub;
        let domain = self.active_domain_layer;

        // Row A: Layered 4-Domain Hub header OR Focused Domain Tab Strip + Right Utilities
        ui.horizontal(|ui| {
            ui.set_width(deck_w);
            ui.set_max_width(deck_w);
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
            ui.spacing_mut().item_spacing.x = 6.0;
            let left_scroll_w = (deck_w - if in_hub { 96.0 } else { 148.0 }).max(80.0);
            ScrollArea::horizontal()
                .id_salt(("smart_ribbon_row_a_layered", domain as usize))
                .max_width(left_scroll_w)
                .max_height(28.0)
                .auto_shrink([false, true])
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        if in_hub {
                            icons::icon_label(
                                ui,
                                AppIcon::Layers,
                                13.0,
                                theme.accent_blue,
                                "Workspace",
                                11.5,
                                theme.text_primary,
                                true,
                            );
                            ui.separator();
                            if Self::glass_icon_button(
                                ui,
                                theme,
                                AppIcon::Folder,
                                self.vault_drawer_open,
                                if vault_connected {
                                    theme.accent_green
                                } else {
                                    theme.accent_blue
                                },
                                &if vault_connected {
                                    format!("Vault · {vault_name}")
                                } else {
                                    "Vault".to_string()
                                },
                            )
                            .clicked()
                            {
                                self.toggle_exclusive_drawer("vault");
                            }
                            if Self::glass_icon_button(
                                ui,
                                theme,
                                AppIcon::Undo,
                                false,
                                theme.accent_blue,
                                "Undo",
                            )
                            .clicked()
                                && can_undo
                            {
                                actions.undo = true;
                            }
                            if Self::glass_icon_button(
                                ui,
                                theme,
                                AppIcon::Redo,
                                false,
                                theme.accent_blue,
                                "Redo",
                            )
                            .clicked()
                                && can_redo
                            {
                                actions.redo = true;
                            }
                        } else {
                            if Self::glass_pill_button(
                                ui,
                                theme,
                                Some(AppIcon::ChevronLeft),
                                "Hub",
                                false,
                                theme.text_secondary,
                                "Return to Workspace Domain Hub (Esc)",
                            )
                            .clicked()
                            {
                                self.active_domain_layer = WorkspaceDomainLayer::Hub;
                            }
                            ui.separator();
                            icons::icon_label(
                                ui,
                                domain.icon(),
                                12.5,
                                theme.accent_blue,
                                domain.label(),
                                10.8,
                                theme.text_secondary,
                                true,
                            );
                            ui.separator();
                            for &tab in domain.tabs() {
                                if Self::glass_pill_button(
                                    ui,
                                    theme,
                                    Some(tab.icon()),
                                    tab.label(),
                                    self.active_ribbon_tab == tab,
                                    theme.accent_blue,
                                    tab.label(),
                                )
                                .clicked()
                                {
                                    self.active_ribbon_tab = tab;
                                }
                            }
                        }
                    });
                });

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                if in_hub {
                    self.render_ribbon_row_a_utilities(ui, theme, actions, true);
                } else {
                    if Self::glass_icon_button(
                        ui,
                        theme,
                        AppIcon::ChevronDown,
                        false,
                        theme.text_secondary,
                        "Minimize",
                    )
                    .clicked()
                    {
                        self.collapse_dynamic_island();
                    }
                    if Self::glass_icon_button(
                        ui,
                        theme,
                        AppIcon::SettingsGear,
                        false,
                        theme.text_secondary,
                        "Settings",
                    )
                    .clicked()
                    {
                        actions.open_settings = true;
                    }
                    if Self::glass_icon_button(
                        ui,
                        theme,
                        AppIcon::Redo,
                        false,
                        theme.accent_blue,
                        "Redo",
                    )
                    .clicked()
                        && can_redo
                    {
                        actions.redo = true;
                    }
                    if Self::glass_icon_button(
                        ui,
                        theme,
                        AppIcon::Undo,
                        false,
                        theme.accent_blue,
                        "Undo",
                    )
                    .clicked()
                        && can_undo
                    {
                        actions.undo = true;
                    }
                }
            });
        });

        ui.add_space(3.0);

        // Row B: Frosted Ribbon Tray — 4-Domain Hub OR Active Tab Tool Groups
        let (_, max_dcr, min_eigengate, _) = self.structural_health_summary_cached(
            &build_view.bim_bus.project,
            members,
            &universal_canvas.earth_fem_cache,
        );
        let tray_bg = theme.ribbon_tray_fill();
        if in_hub {
            Self::render_ribbon_tray_frame(
                ui,
                theme,
                deck_w,
                98.0,
                "smart_ribbon_domain_hub",
                |ui| {
                    Self::ribbon_group(ui, theme, "Domains", |ui| {
                        for &dom in &WorkspaceDomainLayer::DOMAINS {
                            let accent = match dom {
                                WorkspaceDomainLayer::SiteAndEarth => theme.accent_green,
                                WorkspaceDomainLayer::DesignAnd2D => theme.accent_blue,
                                WorkspaceDomainLayer::Analyze => theme.accent_orange,
                                _ => theme.text_secondary,
                            };
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                dom.icon(),
                                dom.label(),
                                false,
                                accent,
                                dom.tooltip(),
                            )
                            .clicked()
                            {
                                self.enter_domain_layer(dom);
                            }
                        }
                    });
                    Self::ribbon_group(ui, theme, "Workspace", |ui| {
                        let vg_filtered = !universal_canvas.visibility_graphics.bim.is_all_visible()
                            || universal_canvas.visibility_graphics.bim.any_locked();
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Layers,
                            "Browser",
                            self.project_browser_drawer_open || vg_filtered,
                            if vg_filtered {
                                theme.accent_orange
                            } else {
                                theme.accent_blue
                            },
                            "Open Project Browser & Visibility/Graphics",
                        )
                        .clicked()
                        {
                            self.toggle_exclusive_drawer("project_browser");
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::SlidersPanel,
                            "Properties",
                            self.properties_drawer_open,
                            theme.accent_green,
                            "Open BIM & Site Properties Inspector",
                        )
                        .clicked()
                        {
                            self.toggle_exclusive_drawer("properties");
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            self.active_view_mode.icon(),
                            "Views",
                            self.view_mode_menu_open,
                            theme.accent_blue,
                            "Open 3D Cameras & 2D Ortho Sheets",
                        )
                        .clicked()
                        {
                            self.toggle_exclusive_drawer("view_modes");
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Sparkles,
                            "Templates",
                            self.launchpad.open,
                            theme.accent_blue,
                            "Open Parametric Starter Template Library",
                        )
                        .clicked()
                        {
                            self.toggle_exclusive_drawer("launchpad");
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            self.workspace_profile.icon(),
                            "Profile",
                            self.workspace_profile_picker_open,
                            theme.text_secondary,
                            "Switch Workspace Profile",
                        )
                        .clicked()
                        {
                            self.toggle_exclusive_drawer("workspace_profile");
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::SaveDisk,
                            "Save",
                            false,
                            theme.accent_green,
                            "Export workspace archive (.eigen.json)",
                        )
                        .clicked()
                        {
                            actions.export_archive = true;
                        }
                    });
                },
            );
        } else {
            Self::render_ribbon_tray_frame(
                ui,
                theme,
                deck_w,
                98.0,
                ("smart_ribbon_tools", self.active_ribbon_tab as usize),
                |ui| {
                    self.render_ribbon_tab_groups(
                        ui,
                        theme,
                        universal_canvas,
                        build_view,
                        members,
                        story_lbl,
                        lvl_cnt,
                        actions,
                    );
                },
            );
        }
        let _ = (tray_bg, proj_name);

        if universal_canvas.section_box.enabled {
            ui.add_space(3.0);
            ui.horizontal_wrapped(|ui| {
                ui.set_max_width(deck_w);
                ui.spacing_mut().item_spacing.x = 4.0;
                ui.spacing_mut().item_spacing.y = 2.0;
                let lvl_cut = universal_canvas.section_box.level_cut_mode;
                icons::icon_label(
                    ui,
                    if lvl_cut {
                        AppIcon::Layers
                    } else {
                        AppIcon::SectionCut
                    },
                    12.0,
                    theme.accent_blue,
                    if lvl_cut { "Level Cut" } else { "Section Box" },
                    10.5,
                    theme.text_primary,
                    true,
                );
                let mut axis_drag = |lbl: &str, val: &mut f32, range: std::ops::RangeInclusive<f32>| {
                    ui.label(
                        egui::RichText::new(lbl)
                            .size(9.5)
                            .color(theme.text_secondary),
                    );
                    ui.add(
                        egui::DragValue::new(val)
                            .range(range)
                            .speed(0.25)
                            .max_decimals(1)
                            .suffix("m"),
                    );
                };
                axis_drag("X0", &mut universal_canvas.section_box.min_enu_m[0], -200.0..=200.0);
                axis_drag("X1", &mut universal_canvas.section_box.max_enu_m[0], -200.0..=200.0);
                axis_drag("Y0", &mut universal_canvas.section_box.min_enu_m[1], -200.0..=200.0);
                axis_drag("Y1", &mut universal_canvas.section_box.max_enu_m[1], -200.0..=200.0);
                axis_drag("Z0", &mut universal_canvas.section_box.min_enu_m[2], -50.0..=250.0);
                axis_drag("Z1", &mut universal_canvas.section_box.max_enu_m[2], -50.0..=250.0);
                for i in 0..3 {
                    if universal_canvas.section_box.max_enu_m[i]
                        < universal_canvas.section_box.min_enu_m[i] + 0.5
                    {
                        universal_canvas.section_box.max_enu_m[i] =
                            universal_canvas.section_box.min_enu_m[i] + 0.5;
                    }
                }
                if lvl_cut {
                    ui.label(
                        egui::RichText::new("Off")
                            .size(9.5)
                            .color(theme.text_secondary),
                    );
                    if ui
                        .add(
                            egui::DragValue::new(
                                &mut universal_canvas.section_box.cut_plane_offset_m,
                            )
                            .range(0.2..=4.0)
                            .speed(0.1)
                            .max_decimals(1)
                            .suffix("m"),
                        )
                        .changed()
                    {
                        universal_canvas
                            .section_box
                            .apply_level_cut(&build_view.bim_bus.project, self.active_story_idx);
                    }
                }
                if Self::glass_pill_button(
                    ui,
                    theme,
                    None,
                    "Wire",
                    universal_canvas.section_box.show_wireframe,
                    theme.accent_blue,
                    "Toggle 3D Section Box wireframe cage overlay",
                )
                .clicked()
                {
                    universal_canvas.section_box.show_wireframe =
                        !universal_canvas.section_box.show_wireframe;
                }
                if Self::glass_pill_button(
                    ui,
                    theme,
                    None,
                    "Site",
                    universal_canvas.section_box.clip_terrain_and_city,
                    theme.accent_orange,
                    "Also clip IfcSite terrain, water, and city buildings outside Section Box",
                )
                .clicked()
                {
                    universal_canvas.section_box.clip_terrain_and_city =
                        !universal_canvas.section_box.clip_terrain_and_city;
                }
                if Self::glass_pill_button(
                    ui,
                    theme,
                    Some(AppIcon::ZoomFit),
                    "Fit",
                    false,
                    theme.accent_green,
                    "Fit Section Box to active BIM structure extents",
                )
                .clicked()
                {
                    universal_canvas
                        .section_box
                        .fit_to_bim_project(&build_view.bim_bus.project, 2.5);
                    universal_canvas.section_box.level_cut_mode = false;
                }
                if Self::glass_pill_button(
                    ui,
                    theme,
                    Some(AppIcon::Close),
                    "Off",
                    false,
                    theme.text_secondary,
                    "Disable 3D Section Box / Level Cut Plane",
                )
                .clicked()
                {
                    universal_canvas.section_box.enabled = false;
                    universal_canvas.section_box.level_cut_mode = false;
                }
            });
        }

        if !universal_canvas.visibility_graphics.bim.is_all_visible()
            || universal_canvas.visibility_graphics.bim.any_locked()
        {
            ui.add_space(3.0);
            ui.horizontal_wrapped(|ui| {
                ui.set_max_width(deck_w);
                ui.spacing_mut().item_spacing = Vec2::new(4.0, 2.0);
                let hidden = universal_canvas.visibility_graphics.bim.hidden_labels();
                let locked = universal_canvas.visibility_graphics.bim.locked_labels();
                if !hidden.is_empty() {
                    icons::pill_badge(
                        ui,
                        AppIcon::SectionCut,
                        format!("Hidden: {}", hidden.join(", ")),
                        theme.accent_blue,
                    );
                }
                if !locked.is_empty() {
                    icons::pill_badge(
                        ui,
                        AppIcon::Lock,
                        format!("Locked: {}", locked.join(", ")),
                        theme.accent_orange,
                    );
                }
                if Self::glass_pill_button(
                    ui,
                    theme,
                    Some(AppIcon::CheckCircle),
                    "Reset VG",
                    false,
                    theme.accent_green,
                    "Show all BIM categories and unlock all locks",
                )
                .clicked()
                {
                    universal_canvas.visibility_graphics.bim.reset_all();
                }
                if Self::glass_pill_button(
                    ui,
                    theme,
                    Some(AppIcon::Layers),
                    "Layers / VG",
                    false,
                    theme.accent_blue,
                    "Open Project Browser Layers / VG manager",
                )
                .clicked()
                {
                    self.open_project_browser_drawer(1);
                }
                if Self::glass_pill_button(
                    ui,
                    theme,
                    Some(AppIcon::Document),
                    "VG .ifcx",
                    false,
                    theme.accent_green,
                    "Export Visibility/Graphics filtered IFCX view (.ifcx)",
                )
                .clicked()
                {
                    actions.export_vg_filtered_ifcx = true;
                }
            });
        }

        if self.active_lens != SpatialLens::Clean {
            ui.add_space(3.0);
            self.render_active_lens_colorbar_strip(
                ui,
                theme,
                max_dcr,
                min_eigengate,
                &universal_canvas.earth_fem_cache,
                universal_canvas.earth_bim_author.active_modal_mode,
                deck_w,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn render_ribbon_tab_groups(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
        _members: &[StructuralMember],
        story_lbl: String,
        lvl_cnt: usize,
        actions: &mut SpatialHudActions,
    ) {
        match self.active_ribbon_tab {
            RibbonCategoryTab::Planning => {
                Self::ribbon_group(ui, theme, "Real Earth", |ui| {
                    for mode in crate::core::gis::RealEarthBasemapMode::ALL {
                        let icon = match mode {
                            crate::core::gis::RealEarthBasemapMode::Satellite => AppIcon::Globe,
                            crate::core::gis::RealEarthBasemapMode::Hybrid => AppIcon::Layers,
                            crate::core::gis::RealEarthBasemapMode::StreetMap => AppIcon::MapPin,
                            crate::core::gis::RealEarthBasemapMode::Topographic => AppIcon::Mountain,
                            crate::core::gis::RealEarthBasemapMode::PureVectorOffline => AppIcon::Palette,
                        };
                        let active = universal_canvas.real_earth_basemap == mode;
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            icon,
                            mode.short_label(),
                            active,
                            theme.accent_blue,
                            mode.display_name(),
                        )
                        .clicked()
                        {
                            universal_canvas.ortho_2d.mode =
                                crate::views::universal_canvas::Ortho2DViewMode::Earth3D;
                            universal_canvas.real_earth_basemap = mode;
                            universal_canvas
                                .earth_tile_atlas
                                .clear_for_basemap_switch(mode);
                            self.active_canvas_mode = SpatialCanvasMode::EarthGlobe;
                            universal_canvas.globe_mode = true;
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Mountain,
                        "3D DEM",
                        universal_canvas.earth_dem_cache.enabled,
                        theme.accent_green,
                        &format!(
                            "Auto-stream AWS Terrarium 3D DEM relief ({} tile(s) cached)",
                            universal_canvas.earth_dem_cache.loaded_tile_count()
                        ),
                    )
                    .clicked()
                    {
                        universal_canvas.earth_dem_cache.enabled =
                            !universal_canvas.earth_dem_cache.enabled;
                    }
                    let relief_lbl = format!(
                        "{:.1}x",
                        universal_canvas.earth_dem_cache.vertical_exaggeration
                    );
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::SlidersPanel,
                        &relief_lbl,
                        universal_canvas.earth_dem_cache.vertical_exaggeration > 1.05,
                        theme.accent_orange,
                        "Cycle 3D terrain vertical exaggeration (1.0x -> 1.5x -> 2.0x -> 3.0x)",
                    )
                    .clicked()
                    {
                        let _ = universal_canvas.earth_dem_cache.cycle_exaggeration();
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Building,
                        "3D OSM",
                        universal_canvas.earth_osm_cache.enabled,
                        theme.accent_blue,
                        &format!(
                            "Auto-stream real 3D OSM buildings, roads & waterways ({} bldgs, {} roads, {} tiles)",
                            universal_canvas.earth_osm_cache.total_buildings_cached(),
                            universal_canvas.earth_osm_cache.total_roads_cached(),
                            universal_canvas.earth_osm_cache.loaded_tile_count(),
                        ),
                    )
                    .clicked()
                    {
                        universal_canvas.earth_osm_cache.enabled =
                            !universal_canvas.earth_osm_cache.enabled;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Mountain,
                        "Contours",
                        universal_canvas.live_dem_contours_enabled,
                        theme.accent_green,
                        &format!(
                            "Toggle live DEM iso-elevation contours ({:.1} m interval)",
                            universal_canvas.live_dem_contour_interval_m
                        ),
                    )
                    .clicked()
                    {
                        universal_canvas.live_dem_contours_enabled =
                            !universal_canvas.live_dem_contours_enabled;
                        universal_canvas.terrain_analysis_cache_hash = 0;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::AlertTriangle,
                        "Slope Map",
                        universal_canvas.live_slope_hazard_enabled,
                        theme.accent_orange,
                        "Toggle SNI 8460 DEM slope-steepness hazard lens (<15° / 15-30° / >30°)",
                    )
                    .clicked()
                    {
                        universal_canvas.live_slope_hazard_enabled =
                            !universal_canvas.live_slope_hazard_enabled;
                        universal_canvas.terrain_analysis_cache_hash = 0;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::ChartLine,
                        "Profile",
                        universal_canvas.terrain_profile_enabled,
                        theme.accent_blue,
                        "Toggle cut/fill terrain elevation section profile (A -> B)",
                    )
                    .clicked()
                    {
                        if universal_canvas.terrain_profile_enabled {
                            universal_canvas.terrain_profile_enabled = false;
                            universal_canvas.active_terrain_profile = None;
                        } else {
                            let _ = universal_canvas.generate_terrain_profile(None);
                        }
                    }
                    let tile_stats = crate::core::web_bridge::earth_tile_cache_stats();
                    let cache_tip = format!(
                        "Clear Real Earth cache (RAM: {}i/{}d/{}o • IDB: {} tiles · {:.1} MB · {} hits)",
                        universal_canvas.earth_tile_atlas.loaded_tile_count(),
                        universal_canvas.earth_dem_cache.loaded_tile_count(),
                        universal_canvas.earth_osm_cache.loaded_tile_count(),
                        tile_stats.total_tiles(),
                        tile_stats.formatted_size_mb(),
                        tile_stats.cache_hits,
                    );
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Trash,
                        "Map Cache",
                        false,
                        theme.accent_orange,
                        &cache_tip,
                    )
                    .clicked()
                    {
                        let (i, d, o) = universal_canvas.clear_all_earth_tile_caches();
                        self.push_trace(
                            format!("Cleared Real Earth tile cache ({i} img, {d} DEM, {o} OSM + persistent)"),
                            true,
                        );
                    }
                });
                Self::ribbon_group(ui, theme, "Site & GIS", |ui| {
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Globe,
                        "Earth 3D",
                        self.active_canvas_mode == SpatialCanvasMode::EarthGlobe,
                        theme.accent_blue,
                        "Switch to Living 3D Vector Earth Globe",
                    )
                    .clicked()
                    {
                        universal_canvas.ortho_2d.mode =
                            crate::views::universal_canvas::Ortho2DViewMode::Earth3D;
                        self.active_canvas_mode = SpatialCanvasMode::EarthGlobe;
                        universal_canvas.globe_mode = true;
                        actions.fit_camera = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Mountain,
                        "Terrain",
                        universal_canvas.show_terrain_contours,
                        theme.accent_green,
                        "Toggle pure-vector 3D TIN terrain contours & SNI 8460 slope overlay",
                    )
                    .clicked()
                    {
                        universal_canvas.show_terrain_contours =
                            !universal_canvas.show_terrain_contours;
                        if universal_canvas.show_terrain_contours {
                            universal_canvas.ensure_site_tin_generated();
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::MapPin,
                        "Real Earth",
                        self.city_hub_drawer_open && self.city_hub_drawer_tab == 2,
                        theme.accent_green,
                        "Search any address or coordinate and stream real DEM contours + OSM buildings/roads",
                    )
                    .clicked()
                    {
                        self.open_city_hub_drawer(2);
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Palette,
                        "Basemap",
                        false,
                        theme.accent_blue,
                        &format!(
                            "Cycle Offline Vector Palette ({})",
                            universal_canvas.world_map.visual_layer_label()
                        ),
                    )
                    .clicked()
                    {
                        universal_canvas.world_map.cycle_basemap_visual_mode();
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Target,
                        "Pick Site",
                        universal_canvas.parcel_pick_active,
                        theme.accent_green,
                        "Click corners directly on Real Earth to define your project site parcel, auto-anchor IfcSite, clear overlapping OSM buildings, and grade a flat pad",
                    )
                    .clicked()
                    {
                        universal_canvas.ortho_2d.mode =
                            crate::views::universal_canvas::Ortho2DViewMode::Earth3D;
                        universal_canvas.globe_mode = true;
                        self.active_canvas_mode = SpatialCanvasMode::EarthGlobe;
                        if universal_canvas.parcel_pick_active {
                            universal_canvas.parcel_pick_active = false;
                            universal_canvas.parcel_draft_lat_lon.clear();
                        } else {
                            universal_canvas.start_site_parcel_pick();
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::RectShape,
                        "Set Lot",
                        universal_canvas.active_site_parcel.is_some()
                            && !universal_canvas.parcel_pick_active,
                        theme.accent_green,
                        "Anchor a quick 30 × 25 m rectangular project lot at the current Real Earth view center",
                    )
                    .clicked()
                    {
                        universal_canvas.ortho_2d.mode =
                            crate::views::universal_canvas::Ortho2DViewMode::Earth3D;
                        self.active_canvas_mode = SpatialCanvasMode::EarthGlobe;
                        universal_canvas.globe_mode = true;
                        let _ = universal_canvas.create_quick_rect_site_parcel(30.0, 25.0, 0.0);
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Trash,
                        "Clear Lot",
                        false,
                        theme.accent_orange,
                        "Clear active site parcel and restore any OSM buildings suppressed inside it",
                    )
                    .clicked()
                    {
                        let _ = universal_canvas.clear_active_site_parcel();
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Compass,
                        "North",
                        universal_canvas.earth_world.camera.heading_deg.rem_euclid(360.0) <= 1.5
                            || universal_canvas.earth_world.camera.heading_deg.rem_euclid(360.0)
                                >= 358.5,
                        theme.accent_blue,
                        "Smoothly align camera compass heading to True North (N)",
                    )
                    .clicked()
                    {
                        universal_canvas.earth_world.camera.reset_north_smooth();
                    }
                    let is_3d_tilt = universal_canvas.earth_world.camera.tilt_deg > 8.0;
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Layers,
                        if is_3d_tilt { "Top 2D" } else { "Tilt 3D" },
                        is_3d_tilt,
                        theme.accent_blue,
                        "Toggle smooth top-down 2D nadir view vs 3D oblique Earth tilt (U)",
                    )
                    .clicked()
                    {
                        universal_canvas.earth_world.camera.toggle_nadir_tilt_smooth();
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Target,
                        "Neighbors",
                        false,
                        theme.accent_orange,
                        "Run District Hazard & Neighboring Pounding Audit",
                    )
                    .clicked()
                    {
                        actions.run_district_hazard_audit = true;
                    }
                });
                Self::ribbon_group(ui, theme, "Landscape", |ui| {
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Mountain,
                        "Bay & Peak",
                        universal_canvas.show_terrain_contours
                            && universal_canvas.site_tin_preset
                                == crate::core::gis::DemTerrainPreset::ArchipelagoBayAndVolcano,
                        theme.accent_green,
                        "Generate realistic tropical Bay, Sandy Beach, Urban Terrace & Volcanic Peak landscape",
                    )
                    .clicked()
                    {
                        universal_canvas.apply_landscape_preset(
                            crate::core::gis::DemTerrainPreset::ArchipelagoBayAndVolcano,
                        );
                        self.active_canvas_mode = SpatialCanvasMode::EarthGlobe;
                        universal_canvas.globe_mode = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Waves,
                        "Fjord",
                        universal_canvas.show_terrain_contours
                            && universal_canvas.site_tin_preset
                                == crate::core::gis::DemTerrainPreset::FjordRiverValley,
                        theme.accent_blue,
                        "Generate alpine Fjord River Valley with navigable waterway and steep coastal cliffs",
                    )
                    .clicked()
                    {
                        universal_canvas.apply_landscape_preset(
                            crate::core::gis::DemTerrainPreset::FjordRiverValley,
                        );
                        self.active_canvas_mode = SpatialCanvasMode::EarthGlobe;
                        universal_canvas.globe_mode = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Globe,
                        "Island",
                        universal_canvas.show_terrain_contours
                            && universal_canvas.site_tin_preset
                                == crate::core::gis::DemTerrainPreset::CoastalIslandMetropolis,
                        theme.accent_blue,
                        "Generate sculpted Coastal Island Harbor surrounded by animated ocean waters",
                    )
                    .clicked()
                    {
                        universal_canvas.apply_landscape_preset(
                            crate::core::gis::DemTerrainPreset::CoastalIslandMetropolis,
                        );
                        self.active_canvas_mode = SpatialCanvasMode::EarthGlobe;
                        universal_canvas.globe_mode = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Waves,
                        "Ocean",
                        universal_canvas.show_water_surface,
                        theme.accent_blue,
                        "Toggle animated coastal ocean waves, Beer-Lambert depth absorption & shoreline foam",
                    )
                    .clicked()
                    {
                        universal_canvas.show_water_surface = !universal_canvas.show_water_surface;
                        if universal_canvas.show_water_surface {
                            universal_canvas.show_terrain_contours = true;
                            universal_canvas.realistic_landscape_enabled = true;
                            universal_canvas.ensure_site_tin_generated();
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Trees,
                        "Biomes",
                        universal_canvas.realistic_landscape_enabled,
                        theme.accent_green,
                        "Toggle realistic elevation/slope biomes (sand, grass, forest, stratified basalt rock, snow)",
                    )
                    .clicked()
                    {
                        universal_canvas.realistic_landscape_enabled =
                            !universal_canvas.realistic_landscape_enabled;
                        if universal_canvas.realistic_landscape_enabled {
                            universal_canvas.show_terrain_contours = true;
                            universal_canvas.ensure_site_tin_generated();
                        }
                    }
                });
                Self::ribbon_group(ui, theme, "Terraform", |ui| {
                    let cur_b = universal_canvas.terrain_sculpt.active_brush;
                    let sculpt_btns = [
                        (
                            crate::core::gis::TerrainSculptBrush::Raise,
                            AppIcon::Mountain,
                            theme.accent_orange,
                        ),
                        (
                            crate::core::gis::TerrainSculptBrush::Lower,
                            AppIcon::ArrowDown,
                            theme.accent_red,
                        ),
                        (
                            crate::core::gis::TerrainSculptBrush::Flatten,
                            AppIcon::Slab,
                            theme.accent_green,
                        ),
                        (
                            crate::core::gis::TerrainSculptBrush::Smooth,
                            AppIcon::Sparkles,
                            theme.accent_blue,
                        ),
                        (
                            crate::core::gis::TerrainSculptBrush::CarveWater,
                            AppIcon::Waves,
                            theme.accent_blue,
                        ),
                    ];
                    for (brush, ic, col) in sculpt_btns {
                        let active = cur_b == Some(brush);
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            ic,
                            brush.short_label(),
                            active,
                            col,
                            brush.tooltip(),
                        )
                        .clicked()
                        {
                            let next = if active { None } else { Some(brush) };
                            universal_canvas.set_terrain_sculpt_brush(next);
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Undo,
                        "Undo TIN",
                        false,
                        theme.text_secondary,
                        "Revert the last 3D terrain sculpt stroke",
                    )
                    .clicked()
                    {
                        universal_canvas.undo_terrain_sculpt();
                    }
                });
                Self::ribbon_group(ui, theme, "Roads", |ui| {
                    let et = universal_canvas.earth_bim_author.active_tool;
                    let rm = universal_canvas.city_scene.road_draw_mode;
                    let curve_active = et == crate::views::universal_canvas::EarthBimTool::Road
                        && rm == crate::core::gis::RoadDrawMode::CurvedSpline;
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::ArcCurve,
                        "Curve Rd",
                        curve_active,
                        theme.accent_blue,
                        "Cities: Skylines II 3-Click Curved Bézier Road (auto-bridges water)",
                    )
                    .clicked()
                    {
                        if curve_active {
                            universal_canvas.earth_bim_author.active_tool =
                                crate::views::universal_canvas::EarthBimTool::None;
                        } else {
                            universal_canvas.set_road_author_mode(
                                false,
                                crate::core::gis::RoadDrawMode::CurvedSpline,
                            );
                        }
                    }
                    let straight_active = et == crate::views::universal_canvas::EarthBimTool::Road
                        && rm == crate::core::gis::RoadDrawMode::Straight;
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::LineSeg,
                        "Straight",
                        straight_active,
                        theme.accent_blue,
                        "Draw 2-Click Straight Terrain-Following Road (auto-bridges water)",
                    )
                    .clicked()
                    {
                        if straight_active {
                            universal_canvas.earth_bim_author.active_tool =
                                crate::views::universal_canvas::EarthBimTool::None;
                        } else {
                            universal_canvas.set_road_author_mode(
                                false,
                                crate::core::gis::RoadDrawMode::Straight,
                            );
                        }
                    }
                    let bridge_active = et == crate::views::universal_canvas::EarthBimTool::Bridge;
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::BridgeSpan,
                        "Bridge",
                        bridge_active,
                        theme.accent_green,
                        "Draw Elevated Cable-Stayed / Pier IfcBridge Spline",
                    )
                    .clicked()
                    {
                        if bridge_active {
                            universal_canvas.earth_bim_author.active_tool =
                                crate::views::universal_canvas::EarthBimTool::None;
                        } else {
                            universal_canvas.set_road_author_mode(
                                true,
                                crate::core::gis::RoadDrawMode::CurvedSpline,
                            );
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Grid,
                        "Road Type",
                        false,
                        theme.accent_orange,
                        &format!(
                            "Cycle Road Class ({})",
                            universal_canvas.city_scene.active_road_kind.label()
                        ),
                    )
                    .clicked()
                    {
                        universal_canvas.city_scene.active_road_kind =
                            universal_canvas.city_scene.active_road_kind.cycle_next();
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Undo,
                        "Undo Rd",
                        false,
                        theme.text_secondary,
                        "Remove the most recently authored IfcRoad / IfcBridge segment",
                    )
                    .clicked()
                    {
                        universal_canvas.city_scene.roads.pop();
                    }
                });
                Self::ribbon_group(ui, theme, "City Zoning", |ui| {
                    let zone_active = universal_canvas.earth_bim_author.active_tool
                        == crate::views::universal_canvas::EarthBimTool::Zone;
                    let cur_zk = universal_canvas.city_scene.active_zone_kind;
                    let cur_dn = universal_canvas.city_scene.active_zone_density;
                    let zone_btns = [
                        (
                            crate::core::gis::IfcxZoneKind::Residential,
                            AppIcon::Building,
                            "Res",
                            theme.accent_green,
                            "Zone Residential Housing Parcels (snaps to roads)",
                        ),
                        (
                            crate::core::gis::IfcxZoneKind::Commercial,
                            AppIcon::BoxPackage,
                            "Com",
                            theme.accent_blue,
                            "Zone Commercial Office & Retail Towers (snaps to roads)",
                        ),
                        (
                            crate::core::gis::IfcxZoneKind::Industrial,
                            AppIcon::Wrench,
                            "Ind",
                            theme.accent_orange,
                            "Zone Industrial & Logistics Halls (snaps to roads)",
                        ),
                        (
                            crate::core::gis::IfcxZoneKind::Park,
                            AppIcon::Trees,
                            "Park",
                            theme.accent_green,
                            "Zone Urban Parks & Pocket Greenery",
                        ),
                    ];
                    for (zk, ic, lbl, col, tip) in zone_btns {
                        let active = zone_active && cur_zk == zk;
                        if Self::ribbon_tool_tile(ui, theme, ic, lbl, active, col, tip).clicked() {
                            if active {
                                universal_canvas.earth_bim_author.active_tool =
                                    crate::views::universal_canvas::EarthBimTool::None;
                            } else {
                                universal_canvas.set_zone_author_mode(zk, cur_dn);
                            }
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Sparkles,
                        "Auto-Zone",
                        false,
                        theme.accent_blue,
                        "Automatically lay road-snapped zoning parcels & spawn procedural IfcBuildings",
                    )
                    .clicked()
                    {
                        universal_canvas.auto_populate_road_parcels();
                    }
                });
                Self::ribbon_group(ui, theme, "City -> BIM", |ui| {
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Building,
                        "Promote",
                        self.city_hub_drawer_open && self.city_hub_drawer_tab == 0,
                        theme.accent_green,
                        "Promote any procedural city building parcel into an editable 6-DOF OpenBIM project",
                    )
                    .clicked()
                    {
                        self.open_city_hub_drawer(0);
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::NodesGraph,
                        "Junctions",
                        (self.city_hub_drawer_open && self.city_hub_drawer_tab == 1)
                            || universal_canvas.city_scene.prefer_roundabouts,
                        theme.accent_blue,
                        "Detect Smart Road Intersections (4-Way, T-Junc, Roundabout) & evaluate HCM LOS",
                    )
                    .clicked()
                    {
                        self.open_city_hub_drawer(1);
                        actions.run_road_intersections = true;
                    }
                });
                Self::ribbon_group(ui, theme, "Utilities", |ui| {
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Layers,
                        "Utilities",
                        self.utilities_drawer_open || universal_canvas.urban_utilities_overlay_visible,
                        theme.accent_blue,
                        "Open Subsurface Urban Utilities (Water, Sewer/Storm, MV Power) & evaluate city network",
                    )
                    .clicked()
                    {
                        self.open_utilities_drawer(0);
                        actions.run_urban_utilities = true;
                    }
                    let xray_active = universal_canvas.urban_utilities_overlay_visible
                        && universal_canvas.urban_utilities_config.xray_underground;
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::SectionCut,
                        "X-Ray",
                        xray_active,
                        theme.accent_green,
                        "Toggle Underground X-Ray view for buried Water, Sewer & MV Power mains",
                    )
                    .clicked()
                    {
                        actions.toggle_urban_utilities_xray = true;
                    }
                });
                Self::ribbon_group(ui, theme, "Ambience", |ui| {
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Trees,
                        "Forests",
                        universal_canvas.city_scene.ambience.show_procedural_forests,
                        theme.accent_green,
                        "Toggle procedural biome hillside & coastal forests",
                    )
                    .clicked()
                    {
                        universal_canvas.city_scene.ambience.show_procedural_forests =
                            !universal_canvas.city_scene.ambience.show_procedural_forests;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Bolt,
                        "Traffic",
                        universal_canvas.city_scene.ambience.show_animated_traffic,
                        theme.accent_orange,
                        "Toggle animated bidirectional 3D road traffic with night headlights",
                    )
                    .clicked()
                    {
                        universal_canvas.city_scene.ambience.show_animated_traffic =
                            !universal_canvas.city_scene.ambience.show_animated_traffic;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Sun,
                        "Shadows",
                        universal_canvas.city_scene.ambience.show_dynamic_shadows,
                        theme.accent_blue,
                        "Toggle dynamic astronomical sun-azimuth cast building shadows",
                    )
                    .clicked()
                    {
                        universal_canvas.city_scene.ambience.show_dynamic_shadows =
                            !universal_canvas.city_scene.ambience.show_dynamic_shadows;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Clock,
                        "Day/Dusk",
                        false,
                        theme.accent_orange,
                        &format!(
                            "Cycle Solar Lighting ({})",
                            universal_canvas.earth_world.camera.lighting_preset_label()
                        ),
                    )
                    .clicked()
                    {
                        universal_canvas.cycle_living_earth_time_of_day();
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Sparkles,
                        "Live City",
                        false,
                        theme.accent_green,
                        "Generate full Cities: Skylines II coastal bay, auto-bridge, high-rises, forests & traffic",
                    )
                    .clicked()
                    {
                        universal_canvas.synthesize_full_living_coastal_city();
                        actions.fit_camera = true;
                    }
                });
                Self::ribbon_group(ui, theme, "Zoning & Brief", |ui| {
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Compass,
                        "Zoning",
                        self.zoning_drawer_open || universal_canvas.zoning_overlay_visible,
                        theme.accent_green,
                        "Open Site Zoning & 3D Buildable Envelope Studio (KDB/KLB/GSB)",
                    )
                    .clicked()
                    {
                        self.open_zoning_drawer(0);
                        actions.run_zoning_agent = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::BoxPackage,
                        "Program",
                        self.program_drawer_open || universal_canvas.program_overlay_visible,
                        theme.accent_green,
                        "Open Spatial Program, Adjacency & 3D Stack/Pack Studio",
                    )
                    .clicked()
                    {
                        self.open_program_drawer(0);
                        actions.run_spatial_program = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Sparkles,
                        "AI Agent",
                        self.design_agent_drawer_open,
                        theme.accent_blue,
                        "Open Chained 6-Stage AI Building Design Agent (+ Sheet S-115)",
                    )
                    .clicked()
                    {
                        self.open_design_agent_drawer();
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Document,
                        "Sheet 1D",
                        self.active_overlay_pillar == Some(NavigationPillar::ResearchConcept),
                        theme.accent_blue,
                        "Open 1. Planning & GIS Inception module sheet",
                    )
                    .clicked()
                    {
                        self.active_overlay_pillar = Some(NavigationPillar::ResearchConcept);
                    }
                });
            }

            RibbonCategoryTab::Drafting => {
                let activate_draw_tool = |ws: &mut Self,
                                              uc: &mut UniversalCanvasState,
                                              bv: &mut BuildView,
                                              tool: UniversalCanvasTool| {
                    ws.active_canvas_mode = SpatialCanvasMode::EarthGlobe;
                    uc.globe_mode = !uc.ortho_2d.is_active();
                    bv.ground_author_tool = Ground3DAuthorTool::Orbit;
                    uc.earth_bim_author.active_tool =
                        crate::views::universal_canvas::EarthBimTool::None;
                    if uc.active_tool == tool {
                        if tool == UniversalCanvasTool::HatchRegion {
                            let next = uc.active_hatch_pattern.cycle_next();
                            uc.active_hatch_pattern = next;
                            ws.push_trace(format!("Hatch pattern -> {}", next.label()), true);
                        } else if tool == UniversalCanvasTool::Polygon {
                            let next = match uc.active_polygon_sides {
                                3 => 4,
                                4 => 5,
                                5 => 6,
                                6 => 8,
                                8 => 12,
                                _ => 3,
                            };
                            uc.active_polygon_sides = next;
                            ws.push_trace(format!("Polygon sides -> {next}-gon"), true);
                        }
                    } else {
                        uc.active_tool = tool;
                        uc.active_arc_end_mm = None;
                        uc.active_angle_arm1_mm = None;
                        uc.active_chain_pts_mm.clear();
                    }
                };

                Self::ribbon_group(ui, theme, "2D Views", |ui| {
                    use crate::views::universal_canvas::Ortho2DViewMode;
                    for (icon, lbl, mode) in [
                        (AppIcon::Globe, "Earth 3D", Ortho2DViewMode::Earth3D),
                        (AppIcon::Layers, "Plan 2D", Ortho2DViewMode::FloorPlan),
                        (AppIcon::Building, "Elev S", Ortho2DViewMode::ElevationSouth),
                        (AppIcon::Building, "Elev E", Ortho2DViewMode::ElevationEast),
                        (AppIcon::SlidersPanel, "Sec X", Ortho2DViewMode::SectionX),
                        (AppIcon::SlidersPanel, "Sec Y", Ortho2DViewMode::SectionY),
                    ] {
                        let active = universal_canvas.ortho_2d.mode == mode;
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            icon,
                            lbl,
                            active,
                            if mode.is_active() {
                                theme.accent_green
                            } else {
                                theme.accent_blue
                            },
                            &format!("Switch to {}", mode.display_name()),
                        )
                        .clicked()
                        {
                            universal_canvas
                                .set_ortho_2d_view(mode, &build_view.bim_bus.project);
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::ChevronUp,
                        "Next Lvl",
                        false,
                        theme.accent_blue,
                        "Cycle active structural level in 2D Floor Plan view",
                    )
                    .clicked()
                    {
                        let n_lvls = build_view.bim_bus.project.levels.len().max(1);
                        universal_canvas.ortho_2d.active_level_idx =
                            (universal_canvas.ortho_2d.active_level_idx + 1) % n_lvls;
                        if universal_canvas.ortho_2d.mode != Ortho2DViewMode::FloorPlan {
                            universal_canvas.set_ortho_2d_view(
                                Ortho2DViewMode::FloorPlan,
                                &build_view.bim_bus.project,
                            );
                        }
                    }
                });

                Self::ribbon_group(ui, theme, "Select", |ui| {
                    let act = SpatialManualTool::OrbitPan
                        .is_active(self.active_canvas_mode, universal_canvas, build_view);
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::SelectArrow,
                        "Modify",
                        act,
                        theme.accent_blue,
                        SpatialManualTool::OrbitPan.tooltip(),
                    )
                    .clicked()
                    {
                        let sub =
                            SpatialManualTool::OrbitPan.apply(self, universal_canvas, build_view);
                        actions.merge(sub);
                    }
                    for ext in [UniversalCanvasTool::BoxSelect, UniversalCanvasTool::Eraser] {
                        let ext_act = universal_canvas.active_tool == ext;
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            ext.app_icon(),
                            ext.short_label(),
                            ext_act,
                            theme.accent_orange,
                            ext.tooltip(),
                        )
                        .clicked()
                        {
                            activate_draw_tool(self, universal_canvas, build_view, ext);
                        }
                    }
                });

                Self::ribbon_group(ui, theme, "Draw", |ui| {
                    for ext in [
                        UniversalCanvasTool::Line,
                        UniversalCanvasTool::Polyline,
                        UniversalCanvasTool::Rectangle,
                        UniversalCanvasTool::Polygon,
                        UniversalCanvasTool::Circle,
                        UniversalCanvasTool::Ellipse,
                        UniversalCanvasTool::Arc,
                        UniversalCanvasTool::Spline,
                        UniversalCanvasTool::Freehand,
                        UniversalCanvasTool::HatchRegion,
                    ] {
                        let ext_act = universal_canvas.active_tool == ext;
                        let lbl = match ext {
                            UniversalCanvasTool::Polygon => {
                                match universal_canvas.active_polygon_sides {
                                    3 => "Poly 3",
                                    4 => "Poly 4",
                                    5 => "Poly 5",
                                    6 => "Poly 6",
                                    8 => "Poly 8",
                                    _ => "Poly 12",
                                }
                            }
                            UniversalCanvasTool::HatchRegion => {
                                universal_canvas.active_hatch_pattern.label()
                            }
                            _ => ext.short_label(),
                        };
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            ext.app_icon(),
                            lbl,
                            ext_act,
                            theme.accent_orange,
                            ext.tooltip(),
                        )
                        .clicked()
                        {
                            activate_draw_tool(self, universal_canvas, build_view, ext);
                        }
                    }
                });

                Self::ribbon_group(ui, theme, "Detail", |ui| {
                    for ext in [
                        UniversalCanvasTool::CenterLine,
                        UniversalCanvasTool::BreakLine,
                        UniversalCanvasTool::InsulationBatt,
                        UniversalCanvasTool::DoorSwing,
                        UniversalCanvasTool::StairRun,
                        UniversalCanvasTool::SectionMark,
                        UniversalCanvasTool::DetailCallout,
                        UniversalCanvasTool::MatchLine,
                        UniversalCanvasTool::NorthArrow,
                        UniversalCanvasTool::HatchRegion,
                    ] {
                        let ext_act = universal_canvas.active_tool == ext;
                        let lbl = if ext == UniversalCanvasTool::HatchRegion {
                            universal_canvas.active_hatch_pattern.label()
                        } else {
                            ext.short_label()
                        };
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            ext.app_icon(),
                            lbl,
                            ext_act,
                            theme.accent_blue,
                            ext.tooltip(),
                        )
                        .clicked()
                        {
                            activate_draw_tool(self, universal_canvas, build_view, ext);
                        }
                    }
                });

                Self::ribbon_group(ui, theme, "Annotate", |ui| {
                    for ext in [
                        UniversalCanvasTool::Dimension,
                        UniversalCanvasTool::AngularDim,
                        UniversalCanvasTool::RadialDim,
                        UniversalCanvasTool::SpotElevation,
                        UniversalCanvasTool::SlopeArrow,
                        UniversalCanvasTool::ElevationMark,
                    ] {
                        let ext_act = universal_canvas.active_tool == ext;
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            ext.app_icon(),
                            ext.short_label(),
                            ext_act,
                            theme.accent_orange,
                            ext.tooltip(),
                        )
                        .clicked()
                        {
                            activate_draw_tool(self, universal_canvas, build_view, ext);
                        }
                    }
                    let meas_act = SpatialManualTool::Measure
                        .is_active(self.active_canvas_mode, universal_canvas, build_view);
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        SpatialManualTool::Measure.icon(),
                        "Meas",
                        meas_act,
                        theme.accent_orange,
                        SpatialManualTool::Measure.tooltip(),
                    )
                    .clicked()
                    {
                        let sub =
                            SpatialManualTool::Measure.apply(self, universal_canvas, build_view);
                        actions.merge(sub);
                    }
                    for ext in [
                        UniversalCanvasTool::LeaderNote,
                        UniversalCanvasTool::RoomTag,
                        UniversalCanvasTool::Callout,
                        UniversalCanvasTool::RevisionCloud,
                    ] {
                        let ext_act = universal_canvas.active_tool == ext;
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            ext.app_icon(),
                            ext.short_label(),
                            ext_act,
                            theme.accent_orange,
                            ext.tooltip(),
                        )
                        .clicked()
                        {
                            activate_draw_tool(self, universal_canvas, build_view, ext);
                        }
                    }
                });

                Self::ribbon_group(ui, theme, "Modify", |ui| {
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::ArrowRight,
                        "Move",
                        false,
                        theme.accent_blue,
                        "Move selected/last 2D entity (+1000 mm East)",
                    )
                    .clicked()
                    {
                        if universal_canvas.translate_selected_or_last(1000.0, 0.0) {
                            self.push_trace("Moved 2D selection (+1.0 m)", true);
                        } else {
                            self.push_trace("Select or draw a 2D entity first.", false);
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Clipboard,
                        "Copy",
                        false,
                        theme.accent_blue,
                        "Copy/duplicate selected or last 2D entity (+1500, +1500 mm)",
                    )
                    .clicked()
                    {
                        if universal_canvas.duplicate_selected_or_last(1500.0, 1500.0) {
                            self.push_trace("Copied 2D selection (+1.5, +1.5 m)", true);
                        } else {
                            self.push_trace("Select or draw a 2D entity first.", false);
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Undo,
                        "Rotate",
                        false,
                        theme.accent_blue,
                        "Rotate selected/last 2D entity +45° around centroid",
                    )
                    .clicked()
                    {
                        if universal_canvas.rotate_selected_or_last(45.0) {
                            self.push_trace("Rotated 2D selection +45°", true);
                        } else {
                            self.push_trace("Select or draw a 2D entity first.", false);
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::ChevronLeft,
                        "MirrorX",
                        false,
                        theme.accent_blue,
                        "Mirror selected/last 2D entity across vertical axis X = 0",
                    )
                    .clicked()
                    {
                        if universal_canvas.mirror_selected_or_last(0.0) {
                            self.push_trace("Mirrored 2D selection across X=0", true);
                        } else {
                            self.push_trace("Select or draw a 2D entity first.", false);
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::ChevronDown,
                        "MirrorY",
                        false,
                        theme.accent_blue,
                        "Mirror selected/last 2D entity across horizontal axis Y = 0",
                    )
                    .clicked()
                    {
                        if universal_canvas.mirror_selected_across_y(0.0) {
                            self.push_trace("Mirrored 2D selection across Y=0", true);
                        } else {
                            self.push_trace("Select or draw a 2D entity first.", false);
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Layers,
                        "Offset",
                        false,
                        theme.accent_blue,
                        "Revit Offset (OF): parallel offset duplicate (+500 mm)",
                    )
                    .clicked()
                    {
                        if universal_canvas.offset_selected_or_last(500.0) {
                            self.push_trace("Offset 2D selection +500 mm", true);
                        } else {
                            self.push_trace("Select or draw a 2D entity first.", false);
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Grid,
                        "Array",
                        false,
                        theme.accent_blue,
                        "Revit Linear Array (AR): duplicate 3×1 @ 3000 mm spacing",
                    )
                    .clicked()
                    {
                        let n = universal_canvas.array_selected_or_last(3, 1, 3000.0, 0.0);
                        if n > 0 {
                            self.push_trace(format!("Arrayed +{n} copies (3×1 @ 3.0 m)"), true);
                        } else {
                            self.push_trace("Select or draw a 2D entity first.", false);
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::RulerSquare,
                        "Trim/Ext",
                        false,
                        theme.accent_green,
                        "Revit Trim/Extend to Corner (TR): intersect 2 selected or last lines",
                    )
                    .clicked()
                    {
                        if universal_canvas.trim_extend_selected_lines() {
                            self.push_trace("Trimmed/Extended 2 lines to corner", true);
                        } else {
                            self.push_trace("Select 2 non-parallel lines first.", false);
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Scissors,
                        "Split",
                        false,
                        theme.accent_green,
                        "Revit Split Element (SL): split Line, Polyline, or Arc at midpoint",
                    )
                    .clicked()
                    {
                        if universal_canvas.split_selected_or_last() {
                            self.push_trace("Split 2D element at midpoint", true);
                        } else {
                            self.push_trace("Select a Line, open Polyline, or Arc to split.", false);
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Palette,
                        "Match",
                        false,
                        theme.accent_green,
                        "Revit Match Type (MA): copy color, stroke & layer from 1st selected to others",
                    )
                    .clicked()
                    {
                        let n = universal_canvas.match_type_properties();
                        if n > 0 {
                            self.push_trace(format!("Matched properties onto {n} entities"), true);
                        } else {
                            self.push_trace("Select 2+ entities (first is source style).", false);
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::RulerSquare,
                        "AlignL",
                        false,
                        theme.accent_blue,
                        "Revit Align Left (AL): align selected entities' left X edge to 1st selected",
                    )
                    .clicked()
                    {
                        let n = universal_canvas
                            .align_selected_mode(crate::views::universal_canvas::AlignMode::Left);
                        if n > 0 {
                            self.push_trace(format!("Aligned {n} entities (Left)"), true);
                        } else {
                            self.push_trace("Select 2+ entities to align.", false);
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Target,
                        "AlignC",
                        false,
                        theme.accent_blue,
                        "Revit Align Center-X: center selected entities on 1st selected X axis",
                    )
                    .clicked()
                    {
                        let n = universal_canvas
                            .align_selected_mode(crate::views::universal_canvas::AlignMode::CenterX);
                        if n > 0 {
                            self.push_trace(format!("Aligned {n} entities (CenterX)"), true);
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::ArrowDown,
                        "AlignT",
                        false,
                        theme.accent_blue,
                        "Revit Align Top: align top Y edge of selected entities to 1st selected",
                    )
                    .clicked()
                    {
                        let n = universal_canvas
                            .align_selected_mode(crate::views::universal_canvas::AlignMode::Top);
                        if n > 0 {
                            self.push_trace(format!("Aligned {n} entities (Top)"), true);
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::ArrowDown,
                        "DistY",
                        false,
                        theme.accent_blue,
                        "Revit Distribute Evenly (Vertical Y): space 3+ selected entities uniformly along Y",
                    )
                    .clicked()
                    {
                        let n = universal_canvas.distribute_selected_vertically();
                        if n > 0 {
                            self.push_trace(format!("Distributed {n} entities vertically"), true);
                        } else {
                            self.push_trace("Select 3+ entities to distribute.", false);
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Plus,
                        "Scale+",
                        false,
                        theme.accent_blue,
                        "Revit Scale (RE): scale selected/last entity by 1.25× around centroid",
                    )
                    .clicked()
                    {
                        if universal_canvas.scale_selected_or_last(1.25) {
                            self.push_trace("Scaled 2D selection 1.25×", true);
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Minus,
                        "Scale-",
                        false,
                        theme.accent_blue,
                        "Revit Scale (RE): scale selected/last entity by 0.80× around centroid",
                    )
                    .clicked()
                    {
                        if universal_canvas.scale_selected_or_last(0.80) {
                            self.push_trace("Scaled 2D selection 0.80×", true);
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Globe,
                        "PolarAr",
                        false,
                        theme.accent_blue,
                        "Revit Radial / Polar Array (AR): duplicate 6 copies evenly around R=3000 mm circle",
                    )
                    .clicked()
                    {
                        let n = universal_canvas.radial_array_selected_or_last(6, 3000.0);
                        if n > 0 {
                            self.push_trace(format!("Polar arrayed +{n} copies (6×360°)"), true);
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::ArrowRight,
                        "DistX",
                        false,
                        theme.accent_blue,
                        "Revit Distribute Evenly: space 3+ selected entities uniformly along X axis",
                    )
                    .clicked()
                    {
                        let n = universal_canvas.distribute_selected_horizontally();
                        if n > 0 {
                            self.push_trace(format!("Distributed {n} entities evenly"), true);
                        } else {
                            self.push_trace("Select 3+ entities to distribute.", false);
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Undo,
                        "Flip",
                        false,
                        theme.accent_green,
                        "Revit Flip (Space): reverse start/end orientation of line, arc, section, slope or marker",
                    )
                    .clicked()
                    {
                        if universal_canvas.flip_selected_entities() {
                            self.push_trace("Flipped 2D selection orientation", true);
                        }
                    }
                    let fillet_r = universal_canvas.active_fillet_radius_mm;
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::ArcCurve,
                        "Fillet",
                        false,
                        theme.accent_green,
                        &format!("Revit Fillet Arc (FA): round intersection of 2 lines with R={fillet_r:.0} mm"),
                    )
                    .clicked()
                    {
                        if universal_canvas.fillet_selected_lines(fillet_r) {
                            self.push_trace(format!("Filleted corner (R={fillet_r:.0} mm)"), true);
                        } else {
                            self.push_trace("Select 2 non-parallel lines to fillet.", false);
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::LineSeg,
                        "Chamfer",
                        false,
                        theme.accent_green,
                        &format!("Revit Chamfer: bevel intersection of 2 lines ({fillet_r:.0} mm setback)"),
                    )
                    .clicked()
                    {
                        if universal_canvas.chamfer_selected_lines(fillet_r) {
                            self.push_trace(format!("Chamfered corner ({fillet_r:.0} mm)"), true);
                        } else {
                            self.push_trace("Select 2 non-parallel lines to chamfer.", false);
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::LinkChain,
                        "Join",
                        false,
                        theme.accent_green,
                        "Revit Join / Close: merge 2 lines into Polyline or close selected Polyline",
                    )
                    .clicked()
                    {
                        if universal_canvas.join_selected_lines_to_polyline() {
                            self.push_trace("Joined/closed Polyline", true);
                        } else {
                            self.push_trace("Select 2 lines or 1 Polyline (3+ pts).", false);
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Sparkles,
                        "Explode",
                        false,
                        theme.accent_orange,
                        "Revit Explode (X): break Rect/Polygon/Polyline into individual Lines",
                    )
                    .clicked()
                    {
                        let n = universal_canvas.explode_selected_or_last();
                        if n > 0 {
                            self.push_trace(format!("Exploded into {n} line segments"), true);
                        } else {
                            self.push_trace("Select a Rect, Polygon, or Polyline.", false);
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Trash,
                        "Delete",
                        false,
                        theme.accent_red,
                        "Delete selected or last 2D drafting entity (Undoable)",
                    )
                    .clicked()
                    {
                        if universal_canvas.delete_selected_or_last() {
                            self.push_trace("Deleted 2D selection", true);
                        }
                    }
                });

                Self::ribbon_group(ui, theme, "Arrange", |ui| {
                    let any_pinned = universal_canvas
                        .selected_entity_ids
                        .iter()
                        .any(|id| universal_canvas.pinned_entity_ids.contains(id));
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        if any_pinned { AppIcon::Lock } else { AppIcon::Unlock },
                        if any_pinned { "Unpin" } else { "Pin" },
                        any_pinned,
                        theme.accent_orange,
                        "Revit Pin / Unpin (PN / UP): protect selected 2D entities from edits/delete",
                    )
                    .clicked()
                    {
                        let (p, u) = universal_canvas.toggle_pin_selected();
                        self.push_trace(format!("Pinned +{p} / Unpinned +{u}"), true);
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::ChevronUp,
                        "Front",
                        false,
                        theme.accent_blue,
                        "Draw Order: bring selected 2D entities to front (render on top)",
                    )
                    .clicked()
                    {
                        if universal_canvas.bring_selected_to_front() {
                            self.push_trace("Brought selection to front", true);
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::ChevronDown,
                        "Back",
                        false,
                        theme.accent_blue,
                        "Draw Order: send selected 2D entities to back (underneath)",
                    )
                    .clicked()
                    {
                        if universal_canvas.send_selected_to_back() {
                            self.push_trace("Sent selection to back", true);
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::SelectArrow,
                        "Similar",
                        false,
                        theme.accent_green,
                        "Revit Select All Instances (SA): select every visible entity of the same type",
                    )
                    .clicked()
                    {
                        let n = universal_canvas.select_similar();
                        if n > 0 {
                            self.push_trace(format!("Selected {n} similar entities"), true);
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Layers,
                        "Pick BIM",
                        false,
                        theme.accent_green,
                        "Revit Pick Lines (PL): trace existing BIM Walls, Beams & Grids into 2D sketch lines",
                    )
                    .clicked()
                    {
                        let n = universal_canvas.pick_bim_edges_to_sketch(&build_view.bim_bus.project);
                        if n > 0 {
                            self.push_trace(format!("Picked +{n} BIM edges to 2D sketch"), true);
                        } else {
                            self.push_trace("No BIM elements found or active CAD layer locked.", false);
                        }
                    }
                });

                Self::ribbon_group(ui, theme, "AutoCAD", |ui| {
                    for ext in [
                        UniversalCanvasTool::XLine,
                        UniversalCanvasTool::Ray,
                        UniversalCanvasTool::NodePoint,
                        UniversalCanvasTool::Donut,
                        UniversalCanvasTool::Wipeout,
                        UniversalCanvasTool::MText,
                    ] {
                        let ext_act = universal_canvas.active_tool == ext;
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            ext.app_icon(),
                            ext.short_label(),
                            ext_act,
                            theme.accent_blue,
                            ext.tooltip(),
                        )
                        .clicked()
                        {
                            activate_draw_tool(self, universal_canvas, build_view, ext);
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::ArrowRight,
                        "Extend",
                        false,
                        theme.accent_green,
                        "AutoCAD Extend (EX): extend selected/last Line to nearest boundary",
                    )
                    .clicked()
                    {
                        if universal_canvas.extend_line_to_boundary() {
                            self.push_trace("Extended Line to boundary", true);
                        } else {
                            self.push_trace("Select a Line facing a crossing boundary.", false);
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::DimensionRuler,
                        "Length+",
                        false,
                        theme.accent_green,
                        "AutoCAD Lengthen (LEN): extend selected Line by +500 mm along its axis",
                    )
                    .clicked()
                    {
                        if universal_canvas.lengthen_selected_line(500.0) {
                            self.push_trace("Lengthened Line +500 mm", true);
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Scissors,
                        "Break",
                        false,
                        theme.accent_orange,
                        "AutoCAD Break (BR): create a 400 mm centered gap inside selected Line",
                    )
                    .clicked()
                    {
                        if universal_canvas.break_line_gap(400.0) {
                            self.push_trace("Broke Line (400 mm gap)", true);
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Trash,
                        "Purge",
                        false,
                        theme.accent_red,
                        "AutoCAD Purge (PU): remove degenerate zero-length lines & empty chains",
                    )
                    .clicked()
                    {
                        let n = universal_canvas.purge_degenerate_entities();
                        self.push_trace(format!("Purged {n} degenerate entities"), true);
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::ChartBar,
                        "Area",
                        false,
                        theme.accent_blue,
                        "AutoCAD Area / List Inquiry (AA): measure total area (m²) & length (m)",
                    )
                    .clicked()
                    {
                        let (a, l, c) = universal_canvas.area_perimeter_inquiry();
                        self.push_trace(format!("Inquiry ({c}): Area {a:.2} m² · Len {l:.2} m"), true);
                    }
                });

                Self::ribbon_group(ui, theme, "Options", |ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("R/Ch:").size(9.5).color(theme.text_secondary));
                            ui.add(
                                egui::DragValue::new(&mut universal_canvas.active_fillet_radius_mm)
                                    .range(50.0..=5000.0)
                                    .speed(25.0)
                                    .suffix("mm"),
                            );
                            ui.label(egui::RichText::new("EL:").size(9.5).color(theme.text_secondary));
                            ui.add(
                                egui::DragValue::new(&mut universal_canvas.active_spot_elev_m)
                                    .range(-50.0..=500.0)
                                    .speed(0.1)
                                    .suffix("m"),
                            );
                        });
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("i%:").size(9.5).color(theme.text_secondary));
                            ui.add(
                                egui::DragValue::new(&mut universal_canvas.active_slope_pct)
                                    .range(0.0..=100.0)
                                    .speed(0.2)
                                    .suffix("%"),
                            );
                            ui.label(egui::RichText::new("Text:").size(9.5).color(theme.text_secondary));
                            ui.add(
                                egui::TextEdit::singleline(&mut universal_canvas.callout_draft)
                                    .desired_width(68.0)
                                    .hint_text("Note/Room"),
                            );
                        });
                    });
                });

                Self::ribbon_group(ui, theme, "Datum & BIM", |ui| {
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Grid,
                        "Grid",
                        false,
                        theme.accent_blue,
                        "Revit Structural Grid (GR): generate 4×3 grid @ 6.0 m spacing",
                    )
                    .clicked()
                    {
                        let n = universal_canvas.generate_structural_grid(
                            4,
                            3,
                            6000.0,
                            6000.0,
                            NavigationPillar::ParametricDED,
                            [0.0, 0.0],
                        );
                        self.push_trace(format!("Generated {n} structural grid lines (4×3 @ 6 m)"), true);
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::RulerSquare,
                        "Ortho",
                        universal_canvas.ortho_mode,
                        theme.accent_blue,
                        "Toggle Ortho 90° lock [F8]",
                    )
                    .clicked()
                    {
                        universal_canvas.ortho_mode = !universal_canvas.ortho_mode;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::MagnetSnap,
                        "OSNAP",
                        universal_canvas.osnap_enabled,
                        theme.accent_green,
                        "Toggle Object Snap (END/MID/INT/PERP/GRID) [F3]",
                    )
                    .clicked()
                    {
                        universal_canvas.osnap_enabled = !universal_canvas.osnap_enabled;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::ArrowRight,
                        "To BIM",
                        false,
                        theme.accent_green,
                        "Promote selected 2D Lines, Polylines, Arcs, Polygons, Rects & Hatches into BIM Walls/Beams/Slabs",
                    )
                    .clicked()
                    {
                        let (w, r, s) =
                            universal_canvas.promote_selection_to_bim(&mut build_view.bim_bus.project);
                        if w + r + s > 0 {
                            actions.sync_fem_and_earth = true;
                            self.push_trace(format!("Promoted +{w}W +{r}B +{s}S on Earth 3D"), true);
                        }
                    }
                });
                Self::ribbon_group(ui, theme, "Layers", |ui| {
                    let act_layer = universal_canvas
                        .visibility_graphics
                        .active_cad_layer()
                        .cloned();
                    let layer_lbl = act_layer
                        .as_ref()
                        .map_or_else(|| "0-Sketch".to_string(), |l| l.name.clone());
                    let layer_locked = act_layer.as_ref().is_some_and(|l| l.locked);
                    let layer_col = act_layer.as_ref().map_or(theme.accent_blue, |l| {
                        Color32::from_rgb(l.color_rgb[0], l.color_rgb[1], l.color_rgb[2])
                    });
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Layers,
                        &layer_lbl,
                        true,
                        layer_col,
                        "Cycle active 2D CAD drafting layer (AutoCAD-compatible)",
                    )
                    .clicked()
                    {
                        universal_canvas.visibility_graphics.cycle_active_cad_layer();
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        if layer_locked { AppIcon::Lock } else { AppIcon::Unlock },
                        if layer_locked { "Locked" } else { "Lock" },
                        layer_locked,
                        theme.accent_orange,
                        "Lock / unlock active 2D CAD drafting layer",
                    )
                    .clicked()
                    {
                        let id = universal_canvas.visibility_graphics.active_cad_layer_id.clone();
                        universal_canvas
                            .visibility_graphics
                            .set_cad_layer_locked(&id, !layer_locked);
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::SlidersPanel,
                        "ByLayer",
                        universal_canvas.visibility_graphics.color_by_layer,
                        theme.accent_blue,
                        "Toggle ByLayer color override for 2D IFCX drafting entities",
                    )
                    .clicked()
                    {
                        universal_canvas.visibility_graphics.color_by_layer =
                            !universal_canvas.visibility_graphics.color_by_layer;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::SlidersPanel,
                        "VG / Layers",
                        self.project_browser_drawer_open && self.project_browser_tab == 1,
                        theme.accent_blue,
                        "Open Visibility/Graphics (VG) & 2D CAD Layer manager",
                    )
                    .clicked()
                    {
                        self.open_project_browser_drawer(1);
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Layers,
                        "IFCX Stack",
                        self.project_browser_drawer_open && self.project_browser_tab == 2,
                        theme.accent_green,
                        "Open Interactive IFCX Multi-Layer Stage Stack (Mute, Solo, Reorder & Delta)",
                    )
                    .clicked()
                    {
                        universal_canvas.sync_ifcx_base_layer(&build_view.bim_bus.project);
                        self.open_project_browser_drawer(2);
                    }
                });
                Self::ribbon_group(ui, theme, "Sheets & Diff", |ui| {
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::RulerSquare,
                        "Sheet 2D",
                        self.active_overlay_pillar == Some(NavigationPillar::ParametricDED),
                        theme.accent_blue,
                        "Open 2. Drafting & Parametric DED Studio sheet",
                    )
                    .clicked()
                    {
                        self.active_overlay_pillar = Some(NavigationPillar::ParametricDED);
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Layers,
                        "IFCX Diff",
                        self.ifcx_diff_drawer_open,
                        theme.accent_orange,
                        "Open Multi-Layer IFCX Visual Diff Inspector",
                    )
                    .clicked()
                    {
                        self.toggle_exclusive_drawer("ifcx_diff");
                        actions.run_ifcx_visual_diff = true;
                    }
                });
            }

            RibbonCategoryTab::Modeling => {
                Self::ribbon_group(ui, theme, "Select", |ui| {
                    let act = SpatialManualTool::OrbitPan
                        .is_active(self.active_canvas_mode, universal_canvas, build_view);
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::SelectArrow,
                        "Modify",
                        act,
                        theme.accent_blue,
                        "Orbit Earth / Select & inspect 3D BIM elements",
                    )
                    .clicked()
                    {
                        let sub =
                            SpatialManualTool::OrbitPan.apply(self, universal_canvas, build_view);
                        actions.merge(sub);
                    }
                });

                Self::ribbon_group(ui, theme, "Build", |ui| {
                    for (tool, lbl) in [
                        (SpatialManualTool::Wall, "Wall"),
                        (SpatialManualTool::Door, "Door"),
                        (SpatialManualTool::Window, "Window"),
                        (SpatialManualTool::Column, "Column"),
                        (SpatialManualTool::Beam, "Beam"),
                        (SpatialManualTool::Slab, "Floor"),
                        (SpatialManualTool::Footing, "Footing"),
                    ] {
                        let act = tool.is_active(self.active_canvas_mode, universal_canvas, build_view);
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            tool.icon(),
                            lbl,
                            act,
                            theme.accent_orange,
                            tool.tooltip(),
                        )
                        .clicked()
                        {
                            let sub = tool.apply(self, universal_canvas, build_view);
                            actions.merge(sub);
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::RectShape,
                        "Box Sel",
                        universal_canvas.box_select_mode,
                        theme.accent_blue,
                        "Toggle 3D Marquee Box-Select (or hold Shift+Drag / Shift+Click to multi-select)",
                    )
                    .clicked()
                    {
                        universal_canvas.box_select_mode = !universal_canvas.box_select_mode;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Building,
                        "Site Frame",
                        !build_view.bim_bus.project.is_empty()
                            && universal_canvas.active_site_parcel.is_some(),
                        theme.accent_green,
                        "Generate a parcel-aligned structural frame strictly inside the active site parcel's GSB setback envelope",
                    )
                    .clicked()
                    {
                        if universal_canvas.active_site_parcel.is_none() {
                            let _ = universal_canvas.create_quick_rect_site_parcel(24.0, 18.0, 0.0);
                        }
                        if let Some(parcel) = universal_canvas.active_site_parcel.clone() {
                            let (proj, rep) =
                                crate::core::gis::build_site_fitted_bim_project_with_config(
                                    &parcel,
                                    &universal_canvas.site_frame_config,
                                );
                            universal_canvas.last_site_frame_report = Some(rep.clone());
                            build_view.bim_bus = crate::core::BimCommandBus::from_project(proj);
                            universal_canvas.ortho_2d.mode =
                                crate::views::universal_canvas::Ortho2DViewMode::Earth3D;
                            universal_canvas.globe_mode = true;
                            universal_canvas.hardware_shadows_enabled = true;
                            actions.sync_fem_and_earth = true;
                            actions.fit_camera = true;
                            self.push_trace(
                                format!(
                                    "{} @ {:.1}° • {} bays • {} / {}",
                                    rep.system.short_label(),
                                    rep.orientation_deg,
                                    rep.active_bay_count,
                                    rep.col_profile,
                                    rep.beam_profile
                                ),
                                true,
                            );
                        }
                    }
                    let sys_cfg = universal_canvas.site_frame_config.system;
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Shield,
                        sys_cfg.short_label(),
                        sys_cfg != crate::core::gis::SiteFrameSystem::RcMomentFrame,
                        theme.accent_blue,
                        &format!(
                            "Cycle Site Frame typology ({}) — RC Frame -> Dual Core -> Steel WF",
                            sys_cfg.display_name()
                        ),
                    )
                    .clicked()
                    {
                        universal_canvas.site_frame_config.system = sys_cfg.cycle_next();
                    }
                    let bsmnt_lbl = format!("{}B", universal_canvas.site_frame_config.basement_levels);
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Layers,
                        &bsmnt_lbl,
                        universal_canvas.site_frame_config.basement_levels > 0,
                        theme.accent_orange,
                        "Cycle Site Frame basement levels with perimeter retaining walls (0B -> 1B -> 2B)",
                    )
                    .clicked()
                    {
                        universal_canvas.site_frame_config.basement_levels =
                            (universal_canvas.site_frame_config.basement_levels + 1) % 3;
                    }
                    let dcr_on = universal_canvas.earth_bim_author.active_lens
                        == crate::views::universal_canvas::EarthBimLens::DcrHeatmap;
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::ChartLine,
                        "Live DCR",
                        dcr_on,
                        theme.accent_orange,
                        "Toggle live 3D DCR% utilization heatmap directly on Real Earth",
                    )
                    .clicked()
                    {
                        universal_canvas.earth_bim_author.active_lens = if dcr_on {
                            crate::views::universal_canvas::EarthBimLens::Clean
                        } else {
                            crate::views::universal_canvas::EarthBimLens::DcrHeatmap
                        };
                    }
                    let sun_playing = universal_canvas.earth_world.camera.sun_timelapse_playing;
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Sun,
                        "Sun Study",
                        sun_playing,
                        theme.accent_orange,
                        "Play/pause daylight shadow study showing real surrounding OSM building shadows on your site",
                    )
                    .clicked()
                    {
                        universal_canvas.hardware_shadows_enabled = true;
                        universal_canvas
                            .earth_world
                            .camera
                            .set_sun_timelapse(!sun_playing, Some(1.5));
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Building,
                        "Massing",
                        self.massing_drawer_open || universal_canvas.massing_overlay_visible,
                        theme.accent_blue,
                        "Open Multi-Option Massing Explorer & 1-Click Mass-to-BIM",
                    )
                    .clicked()
                    {
                        self.open_massing_drawer(0);
                        actions.run_massing_study = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Grid,
                        "X-Brace",
                        false,
                        theme.accent_orange,
                        "Add structural diagonal X-brace to primary perimeter bay",
                    )
                    .clicked()
                    {
                        let pref_lvl = universal_canvas.earth_bim_author.base_level_id.max(1);
                        if let Some((b_id, t_id, s_mm, e_mm)) =
                            build_view.bim_bus.project.default_bracing_bay(pref_lvl, 0)
                        {
                            match build_view.bim_bus.execute(crate::core::BimCommand::AddDiagonalBrace {
                                base_level_id: b_id,
                                top_level_id: t_id,
                                start_mm: s_mm,
                                end_mm: e_mm,
                                x_brace: true,
                                profile_name: "W150x24".to_string(),
                                width_mm: 150.0,
                                depth_mm: 150.0,
                            }) {
                                Ok(msg) => {
                                    actions.sync_fem_and_earth = true;
                                    self.push_trace(msg, true);
                                }
                                Err(err) => self.push_trace(err, false),
                            }
                        } else {
                            self.push_trace(
                                "Need at least 2 story levels before placing diagonal bracing.",
                                false,
                            );
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Scissors,
                        "Split",
                        matches!(self.selected_target, Some(SmartSelectionTarget::Beam(_))),
                        theme.accent_green,
                        "Split selected beam/run cleanly at 50% midpoint",
                    )
                    .clicked()
                    {
                        if let Some(SmartSelectionTarget::Beam(run_id)) = self.selected_target {
                            match build_view.bim_bus.execute(crate::core::BimCommand::SplitBeamRun {
                                run_id,
                                ratio: 0.5,
                            }) {
                                Ok(msg) => {
                                    actions.sync_fem_and_earth = true;
                                    self.push_trace(msg, true);
                                }
                                Err(err) => self.push_trace(err, false),
                            }
                        } else {
                            self.push_trace(
                                "Select a beam/run first, then click Split or run /split 0.5.",
                                false,
                            );
                        }
                    }
                });

                Self::ribbon_group(ui, theme, "Fluid BIM", |ui| {
                    let fa = &mut universal_canvas.fluid_authoring;
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Pencil,
                        "Fluid Draw",
                        fa.active,
                        theme.accent_green,
                        "Toggle Fluid BIM authoring (Ghost Preview, Cursor HUD, numeric entry 6.5 / @45 / R12, Tab justify, PageUp/Dn Z)",
                    )
                    .clicked()
                    {
                        fa.active = !fa.active;
                        if !fa.active {
                            fa.cancel_stroke();
                        }
                        self.push_trace(
                            format!("Fluid BIM authoring: {}", if fa.active { "ON" } else { "OFF" }),
                            true,
                        );
                    }
                    let mode_lbl = fa.draw_mode.label();
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Compass,
                        mode_lbl,
                        fa.active,
                        theme.accent_blue,
                        "Cycle Fluid Draw mode: Straight / Simple Curve / Bezier / Chain / Bay Fill / Upgrade",
                    )
                    .clicked()
                    {
                        let next = fa.cycle_draw_mode();
                        fa.active = true;
                        self.push_trace(format!("Fluid mode -> {}", next.label()), true);
                    }
                    let iv_lbl = match fa.info_view_mode {
                        crate::core::FluidInfoViewMode::Off => "Info View",
                        m => m.label(),
                    };
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Target,
                        iv_lbl,
                        fa.info_view_mode != crate::core::FluidInfoViewMode::Off,
                        theme.accent_orange,
                        "Cycle 6 live reactive Info Views: DCR, Load Path, Stability h_e, SNI, Cost/CO2, Clash X-Ray",
                    )
                    .clicked()
                    {
                        let next = fa.cycle_info_view_mode();
                        self.push_trace(format!("Info View -> {}", next.label()), true);
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Building,
                        "Auto-Frame",
                        false,
                        theme.accent_green,
                        "Generate Polygon Auto-Frame (4-story RC Moment Frame + Blondel stairs) as one atomic BimDelta undo step",
                    )
                    .clicked()
                    {
                        let poly = [
                            crate::core::geom::P2(0.0, 0.0),
                            crate::core::geom::P2(21_000.0, 0.0),
                            crate::core::geom::P2(21_000.0, 14_000.0),
                            crate::core::geom::P2(0.0, 14_000.0),
                        ];
                        let spec = universal_canvas.fluid_authoring.auto_frame_spec.clone();
                        let prev = build_view.bim_bus.commit_auto_frame_delta(&poly, &spec);
                        universal_canvas.fluid_authoring.dirty_tracker.mark_full_rebuild();
                        universal_canvas.fluid_authoring.last_stair_spec = prev.stair;
                        universal_canvas.fluid_authoring.last_auto_frame_preview = Some(prev.clone());
                        actions.sync_fem_and_earth = true;
                        self.push_trace(
                            format!(
                                "Auto-Frame [Δ]: {} cols, {} beams, {} slabs ({}x{} bays, est DCR {:.2})",
                                prev.estimated_columns,
                                prev.estimated_beams,
                                prev.estimated_slabs,
                                prev.bay_count_x,
                                prev.bay_count_y,
                                prev.estimated_dcr
                            ),
                            true,
                        );
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Globe,
                        "Walk",
                        universal_canvas.fluid_authoring.walkthrough.active,
                        theme.accent_blue,
                        "Toggle 1.65m eye-level WASD walkthrough navigation",
                    )
                    .clicked()
                    {
                        let wt = &mut universal_canvas.fluid_authoring.walkthrough;
                        wt.active = !wt.active;
                        self.push_trace(
                            format!(
                                "WASD Walkthrough: {} (eye {:.2}m)",
                                if wt.active { "ON" } else { "OFF" },
                                wt.eye_height_mm * 1e-3
                            ),
                            true,
                        );
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Search,
                        "Focus (F)",
                        false,
                        theme.text_secondary,
                        "Smoothly focus camera onto BIM building extents (shortcut: F)",
                    )
                    .clicked()
                    {
                        universal_canvas.fluid_authoring.spring_camera.target_pitch_deg = 32.0;
                        universal_canvas.fluid_authoring.spring_camera.target_yaw_deg = 35.0;
                        universal_canvas.earth_world.camera.tilt_deg = 32.0;
                        universal_canvas.earth_world.camera.heading_deg = 35.0;
                    }
                });

                Self::ribbon_group(ui, theme, "Analysis", |ui| {
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Shield,
                        "Solve Audit",
                        universal_canvas
                            .last_e2e_audit
                            .as_ref()
                            .is_some_and(|r| r.overall_passed),
                        theme.accent_green,
                        "1-click Site -> Frame -> Solve -> Code Audit -> Calculation Trace (/solve-audit)",
                    )
                    .clicked()
                    {
                        if universal_canvas.active_site_parcel.is_none() {
                            let _ = universal_canvas.create_quick_rect_site_parcel(24.0, 18.0, 0.0);
                        }
                        if build_view.bim_bus.project.columns.is_empty() {
                            if let Some(parcel) = universal_canvas.active_site_parcel.clone() {
                                let proj = crate::core::gis::build_site_fitted_bim_project(
                                    &parcel, 3, 6.0, 3.6,
                                );
                                build_view.bim_bus = crate::core::BimCommandBus::from_project(proj);
                            }
                        }
                        let rep = universal_canvas.run_end_to_end_audit(&build_view.bim_bus.project);
                        universal_canvas.earth_bim_author.active_lens =
                            crate::views::universal_canvas::EarthBimLens::DcrHeatmap;
                        universal_canvas.hardware_shadows_enabled = true;
                        self.open_calc_trace_drawer();
                        actions.sync_fem_and_earth = true;
                        self.push_trace(rep.summary_verdict, rep.overall_passed);
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Clipboard,
                        "Calc Trace",
                        self.calc_trace_drawer_open,
                        theme.accent_blue,
                        "Open editable Loads/Modifiers & Calculation Trace Inspector drawer",
                    )
                    .clicked()
                    {
                        self.toggle_exclusive_drawer("calc_trace");
                    }
                    for (lens, icon, lbl, tip) in [
                        (SpatialLens::Clean, AppIcon::Globe, "Clean", "Lens: Clean Architectural"),
                        (SpatialLens::DcrHeatmap, AppIcon::ChartBar, "DCR%", "Lens: LRFD DCR% Heatmap"),
                        (SpatialLens::EigenGateRedundancy, AppIcon::Shield, "EigenGate", "Lens: EigenGate Redundancy"),
                        (SpatialLens::BendingMoment, AppIcon::ChartLine, "Moment", "Lens: Bending Moment BMD"),
                        (SpatialLens::DeformedShape, AppIcon::NodesGraph, "Deformed", "Lens: 6-DOF Deformed"),
                        (SpatialLens::ModalVibration, AppIcon::Pulse, "Modal", "Lens: Modal Eigenmode"),
                    ] {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            icon,
                            lbl,
                            self.active_lens == lens,
                            theme.accent_blue,
                            tip,
                        )
                        .clicked()
                        {
                            self.apply_lens_to_views(lens, build_view, universal_canvas);
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Column,
                        "3D Rebar",
                        universal_canvas.rebar_3d_visible,
                        theme.accent_blue,
                        "Toggle 3D WebGPU SNI 2847 Rebar & Stirrup Cages (/rebar-3d)",
                    )
                    .clicked()
                    {
                        let next = !universal_canvas.rebar_3d_visible;
                        universal_canvas.rebar_3d_visible = next;
                        if next && build_view.bim_bus.project.rebars.is_empty() {
                            let _ = build_view.bim_bus.execute(
                                crate::core::BimCommand::ReinforceAllConcrete {
                                    preset: crate::core::RebarPreset::default(),
                                },
                            );
                            actions.sync_fem_and_earth = true;
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Layers,
                        "X-Ray RC",
                        universal_canvas.concrete_xray_mode,
                        theme.accent_orange,
                        "Toggle Concrete X-Ray Mode (translucent concrete + 3D rebar cages)",
                    )
                    .clicked()
                    {
                        let next = !universal_canvas.concrete_xray_mode;
                        universal_canvas.concrete_xray_mode = next;
                        if next {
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
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Pulse,
                        "Seismic",
                        self.ground_motion_drawer_open,
                        theme.accent_orange,
                        "Open Live Earthquake Replay & Async StructGNN-CRC drawer",
                    )
                    .clicked()
                    {
                        self.open_ground_motion_drawer();
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Wind,
                        "Wind",
                        self.wind_drawer_open,
                        theme.accent_blue,
                        "Open Wind Aeroelasticity & ISO 10137 Comfort Studio",
                    )
                    .clicked()
                    {
                        self.open_wind_drawer(0);
                        actions.run_wind_studio = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Wall,
                        "ShearWall",
                        self.shear_wall_drawer_open,
                        theme.accent_orange,
                        "Open Special RC Shear Wall & Coupling Beam Studio",
                    )
                    .clicked()
                    {
                        self.open_shear_wall_drawer(0);
                        actions.run_shear_wall_studio = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Wrench,
                        "SteelConn",
                        self.connection_drawer_open,
                        theme.accent_orange,
                        "Open Steel Seismic Connection & Panel-Zone Studio",
                    )
                    .clicked()
                    {
                        self.open_connection_drawer(0);
                        actions.run_connection_studio = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::ArcCurve,
                        "PT Tendon",
                        self.prestress_drawer_open,
                        theme.accent_blue,
                        "Open Post-Tensioned Tendon Drape & Camber Studio",
                    )
                    .clicked()
                    {
                        self.open_prestress_drawer(0);
                        actions.run_prestress_studio = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Grid,
                        "Composite",
                        self.composite_drawer_open,
                        theme.accent_blue,
                        "Open Composite Deck & AISC DG11 Studio",
                    )
                    .clicked()
                    {
                        self.open_composite_drawer(0);
                        actions.run_composite_studio = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Hammer,
                        "Foundation",
                        self.foundation_drawer_open,
                        theme.accent_green,
                        "Open Deep Foundation Pile Group & Punching Studio",
                    )
                    .clicked()
                    {
                        self.open_foundation_drawer(0);
                        actions.run_foundation_studio = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Bolt,
                        "Sim Sheet",
                        self.active_overlay_pillar == Some(NavigationPillar::AnalysisSimulation),
                        theme.accent_orange,
                        "Open Geo-Structural Analysis & Multi-Hazard module sheet",
                    )
                    .clicked()
                    {
                        self.active_overlay_pillar = Some(NavigationPillar::AnalysisSimulation);
                    }
                });

                if self.workspace_profile.show_force_diagrams() {
                    Self::ribbon_group(ui, theme, "Force Diagrams", |ui| {
                    use crate::core::ForceDiagramKind;
                    for (kind, icon, lbl, tip) in [
                        (
                            ForceDiagramKind::BendingMoment,
                            AppIcon::ChartLine,
                            "BMD",
                            "Toggle 3D WebGPU Bending Moment Diagram (/bmd)",
                        ),
                        (
                            ForceDiagramKind::ShearForce,
                            AppIcon::ChartBar,
                            "SFD",
                            "Toggle 3D WebGPU Shear Force Diagram (/sfd)",
                        ),
                        (
                            ForceDiagramKind::AxialForce,
                            AppIcon::Column,
                            "AFD",
                            "Toggle 3D WebGPU Axial Force Diagram (/afd)",
                        ),
                        (
                            ForceDiagramKind::SupportReactions,
                            AppIcon::Target,
                            "React",
                            "Toggle 3D WebGPU Support Reaction Vectors (/reactions)",
                        ),
                    ] {
                        let active = universal_canvas.force_diagram_mode == kind;
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            icon,
                            lbl,
                            active,
                            theme.accent_blue,
                            tip,
                        )
                        .clicked()
                        {
                            universal_canvas.force_diagram_mode = if active {
                                ForceDiagramKind::Off
                            } else {
                                kind
                            };
                            if universal_canvas.force_diagram_mode.is_active() {
                                universal_canvas
                                    .ensure_force_diagram_snapshot(&build_view.bim_bus.project);
                            }
                        }
                    }
                    let combo_tip = if let Some(ref snap) =
                        universal_canvas.cached_force_diagram_snapshot
                    {
                        format!(
                            "Cycle LRFD Load Combination ({}) — Peak M: {:.1} kN·m | V: {:.1} kN | N: {:.1} kN (/combo)",
                            universal_canvas.force_diagram_combo.label(),
                            snap.peak_moment_knm,
                            snap.peak_shear_kn,
                            snap.peak_axial_kn
                        )
                    } else {
                        format!(
                            "Cycle SNI 1727 / ASCE 7 LRFD Load Combination ({}) (/combo)",
                            universal_canvas.force_diagram_combo.label()
                        )
                    };
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Layers,
                        universal_canvas.force_diagram_combo.short_label(),
                        universal_canvas.force_diagram_mode.is_active(),
                        theme.accent_orange,
                        &combo_tip,
                    )
                    .clicked()
                    {
                        universal_canvas.force_diagram_combo =
                            universal_canvas.force_diagram_combo.next();
                        universal_canvas.ensure_force_diagram_snapshot(&build_view.bim_bus.project);
                    }
                    let scale_lbl = format!("{:.1}x", universal_canvas.force_diagram_scale);
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::SlidersPanel,
                        &scale_lbl,
                        (universal_canvas.force_diagram_scale - 1.0).abs() > 0.05,
                        theme.accent_blue,
                        "Cycle 3D force diagram amplitude scale (0.5x / 1.0x / 1.5x / 2.0x)",
                    )
                    .clicked()
                    {
                        let s = universal_canvas.force_diagram_scale;
                        universal_canvas.force_diagram_scale = if s < 0.75 {
                            1.0
                        } else if s < 1.25 {
                            1.5
                        } else if s < 1.75 {
                            2.0
                        } else {
                            0.5
                        };
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::ArrowDown,
                        "Loads",
                        universal_canvas.show_load_arrows,
                        theme.accent_orange,
                        "Toggle 3D WebGPU Applied & Custom Structural Load Arrows (/loads)",
                    )
                    .clicked()
                    {
                        universal_canvas.show_load_arrows = !universal_canvas.show_load_arrows;
                        if universal_canvas.show_load_arrows {
                            universal_canvas
                                .ensure_force_diagram_snapshot(&build_view.bim_bus.project);
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Pulse,
                        "Drift",
                        universal_canvas.show_story_drift_overlay || self.story_drift_drawer_open,
                        theme.accent_green,
                        "SNI 1726 / ASCE 7 Story Drift, Torsional Irregularity & Soft-Story Audit (/drift)",
                    )
                    .clicked()
                    {
                        let next_open = !self.story_drift_drawer_open;
                        if next_open {
                            self.open_story_drift_drawer();
                            universal_canvas.show_story_drift_overlay = true;
                            universal_canvas
                                .ensure_story_drift_report(&build_view.bim_bus.project);
                        } else {
                            self.story_drift_drawer_open = false;
                            universal_canvas.show_story_drift_overlay = false;
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Slab,
                        "Slab",
                        universal_canvas.show_slab_audit_overlay || self.slab_audit_drawer_open,
                        theme.accent_orange,
                        "SNI 2847 / ACI 318 3D Slab Deflection, Crack-Width & Punching b0 Contours (/slab-audit)",
                    )
                    .clicked()
                    {
                        let next_open = !self.slab_audit_drawer_open;
                        if next_open {
                            self.open_slab_audit_drawer();
                            universal_canvas.show_slab_audit_overlay = true;
                            universal_canvas
                                .ensure_slab_audit_report(&build_view.bim_bus.project);
                        } else {
                            self.slab_audit_drawer_open = false;
                            universal_canvas.show_slab_audit_overlay = false;
                        }
                    }
                });
                }

                Self::ribbon_group(ui, theme, "Datum", |ui| {
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Layers,
                        &story_lbl,
                        false,
                        theme.accent_blue,
                        &format!("Active Story: {story_lbl} (click to cycle levels)"),
                    )
                    .clicked()
                    {
                        self.active_story_idx = (self.active_story_idx + 1) % lvl_cnt.max(1);
                        if universal_canvas.section_box.enabled
                            && universal_canvas.section_box.level_cut_mode
                        {
                            universal_canvas
                                .section_box
                                .apply_level_cut(&build_view.bim_bus.project, self.active_story_idx);
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Plus,
                        "Level",
                        false,
                        theme.accent_green,
                        "Add upper floor story (+3.5m) on Earth 3D",
                    )
                    .clicked()
                        && self.add_story_above_top(build_view).is_ok()
                    {
                        actions.sync_fem_and_earth = true;
                        actions.fit_camera = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Grid,
                        "Grids/Lvls",
                        universal_canvas.show_3d_datum_overlay || self.datum_drawer_open,
                        theme.accent_blue,
                        "Open 3D Structural Grid Bubbles & Parametric Level Elevation Editor (/datum)",
                    )
                    .clicked()
                    {
                        let next_open = !self.datum_drawer_open;
                        if next_open {
                            self.open_datum_drawer();
                            universal_canvas.show_3d_datum_overlay = true;
                        } else {
                            self.datum_drawer_open = false;
                            universal_canvas.show_3d_datum_overlay = false;
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::ZoomFit,
                        "Fit View",
                        false,
                        theme.accent_blue,
                        "Fit Earth 3D camera to active BIM structure",
                    )
                    .clicked()
                    {
                        actions.fit_camera = true;
                    }
                    if crate::views::webgpu_earth::SHOW_PURE_WEBGPU_TOGGLE
                        && Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Cpu,
                            "WebGPU",
                            universal_canvas.webgpu_earth.is_active(),
                            theme.accent_blue,
                            "Toggle 100% Pure WebGPU (WGSL) 3D Vector Earth pass",
                        )
                        .clicked()
                    {
                        universal_canvas.webgpu_earth.enabled =
                            !universal_canvas.webgpu_earth.enabled;
                    }
                });

                if self.workspace_profile.show_modeling_specialists() {
                Self::ribbon_group(ui, theme, "Section", |ui| {
                    let sb = &universal_canvas.section_box;
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::SectionCut,
                        "Sec Box",
                        sb.enabled && !sb.level_cut_mode,
                        theme.accent_blue,
                        "Toggle real-time WebGPU 3D Section Box clipping planes",
                    )
                    .clicked()
                    {
                        universal_canvas.toggle_section_box(&build_view.bim_bus.project);
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Layers,
                        "Lvl Cut",
                        universal_canvas.section_box.enabled
                            && universal_canvas.section_box.level_cut_mode,
                        theme.accent_green,
                        "Toggle horizontal Active Level Cut Plane above the active story",
                    )
                    .clicked()
                    {
                        universal_canvas
                            .toggle_level_cut(&build_view.bim_bus.project, self.active_story_idx);
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::ZoomFit,
                        "Fit Box",
                        false,
                        theme.accent_blue,
                        "Fit 3D Section Box extents around the active BIM building",
                    )
                    .clicked()
                    {
                        universal_canvas
                            .section_box
                            .fit_to_bim_project(&build_view.bim_bus.project, 2.5);
                        universal_canvas.section_box.enabled = true;
                        universal_canvas.section_box.level_cut_mode = false;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Mountain,
                        "Site Cut",
                        universal_canvas.section_box.clip_terrain_and_city,
                        theme.accent_orange,
                        "Toggle clipping of IfcSite terrain, coastal ocean & city buildings",
                    )
                    .clicked()
                    {
                        let next = !universal_canvas.section_box.clip_terrain_and_city;
                        universal_canvas.section_box.clip_terrain_and_city = next;
                        if next && !universal_canvas.section_box.enabled {
                            universal_canvas
                                .section_box
                                .fit_to_bim_project(&build_view.bim_bus.project, 6.0);
                            universal_canvas.section_box.enabled = true;
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Wireframe,
                        "Cage",
                        universal_canvas.section_box.show_wireframe,
                        theme.accent_blue,
                        "Toggle 3D Section-Box wireframe cage & draggable ±X/±Y/±Z face handles",
                    )
                    .clicked()
                    {
                        let next = !universal_canvas.section_box.show_wireframe;
                        universal_canvas.section_box.show_wireframe = next;
                        if next && !universal_canvas.section_box.enabled {
                            universal_canvas
                                .section_box
                                .fit_to_bim_project(&build_view.bim_bus.project, 2.5);
                            universal_canvas.section_box.enabled = true;
                        }
                    }
                });

                Self::ribbon_group(ui, theme, "MEP Systems", |ui| {
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Wrench,
                        "MEP Studio",
                        self.mep_drawer_open,
                        theme.accent_blue,
                        "Open Building MEP Systems Studio (HVAC, Plumbing, Electrical & Fire)",
                    )
                    .clicked()
                    {
                        self.open_mep_drawer(0);
                        actions.run_mep_systems = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Layers,
                        "MEP 3D",
                        universal_canvas.mep_overlay_visible,
                        theme.accent_green,
                        "Toggle 3D Pure WebGPU MEP ducts, pipes, cable trays & core risers",
                    )
                    .clicked()
                    {
                        actions.toggle_mep_3d = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Wind,
                        "HVAC",
                        self.mep_drawer_open && self.mep_drawer_tab == 0,
                        theme.accent_blue,
                        "Evaluate ASHRAE HVAC cooling & supply duct sizing",
                    )
                    .clicked()
                    {
                        self.open_mep_drawer(0);
                        actions.run_mep_systems = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Flame,
                        "Fire",
                        self.mep_drawer_open && self.mep_drawer_tab == 1,
                        theme.accent_red,
                        "Inspect NFPA 13 Fire Sprinkler heads, pump & 3D risers",
                    )
                    .clicked()
                    {
                        self.open_mep_drawer(1);
                        actions.run_mep_systems = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::AlertTriangle,
                        "Clash",
                        self.clash_drawer_open,
                        theme.accent_orange,
                        "Open 3D Structure × MEP Clash Detection & BCF Guardrail",
                    )
                    .clicked()
                    {
                        self.open_clash_drawer(0);
                        actions.run_clash_guardrail = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Target,
                        "Clash 3D",
                        universal_canvas.clash_overlay_visible,
                        theme.accent_red,
                        "Toggle 3D Pure WebGPU Clash Beacons & interference prisms",
                    )
                    .clicked()
                    {
                        actions.toggle_clash_3d = true;
                    }
                });
                } else {
                    let hidden = self.workspace_profile.hidden_row_b_groups(RibbonCategoryTab::Modeling);
                    Self::ribbon_group(ui, theme, "Specialists", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::SlidersPanel,
                            &format!("+{hidden} More"),
                            self.workspace_profile_picker_open,
                            theme.text_secondary,
                            "Show specialist groups (Section Box, MEP Systems, Clash) via Workspace Profile selector",
                        )
                        .clicked()
                        {
                            self.toggle_exclusive_drawer("workspace_profile");
                        }
                    });
                }
            }

            RibbonCategoryTab::Scheduling => {
                Self::ribbon_group(ui, theme, "4D Phasing", |ui| {
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Play,
                        "4D Lens",
                        self.active_lens == SpatialLens::Erection4D,
                        theme.accent_blue,
                        "Switch 3D model to 4D Phased Erection Lens",
                    )
                    .clicked()
                    {
                        self.apply_lens_to_views(
                            SpatialLens::Erection4D,
                            build_view,
                            universal_canvas,
                        );
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Clock,
                        "4D CPM",
                        self.construction_lca_drawer_open
                            && self.construction_lca_drawer_tab == 0,
                        theme.accent_blue,
                        "Open 4D CPM Construction Sequence & 5D S-Curve Studio",
                    )
                    .clicked()
                    {
                        self.open_construction_lca_drawer(0);
                        actions.run_construction_lca_studio = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Cube3D,
                        "3D Phase",
                        false,
                        theme.accent_green,
                        "Toggle 3D Pure WebGPU Construction Sequence overlay",
                    )
                    .clicked()
                    {
                        actions.toggle_construction_3d = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::SlidersPanel,
                        "4D Sheet",
                        self.active_overlay_pillar == Some(NavigationPillar::TimeScheduling),
                        theme.accent_blue,
                        "Open 4. Scheduling & 4D Phased Erection module sheet",
                    )
                    .clicked()
                    {
                        self.active_overlay_pillar = Some(NavigationPillar::TimeScheduling);
                    }
                });
            }

            RibbonCategoryTab::Budgeting => {
                Self::ribbon_group(ui, theme, "5D Costing", |ui| {
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Coins,
                        "S-Curve",
                        self.construction_lca_drawer_open,
                        theme.accent_orange,
                        "Open 5D Cost S-Curve & QTO Studio",
                    )
                    .clicked()
                    {
                        self.open_construction_lca_drawer(0);
                        actions.run_construction_lca_studio = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::ChartLine,
                        "Portfolio",
                        self.portfolio_drawer_open,
                        theme.accent_green,
                        "Open District Portfolio Budget Capex Pareto Optimizer",
                    )
                    .clicked()
                    {
                        universal_canvas.portfolio_retrofit_config.overlay_visible = true;
                        self.toggle_exclusive_drawer("portfolio");
                        actions.run_portfolio_retrofit = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Wrench,
                        "Rebar BBS",
                        self.field_qaqc_drawer_open,
                        theme.accent_blue,
                        "Open 1D Rebar Bar-Bending Schedule & Stock Optimization",
                    )
                    .clicked()
                    {
                        self.open_field_qaqc_drawer(0);
                        actions.run_field_fabrication =
                            Some(universal_canvas.field_fab_config.stock_length_m);
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Document,
                        "5D Sheet",
                        self.active_overlay_pillar == Some(NavigationPillar::CostBudgeting),
                        theme.accent_blue,
                        "Open 5. Budgeting & 5D Heatmap Costing module sheet",
                    )
                    .clicked()
                    {
                        self.active_overlay_pillar = Some(NavigationPillar::CostBudgeting);
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Book,
                        "Reports",
                        self.active_overlay_pillar == Some(NavigationPillar::ReportPublishing),
                        theme.accent_green,
                        "Open Report Publishing Suite",
                    )
                    .clicked()
                    {
                        self.active_overlay_pillar = Some(NavigationPillar::ReportPublishing);
                    }
                });
            }

            RibbonCategoryTab::Sustainability => {
                Self::ribbon_group(ui, theme, "Solar & OTTV", |ui| {
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Sun,
                        "Solar OTTV",
                        self.solar_drawer_open && self.solar_drawer_tab == 0,
                        theme.accent_orange,
                        "Open 3D Solar Irradiation, Cast Shadow & SNI 6389 OTTV Studio",
                    )
                    .clicked()
                    {
                        self.open_solar_drawer(0);
                        actions.run_solar_envelope = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::ChartBar,
                        "Orientations",
                        self.solar_drawer_open && self.solar_drawer_tab == 1,
                        theme.accent_orange,
                        "Inspect N/E/S/W/Roof OTTV & Irradiation breakdown",
                    )
                    .clicked()
                    {
                        self.open_solar_drawer(1);
                        actions.run_solar_envelope = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Cube3D,
                        "3D Heatmap",
                        universal_canvas.solar_overlay_visible,
                        theme.accent_orange,
                        "Toggle 3D Pure WebGPU Solar Thermal Heatmap & Cast Shadow polygon",
                    )
                    .clicked()
                    {
                        actions.toggle_solar_3d = true;
                    }
                });
                Self::ribbon_group(ui, theme, "Daylight & Interior", |ui| {
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Sun,
                        "Daylight",
                        self.daylight_drawer_open && self.daylight_drawer_tab == 0,
                        theme.accent_green,
                        "Open Interior Daylight Autonomy (sDA/ASE/DGP), LEED v4.1 & Finishes Studio",
                    )
                    .clicked()
                    {
                        self.open_daylight_drawer(0);
                        actions.run_daylight_interior = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Grid,
                        "Lux Grid",
                        self.daylight_drawer_open && self.daylight_drawer_tab == 1,
                        theme.accent_green,
                        "Inspect Work-Plane Lux Heatmap & Room Architectural Finishes BOQ",
                    )
                    .clicked()
                    {
                        self.open_daylight_drawer(1);
                        actions.run_daylight_interior = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Cube3D,
                        "3D Lux",
                        universal_canvas.daylight_overlay_visible,
                        theme.accent_green,
                        "Toggle 3D Pure WebGPU Interior Work-Plane Lux Heatmap overlay",
                    )
                    .clicked()
                    {
                        actions.toggle_daylight_3d = true;
                    }
                });
                Self::ribbon_group(ui, theme, "Carbon LCA", |ui| {
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Leaf,
                        "6D LCA",
                        self.construction_lca_drawer_open
                            && self.construction_lca_drawer_tab == 1,
                        theme.accent_green,
                        "Open 6D Embodied Carbon LCA & Material Substitution Studio",
                    )
                    .clicked()
                    {
                        self.open_construction_lca_drawer(1);
                        actions.run_construction_lca_studio = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Document,
                        "6D Sheet",
                        self.active_overlay_pillar == Some(NavigationPillar::SustainabilityEnergy),
                        theme.accent_green,
                        "Open 6. Sustainability & 6D Heliodon LCA module sheet",
                    )
                    .clicked()
                    {
                        self.active_overlay_pillar =
                            Some(NavigationPillar::SustainabilityEnergy);
                    }
                });
            }

            RibbonCategoryTab::Facility => {
                Self::ribbon_group(ui, theme, "Digital Twin", |ui| {
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Pulse,
                        "SHM Lens",
                        self.active_lens == SpatialLens::ShmDigitalTwin,
                        theme.accent_blue,
                        "Switch 3D view to Live SHM Digital Twin Lens",
                    )
                    .clicked()
                    {
                        self.apply_lens_to_views(
                            SpatialLens::ShmDigitalTwin,
                            build_view,
                            universal_canvas,
                        );
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Shield,
                        "SHM Twin",
                        self.shm_drawer_open,
                        theme.accent_green,
                        "Open Live SHM Digital Twin & Automated ATC-20 Placard Studio",
                    )
                    .clicked()
                    {
                        self.open_shm_drawer();
                        actions.run_shm_digital_twin = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Layers,
                        "Collab",
                        self.collab_drawer_open,
                        theme.accent_blue,
                        "Open SHA-256 Checkpoints, Trade Study & Governance drawer",
                    )
                    .clicked()
                    {
                        self.open_collab_drawer(0);
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Building,
                        "7D Sheet",
                        self.active_overlay_pillar == Some(NavigationPillar::FacilityManagement),
                        theme.accent_blue,
                        "Open 7. Facility & 7D Digital Twin module sheet",
                    )
                    .clicked()
                    {
                        self.active_overlay_pillar = Some(NavigationPillar::FacilityManagement);
                    }
                });
                Self::ribbon_group(ui, theme, "Prediction", |ui| {
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Target,
                        "Reliability",
                        self.reliability_drawer_open,
                        theme.accent_orange,
                        "Open Structural Reliability FORM/SORM & Fragility Studio",
                    )
                    .clicked()
                    {
                        self.open_reliability_drawer(0);
                        actions.run_reliability_studio = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::ChartLine,
                        "AI Aging",
                        self.active_overlay_pillar == Some(NavigationPillar::Prediction),
                        theme.accent_blue,
                        "Open AI Structural Aging & Prediction module sheet",
                    )
                    .clicked()
                    {
                        self.active_overlay_pillar = Some(NavigationPillar::Prediction);
                    }
                });
            }

            RibbonCategoryTab::Safety => {
                if self.workspace_profile.show_life_safety() {
                Self::ribbon_group(ui, theme, "Life Safety", |ui| {
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Shield,
                        "Evacuation",
                        self.evacuation_drawer_open,
                        theme.accent_green,
                        "Compute A* post-disaster safe evacuation & responder routes",
                    )
                    .clicked()
                    {
                        self.open_evacuation_drawer();
                        actions.run_evacuation_routing = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Flame,
                        "Extreme",
                        self.extreme_events_drawer_open,
                        theme.accent_red,
                        "Open Extreme Events Studio (Blast UFC 3-340-02 & Fire ISO 834)",
                    )
                    .clicked()
                    {
                        self.open_extreme_events_drawer(0);
                        actions.run_extreme_events = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Target,
                        "Risk Field",
                        self.collab_drawer_open && self.collab_drawer_tab == 1,
                        theme.accent_orange,
                        "Toggle 3D Pure WebGPU District Risk Field Heatmap",
                    )
                    .clicked()
                    {
                        universal_canvas.collab_state.config.risk_heatmap_visible =
                            !universal_canvas.collab_state.config.risk_heatmap_visible;
                        self.open_collab_drawer(1);
                        actions.refresh_district_risk_field = true;
                    }
                });
                } else {
                    Self::ribbon_group(ui, theme, "Specialists", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::SlidersPanel,
                            "+1 More",
                            self.workspace_profile_picker_open,
                            theme.text_secondary,
                            "Show Life Safety group (Evacuation, Extreme Events, Risk Field) via Workspace Profile selector",
                        )
                        .clicked()
                        {
                            self.toggle_exclusive_drawer("workspace_profile");
                        }
                    });
                }
                Self::ribbon_group(ui, theme, "Resilience", |ui| {
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Lock,
                        "Isolation",
                        self.isolation_drawer_open,
                        theme.accent_blue,
                        "Open Seismic Base Isolation & Damper Studio",
                    )
                    .clicked()
                    {
                        self.open_isolation_drawer(0);
                        actions.run_isolation_studio = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Wrench,
                        "Retrofit",
                        universal_canvas.last_retrofit_report.is_some(),
                        theme.accent_orange,
                        "Run Auto-Retrofit structural strengthening synthesis",
                    )
                    .clicked()
                    {
                        actions.run_structural_retrofit = Some(universal_canvas.retrofit_strategy);
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::CheckCircle,
                        "AutoRepair",
                        false,
                        theme.accent_green,
                        "Auto-Repair low-redundancy / overstressed elements cleanly",
                    )
                    .clicked()
                    {
                        actions.run_auto_repair = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Document,
                        "8D Sheet",
                        self.active_overlay_pillar == Some(NavigationPillar::SafetyHealth),
                        theme.accent_blue,
                        "Open 8. Safety & 8D Crane Sweep Risk module sheet",
                    )
                    .clicked()
                    {
                        self.active_overlay_pillar = Some(NavigationPillar::SafetyHealth);
                    }
                });
            }

            RibbonCategoryTab::Construction => {
                Self::ribbon_group(ui, theme, "Field QA/QC", |ui| {
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Clipboard,
                        "QA/QC",
                        self.field_qaqc_drawer_open,
                        theme.accent_blue,
                        "Open Field QA/QC Waypoints, NCR Logs & Sheet S-103",
                    )
                    .clicked()
                    {
                        self.open_field_qaqc_drawer(0);
                        actions.run_field_fabrication =
                            Some(universal_canvas.field_fab_config.stock_length_m);
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Waves,
                        "EigenFlow",
                        self.eigenflow_drawer_open && self.eigenflow_drawer_tab != 3,
                        theme.accent_green,
                        "Open EigenFlow Non-Linear Pushover & Solver Studio",
                    )
                    .clicked()
                    {
                        self.open_eigenflow_drawer(0);
                        actions.run_eigenflow_studio = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Shield,
                        "Eigen-Fusion",
                        self.eigenflow_drawer_open && self.eigenflow_drawer_tab == 3,
                        theme.accent_blue,
                        "Open 4-Pillar Eigen-Fusion Cockpit (EigenGraph + EigenGate + EigenFlow + EigenThink)",
                    )
                    .clicked()
                    {
                        self.open_eigenflow_drawer(3);
                        actions.run_eigen_fusion_audit = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Recycle,
                        "9D Sheet",
                        self.active_overlay_pillar == Some(NavigationPillar::LeanConstruction),
                        theme.accent_blue,
                        "Open 9. Construction & 9D Site Logistics module sheet",
                    )
                    .clicked()
                    {
                        self.active_overlay_pillar = Some(NavigationPillar::LeanConstruction);
                    }
                });
                Self::ribbon_group(ui, theme, "Earthworks", |ui| {
                    for ext in [
                        UniversalCanvasTool::EarthUplift,
                        UniversalCanvasTool::EarthCarve,
                        UniversalCanvasTool::EarthSeawall,
                        UniversalCanvasTool::EarthBridge,
                        UniversalCanvasTool::EarthCorridor,
                    ] {
                        let act = build_view.ground_author_tool == Ground3DAuthorTool::Orbit
                            && universal_canvas.active_tool == ext;
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            ext.app_icon(),
                            ext.short_label(),
                            act,
                            theme.accent_orange,
                            ext.tooltip(),
                        )
                        .clicked()
                        {
                            self.active_canvas_mode = SpatialCanvasMode::EarthGlobe;
                            universal_canvas.globe_mode = true;
                            build_view.ground_author_tool = Ground3DAuthorTool::Orbit;
                            universal_canvas.earth_bim_author.active_tool =
                                crate::views::universal_canvas::EarthBimTool::None;
                            universal_canvas.active_tool = ext;
                        }
                    }
                });
            }

            RibbonCategoryTab::Industrialization => {
                Self::ribbon_group(ui, theme, "DfMA & BIM", |ui| {
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Building,
                        "Mass-to-BIM",
                        self.massing_drawer_open,
                        theme.accent_blue,
                        "Open Mass-to-BIM Structural Conversion Studio",
                    )
                    .clicked()
                    {
                        self.open_massing_drawer(0);
                        actions.run_massing_study = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Bot,
                        "AI Firm",
                        self.active_overlay_pillar == Some(NavigationPillar::AiAgent),
                        theme.accent_blue,
                        "Open Agent & Virtual Firm module sheet",
                    )
                    .clicked()
                    {
                        self.active_overlay_pillar = Some(NavigationPillar::AiAgent);
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Cpu,
                        "10D Sheet",
                        self.active_overlay_pillar
                            == Some(NavigationPillar::IndustrializedAutomation),
                        theme.accent_blue,
                        "Open 10. Automation & 10D DfMA Prefab module sheet",
                    )
                    .clicked()
                    {
                        self.active_overlay_pillar =
                            Some(NavigationPillar::IndustrializedAutomation);
                    }
                });
            }

            RibbonCategoryTab::Export => {
                Self::ribbon_group(ui, theme, "Core IFCX & Archive", |ui| {
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Cube3D,
                        "BIM .ifcx",
                        false,
                        theme.accent_blue,
                        "Export georeferenced IFCX (IFC 5 JSON ECS) site & BIM layer",
                    )
                    .clicked()
                    {
                        actions.export_ifcx = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Globe,
                        "Earth .ifcx",
                        false,
                        theme.accent_green,
                        "Export composed Living Earth Globe + Site IFCX graph",
                    )
                    .clicked()
                    {
                        actions.export_earth_ifcx = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Layers,
                        "VG .ifcx",
                        false,
                        theme.accent_blue,
                        "Export Visibility/Graphics (VG) filtered IFCX view (.ifcx)",
                    )
                    .clicked()
                    {
                        actions.export_vg_filtered_ifcx = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Pencil,
                        "Draft .ifcx",
                        false,
                        theme.accent_green,
                        "Export IFCX 2D drafting layers, sketch entities & visible BIM (.ifcx)",
                    )
                    .clicked()
                    {
                        actions.export_drafting_ifcx = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Building,
                        "City .ifcx",
                        false,
                        theme.accent_blue,
                        "Export unified Living City IFCX bundle (Site + Road + Bridge + Zone + Building)",
                    )
                    .clicked()
                    {
                        let _ = universal_canvas
                            .export_living_city_ifcx_bundle(&build_view.bim_bus.project);
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::SaveDisk,
                        "Save JSON",
                        false,
                        theme.accent_blue,
                        "Export .eigen.json unified workspace archive",
                    )
                    .clicked()
                    {
                        actions.export_archive = true;
                    }
                });
                Self::ribbon_group(ui, theme, "Stage & Variants", |ui| {
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Layers,
                        "Flatten .ifcx",
                        false,
                        theme.accent_blue,
                        "Export composed active IFCX stage layers into a flattened .ifcx",
                    )
                    .clicked()
                    {
                        actions.export_flattened_ifcx = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Document,
                        "Stage Delta",
                        false,
                        theme.accent_orange,
                        "Export active IFCX stage layer / sparse delta (.ifcx)",
                    )
                    .clicked()
                    {
                        actions.export_delta_ifcx = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Layers,
                        "Variants .ifcx",
                        false,
                        theme.accent_green,
                        "Export single-file multi-variant IFCX document (.ifcx)",
                    )
                    .clicked()
                    {
                        actions.export_variant_set_ifcx = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Document,
                        "Variant CSV",
                        false,
                        theme.accent_blue,
                        "Export comparative Variant Set engineering metrics (.csv)",
                    )
                    .clicked()
                    {
                        actions.export_variant_csv = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Document,
                        "Variant LaTeX",
                        false,
                        theme.accent_orange,
                        "Export publication-ready LaTeX booktabs Variant Set table (.tex)",
                    )
                    .clicked()
                    {
                        actions.export_variant_latex = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Document,
                        "Fusion .tex",
                        false,
                        theme.accent_orange,
                        "Export Eigen-Fusion 4-pillar verification table as LaTeX (.tex)",
                    )
                    .clicked()
                    {
                        actions.export_eigen_fusion_latex = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Document,
                        "Fusion .csv",
                        false,
                        theme.accent_blue,
                        "Export Eigen-Fusion closed-loop iteration telemetry (.csv)",
                    )
                    .clicked()
                    {
                        actions.export_eigen_fusion_csv = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Printer,
                        "Fusion S-119",
                        false,
                        theme.accent_orange,
                        "Export Archival A3 Sheet S-119 Pure-Vector Eigen-Fusion Verification Proof (.svg)",
                    )
                    .clicked()
                    {
                        actions.export_eigen_fusion_s119 = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Printer,
                        "Rebar S-120",
                        false,
                        theme.accent_blue,
                        "Export Archival A3 Sheet S-120 SNI 2847 Bar Bending Schedule & Rebar Audit (.svg)",
                    )
                    .clicked()
                    {
                        actions.export_rebar_bbs_s120 = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Printer,
                        "Forces S-121",
                        false,
                        theme.accent_blue,
                        "Export Archival A3 Sheet S-121 Structural Force Diagrams & Support Reactions (.svg)",
                    )
                    .clicked()
                    {
                        actions.export_force_diagrams_s121 = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Printer,
                        "Drift S-122",
                        false,
                        theme.accent_orange,
                        "Export Archival A3 Sheet S-122 Story Drift & Slab Punching Audit (.svg)",
                    )
                    .clicked()
                    {
                        actions.export_sheet_s122_drift_slab = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::MapPin,
                        "Measure .ifcx",
                        false,
                        theme.accent_green,
                        "Export pinned 3D measurement annotations as native IFCX overlay (.ifcx)",
                    )
                    .clicked()
                    {
                        actions.export_measurements_3d_ifcx = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::MapPin,
                        "Pin BCF",
                        false,
                        theme.accent_orange,
                        "Drop a 3D BCF Review Pin at active selection (/pin add | /pin ifcx)",
                    )
                    .clicked()
                    {
                        let anchor_enu = if let Some((k, id)) = universal_canvas.highlighted_bim_element {
                            universal_canvas
                                .selected_bim_anchor_mm_and_z_m(&build_view.bim_bus.project, k, id)
                                .map(|([x, y], z, _)| [(x * 1e-3) as f32, (y * 1e-3) as f32, z as f32])
                                .unwrap_or([0.0, 0.0, 4.0])
                        } else {
                            [0.0, 0.0, 4.0]
                        };
                        let linked = universal_canvas
                            .highlighted_bim_element
                            .map(|(k, id)| format!("{k:?} #{id}"));
                        let pin = universal_canvas.add_review_pin(
                            "3D Review Note",
                            "Pinned from Modeling/Deliverables ribbon",
                            anchor_enu,
                            crate::core::IfcxReviewPinSeverity::Warning,
                            linked,
                        );
                        self.push_trace(format!("Added 3D BCF Pin #{} '{}'", pin.id, pin.title), true);
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::CheckCircle,
                        "Collab .ifcx",
                        false,
                        theme.accent_green,
                        "Export signed collaborative .ifcx-bundle.json handover package",
                    )
                    .clicked()
                    {
                        actions.export_collab_bundle_ifcx = true;
                    }
                });
                Self::ribbon_group(ui, theme, "Analysis IFCX", |ui| {
                    for (icon, lbl, accent, tip, kind) in [
                        (
                            AppIcon::Shield,
                            "Retrofit .ifcx",
                            theme.accent_green,
                            "Export automated structural retrofit Delta .ifcx",
                            0u8,
                        ),
                        (
                            AppIcon::Bolt,
                            "EigenFlow",
                            theme.accent_blue,
                            "Export eigengraph::eigenflow non-linear cascade .ifcx",
                            1,
                        ),
                        (
                            AppIcon::AlertTriangle,
                            "Cascade",
                            theme.accent_red,
                            "Export Two-Stage CRC progressive collapse .ifcx",
                            2,
                        ),
                        (
                            AppIcon::Target,
                            "SSI .ifcx",
                            theme.accent_orange,
                            "Export subsurface geotechnical SSI .ifcx",
                            3,
                        ),
                        (
                            AppIcon::Wrench,
                            "MEP .ifcx",
                            theme.accent_blue,
                            "Export eigengraph::mep::systems 4-discipline MEP .ifcx",
                            4,
                        ),
                        (
                            AppIcon::AlertTriangle,
                            "Clash .ifcx",
                            theme.accent_orange,
                            "Export 3D Clash & BCF guardrail .ifcx",
                            5,
                        ),
                        (
                            AppIcon::SectionCut,
                            "Utilities",
                            theme.accent_blue,
                            "Export subsurface urban utilities .ifcx",
                            6,
                        ),
                        (
                            AppIcon::Compass,
                            "Junctions",
                            theme.accent_green,
                            "Export smart road intersections & HCM LOS .ifcx",
                            7,
                        ),
                        (
                            AppIcon::Sun,
                            "Solar .ifcx",
                            theme.accent_orange,
                            "Export eigengraph::design::solar_ottv .ifcx",
                            8,
                        ),
                        (
                            AppIcon::Sun,
                            "Lux .ifcx",
                            theme.accent_blue,
                            "Export eigengraph::design::daylight_interior .ifcx",
                            9,
                        ),
                        (
                            AppIcon::CheckCircle,
                            "QA/QC .ifcx",
                            theme.accent_green,
                            "Export Field QA/QC & Rebar BBS .ifcx",
                            10,
                        ),
                    ] {
                        if Self::ribbon_tool_tile(ui, theme, icon, lbl, false, accent, tip).clicked()
                        {
                            match kind {
                                0 => actions.export_retrofit_delta_ifcx = true,
                                1 => actions.export_eigenflow_ifcx = true,
                                2 => actions.export_crc_cascade_ifcx = true,
                                3 => actions.export_subsurface_ssi_ifcx = true,
                                4 => actions.export_mep_ifcx = true,
                                5 => actions.export_clash_ifcx = true,
                                6 => actions.export_urban_utilities_ifcx = true,
                                7 => actions.export_intersections_ifcx = true,
                                8 => actions.export_solar_ifcx = true,
                                9 => actions.export_daylight_ifcx = true,
                                _ => actions.export_field_qaqc_ifcx = true,
                            }
                        }
                    }
                });
                Self::ribbon_group(ui, theme, "Vector Sheets (SVG)", |ui| {
                    for (icon, lbl, accent, tip, sheet_idx) in [
                        (
                            AppIcon::Book,
                            "Binder",
                            theme.accent_orange,
                            "Export Unified Multi-Sheet Dossier Binder (S-000 + active sheets, print-ready A3 HTML/SVG)",
                            9u8,
                        ),
                        (
                            AppIcon::Book,
                            "Index S-000",
                            theme.accent_green,
                            "Export Master Engineering Dossier Drawing Index S-000 (.svg)",
                            0u8,
                        ),
                        (
                            AppIcon::Document,
                            "Dossier S-100",
                            theme.accent_blue,
                            "Export Archival A3 Pure-Vector Calculation Dossier S-100 (.svg)",
                            1,
                        ),
                        (
                            AppIcon::Wrench,
                            "Shop S-103",
                            theme.accent_green,
                            "Export A3 Sheet S-103 Pure-Vector Rebar BBS & Field QA/QC (.svg)",
                            2,
                        ),
                        (
                            AppIcon::Bolt,
                            "EigenFlow S-104",
                            theme.accent_orange,
                            "Export A3 Sheet S-104 EigenFlow Non-Linear & Cascade Annex (.svg)",
                            3,
                        ),
                        (
                            AppIcon::Clock,
                            "4D/6D S-114",
                            theme.accent_green,
                            "Export 4D/5D/6D Construction Sequence Sheet S-114 (.svg)",
                            4,
                        ),
                        (
                            AppIcon::Document,
                            "Brief S-115",
                            theme.accent_blue,
                            "Export Archival A3 Sheet S-115 Feasibility Brief (.svg)",
                            5,
                        ),
                        (
                            AppIcon::Wrench,
                            "MEP S-116",
                            theme.accent_blue,
                            "Export Archival A3 Sheet S-116 Building MEP Systems Annex (.svg)",
                            6,
                        ),
                        (
                            AppIcon::AlertTriangle,
                            "Clash S-117",
                            theme.accent_orange,
                            "Export Archival A3 Sheet S-117 3D Clash & BCF 2.1 Annex (.svg)",
                            7,
                        ),
                        (
                            AppIcon::Layers,
                            "City S-118",
                            theme.accent_green,
                            "Export Archival A3 Sheet S-118 Urban Utilities & Intersections (.svg)",
                            8,
                        ),
                    ] {
                        if Self::ribbon_tool_tile(ui, theme, icon, lbl, false, accent, tip).clicked()
                        {
                            match sheet_idx {
                                0 => actions.export_master_dossier_svg = true,
                                1 => actions.export_vector_dossier_svg = true,
                                2 => actions.export_shop_drawing_svg = true,
                                3 => actions.export_eigenflow_svg = true,
                                4 => actions.export_construction_svg = true,
                                5 => actions.export_feasibility_s115 = true,
                                6 => actions.export_mep_s116 = true,
                                7 => actions.export_clash_s117 = true,
                                8 => actions.export_city_infra_s118 = true,
                                _ => actions.export_unified_dossier_binder = true,
                            }
                        }
                    }
                });
                Self::ribbon_group(ui, theme, "Data & Reports", |ui| {
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Document,
                        "BBS .csv",
                        false,
                        theme.accent_blue,
                        "Export Rebar Bending Schedule (.csv)",
                    )
                    .clicked()
                    {
                        actions.export_bbs_csv = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Document,
                        "CutList .csv",
                        false,
                        theme.accent_green,
                        "Export 1D Stock-Bar Cut-List Optimization (.csv)",
                    )
                    .clicked()
                    {
                        actions.export_cutlist_csv = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Shield,
                        "Permit .svg",
                        false,
                        theme.accent_blue,
                        "Export Regulatory Permit Compliance Annex (.svg)",
                    )
                    .clicked()
                    {
                        actions.export_permit_annex_svg = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Bolt,
                        "Sweep .ifcx",
                        false,
                        theme.accent_blue,
                        "Export Parametric Experiment Sweep dataset (.ifcx)",
                    )
                    .clicked()
                    {
                        actions.export_sweep_ifcx = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Document,
                        "Sweep CSV",
                        false,
                        theme.accent_green,
                        "Export Parametric Experiment Sweep table (.csv)",
                    )
                    .clicked()
                    {
                        actions.export_sweep_csv = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Document,
                        "Sweep LaTeX",
                        false,
                        theme.accent_orange,
                        "Export Parametric Experiment Sweep LaTeX booktabs table (.tex)",
                    )
                    .clicked()
                    {
                        actions.export_sweep_latex = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Printer,
                        "Sweep Chart",
                        false,
                        theme.accent_green,
                        "Export pure-vector Experiment Sweep dual-curve chart (.svg)",
                    )
                    .clicked()
                    {
                        actions.export_sweep_svg = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Printer,
                        "Report Sheet",
                        self.active_overlay_pillar == Some(NavigationPillar::ReportPublishing),
                        theme.accent_green,
                        "Open 11. Report & Dossier Export workspace sheet",
                    )
                    .clicked()
                    {
                        self.active_overlay_pillar = Some(NavigationPillar::ReportPublishing);
                    }
                });
            }
        }
    }
}
