//! Pixel-identical fixed-height (`106.0px`) multi-layer horizontal-slide Ribbon Decks
//! for core Dynamic Island menus:
//! - Project Browser (`Layer 2 -> Layer 5`)
//! - Live Properties & Smart Element Inspector (`Layer 2 -> Layer 4`)
//! - View Modes (`Layer 2`)
//! - Engineering Vault (`Layer 2 -> Layer 4`)
//! - Attach `@Context`, Conversation History, and Gemini API Key (`Layer 2 -> Layer 3`)

use super::*;
use egui::{DragValue, RichText, ScrollArea, TextEdit, Ui, Vec2};

use crate::core::{
    compute_site_environmental_coupling, BimCommand, BimElementKind, ExperimentSweepParameter,
    InternalVault,
};
use crate::icons::AppIcon;
use crate::models::{DatabaseComponent, NavigationPillar, ProjectItem, StructuralMember};
use crate::theme::MacTheme;
use crate::views::{AiAssistantView, BuildView, UniversalCanvasState};

pub(super) fn truncate_ribbon_text(s: &str, max_chars: usize) -> String {
    let trimmed = s.trim();
    if trimmed.chars().count() <= max_chars {
        trimmed.to_string()
    } else {
        let take = max_chars.saturating_sub(1);
        let prefix: String = trimmed.chars().take(take).collect();
        format!("{prefix}…")
    }
}

impl SpatialWorkspaceState {
    /// Dispatches the highest-priority active Layer-2+ Ribbon Deck directly inside
    /// `antigravity_glass_frame`, matching Layer 1 Main Ribbon, Terraform Brush, and Settings.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_active_focus_ribbon_deck(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
        ai_assistant: &mut AiAssistantView,
        members: &[StructuralMember],
        projects: &[ProjectItem],
        db_components: &mut Vec<DatabaseComponent>,
        vault_projects: &[crate::core::vault::PersonalVaultProjectEntry],
        actions: &mut SpatialHudActions,
        cap_w: f32,
    ) {
        if self.workspace_profile_picker_open {
            self.render_workspace_profile_ribbon_deck(ui, theme, actions, cap_w);
        } else if self.project_browser_drawer_open {
            self.render_project_browser_ribbon_deck(
                ui,
                theme,
                universal_canvas,
                build_view,
                vault_projects,
                actions,
                cap_w,
            );
        } else if self.story_drift_drawer_open {
            self.render_story_drift_ribbon_deck(
                ui,
                theme,
                universal_canvas,
                build_view,
                actions,
                cap_w,
            );
        } else if self.slab_audit_drawer_open {
            self.render_slab_audit_ribbon_deck(
                ui,
                theme,
                universal_canvas,
                build_view,
                actions,
                cap_w,
            );
        } else if self.calc_trace_drawer_open {
            self.render_calc_trace_ribbon_deck(
                ui,
                theme,
                universal_canvas,
                build_view,
                actions,
                cap_w,
            );
        } else if self.datum_drawer_open {
            self.render_datum_ribbon_deck(
                ui,
                theme,
                universal_canvas,
                build_view,
                actions,
                cap_w,
            );
        } else if self.shear_wall_drawer_open {
            self.render_shear_wall_ribbon_deck(ui, theme, universal_canvas, actions, cap_w);
        } else if self.foundation_drawer_open {
            self.render_foundation_ribbon_deck(ui, theme, universal_canvas, actions, cap_w);
        } else if self.connection_drawer_open {
            self.render_connection_ribbon_deck(ui, theme, universal_canvas, actions, cap_w);
        } else if self.prestress_drawer_open {
            self.render_prestress_ribbon_deck(ui, theme, universal_canvas, actions, cap_w);
        } else if self.composite_drawer_open {
            self.render_composite_ribbon_deck(ui, theme, universal_canvas, actions, cap_w);
        } else if self.reliability_drawer_open {
            self.render_reliability_ribbon_deck(ui, theme, universal_canvas, actions, cap_w);
        } else if self.isolation_drawer_open {
            self.render_isolation_ribbon_deck(ui, theme, universal_canvas, actions, cap_w);
        } else if self.wind_drawer_open {
            self.render_wind_ribbon_deck(ui, theme, universal_canvas, actions, cap_w);
        } else if self.ifcx_diff_drawer_open {
            self.render_ifcx_diff_ribbon_deck(ui, theme, universal_canvas, actions, cap_w);
        } else if self.portfolio_drawer_open {
            self.render_portfolio_ribbon_deck(ui, theme, universal_canvas, actions, cap_w);
        } else if self.ground_motion_drawer_open {
            self.render_ground_motion_ribbon_deck(
                ui,
                theme,
                universal_canvas,
                build_view,
                actions,
                cap_w,
            );
        } else if self.shm_drawer_open {
            self.render_shm_ribbon_deck(
                ui,
                theme,
                universal_canvas,
                build_view,
                actions,
                cap_w,
            );
        } else if self.evacuation_drawer_open {
            self.render_evacuation_ribbon_deck(ui, theme, universal_canvas, actions, cap_w);
        } else if self.eigenflow_drawer_open {
            self.render_eigenflow_ribbon_deck(ui, theme, universal_canvas, actions, cap_w);
        } else if self.extreme_events_drawer_open {
            self.render_extreme_events_ribbon_deck(ui, theme, universal_canvas, actions, cap_w);
        } else if self.zoning_drawer_open {
            self.render_zoning_ribbon_deck(ui, theme, universal_canvas, actions, cap_w);
        } else if self.program_drawer_open {
            self.render_program_ribbon_deck(ui, theme, universal_canvas, actions, cap_w);
        } else if self.massing_drawer_open {
            self.render_massing_ribbon_deck(ui, theme, universal_canvas, actions, cap_w);
        } else if self.design_agent_drawer_open {
            self.render_design_agent_ribbon_deck(ui, theme, universal_canvas, actions, cap_w);
        } else if self.solar_drawer_open {
            self.render_solar_ribbon_deck(ui, theme, universal_canvas, actions, cap_w);
        } else if self.daylight_drawer_open {
            self.render_daylight_ribbon_deck(ui, theme, universal_canvas, actions, cap_w);
        } else if self.mep_drawer_open {
            self.render_mep_ribbon_deck(ui, theme, universal_canvas, actions, cap_w);
        } else if self.clash_drawer_open {
            self.render_clash_ribbon_deck(ui, theme, universal_canvas, actions, cap_w);
        } else if self.utilities_drawer_open {
            self.render_utilities_ribbon_deck(ui, theme, universal_canvas, actions, cap_w);
        } else if self.city_hub_drawer_open {
            self.render_city_hub_ribbon_deck(ui, theme, universal_canvas, actions, cap_w);
        } else if self.construction_lca_drawer_open {
            self.render_construction_lca_ribbon_deck(ui, theme, universal_canvas, actions, cap_w);
        } else if self.field_qaqc_drawer_open {
            self.render_field_qaqc_ribbon_deck(ui, theme, universal_canvas, actions, cap_w);
        } else if self.collab_drawer_open {
            self.render_collab_ribbon_deck(ui, theme, universal_canvas, actions, cap_w);
        } else if self.properties_drawer_open || (!self.view_mode_menu_open && self.selected_target.is_some()) {
            self.render_properties_ribbon_deck(
                ui,
                theme,
                universal_canvas,
                build_view,
                ai_assistant,
                members,
                projects,
                db_components,
                actions,
                cap_w,
            );
        } else if self.view_mode_menu_open {
            self.render_view_modes_ribbon_deck(
                ui,
                theme,
                universal_canvas,
                build_view,
                actions,
                cap_w,
            );
        } else if self.vault_drawer_open || self.vault_path_popover_open {
            self.render_vault_ribbon_deck(
                ui,
                theme,
                universal_canvas,
                vault_projects,
                actions,
                cap_w,
            );
        } else if self.context_picker_open {
            self.render_context_picker_ribbon_deck(
                ui,
                theme,
                universal_canvas,
                build_view,
                vault_projects,
                actions,
                cap_w,
            );
        } else if self.history_popover_open {
            self.render_history_ribbon_deck(ui, theme, ai_assistant, actions, cap_w);
        } else if self.api_key_popover_open {
            self.render_api_key_ribbon_deck(ui, theme, actions, cap_w);
        }
    }

    // -------------------------------------------------------------------------
    // 1. Project Browser Ribbon Deck (Layer 2 -> Layer 5)
    // -------------------------------------------------------------------------

    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_project_browser_ribbon_deck(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
        vault_projects: &[crate::core::vault::PersonalVaultProjectEntry],
        actions: &mut SpatialHudActions,
        cap_w: f32,
    ) {
        if ui.ctx().input(|i| i.key_pressed(egui::Key::Escape)) {
            if let Some(parent) = self.project_browser_ribbon_layer.parent() {
                self.project_browser_ribbon_layer = parent;
            } else {
                self.project_browser_drawer_open = false;
                self.project_browser_ribbon_layer = ProjectBrowserRibbonLayer::Root;
            }
            return;
        }

        let deck_w = cap_w.max(165.0);
        let layer = self.project_browser_ribbon_layer.clone();
        let hdr = Self::render_ribbon_deck_row_a_header(
            ui,
            theme,
            deck_w,
            layer.header_icon(),
            &layer.breadcrumb_title(),
            "Return to previous Project Browser layer or main Toolbox (Esc)",
            "Close Project Browser (Esc)",
            false,
        );
        if hdr.back_clicked {
            if let Some(parent) = layer.parent() {
                self.project_browser_ribbon_layer = parent;
            } else {
                self.project_browser_drawer_open = false;
                self.project_browser_ribbon_layer = ProjectBrowserRibbonLayer::Root;
            }
            return;
        }
        if hdr.done_clicked {
            self.project_browser_drawer_open = false;
            self.project_browser_ribbon_layer = ProjectBrowserRibbonLayer::Root;
            return;
        }
        if hdr.minimize_clicked {
            self.collapse_dynamic_island();
            return;
        }
        if hdr.settings_clicked {
            actions.open_settings = true;
            return;
        }

        let mut next_layer: Option<ProjectBrowserRibbonLayer> = None;
        let mut close_browser = false;
        let mut open_properties = false;
        let mut open_vault_config = false;

        Self::render_ribbon_tray_frame(
            ui,
            theme,
            deck_w,
            106.0,
            ("layer2_project_browser_ribbon", &layer),
            |ui| {
                match &layer {
                    ProjectBrowserRibbonLayer::Root => {
                        self.project_browser_tab = 0;
                        Self::ribbon_group(ui, theme, "Model", |ui| {
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Cube3D,
                                "Levels",
                                false,
                                theme.accent_blue,
                                "Browse Story Levels, Camera Presets & Saved Views",
                            )
                            .clicked()
                            {
                                next_layer = Some(ProjectBrowserRibbonLayer::LevelsAndViews);
                            }
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Building,
                                "Elements",
                                false,
                                theme.accent_green,
                                "Inspect Columns, Beams, Walls, Slabs, Footings & 2D CAD",
                            )
                            .clicked()
                            {
                                next_layer = Some(ProjectBrowserRibbonLayer::BimElementsRoot);
                            }
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Compass,
                                "City & CAD",
                                false,
                                theme.accent_orange,
                                "City-to-BIM Hub, Urban Utilities & 2D Overlay Counts",
                            )
                            .clicked()
                            {
                                next_layer = Some(ProjectBrowserRibbonLayer::CityAndCad);
                            }
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Printer,
                                "Dossier",
                                false,
                                theme.accent_blue,
                                "Export Archival Engineering Dossier Sheets & Binder",
                            )
                            .clicked()
                            {
                                next_layer = Some(ProjectBrowserRibbonLayer::DossierSheets);
                            }
                        });
                        Self::ribbon_group(ui, theme, "Visibility & IFCX", |ui| {
                            let vg_active = !universal_canvas.visibility_graphics.bim.is_all_visible()
                                || universal_canvas.visibility_graphics.bim.any_locked();
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Layers,
                                "Layers/VG",
                                vg_active,
                                theme.accent_orange,
                                "BIM Visibility/Graphics, 3D Overlays & 2D CAD Layers",
                            )
                            .clicked()
                            {
                                self.project_browser_tab = 1;
                                next_layer = Some(ProjectBrowserRibbonLayer::VisibilityGraphicsRoot);
                            }
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::NodesGraph,
                                "IFCX Stack",
                                false,
                                theme.accent_blue,
                                "USD-Style IFCX Layer Stack, Variants, Sweep & IFCXQL",
                            )
                            .clicked()
                            {
                                self.project_browser_tab = 2;
                                next_layer = Some(ProjectBrowserRibbonLayer::IfcxStackRoot);
                            }
                        });
                        Self::ribbon_group(ui, theme, "Workspace", |ui| {
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Folder,
                                "Vault",
                                false,
                                theme.accent_green,
                                "Browse & open projects in Engineering Vault",
                            )
                            .clicked()
                            {
                                self.project_browser_tab = 3;
                                next_layer = Some(ProjectBrowserRibbonLayer::Vault);
                            }
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::SlidersPanel,
                                "Properties",
                                false,
                                theme.accent_blue,
                                "Switch to Live Properties & Smart Element Inspector",
                            )
                            .clicked()
                            {
                                open_properties = true;
                            }
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Close,
                                "Done",
                                false,
                                theme.text_secondary,
                                "Close Project Browser (Esc)",
                            )
                            .clicked()
                            {
                                close_browser = true;
                            }
                        });
                    }
                    ProjectBrowserRibbonLayer::LevelsAndViews => {
                        let mut sorted_levels = build_view.bim_bus.project.levels.clone();
                        sorted_levels.sort_by(|a, b| a.elevation_mm.total_cmp(&b.elevation_mm));
                        Self::ribbon_group(ui, theme, "Story Levels", |ui| {
                            for (idx, lvl) in sorted_levels.iter().enumerate() {
                                let lbl = truncate_ribbon_text(&lvl.name, 11);
                                let active = idx == self.active_story_idx;
                                if Self::ribbon_tool_tile(
                                    ui,
                                    theme,
                                    AppIcon::Building,
                                    &lbl,
                                    active,
                                    theme.accent_blue,
                                    &format!(
                                        "{} ({:.2} m) — Activate story & sync Level Cut",
                                        lvl.name,
                                        lvl.elevation_mm * 0.001
                                    ),
                                )
                                .clicked()
                                {
                                    self.active_story_idx = idx;
                                    if universal_canvas.section_box.level_cut_mode {
                                        universal_canvas
                                            .section_box
                                            .apply_level_cut(&build_view.bim_bus.project, idx);
                                    }
                                    self.push_trace(format!("Active Level -> {}", lvl.name), true);
                                }
                            }
                        });
                        Self::ribbon_group(ui, theme, "Camera Presets", |ui| {
                            for (cam_key, cam_lbl, icon) in [
                                ("iso", "3D Iso", AppIcon::Cube3D),
                                ("top", "Top Plan", AppIcon::MapPin),
                                ("elev", "Elev", AppIcon::Building),
                            ] {
                                if Self::ribbon_tool_tile(
                                    ui,
                                    theme,
                                    icon,
                                    cam_lbl,
                                    false,
                                    theme.accent_blue,
                                    &format!("Switch 3D camera to {cam_lbl}"),
                                )
                                .clicked()
                                {
                                    self.apply_camera_preset(build_view, universal_canvas, cam_key);
                                    actions.fit_camera = true;
                                }
                            }
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::SaveDisk,
                                "+ Save",
                                false,
                                theme.accent_green,
                                "Save current 3D camera & sun preset",
                            )
                            .clicked()
                            {
                                let preset = universal_canvas.capture_camera_preset("");
                                self.push_trace(
                                    format!("Saved 3D View '{}' (#{})", preset.name, preset.id),
                                    true,
                                );
                            }
                        });
                        if !universal_canvas.saved_camera_presets.is_empty() {
                            let presets = universal_canvas.saved_camera_presets.clone();
                            Self::ribbon_group(ui, theme, "Saved Views", |ui| {
                                for preset in &presets {
                                    let active = universal_canvas.active_saved_camera_id == Some(preset.id);
                                    if Self::ribbon_tool_tile(
                                        ui,
                                        theme,
                                        AppIcon::Compass,
                                        &truncate_ribbon_text(&preset.name, 11),
                                        active,
                                        theme.accent_blue,
                                        &format!("Recall Saved View '{}'", preset.name),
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
                        }
                    }
                    ProjectBrowserRibbonLayer::BimElementsRoot => {
                        let proj = &build_view.bim_bus.project;
                        Self::ribbon_group(ui, theme, "Categories", |ui| {
                            for cat in BimBrowserCategory::ALL {
                                let count = match cat {
                                    BimBrowserCategory::Columns => proj.columns.len(),
                                    BimBrowserCategory::Beams => proj.runs.len(),
                                    BimBrowserCategory::Walls => proj.walls.len(),
                                    BimBrowserCategory::Slabs => proj.slabs.len(),
                                    BimBrowserCategory::Footings => proj.footings.len(),
                                    BimBrowserCategory::CadShapes => universal_canvas.entities.len(),
                                };
                                if Self::ribbon_tool_tile(
                                    ui,
                                    theme,
                                    cat.icon(),
                                    &format!("{} ({count})", cat.label()),
                                    false,
                                    theme.accent_blue,
                                    &format!("Drill into {} elements ({count})", cat.label()),
                                )
                                .clicked()
                                {
                                    next_layer = Some(ProjectBrowserRibbonLayer::BimCategory(cat));
                                }
                            }
                        });
                        Self::ribbon_group(ui, theme, "Filter", |ui| {
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 4.0;
                                ui.add(
                                    TextEdit::singleline(&mut self.project_browser_search)
                                        .desired_width(135.0)
                                        .hint_text("Filter C1, B1, W1..."),
                                );
                                ui.label(
                                    RichText::new("Type ID or pick a category")
                                        .size(8.8)
                                        .color(theme.text_muted),
                                );
                            });
                        });
                    }
                    ProjectBrowserRibbonLayer::BimCategory(cat) => {
                        let q = self.project_browser_search.trim().to_ascii_lowercase();
                        Self::ribbon_group(ui, theme, "Filter", |ui| {
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 4.0;
                                ui.add(
                                    TextEdit::singleline(&mut self.project_browser_search)
                                        .desired_width(120.0)
                                        .hint_text("Search ID..."),
                                );
                                ui.label(
                                    RichText::new("Click tile to inspect")
                                        .size(8.8)
                                        .color(theme.text_muted),
                                );
                            });
                            if !self.project_browser_search.is_empty()
                                && Self::ribbon_tool_tile(
                                    ui,
                                    theme,
                                    AppIcon::Close,
                                    "Clear",
                                    false,
                                    theme.accent_orange,
                                    "Clear search filter",
                                )
                                .clicked()
                            {
                                self.project_browser_search.clear();
                            }
                        });
                        let mut picked: Option<SmartSelectionTarget> = None;
                        Self::ribbon_group(ui, theme, cat.label(), |ui| {
                            let proj = &build_view.bim_bus.project;
                            let mut any = false;
                            match cat {
                                BimBrowserCategory::Columns => {
                                    for c in proj.columns.iter().take(24) {
                                        let name = format!("C{}", c.id);
                                        if !q.is_empty() && !name.to_ascii_lowercase().contains(&q) {
                                            continue;
                                        }
                                        any = true;
                                        let active =
                                            self.selected_target == Some(SmartSelectionTarget::Column(c.id));
                                        if Self::ribbon_tool_tile(
                                            ui,
                                            theme,
                                            AppIcon::Column,
                                            &name,
                                            active,
                                            theme.accent_blue,
                                            &format!("{} ({:.0}x{:.0} mm)", c.name, c.width_mm, c.depth_mm),
                                        )
                                        .clicked()
                                        {
                                            picked = Some(SmartSelectionTarget::Column(c.id));
                                        }
                                    }
                                }
                                BimBrowserCategory::Beams => {
                                    for b in proj.runs.iter().take(24) {
                                        let name = format!("B{}", b.id);
                                        if !q.is_empty() && !name.to_ascii_lowercase().contains(&q) {
                                            continue;
                                        }
                                        any = true;
                                        let active =
                                            self.selected_target == Some(SmartSelectionTarget::Beam(b.id));
                                        if Self::ribbon_tool_tile(
                                            ui,
                                            theme,
                                            AppIcon::Beam,
                                            &name,
                                            active,
                                            theme.accent_blue,
                                            &format!("{} ({:.0}x{:.0} mm)", b.name, b.width_mm, b.depth_mm),
                                        )
                                        .clicked()
                                        {
                                            picked = Some(SmartSelectionTarget::Beam(b.id));
                                        }
                                    }
                                }
                                BimBrowserCategory::Walls => {
                                    for w in proj.walls.iter().take(24) {
                                        let name = format!("W{}", w.id);
                                        if !q.is_empty() && !name.to_ascii_lowercase().contains(&q) {
                                            continue;
                                        }
                                        any = true;
                                        let active =
                                            self.selected_target == Some(SmartSelectionTarget::Wall(w.id));
                                        if Self::ribbon_tool_tile(
                                            ui,
                                            theme,
                                            AppIcon::Wall,
                                            &name,
                                            active,
                                            theme.accent_green,
                                            &format!("{} (t={:.0} mm)", w.name, w.thickness_mm),
                                        )
                                        .clicked()
                                        {
                                            picked = Some(SmartSelectionTarget::Wall(w.id));
                                        }
                                    }
                                }
                                BimBrowserCategory::Slabs => {
                                    for s in proj.slabs.iter().take(24) {
                                        let name = format!("S{}", s.id);
                                        if !q.is_empty() && !name.to_ascii_lowercase().contains(&q) {
                                            continue;
                                        }
                                        any = true;
                                        let active =
                                            self.selected_target == Some(SmartSelectionTarget::Slab(s.id));
                                        if Self::ribbon_tool_tile(
                                            ui,
                                            theme,
                                            AppIcon::Slab,
                                            &name,
                                            active,
                                            theme.accent_orange,
                                            &format!("{} (t={:.0} mm)", s.name, s.thickness_mm),
                                        )
                                        .clicked()
                                        {
                                            picked = Some(SmartSelectionTarget::Slab(s.id));
                                        }
                                    }
                                }
                                BimBrowserCategory::Footings => {
                                    for f in proj.footings.iter().take(24) {
                                        let name = format!("F{}", f.id);
                                        if !q.is_empty() && !name.to_ascii_lowercase().contains(&q) {
                                            continue;
                                        }
                                        any = true;
                                        let active =
                                            self.selected_target == Some(SmartSelectionTarget::Footing(f.id));
                                        if Self::ribbon_tool_tile(
                                            ui,
                                            theme,
                                            AppIcon::Target,
                                            &name,
                                            active,
                                            theme.accent_orange,
                                            &format!("{} ({:.0}x{:.0} mm)", f.name, f.width_mm, f.length_mm),
                                        )
                                        .clicked()
                                        {
                                            picked = Some(SmartSelectionTarget::Footing(f.id));
                                        }
                                    }
                                }
                                BimBrowserCategory::CadShapes => {
                                    for ent in universal_canvas.entities.iter().take(24) {
                                        let name = format!("CAD #{}", ent.id);
                                        if !q.is_empty() && !name.to_ascii_lowercase().contains(&q) {
                                            continue;
                                        }
                                        any = true;
                                        let active = self.selected_target
                                            == Some(SmartSelectionTarget::SketchEntity(ent.id));
                                        if Self::ribbon_tool_tile(
                                            ui,
                                            theme,
                                            AppIcon::Pencil,
                                            &format!("#{}", ent.id),
                                            active,
                                            theme.accent_blue,
                                            &format!("2D Entity #{} [{}]", ent.id, ent.layer_id),
                                        )
                                        .clicked()
                                        {
                                            picked = Some(SmartSelectionTarget::SketchEntity(ent.id));
                                        }
                                    }
                                }
                            }
                            if !any {
                                ui.label(
                                    RichText::new("No matching items")
                                        .size(9.5)
                                        .color(theme.text_muted),
                                );
                            }
                        });
                        if let Some(target) = picked {
                            self.selected_target = Some(target);
                            self.popup_tab = SmartPopupTab::Properties;
                            match target {
                                SmartSelectionTarget::Column(id) => {
                                    universal_canvas.highlighted_bim_element =
                                        Some((BimElementKind::Column, id));
                                }
                                SmartSelectionTarget::Beam(id) => {
                                    universal_canvas.highlighted_bim_element =
                                        Some((BimElementKind::Run, id));
                                }
                                SmartSelectionTarget::Wall(id) => {
                                    universal_canvas.highlighted_bim_element =
                                        Some((BimElementKind::Wall, id));
                                }
                                SmartSelectionTarget::Slab(id) => {
                                    universal_canvas.highlighted_bim_element =
                                        Some((BimElementKind::Slab, id));
                                }
                                SmartSelectionTarget::Footing(id) => {
                                    universal_canvas.highlighted_bim_element =
                                        Some((BimElementKind::Footing, id));
                                }
                                SmartSelectionTarget::SketchEntity(eid) => {
                                    universal_canvas.set_single_selection(Some(eid));
                                }
                                SmartSelectionTarget::EarthSite { .. } => {}
                            }
                            open_properties = true;
                        }
                    }
                    ProjectBrowserRibbonLayer::CityAndCad => {
                        Self::ribbon_group(ui, theme, "Urban Studios", |ui| {
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Building,
                                "City Hub",
                                false,
                                theme.accent_orange,
                                "Open City-to-BIM & Road Intersections Studio",
                            )
                            .clicked()
                            {
                                self.open_city_hub_drawer(0);
                            }
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::SectionCut,
                                "Utilities",
                                false,
                                theme.accent_blue,
                                "Open Subsurface Urban Utilities & Underground X-Ray",
                            )
                            .clicked()
                            {
                                self.open_utilities_drawer(0);
                            }
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Pencil,
                                "2D CAD",
                                false,
                                theme.accent_green,
                                "Browse 2D CAD Sketch Entities",
                            )
                            .clicked()
                            {
                                next_layer = Some(ProjectBrowserRibbonLayer::BimCategory(
                                    BimBrowserCategory::CadShapes,
                                ));
                            }
                        });
                        Self::ribbon_group(ui, theme, "Scene Telemetry", |ui| {
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 3.0;
                                ui.label(
                                    RichText::new(format!(
                                        "{} Roads · {} Zones",
                                        universal_canvas.city_scene.roads.len(),
                                        universal_canvas.city_scene.zones.len()
                                    ))
                                    .size(9.5)
                                    .strong()
                                    .color(theme.text_primary),
                                );
                                ui.label(
                                    RichText::new(format!(
                                        "{} 2D CAD Vector Shapes",
                                        universal_canvas.entities.len()
                                    ))
                                    .size(9.0)
                                    .color(theme.text_muted),
                                );
                            });
                        });
                    }
                    ProjectBrowserRibbonLayer::DossierSheets => {
                        Self::ribbon_group(ui, theme, "Archival Dossiers", |ui| {
                            for (icon, lbl, tip, act_id) in [
                                (AppIcon::Printer, "Index S-000", "Export Master Drawing Index S-000 (.svg)", 0usize),
                                (AppIcon::Layers, "Binder", "Export Unified Multi-Sheet A3 Binder (.html)", 1),
                                (AppIcon::Document, "Dossier .svg", "Export A3 Pure-Vector SVG Dossier", 2),
                                (AppIcon::Wrench, "S-116 MEP", "Export Sheet S-116 Building MEP Systems", 3),
                                (AppIcon::AlertTriangle, "S-117 Clash", "Export Sheet S-117 3D Clash & BCF", 4),
                                (AppIcon::Building, "S-118 City", "Export Sheet S-118 Urban Utilities", 5),
                            ] {
                                if Self::ribbon_tool_tile(ui, theme, icon, lbl, false, theme.accent_green, tip).clicked() {
                                    match act_id {
                                        0 => actions.export_master_dossier_svg = true,
                                        1 => actions.export_unified_dossier_binder = true,
                                        2 => actions.export_vector_dossier_svg = true,
                                        3 => actions.export_mep_s116 = true,
                                        4 => actions.export_clash_s117 = true,
                                        _ => actions.export_city_infra_s118 = true,
                                    }
                                }
                            }
                        });
                    }
                    ProjectBrowserRibbonLayer::VisibilityGraphicsRoot => {
                        self.project_browser_tab = 1;
                        Self::ribbon_group(ui, theme, "Categories", |ui| {
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Column,
                                "BIM VG",
                                false,
                                theme.accent_blue,
                                "Show, Hide, Lock & Isolate structural BIM categories",
                            )
                            .clicked()
                            {
                                next_layer = Some(ProjectBrowserRibbonLayer::VgBim);
                            }
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Sun,
                                "3D Overlays",
                                false,
                                theme.accent_orange,
                                "Toggle 15 interactive 3D engineering & hazard overlays",
                            )
                            .clicked()
                            {
                                next_layer = Some(ProjectBrowserRibbonLayer::VgOverlays);
                            }
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Pencil,
                                "CAD Layers",
                                false,
                                theme.accent_green,
                                "Manage 2D CAD Drafting Layers, AIA & ISO 13567 presets",
                            )
                            .clicked()
                            {
                                next_layer = Some(ProjectBrowserRibbonLayer::VgCadLayers);
                            }
                        });
                        Self::ribbon_group(ui, theme, "Quick Actions", |ui| {
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::CheckCircle,
                                "Show All",
                                universal_canvas.visibility_graphics.bim.is_all_visible(),
                                theme.accent_green,
                                "Restore visibility of all BIM structural categories",
                            )
                            .clicked()
                            {
                                universal_canvas.visibility_graphics.bim.show_all();
                            }
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Close,
                                "Clear Ov",
                                false,
                                theme.accent_red,
                                "Hide all 3D engineering overlays back to clean BIM",
                            )
                            .clicked()
                            {
                                universal_canvas.hide_all_engineering_overlays();
                            }
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Palette,
                                "ByLayer",
                                universal_canvas.visibility_graphics.color_by_layer,
                                theme.accent_blue,
                                "Toggle CAD ByLayer stroke color override",
                            )
                            .clicked()
                            {
                                universal_canvas.visibility_graphics.color_by_layer =
                                    !universal_canvas.visibility_graphics.color_by_layer;
                            }
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Document,
                                "VG .ifcx",
                                false,
                                theme.accent_blue,
                                "Export IFCX snapshot filtered by visible categories",
                            )
                            .clicked()
                            {
                                actions.export_vg_filtered_ifcx = true;
                            }
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Document,
                                "Draft .ifcx",
                                false,
                                theme.accent_green,
                                "Export IFCX 2D drafting layers & sketch entities",
                            )
                            .clicked()
                            {
                                actions.export_drafting_ifcx = true;
                            }
                        });
                    }
                    ProjectBrowserRibbonLayer::VgBim => {
                        let vg = &mut universal_canvas.visibility_graphics.bim;
                        Self::ribbon_group(ui, theme, "Visibility", |ui| {
                            for (lbl, icon, flag) in [
                                ("Columns", AppIcon::Column, &mut vg.show_columns),
                                ("Beams", AppIcon::Beam, &mut vg.show_beams),
                                ("Walls", AppIcon::Wall, &mut vg.show_walls),
                                ("Slabs", AppIcon::Slab, &mut vg.show_slabs),
                                ("Footings", AppIcon::Target, &mut vg.show_footings),
                                ("Grid Axes", AppIcon::Grid, &mut vg.show_grid_and_axes),
                            ] {
                                if Self::ribbon_tool_tile(
                                    ui,
                                    theme,
                                    icon,
                                    lbl,
                                    *flag,
                                    theme.accent_green,
                                    &format!("Toggle {lbl} visibility"),
                                )
                                .clicked()
                                {
                                    *flag = !*flag;
                                }
                            }
                        });
                        Self::ribbon_group(ui, theme, "Lock", |ui| {
                            for (lbl, flag) in [
                                ("Lock Col", &mut vg.lock_columns),
                                ("Lock Beam", &mut vg.lock_beams),
                                ("Lock Wall", &mut vg.lock_walls),
                                ("Lock Slab", &mut vg.lock_slabs),
                                ("Lock Ftg", &mut vg.lock_footings),
                            ] {
                                if Self::ribbon_tool_tile(
                                    ui,
                                    theme,
                                    if *flag { AppIcon::Lock } else { AppIcon::Unlock },
                                    lbl,
                                    *flag,
                                    theme.accent_orange,
                                    &format!("Toggle {lbl} against accidental edits"),
                                )
                                .clicked()
                                {
                                    *flag = !*flag;
                                }
                            }
                        });
                        Self::ribbon_group(ui, theme, "Isolate", |ui| {
                            for (key, lbl) in [
                                ("columns", "Iso Col"),
                                ("beams", "Iso Beam"),
                                ("walls", "Iso Wall"),
                                ("slabs", "Iso Slab"),
                                ("footings", "Iso Ftg"),
                            ] {
                                if Self::ribbon_tool_tile(
                                    ui,
                                    theme,
                                    AppIcon::Target,
                                    lbl,
                                    false,
                                    theme.accent_blue,
                                    &format!("Isolate {key} only"),
                                )
                                .clicked()
                                {
                                    vg.isolate_category(key);
                                }
                            }
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::CheckCircle,
                                "Show All",
                                vg.is_all_visible(),
                                theme.accent_green,
                                "Restore all BIM categories",
                            )
                            .clicked()
                            {
                                vg.show_all();
                            }
                        });
                    }
                    ProjectBrowserRibbonLayer::VgOverlays => {
                        Self::ribbon_group(ui, theme, "BIM & City", |ui| {
                            for (lbl, icon, flag) in [
                                ("MEP", AppIcon::Wrench, &mut universal_canvas.mep_overlay_visible),
                                ("Clash 3D", AppIcon::AlertTriangle, &mut universal_canvas.clash_overlay_visible),
                                ("Utilities", AppIcon::Layers, &mut universal_canvas.urban_utilities_overlay_visible),
                                ("X-Ray Gnd", AppIcon::SectionCut, &mut universal_canvas.urban_utilities_config.xray_underground),
                                ("Ocean", AppIcon::Waves, &mut universal_canvas.show_water_surface),
                                ("Section", AppIcon::SectionCut, &mut universal_canvas.section_box.enabled),
                            ] {
                                if Self::ribbon_tool_tile(
                                    ui,
                                    theme,
                                    icon,
                                    lbl,
                                    *flag,
                                    theme.accent_blue,
                                    &format!("Toggle {lbl} 3D overlay"),
                                )
                                .clicked()
                                {
                                    *flag = !*flag;
                                }
                            }
                        });
                        Self::ribbon_group(ui, theme, "Env & Hazard", |ui| {
                            for (lbl, icon, flag) in [
                                ("Solar", AppIcon::Sun, &mut universal_canvas.solar_overlay_visible),
                                ("Daylight", AppIcon::Sun, &mut universal_canvas.daylight_overlay_visible),
                                ("Zoning", AppIcon::Compass, &mut universal_canvas.zoning_overlay_visible),
                                ("Massing", AppIcon::Building, &mut universal_canvas.massing_overlay_visible),
                                ("SSI Soil", AppIcon::Layers, &mut universal_canvas.subsurface_ssi.xray_subsurface_visible),
                                ("EigenFlow", AppIcon::Bolt, &mut universal_canvas.eigenflow_overlay_visible),
                                ("Extreme", AppIcon::Flame, &mut universal_canvas.extreme_events_overlay_visible),
                                ("QA/QC 3D", AppIcon::Clipboard, &mut universal_canvas.field_qaqc_overlay_visible),
                                ("Evac", AppIcon::Shield, &mut universal_canvas.evacuation_config.overlay_visible),
                            ] {
                                if Self::ribbon_tool_tile(
                                    ui,
                                    theme,
                                    icon,
                                    lbl,
                                    *flag,
                                    theme.accent_orange,
                                    &format!("Toggle {lbl} 3D overlay"),
                                )
                                .clicked()
                                {
                                    *flag = !*flag;
                                }
                            }
                        });
                        Self::ribbon_group(ui, theme, "Actions", |ui| {
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Close,
                                "Clear All",
                                false,
                                theme.accent_red,
                                "Hide all 3D engineering overlays",
                            )
                            .clicked()
                            {
                                universal_canvas.hide_all_engineering_overlays();
                            }
                        });
                    }
                    ProjectBrowserRibbonLayer::VgCadLayers => {
                        let active_id = universal_canvas.visibility_graphics.active_cad_layer_id.clone();
                        let layers_snapshot: Vec<(String, String, bool, bool)> = universal_canvas
                            .visibility_graphics
                            .cad_layers
                            .iter()
                            .map(|l| (l.id.clone(), l.name.clone(), l.visible, l.id == active_id))
                            .collect();
                        Self::ribbon_group(ui, theme, "CAD Layers (Tap to Edit)", |ui| {
                            for (lid, lname, visible, is_act) in layers_snapshot {
                                if Self::ribbon_tool_tile(
                                    ui,
                                    theme,
                                    if visible { AppIcon::Layers } else { AppIcon::Close },
                                    &truncate_ribbon_text(&lname, 11),
                                    is_act,
                                    if visible { theme.accent_green } else { theme.text_muted },
                                    &format!("Layer {lname} — Open Layer 5 controls (Active/Vis/Lock/Solo/Color)"),
                                )
                                .clicked()
                                {
                                    next_layer = Some(ProjectBrowserRibbonLayer::VgCadLayerDetail(lid));
                                }
                            }
                        });
                        Self::ribbon_group(ui, theme, "Presets", |ui| {
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Palette,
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
                                AppIcon::CheckCircle,
                                "All On",
                                universal_canvas.visibility_graphics.cad_layers.iter().all(|l| l.visible),
                                theme.accent_green,
                                "Show all 2D CAD layers",
                            )
                            .clicked()
                            {
                                universal_canvas.visibility_graphics.show_all_cad_layers();
                            }
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Plus,
                                "+ AIA",
                                false,
                                theme.accent_blue,
                                "Add standard AIA Structural & MEP CAD layers",
                            )
                            .clicked()
                            {
                                let added = universal_canvas.visibility_graphics.apply_standard_preset(
                                    crate::views::universal_canvas::CadLayerStandardPreset::AiaStructural,
                                );
                                self.push_trace(format!("Applied AIA layer preset (+{added})"), true);
                            }
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Plus,
                                "+ ISO",
                                false,
                                theme.accent_blue,
                                "Add ISO 13567 CAD drafting layers",
                            )
                            .clicked()
                            {
                                let added = universal_canvas.visibility_graphics.apply_standard_preset(
                                    crate::views::universal_canvas::CadLayerStandardPreset::Iso13567,
                                );
                                self.push_trace(format!("Applied ISO 13567 preset (+{added})"), true);
                            }
                        });
                        Self::ribbon_group(ui, theme, "New Layer", |ui| {
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 4.0;
                                ui.add(
                                    TextEdit::singleline(&mut self.new_cad_layer_name)
                                        .desired_width(110.0)
                                        .hint_text("e.g. A-Furn"),
                                );
                                ui.label(RichText::new("Custom 2D CAD").size(8.6).color(theme.text_muted));
                            });
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Plus,
                                "+ Add",
                                false,
                                theme.accent_green,
                                "Create custom 2D CAD layer",
                            )
                            .clicked()
                                && universal_canvas
                                    .visibility_graphics
                                    .add_custom_layer(&self.new_cad_layer_name, [168, 85, 247])
                            {
                                self.new_cad_layer_name.clear();
                            }
                        });
                    }
                    ProjectBrowserRibbonLayer::VgCadLayerDetail(layer_id) => {
                        let lid = layer_id.clone();
                        let info = universal_canvas
                            .visibility_graphics
                            .cad_layers
                            .iter()
                            .find(|l| l.id == lid)
                            .map(|l| (l.visible, l.locked, universal_canvas.visibility_graphics.active_cad_layer_id == lid));
                        if let Some((visible, locked, is_act)) = info {
                            Self::ribbon_group(ui, theme, "Layer State", |ui| {
                                if Self::ribbon_tool_tile(
                                    ui,
                                    theme,
                                    AppIcon::CheckCircle,
                                    "Active",
                                    is_act,
                                    theme.accent_blue,
                                    "Set as active 2D CAD drafting layer",
                                )
                                .clicked()
                                {
                                    universal_canvas.visibility_graphics.active_cad_layer_id = lid.clone();
                                }
                                if Self::ribbon_tool_tile(
                                    ui,
                                    theme,
                                    if visible { AppIcon::Layers } else { AppIcon::Close },
                                    if visible { "Visible" } else { "Hidden" },
                                    visible,
                                    theme.accent_green,
                                    "Toggle CAD layer visibility",
                                )
                                .clicked()
                                {
                                    if let Some(l) = universal_canvas
                                        .visibility_graphics
                                        .cad_layers
                                        .iter_mut()
                                        .find(|l| l.id == lid)
                                    {
                                        l.visible = !l.visible;
                                    }
                                }
                                if Self::ribbon_tool_tile(
                                    ui,
                                    theme,
                                    if locked { AppIcon::Lock } else { AppIcon::Unlock },
                                    if locked { "Locked" } else { "Unlock" },
                                    locked,
                                    theme.accent_orange,
                                    "Toggle lock on this CAD layer",
                                )
                                .clicked()
                                {
                                    universal_canvas
                                        .visibility_graphics
                                        .set_cad_layer_locked(&lid, !locked);
                                }
                                if Self::ribbon_tool_tile(
                                    ui,
                                    theme,
                                    AppIcon::Target,
                                    "Solo",
                                    false,
                                    theme.accent_blue,
                                    "Isolate and activate this CAD layer",
                                )
                                .clicked()
                                {
                                    universal_canvas.visibility_graphics.isolate_cad_layer(&lid);
                                }
                                if Self::ribbon_tool_tile(
                                    ui,
                                    theme,
                                    AppIcon::Palette,
                                    "Color",
                                    false,
                                    theme.accent_orange,
                                    "Cycle layer stroke color",
                                )
                                .clicked()
                                {
                                    let _ = universal_canvas.visibility_graphics.cycle_layer_color(&lid);
                                }
                            });
                            if lid != "0-Sketch" && !locked {
                                Self::ribbon_group(ui, theme, "Manage", |ui| {
                                    if Self::ribbon_tool_tile(
                                        ui,
                                        theme,
                                        AppIcon::Trash,
                                        "Delete",
                                        false,
                                        theme.accent_red,
                                        "Delete layer (shapes migrate to 0-Sketch)",
                                    )
                                    .clicked()
                                    {
                                        if let Some(migrated) =
                                            universal_canvas.delete_cad_layer_and_reassign_entities(&lid)
                                        {
                                            self.push_trace(
                                                format!("Deleted {lid} (migrated {migrated} -> 0-Sketch)"),
                                                true,
                                            );
                                            next_layer = Some(ProjectBrowserRibbonLayer::VgCadLayers);
                                        }
                                    }
                                });
                            }
                        } else {
                            Self::ribbon_group(ui, theme, "Layer", |ui| {
                                ui.label(RichText::new("Layer removed").size(9.5).color(theme.text_muted));
                            });
                        }
                    }
                    ProjectBrowserRibbonLayer::IfcxStackRoot => {
                        self.project_browser_tab = 2;
                        Self::ribbon_group(ui, theme, "USD Stage", |ui| {
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Layers,
                                "Layer Stack",
                                false,
                                theme.accent_blue,
                                "Manage non-destructive USD-style IFCX stage layers",
                            )
                            .clicked()
                            {
                                next_layer = Some(ProjectBrowserRibbonLayer::IfcxLayerStack);
                            }
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Bolt,
                                "Variant Sets",
                                false,
                                theme.accent_green,
                                "Capture, compare & switch IFCX design variants",
                            )
                            .clicked()
                            {
                                next_layer = Some(ProjectBrowserRibbonLayer::IfcxVariants);
                            }
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::SlidersPanel,
                                "Sweep",
                                false,
                                theme.accent_orange,
                                "Run parametric experiment sweep across BIM & FEM",
                            )
                            .clicked()
                            {
                                next_layer = Some(ProjectBrowserRibbonLayer::IfcxSweep);
                            }
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Search,
                                "IFCXQL",
                                false,
                                theme.accent_blue,
                                "Query composed IFCX graph with deterministic IFCXQL",
                            )
                            .clicked()
                            {
                                next_layer = Some(ProjectBrowserRibbonLayer::IfcxQuery);
                            }
                        });
                        Self::ribbon_group(ui, theme, "Actions", |ui| {
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Document,
                                "IFCX Diff",
                                false,
                                theme.accent_blue,
                                "Open Multi-Layer IFCX Visual Diff Inspector",
                            )
                            .clicked()
                            {
                                self.toggle_exclusive_drawer("__none");
                                self.ifcx_diff_drawer_open = true;
                            }
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Cube3D,
                                "Flatten .ifcx",
                                false,
                                theme.accent_green,
                                "Export flattened composed stage (.ifcx)",
                            )
                            .clicked()
                            {
                                actions.export_flattened_ifcx = true;
                            }
                        });
                    }
                    ProjectBrowserRibbonLayer::IfcxLayerStack => {
                        if universal_canvas.ifcx_stage_stack.is_empty() {
                            universal_canvas.sync_ifcx_base_layer(&build_view.bim_bus.project);
                        }
                        let active_id = universal_canvas.ifcx_stage_stack.active_layer_id.clone();
                        let layers: Vec<(String, String, bool, bool)> = universal_canvas
                            .ifcx_stage_stack
                            .layers
                            .iter()
                            .map(|l| (l.id.clone(), l.name.clone(), l.muted, l.id == active_id))
                            .collect();
                        Self::ribbon_group(ui, theme, "Stage Layers (Tap to Edit)", |ui| {
                            for (lid, lname, muted, is_act) in layers {
                                if Self::ribbon_tool_tile(
                                    ui,
                                    theme,
                                    if muted { AppIcon::Close } else { AppIcon::Layers },
                                    &truncate_ribbon_text(&lname, 11),
                                    is_act,
                                    if muted { theme.text_muted } else { theme.accent_blue },
                                    &format!("IFCX Layer '{lname}' — Open Layer 5 Mute/Solo/Lock/Order controls"),
                                )
                                .clicked()
                                {
                                    next_layer = Some(ProjectBrowserRibbonLayer::IfcxLayerDetail(lid));
                                }
                            }
                        });
                        Self::ribbon_group(ui, theme, "Stage Ops", |ui| {
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Plus,
                                "+ Delta",
                                false,
                                theme.accent_green,
                                "Capture sparse delta layer",
                            )
                            .clicked()
                            {
                                let (lid, n) =
                                    universal_canvas.capture_ifcx_delta_layer(&build_view.bim_bus.project, None);
                                self.push_trace(format!("Captured '{lid}' ({n} nodes)"), true);
                            }
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::CheckCircle,
                                "Unmute All",
                                false,
                                theme.accent_blue,
                                "Unmute all IFCX stage layers",
                            )
                            .clicked()
                            {
                                universal_canvas.ifcx_stage_stack.unmute_all();
                            }
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Bolt,
                                "Apply 3D",
                                false,
                                theme.accent_orange,
                                "Compose active layers and apply to BIM + FEM",
                            )
                            .clicked()
                            {
                                match universal_canvas
                                    .apply_composed_ifcx_stage_to_bim(&mut build_view.bim_bus)
                                {
                                    Ok(msg) => {
                                        actions.sync_fem_and_earth = true;
                                        self.push_trace(msg, true);
                                    }
                                    Err(err) => self.push_trace(err, false),
                                }
                            }
                        });
                        Self::ribbon_group(ui, theme, "Capture", |ui| {
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 4.0;
                                ui.add(
                                    TextEdit::singleline(&mut self.new_ifcx_layer_name)
                                        .desired_width(110.0)
                                        .hint_text("Delta layer name"),
                                );
                                ui.label(RichText::new("USD-style IFCX").size(8.6).color(theme.text_muted));
                            });
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::SaveDisk,
                                "+ Layer",
                                false,
                                theme.accent_green,
                                "Capture named delta layer",
                            )
                            .clicked()
                            {
                                let custom = self.new_ifcx_layer_name.trim().to_string();
                                let name_opt = (!custom.is_empty()).then_some(custom.as_str());
                                let (lid, n) = universal_canvas
                                    .capture_ifcx_delta_layer(&build_view.bim_bus.project, name_opt);
                                self.new_ifcx_layer_name.clear();
                                self.push_trace(format!("Captured '{lid}' ({n} nodes)"), true);
                            }
                        });
                    }
                    ProjectBrowserRibbonLayer::IfcxLayerDetail(lid_ref) => {
                        let lid = lid_ref.clone();
                        let info = universal_canvas
                            .ifcx_stage_stack
                            .layers
                            .iter()
                            .find(|l| l.id == lid)
                            .map(|l| {
                                (
                                    l.muted,
                                    l.locked,
                                    l.ghost_opacity,
                                    universal_canvas.ifcx_stage_stack.active_layer_id == lid,
                                )
                            });
                        if let Some((muted, locked, ghost, is_act)) = info {
                            Self::ribbon_group(ui, theme, "Layer Ops", |ui| {
                                if Self::ribbon_tool_tile(
                                    ui,
                                    theme,
                                    AppIcon::CheckCircle,
                                    "Active",
                                    is_act,
                                    theme.accent_blue,
                                    "Set active target IFCX stage layer",
                                )
                                .clicked()
                                {
                                    universal_canvas.ifcx_stage_stack.active_layer_id = lid.clone();
                                }
                                if Self::ribbon_tool_tile(
                                    ui,
                                    theme,
                                    if muted { AppIcon::Close } else { AppIcon::Layers },
                                    if muted { "Muted" } else { "Unmuted" },
                                    !muted,
                                    theme.accent_green,
                                    "Toggle mute on this IFCX layer",
                                )
                                .clicked()
                                {
                                    universal_canvas.ifcx_stage_stack.toggle_mute(&lid);
                                }
                                if Self::ribbon_tool_tile(
                                    ui,
                                    theme,
                                    AppIcon::Target,
                                    "Solo",
                                    false,
                                    theme.accent_blue,
                                    "Solo this IFCX layer",
                                )
                                .clicked()
                                {
                                    universal_canvas.ifcx_stage_stack.solo_layer(&lid);
                                }
                                if Self::ribbon_tool_tile(
                                    ui,
                                    theme,
                                    if locked { AppIcon::Lock } else { AppIcon::Unlock },
                                    if locked { "Locked" } else { "Unlock" },
                                    locked,
                                    theme.accent_orange,
                                    "Lock or unlock IFCX layer",
                                )
                                .clicked()
                                {
                                    universal_canvas.ifcx_stage_stack.toggle_lock(&lid);
                                }
                                if Self::ribbon_tool_tile(
                                    ui,
                                    theme,
                                    AppIcon::ChevronUp,
                                    "Up",
                                    false,
                                    theme.text_secondary,
                                    "Raise layer priority",
                                )
                                .clicked()
                                {
                                    universal_canvas.ifcx_stage_stack.move_layer_up(&lid);
                                }
                                if Self::ribbon_tool_tile(
                                    ui,
                                    theme,
                                    AppIcon::ChevronDown,
                                    "Down",
                                    false,
                                    theme.text_secondary,
                                    "Lower layer priority",
                                )
                                .clicked()
                                {
                                    universal_canvas.ifcx_stage_stack.move_layer_down(&lid);
                                }
                                if Self::ribbon_tool_tile(
                                    ui,
                                    theme,
                                    AppIcon::Palette,
                                    &format!("Alpha {:.0}%", ghost * 100.0),
                                    ghost < 0.99,
                                    theme.accent_blue,
                                    "Cycle layer ghost opacity",
                                )
                                .clicked()
                                {
                                    universal_canvas.ifcx_stage_stack.cycle_ghost_opacity(&lid);
                                }
                                if lid != "base_bim"
                                    && !locked
                                    && Self::ribbon_tool_tile(
                                        ui,
                                        theme,
                                        AppIcon::Trash,
                                        "Delete",
                                        false,
                                        theme.accent_red,
                                        "Remove IFCX delta layer",
                                    )
                                    .clicked()
                                {
                                    universal_canvas.ifcx_stage_stack.remove_layer(&lid);
                                    next_layer = Some(ProjectBrowserRibbonLayer::IfcxLayerStack);
                                }
                            });
                        } else {
                            Self::ribbon_group(ui, theme, "IFCX Layer", |ui| {
                                ui.label(RichText::new("Layer removed").size(9.5).color(theme.text_muted));
                            });
                        }
                    }
                    ProjectBrowserRibbonLayer::IfcxVariants => {
                        universal_canvas.ensure_ifcx_variant_baseline(&build_view.bim_bus.project);
                        let var_cnt = universal_canvas.ifcx_variant_set.variants.len();
                        let active_var_id = universal_canvas.ifcx_variant_set.active_variant_id.clone();
                        let variants: Vec<(String, String, String, f64)> = universal_canvas
                            .ifcx_variant_set
                            .variants
                            .iter()
                            .map(|v| (v.id.clone(), v.name.clone(), v.notes.clone(), v.metrics.max_dcr_pct))
                            .collect();
                        Self::ribbon_group(ui, theme, "Actions", |ui| {
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Plus,
                                "+ Capture",
                                false,
                                theme.accent_green,
                                "Capture current BIM as an IFCX variant",
                            )
                            .clicked()
                            {
                                let vname = format!("Option #{var_cnt}");
                                let vid = universal_canvas.capture_ifcx_variant(
                                    &build_view.bim_bus.project,
                                    &vname,
                                    "Captured user design option",
                                );
                                self.push_trace(format!("Captured IFCX variant '{vid}'"), true);
                            }
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Bolt,
                                "+ Research",
                                false,
                                theme.accent_blue,
                                "Generate 5-option structural research variant suite",
                            )
                            .clicked()
                            {
                                let total =
                                    universal_canvas.generate_research_variant_suite(&build_view.bim_bus.project);
                                self.push_trace(format!("Generated {total}-option Variant Suite"), true);
                            }
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Document,
                                "Var .ifcx",
                                false,
                                theme.accent_green,
                                "Export all variants in single .ifcx file",
                            )
                            .clicked()
                            {
                                actions.export_variant_set_ifcx = true;
                            }
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Document,
                                "CSV",
                                false,
                                theme.accent_blue,
                                "Export variant comparison CSV",
                            )
                            .clicked()
                            {
                                actions.export_variant_csv = true;
                            }
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Document,
                                "LaTeX",
                                false,
                                theme.accent_orange,
                                "Export LaTeX booktabs table (.tex)",
                            )
                            .clicked()
                            {
                                actions.export_variant_latex = true;
                            }
                        });
                        Self::ribbon_group(ui, theme, "Variants", |ui| {
                            let mut switch_id: Option<String> = None;
                            for (vid, vname, vnotes, dcr) in variants {
                                let is_act = vid == active_var_id;
                                if Self::ribbon_tool_tile(
                                    ui,
                                    theme,
                                    AppIcon::Cube3D,
                                    &truncate_ribbon_text(&vname, 11),
                                    is_act,
                                    if dcr > 100.0 { theme.accent_red } else { theme.accent_green },
                                    &format!("{vname} (DCR {dcr:.1}%) — {vnotes}"),
                                )
                                .clicked()
                                {
                                    switch_id = Some(vid);
                                }
                            }
                            if let Some(vid) = switch_id {
                                match universal_canvas.switch_ifcx_variant(&vid, &mut build_view.bim_bus) {
                                    Ok(msg) => {
                                        actions.sync_fem_and_earth = true;
                                        self.push_trace(msg, true);
                                    }
                                    Err(err) => self.push_trace(err, false),
                                }
                            }
                        });
                    }
                    ProjectBrowserRibbonLayer::IfcxSweep => {
                        Self::ribbon_group(ui, theme, "Parameter", |ui| {
                            for param in ExperimentSweepParameter::ALL {
                                let active = universal_canvas.experiment_sweep_config.parameter == param;
                                if Self::ribbon_tool_tile(
                                    ui,
                                    theme,
                                    AppIcon::SlidersPanel,
                                    param.short_label(),
                                    active,
                                    theme.accent_blue,
                                    param.label(),
                                )
                                .clicked()
                                {
                                    universal_canvas.experiment_sweep_config.parameter = param;
                                    let (s0, s1) = param.default_range();
                                    universal_canvas.experiment_sweep_config.start_value = s0;
                                    universal_canvas.experiment_sweep_config.end_value = s1;
                                }
                            }
                        });
                        Self::ribbon_group(ui, theme, "Range", |ui| {
                            let cfg = &mut universal_canvas.experiment_sweep_config;
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 4.0;
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new("From:").size(9.0).color(theme.text_muted));
                                    ui.add(DragValue::new(&mut cfg.start_value).range(0.0..=500.0).speed(0.02));
                                    ui.label(RichText::new("To:").size(9.0).color(theme.text_muted));
                                    ui.add(DragValue::new(&mut cfg.end_value).range(0.0..=500.0).speed(0.02));
                                });
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new("Steps:").size(9.0).color(theme.text_muted));
                                    let mut steps = cfg.steps.clamp(2, 12) as u32;
                                    if ui.add(DragValue::new(&mut steps).range(2..=12)).changed() {
                                        cfg.steps = steps as usize;
                                    }
                                });
                            });
                        });
                        Self::ribbon_group(ui, theme, "Run & Export", |ui| {
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Bolt,
                                "Run Sweep",
                                false,
                                theme.accent_green,
                                "Run parametric experiment sweep across active BIM",
                            )
                            .clicked()
                            {
                                let rep = universal_canvas.run_experiment_sweep(&build_view.bim_bus.project);
                                self.push_trace(rep.summary, true);
                            }
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Document,
                                "Sweep .ifcx",
                                false,
                                theme.accent_blue,
                                "Export Experiment Sweep (.ifcx)",
                            )
                            .clicked()
                            {
                                actions.export_sweep_ifcx = true;
                            }
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Document,
                                "CSV",
                                false,
                                theme.accent_blue,
                                "Export Sweep dataset (.csv)",
                            )
                            .clicked()
                            {
                                actions.export_sweep_csv = true;
                            }
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Printer,
                                "Chart .svg",
                                false,
                                theme.accent_green,
                                "Export Sweep vector chart (.svg)",
                            )
                            .clicked()
                            {
                                actions.export_sweep_svg = true;
                            }
                        });
                    }
                    ProjectBrowserRibbonLayer::IfcxQuery => {
                        let mut trigger = false;
                        Self::ribbon_group(ui, theme, "IFCXQL Query", |ui| {
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 4.0;
                                let resp = ui.add(
                                    TextEdit::singleline(&mut self.ifcxql_query_input)
                                        .desired_width(170.0)
                                        .hint_text("class:IfcColumn storey:L1"),
                                );
                                if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                                    trigger = true;
                                }
                                let hit_txt = self
                                    .last_ifcxql_result
                                    .as_ref()
                                    .map(|r| format!("{}/{} hits · {}", r.matched_count, r.total_nodes_scanned, r.document_sha256_prefix))
                                    .unwrap_or_else(|| "Enter query and click Run".to_string());
                                ui.label(RichText::new(truncate_ribbon_text(&hit_txt, 30)).size(8.6).color(theme.accent_blue));
                            });
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Search,
                                "Run Query",
                                false,
                                theme.accent_green,
                                "Execute deterministic IFCXQL query",
                            )
                            .clicked()
                            {
                                trigger = true;
                            }
                        });
                        Self::ribbon_group(ui, theme, "Presets", |ui| {
                            for (lbl, expr) in [
                                ("Columns", "class:IfcColumn"),
                                ("Beams", "class:IfcBeam"),
                                ("Slabs", "class:IfcSlab"),
                                ("Eigen NS", "has:eigengraph"),
                            ] {
                                if Self::ribbon_tool_tile(
                                    ui,
                                    theme,
                                    AppIcon::Layers,
                                    lbl,
                                    self.ifcxql_query_input.trim() == expr,
                                    theme.accent_blue,
                                    expr,
                                )
                                .clicked()
                                {
                                    self.ifcxql_query_input = expr.to_string();
                                    trigger = true;
                                }
                            }
                        });
                        if trigger {
                            if universal_canvas.ifcx_stage_stack.is_empty() {
                                universal_canvas.sync_ifcx_base_layer(&build_view.bim_bus.project);
                            }
                            let doc = universal_canvas
                                .ifcx_stage_stack
                                .export_flattened_document("composed_stage");
                            let filter = crate::core::parse_ifcxql_expression(&self.ifcxql_query_input);
                            let res = doc.query_graph(&filter, &self.ifcxql_query_input);
                            self.push_trace(res.to_summary(), true);
                            self.last_ifcxql_result = Some(res);
                        }
                    }
                    ProjectBrowserRibbonLayer::Vault => {
                        self.project_browser_tab = 3;
                        let status = InternalVault::connection_status();
                        Self::ribbon_group(ui, theme, "Vault", |ui| {
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Folder,
                                if status.connected { "Switch Dir" } else { "Add Dir" },
                                false,
                                theme.accent_blue,
                                "Select local folder for Engineering Vault",
                            )
                            .clicked()
                            {
                                actions.add_vault_folder = true;
                            }
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::SaveDisk,
                                "Save",
                                false,
                                theme.accent_green,
                                "Save current workspace into Engineering Vault",
                            )
                            .clicked()
                            {
                                actions.save_active_to_vault = true;
                            }
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::SlidersPanel,
                                "Path Setup",
                                false,
                                theme.accent_orange,
                                "Open Vault Path & Create New configuration deck",
                            )
                            .clicked()
                            {
                                open_vault_config = true;
                            }
                        });
                        Self::ribbon_group(ui, theme, "Projects", |ui| {
                            if vault_projects.is_empty() {
                                ui.label(
                                    RichText::new("No Vault projects yet")
                                        .size(9.5)
                                        .color(theme.text_muted),
                                );
                            } else {
                                for proj in vault_projects.iter().take(16) {
                                    if Self::ribbon_tool_tile(
                                        ui,
                                        theme,
                                        AppIcon::Building,
                                        &truncate_ribbon_text(&proj.name, 11),
                                        false,
                                        theme.accent_blue,
                                        &format!("Open '{}' onto Earth 3D", proj.name),
                                    )
                                    .clicked()
                                    {
                                        actions.open_vault_project = Some(proj.clone());
                                    }
                                }
                            }
                        });
                    }
                }
            },
        );

        if let Some(nl) = next_layer {
            self.project_browser_ribbon_layer = nl;
        }
        if close_browser {
            self.project_browser_drawer_open = false;
            self.project_browser_ribbon_layer = ProjectBrowserRibbonLayer::Root;
        } else if open_properties {
            self.open_properties_drawer();
        } else if open_vault_config {
            self.toggle_exclusive_drawer("vault");
            self.vault_ribbon_layer = VaultRibbonLayer::PathConfig;
        }
    }

    // -------------------------------------------------------------------------
    // 2. Live Properties & Smart Element Inspector Ribbon Deck (Layer 2 -> Layer 4)
    // -------------------------------------------------------------------------

    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_properties_ribbon_deck(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
        ai_assistant: &mut AiAssistantView,
        members: &[StructuralMember],
        projects: &[ProjectItem],
        db_components: &mut Vec<DatabaseComponent>,
        actions: &mut SpatialHudActions,
        cap_w: f32,
    ) {
        if let Some(target) = self.selected_target {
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
        }

        if ui.ctx().input(|i| i.key_pressed(egui::Key::Escape)) {
            if let Some(parent) = self.properties_ribbon_layer.parent() {
                self.properties_ribbon_layer = parent;
            } else {
                self.properties_drawer_open = false;
                self.selected_target = None;
                self.popup_pinned = false;
                universal_canvas.highlighted_bim_element = None;
                universal_canvas.last_picked_earth_lat_lon = None;
                self.properties_ribbon_layer = PropertiesRibbonLayer::Root;
            }
            return;
        }

        let target_meta = self.selected_target.map(|t| {
            let (title, sub, icon) = Self::describe_target(t, &build_view.bim_bus.project);
            if matches!(t, SmartSelectionTarget::EarthSite { .. })
                && universal_canvas.earth_osm_cache.selected_way_id.is_some()
            {
                ("OSM Building".to_string(), sub, AppIcon::Building)
            } else {
                (title, sub, icon)
            }
        });
        let target_title_ref = target_meta.as_ref().map(|(t, _, _)| t.as_str());
        let target_icon = target_meta.as_ref().map(|(_, _, icon)| *icon);

        let deck_w = cap_w.max(165.0);
        let layer = self.properties_ribbon_layer.clone();
        let hdr = Self::render_ribbon_deck_row_a_header(
            ui,
            theme,
            deck_w,
            layer.header_icon(target_icon),
            &layer.breadcrumb_title(target_title_ref),
            "Return to previous Properties layer or main Toolbox (Esc)",
            "Close Properties & clear selection (Esc)",
            false,
        );
        if hdr.back_clicked {
            if let Some(parent) = layer.parent() {
                self.properties_ribbon_layer = parent;
            } else {
                self.properties_drawer_open = false;
                self.selected_target = None;
                self.popup_pinned = false;
                universal_canvas.highlighted_bim_element = None;
                universal_canvas.last_picked_earth_lat_lon = None;
                universal_canvas.earth_osm_cache.clear_selection();
                self.properties_ribbon_layer = PropertiesRibbonLayer::Root;
            }
            return;
        }
        if hdr.done_clicked {
            self.properties_drawer_open = false;
            self.selected_target = None;
            self.popup_pinned = false;
            universal_canvas.highlighted_bim_element = None;
            universal_canvas.last_picked_earth_lat_lon = None;
            universal_canvas.earth_osm_cache.clear_selection();
            self.properties_ribbon_layer = PropertiesRibbonLayer::Root;
            return;
        }
        if hdr.minimize_clicked {
            self.collapse_dynamic_island();
            return;
        }
        if hdr.settings_clicked {
            actions.open_settings = true;
            return;
        }

        let mut next_layer: Option<PropertiesRibbonLayer> = None;
        let mut open_browser = false;
        let mut clear_selection = false;

        Self::render_ribbon_tray_frame(
            ui,
            theme,
            deck_w,
            106.0,
            ("layer2_properties_ribbon", &layer, self.selected_target.is_some()),
            |ui| {
                match self.selected_target {
                    None => {
                        self.render_project_properties_ribbon_groups(
                            ui,
                            theme,
                            &layer,
                            universal_canvas,
                            build_view,
                            actions,
                            &mut next_layer,
                            &mut open_browser,
                            &mut clear_selection,
                        );
                    }
                    Some(SmartSelectionTarget::EarthSite { lat, lon }) => {
                        self.render_earth_site_ribbon_groups(
                            ui,
                            theme,
                            lat,
                            lon,
                            universal_canvas,
                            build_view,
                            actions,
                            &mut clear_selection,
                        );
                    }
                    Some(SmartSelectionTarget::SketchEntity(eid)) => {
                        self.render_sketch_entity_ribbon_groups(
                            ui,
                            theme,
                            eid,
                            universal_canvas,
                            build_view,
                            actions,
                            &mut clear_selection,
                        );
                    }
                    Some(target) => {
                        self.render_bim_element_properties_ribbon_groups(
                            ui,
                            theme,
                            target,
                            &layer,
                            universal_canvas,
                            build_view,
                            ai_assistant,
                            members,
                            projects,
                            db_components,
                            actions,
                            &mut next_layer,
                            &mut open_browser,
                            &mut clear_selection,
                        );
                    }
                }
            },
        );

        if let Some(nl) = next_layer {
            self.properties_ribbon_layer = nl;
        }
        if clear_selection {
            self.selected_target = None;
            self.popup_pinned = false;
            self.properties_drawer_open = false;
            self.properties_ribbon_layer = PropertiesRibbonLayer::Root;
            universal_canvas.highlighted_bim_element = None;
            universal_canvas.last_picked_earth_lat_lon = None;
            universal_canvas.earth_osm_cache.clear_selection();
        } else if open_browser {
            self.open_project_browser_drawer(self.project_browser_tab);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn render_project_properties_ribbon_groups(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        layer: &PropertiesRibbonLayer,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
        actions: &mut SpatialHudActions,
        next_layer: &mut Option<PropertiesRibbonLayer>,
        open_browser: &mut bool,
        clear_selection: &mut bool,
    ) {
        match layer {
            PropertiesRibbonLayer::VisualLens => {
                Self::ribbon_group(ui, theme, "Structural Lenses", |ui| {
                    for (lens, lbl, icon) in [
                        (SpatialLens::Clean, "Clean BIM", AppIcon::Cube3D),
                        (SpatialLens::DcrHeatmap, "DCR%", AppIcon::ChartBar),
                        (SpatialLens::EigenGateRedundancy, "EigenGate", AppIcon::Shield),
                        (SpatialLens::AxialForce, "Axial NFD", AppIcon::Pulse),
                        (SpatialLens::ShearForce, "Shear SFD", AppIcon::Pulse),
                        (SpatialLens::BendingMoment, "Moment", AppIcon::ChartLine),
                        (SpatialLens::DeformedShape, "Deformed", AppIcon::NodesGraph),
                        (SpatialLens::ModalVibration, "Modal", AppIcon::Pulse),
                        (SpatialLens::Erection4D, "4D Build", AppIcon::Clock),
                    ] {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            icon,
                            lbl,
                            self.active_lens == lens,
                            theme.accent_blue,
                            &format!("Switch 3D viewport lens to {}", lens.label()),
                        )
                        .clicked()
                        {
                            self.apply_lens_to_views(lens, build_view, universal_canvas);
                        }
                    }
                });
            }
            PropertiesRibbonLayer::SectionAndView => {
                Self::ribbon_group(ui, theme, "Section & View", |ui| {
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::SectionCut,
                        "Section Box",
                        universal_canvas.section_box.enabled,
                        theme.accent_orange,
                        "Toggle hardware WebGPU 3D Section Box",
                    )
                    .clicked()
                    {
                        universal_canvas.toggle_section_box(&build_view.bim_bus.project);
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Building,
                        "Level Cut",
                        universal_canvas.section_box.level_cut_mode,
                        theme.accent_blue,
                        "Toggle horizontal Level Cut synchronized with active Story",
                    )
                    .clicked()
                    {
                        let next_on = !universal_canvas.section_box.level_cut_mode;
                        universal_canvas.section_box.level_cut_mode = next_on;
                        if next_on {
                            universal_canvas
                                .section_box
                                .apply_level_cut(&build_view.bim_bus.project, self.active_story_idx);
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Layers,
                        "X-Ray",
                        universal_canvas.concrete_xray_mode,
                        theme.accent_blue,
                        "Toggle Concrete X-Ray Rebar Cage View",
                    )
                    .clicked()
                    {
                        universal_canvas.concrete_xray_mode = !universal_canvas.concrete_xray_mode;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Sun,
                        "Shadows",
                        universal_canvas.hardware_shadows_enabled,
                        theme.accent_orange,
                        "Toggle 2048px PCF Soft Self-Shadows",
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
                    }
                });
            }
            PropertiesRibbonLayer::ActiveStory => {
                let mut sorted_levels = build_view.bim_bus.project.levels.clone();
                sorted_levels.sort_by(|a, b| a.elevation_mm.total_cmp(&b.elevation_mm));
                Self::ribbon_group(ui, theme, "Story Levels", |ui| {
                    for (idx, lvl) in sorted_levels.iter().enumerate() {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Building,
                            &truncate_ribbon_text(&lvl.name, 11),
                            idx == self.active_story_idx,
                            theme.accent_blue,
                            &format!("{} ({:.2} m)", lvl.name, lvl.elevation_mm * 0.001),
                        )
                        .clicked()
                        {
                            self.active_story_idx = idx;
                            if universal_canvas.section_box.level_cut_mode {
                                universal_canvas
                                    .section_box
                                    .apply_level_cut(&build_view.bim_bus.project, idx);
                            }
                        }
                    }
                });
            }
            PropertiesRibbonLayer::SiteOrigin => {
                let (mut lat, mut lon) = universal_canvas.ground_origin_lat_lon;
                let site = compute_site_environmental_coupling(lat, lon, &universal_canvas.earth_world);
                Self::ribbon_group(ui, theme, "WGS-84 Origin", |ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 4.0;
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Lat:").size(9.0).color(theme.text_muted));
                            if ui.add(DragValue::new(&mut lat).range(-85.0..=85.0).speed(0.001)).changed() {
                                universal_canvas.ground_origin_lat_lon.0 = lat;
                            }
                            ui.label(RichText::new("Lon:").size(9.0).color(theme.text_muted));
                            if ui.add(DragValue::new(&mut lon).range(-180.0..=180.0).speed(0.001)).changed() {
                                universal_canvas.ground_origin_lat_lon.1 = lon;
                            }
                        });
                        ui.label(
                            RichText::new(format!(
                                "Ss {:.2}g · Wind {:.0}m/s · {}",
                                site.seismic_pga_ss_g, site.design_wind_ms, site.recommended_soil_class
                            ))
                            .size(8.8)
                            .color(theme.accent_orange),
                        );
                    });
                });
                Self::ribbon_group(ui, theme, "Actions", |ui| {
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Bolt,
                        "Sync Seismic",
                        false,
                        theme.accent_orange,
                        "Apply local Earth site Ss/S1 & wind speed to FEM",
                    )
                    .clicked()
                    {
                        universal_canvas.ground_origin_anchored = true;
                        actions.apply_site_seismic = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::ZoomFit,
                        "Focus Site",
                        false,
                        theme.accent_blue,
                        "Fly camera directly to ground origin",
                    )
                    .clicked()
                    {
                        universal_canvas.earth_world.start_fly_to(
                            &universal_canvas.world_map,
                            universal_canvas.ground_origin_lat_lon.0,
                            universal_canvas.ground_origin_lat_lon.1,
                            18.0,
                            "Site Origin",
                        );
                        actions.fit_camera = true;
                    }
                });
            }
            _ => {
                Self::ribbon_group(ui, theme, "Project", |ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 4.0;
                        ui.add(
                            TextEdit::singleline(&mut build_view.bim_bus.project.project_name)
                                .desired_width(175.0)
                                .hint_text("Project title"),
                        );
                        let p = &build_view.bim_bus.project;
                        ui.label(
                            RichText::new(format!(
                                "{}C · {}B · {}W · {}S · {}F",
                                p.columns.len(),
                                p.runs.len(),
                                p.walls.len(),
                                p.slabs.len(),
                                p.footings.len(),
                            ))
                            .size(8.8)
                            .monospace()
                            .color(theme.text_muted),
                        );
                    });
                });
                Self::ribbon_group(ui, theme, "Inspect", |ui| {
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Cube3D,
                        "Visual Lens",
                        self.active_lens != SpatialLens::Clean,
                        theme.accent_blue,
                        "Open Layer 3: Structural & Lifecycle Visualization Lenses",
                    )
                    .clicked()
                    {
                        *next_layer = Some(PropertiesRibbonLayer::VisualLens);
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::SectionCut,
                        "Section&View",
                        universal_canvas.section_box.enabled,
                        theme.accent_orange,
                        "Open Layer 3: Section Box, Level Cut, X-Ray & Shadows",
                    )
                    .clicked()
                    {
                        *next_layer = Some(PropertiesRibbonLayer::SectionAndView);
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Building,
                        "Story",
                        false,
                        theme.accent_green,
                        "Open Layer 3: Active Story Levels",
                    )
                    .clicked()
                    {
                        *next_layer = Some(PropertiesRibbonLayer::ActiveStory);
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Globe,
                        "Site WGS84",
                        universal_canvas.ground_origin_anchored,
                        theme.accent_blue,
                        "Open Layer 3: Geographic WGS-84 Origin & Hazard Coupling",
                    )
                    .clicked()
                    {
                        *next_layer = Some(PropertiesRibbonLayer::SiteOrigin);
                    }
                });
                Self::ribbon_group(ui, theme, "Navigate", |ui| {
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Layers,
                        "Browser",
                        false,
                        theme.accent_blue,
                        "Switch to Project Browser Ribbon Deck",
                    )
                    .clicked()
                    {
                        *open_browser = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Close,
                        "Done",
                        false,
                        theme.text_secondary,
                        "Close Properties (Esc)",
                    )
                    .clicked()
                    {
                        *clear_selection = true;
                    }
                });
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn render_earth_site_ribbon_groups(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        lat: f64,
        lon: f64,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
        actions: &mut SpatialHudActions,
        clear_selection: &mut bool,
    ) {
        let selected_osm = universal_canvas
            .earth_osm_cache
            .selected_way_id
            .and_then(|id| universal_canvas.earth_osm_cache.building_by_way_id(id));
        if let Some(bldg) = selected_osm {
            Self::ribbon_group(ui, theme, "OSM Building", |ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(
                        RichText::new(truncate_ribbon_text(&bldg.name, 24))
                            .size(9.4)
                            .strong()
                            .color(theme.accent_blue),
                    );
                    ui.label(
                        RichText::new(format!(
                            "{} · {}F ({:.1}m)",
                            truncate_ribbon_text(&bldg.typology, 14),
                            bldg.levels,
                            bldg.height_m
                        ))
                        .size(8.6)
                        .color(theme.text_secondary),
                    );
                    ui.label(
                        RichText::new(format!(
                            "{:.0} m² · {} · #{}",
                            bldg.footprint_area_m2,
                            bldg.roof_shape.label(),
                            bldg.way_id
                        ))
                        .size(8.3)
                        .monospace()
                        .color(theme.text_muted),
                    );
                });
                if Self::ribbon_tool_tile(
                    ui,
                    theme,
                    AppIcon::Target,
                    "Redevelop",
                    false,
                    theme.accent_green,
                    "Convert this OSM building footprint into an active redevelopment parcel (3 m GSB)",
                )
                .clicked()
                {
                    if let Some(msg) = universal_canvas.redevelop_selected_osm_building(3.0) {
                        self.push_trace(msg, true);
                    }
                }
                if Self::ribbon_tool_tile(
                    ui,
                    theme,
                    AppIcon::Building,
                    "Frame Lot",
                    false,
                    theme.accent_blue,
                    "Redevelop this OSM footprint and generate a site-fitted 3-story RC frame",
                )
                .clicked()
                {
                    if let Some(msg) = universal_canvas.redevelop_selected_osm_building(3.0) {
                        self.push_trace(msg, true);
                        if let Some(ref parcel) = universal_canvas.active_site_parcel {
                            let bim =
                                crate::core::gis::build_site_fitted_bim_project(parcel, 3, 6.0, 3.6);
                            build_view.bim_bus = crate::core::BimCommandBus::from_project(bim);
                            actions.sync_fem_and_earth = true;
                            actions.fit_camera = true;
                            self.push_trace(
                                format!("Generated 3-story site-fitted RC frame on {}", parcel.name),
                                true,
                            );
                        }
                    }
                }
                if Self::ribbon_tool_tile(
                    ui,
                    theme,
                    AppIcon::Trash,
                    "Hide Bldg",
                    false,
                    theme.accent_orange,
                    "Suppress this OSM building footprint from the 3D scene",
                )
                .clicked()
                {
                    let _ = universal_canvas
                        .earth_osm_cache
                        .suppress_way_ids(&[bldg.way_id]);
                    universal_canvas.earth_osm_cache.clear_selection();
                    self.push_trace(format!("Hidden OSM building #{}", bldg.way_id), true);
                }
            });
        }
        let picked = compute_site_environmental_coupling(lat, lon, &universal_canvas.earth_world);
        Self::ribbon_group(ui, theme, "Site Telemetry", |ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 3.0;
                ui.label(
                    RichText::new(format!(
                        "Elev {:+.1}m · Ss {:.2}g / S1 {:.2}g",
                        picked.elevation_m, picked.seismic_pga_ss_g, picked.seismic_pga_s1_g
                    ))
                    .size(9.4)
                    .strong()
                    .color(theme.accent_orange),
                );
                ui.label(
                    RichText::new(format!(
                        "Wind {:.0}m/s · Flood {:.0}% · {}",
                        picked.design_wind_ms,
                        picked.flood_risk_index * 100.0,
                        picked.recommended_soil_class
                    ))
                    .size(8.8)
                    .color(theme.text_secondary),
                );
            });
        });
        Self::ribbon_group(ui, theme, "Site Actions", |ui| {
            if Self::ribbon_tool_tile(
                ui,
                theme,
                AppIcon::MapPin,
                "Anchor",
                false,
                theme.accent_blue,
                "Anchor BIM Origin to these coordinates",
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
            if Self::ribbon_tool_tile(
                ui,
                theme,
                AppIcon::Column,
                "Build Here",
                false,
                theme.accent_green,
                "Anchor Earth origin and enter Column build tool",
            )
            .clicked()
            {
                universal_canvas.ground_origin_lat_lon = (lat, lon);
                universal_canvas.ground_origin_anchored = true;
                let _ = SpatialManualTool::Column.apply(self, universal_canvas, build_view);
                actions.anchor_and_build_site = Some((lat, lon));
            }
            if Self::ribbon_tool_tile(
                ui,
                theme,
                AppIcon::Grid,
                "3x2 Portal",
                false,
                theme.accent_orange,
                "Synthesize a 2-story 3x2 portal frame directly on this site",
            )
            .clicked()
            {
                universal_canvas.ground_origin_lat_lon = (lat, lon);
                universal_canvas.ground_origin_anchored = true;
                if let Ok(msg) = build_view
                    .bim_bus
                    .execute_natural_language("portal 3x2 @6m 2floors")
                {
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
                && Self::ribbon_tool_tile(
                    ui,
                    theme,
                    AppIcon::ZoomFit,
                    "Focus Bldg",
                    false,
                    theme.accent_blue,
                    "Fly camera onto active structure",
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
            }
            if Self::ribbon_tool_tile(
                ui,
                theme,
                AppIcon::Bolt,
                "Sync Seismic",
                false,
                theme.accent_orange,
                "Sync site seismic Ss/S1 & wind speed into FEM",
            )
            .clicked()
            {
                universal_canvas.ground_origin_lat_lon = (lat, lon);
                universal_canvas.ground_origin_anchored = true;
                actions.apply_site_seismic = true;
            }
            if !universal_canvas.earth_osm_cache.suppressed_way_ids.is_empty()
                && Self::ribbon_tool_tile(
                    ui,
                    theme,
                    AppIcon::Undo,
                    "Restore OSM",
                    false,
                    theme.accent_blue,
                    "Restore all hidden/suppressed 3D OSM buildings",
                )
                .clicked()
            {
                let restored = universal_canvas.earth_osm_cache.restore_all_suppressed();
                self.push_trace(format!("Restored {restored} suppressed OSM building(s)"), true);
            }
            if Self::ribbon_tool_tile(
                ui,
                theme,
                AppIcon::Close,
                "Clear",
                false,
                theme.text_secondary,
                "Dismiss Earth Site selection",
            )
            .clicked()
            {
                *clear_selection = true;
            }
        });
    }

    fn render_sketch_entity_ribbon_groups(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        eid: usize,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
        actions: &mut SpatialHudActions,
        clear_selection: &mut bool,
    ) {
        let cur_layer = universal_canvas
            .entities
            .iter()
            .find(|e| e.id == eid)
            .map(|e| {
                if e.layer_id.trim().is_empty() {
                    "0-Sketch".to_string()
                } else {
                    e.layer_id.trim().to_string()
                }
            })
            .unwrap_or_else(|| "0-Sketch".to_string());
        Self::ribbon_group(ui, theme, "2D CAD Style", |ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Stroke px:").size(9.0).color(theme.text_muted));
                    ui.add(DragValue::new(&mut self.sketch_edit_width).range(0.8..=12.0).speed(0.1));
                });
                ui.label(
                    RichText::new(format!("Layer: {cur_layer}"))
                        .size(8.8)
                        .color(theme.accent_green),
                );
            });
            if Self::ribbon_tool_tile(
                ui,
                theme,
                AppIcon::CheckCircle,
                "Apply",
                false,
                theme.accent_green,
                "Apply updated stroke color & width",
            )
            .clicked()
                && universal_canvas.update_entity_style(eid, self.sketch_edit_color, self.sketch_edit_width)
            {
                self.push_trace(format!("Updated 2D CAD #{eid}"), true);
            }
            if Self::ribbon_tool_tile(
                ui,
                theme,
                AppIcon::Palette,
                "Color",
                false,
                theme.accent_blue,
                "Cycle 2D stroke accent color",
            )
            .clicked()
            {
                self.sketch_edit_color = match self.sketch_edit_color {
                    [59, 130, 246] => [16, 185, 129],
                    [16, 185, 129] => [249, 115, 22],
                    [249, 115, 22] => [168, 85, 247],
                    _ => [59, 130, 246],
                };
                let _ = universal_canvas.update_entity_style(eid, self.sketch_edit_color, self.sketch_edit_width);
            }
        });
        Self::ribbon_group(ui, theme, "Actions", |ui| {
            if Self::ribbon_tool_tile(
                ui,
                theme,
                AppIcon::Building,
                "To BIM",
                false,
                theme.accent_blue,
                "Promote selected 2D CAD boundary to 3D BIM",
            )
            .clicked()
            {
                let (w, r, s) = universal_canvas.promote_selection_to_bim(&mut build_view.bim_bus.project);
                if w + r + s > 0 {
                    actions.sync_fem_and_earth = true;
                    self.push_trace(format!("Promoted +{w}W +{r}B +{s}S to BIM"), true);
                }
            }
            if Self::ribbon_tool_tile(
                ui,
                theme,
                AppIcon::Trash,
                "Delete",
                false,
                theme.accent_red,
                "Delete 2D CAD entity (Undoable)",
            )
            .clicked()
                && universal_canvas.delete_entity_by_id(eid)
            {
                *clear_selection = true;
                self.push_trace(format!("Deleted 2D CAD #{eid}"), true);
            }
            if Self::ribbon_tool_tile(
                ui,
                theme,
                AppIcon::Close,
                "Clear",
                false,
                theme.text_secondary,
                "Clear selection",
            )
            .clicked()
            {
                *clear_selection = true;
            }
        });
    }

    #[allow(clippy::too_many_arguments)]
    fn render_bim_element_properties_ribbon_groups(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        target: SmartSelectionTarget,
        layer: &PropertiesRibbonLayer,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
        ai_assistant: &mut AiAssistantView,
        members: &[StructuralMember],
        projects: &[ProjectItem],
        db_components: &mut Vec<DatabaseComponent>,
        actions: &mut SpatialHudActions,
        next_layer: &mut Option<PropertiesRibbonLayer>,
        open_browser: &mut bool,
        clear_selection: &mut bool,
    ) {
        let (elem_title, _, _) = Self::describe_target(target, &build_view.bim_bus.project);
        let (kind_opt, elem_id) = match target {
            SmartSelectionTarget::Column(id) => (Some(BimElementKind::Column), id),
            SmartSelectionTarget::Beam(id) => (Some(BimElementKind::Run), id),
            SmartSelectionTarget::Wall(id) => (Some(BimElementKind::Wall), id),
            SmartSelectionTarget::Slab(id) => (Some(BimElementKind::Slab), id),
            SmartSelectionTarget::Footing(id) => (Some(BimElementKind::Footing), id),
            _ => (None, 0),
        };
        let is_locked = kind_opt
            .is_some_and(|k| universal_canvas.visibility_graphics.bim.is_bim_kind_locked(k));
        let fem_id = kind_opt.and_then(|k| {
            universal_canvas
                .earth_fem_cache
                .fem_id(k, elem_id)
                .or_else(|| build_view.bim_bus.project.fem_id_for_bim_element(k, elem_id))
        });
        let fem_member = fem_id.and_then(|fid| members.iter().find(|m| m.id == fid));

        match layer {
            PropertiesRibbonLayer::ElementGeometry => {
                if is_locked {
                    Self::ribbon_group(ui, theme, "Category Locked", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Unlock,
                            "Unlock",
                            false,
                            theme.accent_orange,
                            "Unlock BIM category in Layers / VG",
                        )
                        .clicked()
                        {
                            if let Some(k) = kind_opt {
                                universal_canvas.visibility_graphics.bim.set_bim_kind_locked(k, false);
                            }
                        }
                    });
                } else {
                    Self::ribbon_group(ui, theme, "Parameters (mm)", |ui| {
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 4.0;
                            match target {
                                SmartSelectionTarget::Column(_) | SmartSelectionTarget::Beam(_) => {
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new("b:").size(9.0).color(theme.text_muted));
                                        ui.add(DragValue::new(&mut self.edit_width_mm).range(100.0..=2500.0).speed(10.0));
                                        ui.label(RichText::new("h:").size(9.0).color(theme.text_muted));
                                        ui.add(DragValue::new(&mut self.edit_depth_mm).range(100.0..=3000.0).speed(10.0));
                                    });
                                    if matches!(target, SmartSelectionTarget::Column(_)) {
                                        ui.horizontal(|ui| {
                                            ui.label(RichText::new("Rot°:").size(9.0).color(theme.text_muted));
                                            ui.add(DragValue::new(&mut self.edit_rot_deg).range(-180.0..=180.0).speed(1.0));
                                        });
                                    } else {
                                        ui.label(RichText::new("Beam/Run section").size(8.6).color(theme.text_muted));
                                    }
                                }
                                SmartSelectionTarget::Wall(_) => {
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new("Thick:").size(9.0).color(theme.text_muted));
                                        ui.add(DragValue::new(&mut self.edit_thickness_mm).range(80.0..=1500.0).speed(10.0));
                                    });
                                    ui.checkbox(&mut self.edit_is_structural, "Shear Wall");
                                }
                                SmartSelectionTarget::Footing(_) => {
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new("B:").size(9.0).color(theme.text_muted));
                                        ui.add(DragValue::new(&mut self.edit_width_mm).range(600.0..=6000.0).speed(50.0));
                                        ui.label(RichText::new("L:").size(9.0).color(theme.text_muted));
                                        ui.add(DragValue::new(&mut self.edit_length_mm).range(600.0..=6000.0).speed(50.0));
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new("h:").size(9.0).color(theme.text_muted));
                                        ui.add(DragValue::new(&mut self.edit_thickness_mm).range(250.0..=2000.0).speed(25.0));
                                    });
                                }
                                SmartSelectionTarget::Slab(_) => {
                                    ui.label(RichText::new("Slab geometry synced via Level/Story").size(9.0).color(theme.text_muted));
                                }
                                _ => {}
                            }
                        });
                    });
                    Self::ribbon_group(ui, theme, "Modify", |ui| {
                        if !matches!(target, SmartSelectionTarget::Slab(_))
                            && Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::CheckCircle,
                                "Apply",
                                false,
                                theme.accent_blue,
                                "Commit section resize command (Undoable)",
                            )
                            .clicked()
                        {
                            self.apply_bim_element_resize(target, build_view, actions);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Wrench,
                            "Auto-Size",
                            false,
                            theme.accent_green,
                            "Auto-size selected member to target DCR <= 85%",
                        )
                        .clicked()
                            && self.auto_size_selected_element(build_view).is_ok()
                        {
                            actions.sync_fem_and_earth = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Trash,
                            "Delete",
                            false,
                            theme.accent_red,
                            "Delete element (Undoable)",
                        )
                        .clicked()
                        {
                            if let Ok(msg) = build_view.bim_bus.execute(BimCommand::DeleteElement {
                                element_id: elem_id,
                            }) {
                                actions.sync_fem_and_earth = true;
                                *clear_selection = true;
                                self.push_trace(msg, true);
                            }
                        }
                    });
                }
            }
            PropertiesRibbonLayer::ElementCalculations => {
                Self::ribbon_group(ui, theme, "FEM & EigenGate", |ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 3.0;
                        let util = fem_member.map(|m| m.utilization * 100.0).unwrap_or(28.0);
                        let eg = fem_member.map(|m| m.eigengate).unwrap_or(0.90);
                        let pu = fem_member.map(|m| m.force_kn).unwrap_or(0.0);
                        let mu = fem_member.map(|m| m.moment_my_knm).unwrap_or(0.0);
                        ui.label(
                            RichText::new(format!("DCR {util:.1}% · EigenGate {eg:.3}"))
                                .size(9.5)
                                .strong()
                                .color(if util > 85.0 { theme.accent_red } else { theme.accent_green }),
                        );
                        ui.label(
                            RichText::new(format!("Pu {pu:.1} kN · My {mu:.1} kNm"))
                                .size(8.8)
                                .monospace()
                                .color(theme.text_secondary),
                        );
                    });
                });
                Self::ribbon_group(ui, theme, "Verify & Lenses", |ui| {
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Wrench,
                        "Auto-Repair",
                        false,
                        theme.accent_green,
                        "Run EigenGate Auto-Repair across critical members",
                    )
                    .clicked()
                    {
                        actions.run_auto_repair = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::ChartBar,
                        "DCR Lens",
                        self.active_lens == SpatialLens::DcrHeatmap,
                        theme.accent_blue,
                        "Switch 3D viewport to DCR Utilization heatmap",
                    )
                    .clicked()
                    {
                        self.apply_lens_to_views(SpatialLens::DcrHeatmap, build_view, universal_canvas);
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::ChartLine,
                        "Moment",
                        self.active_lens == SpatialLens::BendingMoment,
                        theme.accent_orange,
                        "Switch 3D viewport to Bending Moment BMD",
                    )
                    .clicked()
                    {
                        self.apply_lens_to_views(SpatialLens::BendingMoment, build_view, universal_canvas);
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::NodesGraph,
                        "Deformed",
                        self.active_lens == SpatialLens::DeformedShape,
                        theme.accent_blue,
                        "Switch 3D viewport to Deformed 6-DOF Shape",
                    )
                    .clicked()
                    {
                        self.apply_lens_to_views(SpatialLens::DeformedShape, build_view, universal_canvas);
                    }
                });
            }
            PropertiesRibbonLayer::ElementLifecycle => {
                Self::ribbon_group(ui, theme, "5D Cost & 6D LCA", |ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 3.0;
                        let vol_m3 = match target {
                            SmartSelectionTarget::Column(id) => build_view
                                .bim_bus
                                .project
                                .columns
                                .iter()
                                .find(|c| c.id == id)
                                .map(|c| {
                                    let h = (build_view.bim_bus.project.level_elevation(c.top_level_id)
                                        - build_view.bim_bus.project.level_elevation(c.base_level_id))
                                    .abs()
                                        * 0.001;
                                    h * (c.width_mm * 0.001) * (c.depth_mm * 0.001)
                                })
                                .unwrap_or(0.5),
                            SmartSelectionTarget::Beam(id) => build_view
                                .bim_bus
                                .project
                                .runs
                                .iter()
                                .find(|r| r.id == id)
                                .map(|r| (r.start.dist(r.end) * 0.001) * (r.width_mm * 0.001) * (r.depth_mm * 0.001))
                                .unwrap_or(0.6),
                            SmartSelectionTarget::Footing(id) => build_view
                                .bim_bus
                                .project
                                .footings
                                .iter()
                                .find(|f| f.id == id)
                                .map(|f| (f.width_mm * 0.001) * (f.length_mm * 0.001) * (f.thickness_mm * 0.001))
                                .unwrap_or(0.9),
                            _ => 1.2,
                        };
                        let rebar_kg = vol_m3 * 125.0;
                        let co2_kg = vol_m3 * 335.0 + rebar_kg * 1.15;
                        ui.label(
                            RichText::new(format!("Vol {vol_m3:.2} m³ · Rebar {rebar_kg:.0} kg"))
                                .size(9.4)
                                .strong()
                                .color(theme.text_primary),
                        );
                        ui.label(
                            RichText::new(format!("Embodied Carbon {co2_kg:.0} kgCO2e"))
                                .size(8.8)
                                .color(theme.accent_green),
                        );
                    });
                });
                Self::ribbon_group(ui, theme, "Studios", |ui| {
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Clock,
                        "4D/5D/6D",
                        false,
                        theme.accent_blue,
                        "Open 4D/5D/6D Construction & LCA Studio",
                    )
                    .clicked()
                    {
                        self.open_construction_lca_drawer(0);
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Printer,
                        "Binder",
                        false,
                        theme.accent_green,
                        "Export Unified Multi-Sheet Dossier Binder",
                    )
                    .clicked()
                    {
                        actions.export_unified_dossier_binder = true;
                    }
                });
            }
            PropertiesRibbonLayer::ElementAskAi => {
                Self::ribbon_group(ui, theme, "EigenAI Actions", |ui| {
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Target,
                        "Attach @",
                        false,
                        theme.accent_blue,
                        &format!("Attach @{elem_title} to Dynamic Island AI Context"),
                    )
                    .clicked()
                    {
                        self.attach_context(AiContextAttachment::SelectedElement);
                        self.command_bar_expanded = true;
                        self.request_focus_command = true;
                    }
                    for (lbl, query) in [
                        ("Audit DCR", format!("screen eigengate and p-m-v interaction for @{elem_title}")),
                        ("Check N-1", format!("n-2 cascading disruption check around @{elem_title}")),
                        ("Optimize", "recommend eigengate bracing".to_string()),
                    ] {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Sparkles,
                            lbl,
                            false,
                            theme.accent_orange,
                            &query,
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
                            self.push_trace(format!("EigenAI audited @{elem_title}"), true);
                        }
                    }
                });
            }
            _ => {
                // Root layer for selected BIM element
                Self::ribbon_group(ui, theme, "Inspect", |ui| {
                    for (lbl, icon, next) in [
                        ("Geometry", AppIcon::RulerSquare, PropertiesRibbonLayer::ElementGeometry),
                        ("Calc", AppIcon::ChartLine, PropertiesRibbonLayer::ElementCalculations),
                        ("5D / 6D", AppIcon::Coins, PropertiesRibbonLayer::ElementLifecycle),
                        ("Ask AI", AppIcon::Sparkles, PropertiesRibbonLayer::ElementAskAi),
                    ] {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            icon,
                            lbl,
                            false,
                            theme.accent_blue,
                            &format!("Open Layer 3: {elem_title} · {lbl}"),
                        )
                        .clicked()
                        {
                            *next_layer = Some(next);
                        }
                    }
                });
                Self::ribbon_group(ui, theme, "Quick Edit", |ui| {
                    if is_locked {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Unlock,
                            "Unlock",
                            false,
                            theme.accent_orange,
                            "Category locked in Layers/VG — click to unlock",
                        )
                        .clicked()
                        {
                            if let Some(k) = kind_opt {
                                universal_canvas.visibility_graphics.bim.set_bim_kind_locked(k, false);
                            }
                        }
                    } else {
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 4.0;
                            match target {
                                SmartSelectionTarget::Column(_) | SmartSelectionTarget::Beam(_) => {
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new("b:").size(9.0).color(theme.text_muted));
                                        ui.add(DragValue::new(&mut self.edit_width_mm).range(100.0..=2500.0).speed(10.0));
                                        ui.label(RichText::new("h:").size(9.0).color(theme.text_muted));
                                        ui.add(DragValue::new(&mut self.edit_depth_mm).range(100.0..=3000.0).speed(10.0));
                                    });
                                    ui.label(RichText::new("Section mm").size(8.6).color(theme.text_muted));
                                }
                                SmartSelectionTarget::Wall(_) => {
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new("t:").size(9.0).color(theme.text_muted));
                                        ui.add(DragValue::new(&mut self.edit_thickness_mm).range(80.0..=1500.0).speed(10.0));
                                    });
                                    ui.checkbox(&mut self.edit_is_structural, "Structural");
                                }
                                SmartSelectionTarget::Footing(_) => {
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new("B:").size(9.0).color(theme.text_muted));
                                        ui.add(DragValue::new(&mut self.edit_width_mm).range(600.0..=6000.0).speed(50.0));
                                        ui.label(RichText::new("h:").size(9.0).color(theme.text_muted));
                                        ui.add(DragValue::new(&mut self.edit_thickness_mm).range(250.0..=2000.0).speed(25.0));
                                    });
                                    ui.label(RichText::new("Footing mm").size(8.6).color(theme.text_muted));
                                }
                                SmartSelectionTarget::Slab(_) => {
                                    ui.label(RichText::new("Selected Slab").size(9.2).color(theme.text_primary));
                                }
                                _ => {}
                            }
                        });
                        if !matches!(target, SmartSelectionTarget::Slab(_))
                            && Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::CheckCircle,
                                "Apply",
                                false,
                                theme.accent_green,
                                "Apply dimension change (Undoable)",
                            )
                            .clicked()
                        {
                            self.apply_bim_element_resize(target, build_view, actions);
                        }
                    }
                });
                Self::ribbon_group(ui, theme, "Selection", |ui| {
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::MapPin,
                        if self.popup_pinned { "Pinned" } else { "Pin" },
                        self.popup_pinned,
                        theme.accent_blue,
                        "Pin Properties inspector across canvas clicks",
                    )
                    .clicked()
                    {
                        self.popup_pinned = !self.popup_pinned;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Layers,
                        "Browser",
                        false,
                        theme.accent_blue,
                        "Switch to Project Browser Ribbon Deck",
                    )
                    .clicked()
                    {
                        *open_browser = true;
                    }
                    if !is_locked
                        && Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Trash,
                            "Delete",
                            false,
                            theme.accent_red,
                            "Delete selected element (Undoable)",
                        )
                        .clicked()
                    {
                        if let Ok(msg) = build_view.bim_bus.execute(BimCommand::DeleteElement {
                            element_id: elem_id,
                        }) {
                            actions.sync_fem_and_earth = true;
                            *clear_selection = true;
                            self.push_trace(msg, true);
                        }
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Close,
                        "Clear",
                        false,
                        theme.text_secondary,
                        "Clear active selection",
                    )
                    .clicked()
                    {
                        *clear_selection = true;
                    }
                });
            }
        }
    }

    fn apply_bim_element_resize(
        &mut self,
        target: SmartSelectionTarget,
        build_view: &mut BuildView,
        actions: &mut SpatialHudActions,
    ) {
        let res = match target {
            SmartSelectionTarget::Column(col_id) => build_view.bim_bus.execute(BimCommand::ResizeColumn {
                column_id: col_id,
                width_mm: self.edit_width_mm,
                depth_mm: self.edit_depth_mm,
                rotation_deg: self.edit_rot_deg,
                profile_name: format!("RC {:.0}x{:.0}", self.edit_width_mm, self.edit_depth_mm),
            }),
            SmartSelectionTarget::Beam(run_id) => build_view.bim_bus.execute(BimCommand::ResizeRun {
                run_id,
                width_mm: self.edit_width_mm,
                depth_mm: self.edit_depth_mm,
                profile_name: format!("RC {:.0}x{:.0}", self.edit_width_mm, self.edit_depth_mm),
            }),
            SmartSelectionTarget::Wall(wall_id) => build_view.bim_bus.execute(BimCommand::ResizeWall {
                wall_id,
                thickness_mm: self.edit_thickness_mm,
                is_structural: self.edit_is_structural,
            }),
            SmartSelectionTarget::Footing(foot_id) => build_view.bim_bus.execute(BimCommand::ResizeFooting {
                footing_id: foot_id,
                width_mm: self.edit_width_mm,
                length_mm: self.edit_length_mm,
                thickness_mm: self.edit_thickness_mm,
            }),
            _ => return,
        };
        if let Ok(msg) = res {
            actions.sync_fem_and_earth = true;
            self.push_trace(msg, true);
        }
    }

    // -------------------------------------------------------------------------
    // 3. View Modes Ribbon Deck (Layer 2)
    // -------------------------------------------------------------------------

    pub(super) fn render_view_modes_ribbon_deck(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
        actions: &mut SpatialHudActions,
        cap_w: f32,
    ) {
        if ui.ctx().input(|i| i.key_pressed(egui::Key::Escape)) {
            self.view_mode_menu_open = false;
            return;
        }
        let deck_w = cap_w.max(165.0);
        let hdr = Self::render_ribbon_deck_row_a_header(
            ui,
            theme,
            deck_w,
            self.active_view_mode.icon(),
            &format!("View Modes · {}", self.active_view_mode.label()),
            "Return to main Toolbox (Esc)",
            "Close View Modes (Esc)",
            false,
        );
        if hdr.back_clicked || hdr.done_clicked {
            self.view_mode_menu_open = false;
            return;
        }
        if hdr.minimize_clicked {
            self.collapse_dynamic_island();
            return;
        }
        if hdr.settings_clicked {
            actions.open_settings = true;
            return;
        }
        self.render_view_modes_layer2_deck(ui, theme, universal_canvas, build_view, actions, deck_w);
    }

    // -------------------------------------------------------------------------
    // 3b. Workspace Profile Ribbon Deck (Layer 2)
    // -------------------------------------------------------------------------

    pub(super) fn render_workspace_profile_ribbon_deck(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        actions: &mut SpatialHudActions,
        cap_w: f32,
    ) {
        if ui.ctx().input(|i| i.key_pressed(egui::Key::Escape)) {
            self.workspace_profile_picker_open = false;
            return;
        }
        let deck_w = cap_w.max(165.0);
        let hdr = Self::render_ribbon_deck_row_a_header(
            ui,
            theme,
            deck_w,
            self.workspace_profile.icon(),
            &format!(
                "Profile · {} ({}/11)",
                self.workspace_profile.label(),
                self.workspace_profile.visible_tabs().len()
            ),
            "Back (Esc)",
            "Close (Esc)",
            false,
        );
        if hdr.back_clicked || hdr.done_clicked {
            self.workspace_profile_picker_open = false;
            return;
        }
        if hdr.minimize_clicked {
            self.collapse_dynamic_island();
            return;
        }
        if hdr.settings_clicked {
            actions.open_settings = true;
            return;
        }

        let mut next_profile: Option<WorkspaceProfile> = None;
        let mut jump_tab: Option<RibbonCategoryTab> = None;
        let mut open_launchpad = false;
        let mut open_slash = false;

        Self::render_ribbon_tray_frame(
            ui,
            theme,
            deck_w,
            106.0,
            "layer2_workspace_profile_tray",
            |ui| {
                Self::ribbon_group(ui, theme, "Profile", |ui| {
                    for prof in WorkspaceProfile::ALL {
                        let (icon, short_label, accent) = match prof {
                            WorkspaceProfile::CoreStructural => {
                                (AppIcon::Cube3D, "Core (4)", theme.accent_blue)
                            }
                            WorkspaceProfile::ArchitectAndUrban => {
                                (AppIcon::Compass, "Architect (5)", theme.accent_green)
                            }
                            WorkspaceProfile::ResilienceAndResearch => {
                                (AppIcon::Shield, "Resilience (5)", theme.accent_orange)
                            }
                            WorkspaceProfile::FullAecSuite => {
                                (AppIcon::Grid, "Full (11)", theme.text_secondary)
                            }
                        };
                        let active = self.workspace_profile == prof;
                        let tip = format!("{} · {}", prof.label(), prof.description());
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            icon,
                            short_label,
                            active,
                            accent,
                            &tip,
                        )
                        .clicked()
                        {
                            next_profile = Some(prof);
                        }
                    }
                });

                Self::ribbon_group(ui, theme, "Visible Tabs", |ui| {
                    for &tab in self.workspace_profile.visible_tabs() {
                        let short_label = match tab {
                            RibbonCategoryTab::Industrialization => "Industry",
                            RibbonCategoryTab::Sustainability => "Sustain.",
                            RibbonCategoryTab::Construction => "Construct.",
                            _ => tab.label(),
                        };
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            tab.icon(),
                            short_label,
                            self.active_ribbon_tab == tab,
                            theme.accent_blue,
                            &format!("Jump to {} tab", tab.label()),
                        )
                        .clicked()
                        {
                            jump_tab = Some(tab);
                        }
                    }
                });

                Self::ribbon_group(ui, theme, "Quick Access", |ui| {
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Sparkles,
                        "Welcome",
                        self.launchpad.open,
                        theme.accent_blue,
                        "Starter templates",
                    )
                    .clicked()
                    {
                        open_launchpad = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Search,
                        "All Tools",
                        false,
                        theme.accent_orange,
                        "Slash commands (/)",
                    )
                    .clicked()
                    {
                        open_slash = true;
                    }
                });
            },
        );

        if let Some(prof) = next_profile {
            self.set_workspace_profile_persisted(prof);
            self.workspace_profile_picker_open = false;
        } else if let Some(tab) = jump_tab {
            self.active_ribbon_tab = tab;
            self.workspace_profile_picker_open = false;
        } else if open_launchpad {
            self.toggle_exclusive_drawer("launchpad");
        } else if open_slash {
            self.workspace_profile_picker_open = false;
            self.command_input = "/".to_string();
            self.request_focus_command = true;
        }
    }

    // -------------------------------------------------------------------------
    // 4. Engineering Vault Ribbon Deck (Layer 2 -> Layer 4)
    // -------------------------------------------------------------------------

    pub(super) fn render_vault_ribbon_deck(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        vault_projects: &[crate::core::vault::PersonalVaultProjectEntry],
        actions: &mut SpatialHudActions,
        cap_w: f32,
    ) {
        if ui.ctx().input(|i| i.key_pressed(egui::Key::Escape)) {
            if let Some(parent) = self.vault_ribbon_layer.parent() {
                self.vault_ribbon_layer = parent;
            } else {
                self.vault_drawer_open = false;
                self.vault_path_popover_open = false;
            }
            return;
        }
        let status = InternalVault::connection_status();
        let deck_w = cap_w.max(165.0);
        let layer = self.vault_ribbon_layer.clone();
        let hdr = Self::render_ribbon_deck_row_a_header(
            ui,
            theme,
            deck_w,
            layer.header_icon(),
            &layer.breadcrumb_title(&status.vault_name),
            "Return to previous Vault layer or main Toolbox (Esc)",
            "Close Vault (Esc)",
            false,
        );
        if hdr.back_clicked {
            if let Some(parent) = layer.parent() {
                self.vault_ribbon_layer = parent;
            } else {
                self.vault_drawer_open = false;
                self.vault_path_popover_open = false;
            }
            return;
        }
        if hdr.done_clicked {
            self.vault_drawer_open = false;
            self.vault_path_popover_open = false;
            self.vault_ribbon_layer = VaultRibbonLayer::Root;
            return;
        }
        if hdr.minimize_clicked {
            self.collapse_dynamic_island();
            return;
        }
        if hdr.settings_clicked {
            actions.open_settings = true;
            return;
        }

        let mut next_layer: Option<VaultRibbonLayer> = None;
        let mut close_vault = false;

        Self::render_ribbon_tray_frame(
            ui,
            theme,
            deck_w,
            106.0,
            ("layer2_vault_ribbon", &layer),
            |ui| {
                match &layer {
                    VaultRibbonLayer::Root => {
                        Self::ribbon_group(ui, theme, "Actions", |ui| {
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Folder,
                                if status.connected { "Switch" } else { "Add Folder" },
                                false,
                                theme.accent_blue,
                                "Select local folder to mount as Engineering Vault",
                            )
                            .clicked()
                            {
                                actions.add_vault_folder = true;
                            }
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::SaveDisk,
                                "Save",
                                false,
                                theme.accent_green,
                                "Save current workspace into Engineering Vault",
                            )
                            .clicked()
                            {
                                actions.save_active_to_vault = true;
                            }
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Plus,
                                "+ @Vault",
                                false,
                                theme.accent_blue,
                                "Attach Vault overview into AI Context",
                            )
                            .clicked()
                            {
                                self.attach_context(AiContextAttachment::VaultWorkspace);
                            }
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::SlidersPanel,
                                "Path",
                                false,
                                theme.accent_orange,
                                "Open Layer 3: Mount path, IndexedDB, or Create New Vault",
                            )
                            .clicked()
                            {
                                next_layer = Some(VaultRibbonLayer::PathConfig);
                            }
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Document,
                                "Files",
                                false,
                                theme.accent_blue,
                                "Open Layer 3: Browse Vault knowledge & model files",
                            )
                            .clicked()
                            {
                                next_layer = Some(VaultRibbonLayer::Files);
                            }
                        });
                        Self::ribbon_group(ui, theme, "Projects", |ui| {
                            if vault_projects.is_empty() {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 3.0;
                                    ui.label(
                                        RichText::new(if status.connected {
                                            "No projects in Vault"
                                        } else {
                                            "Vault Disconnected"
                                        })
                                        .size(9.4)
                                        .color(theme.text_muted),
                                    );
                                    if let Some(ref fb) = self.vault_feedback {
                                        ui.label(
                                            RichText::new(truncate_ribbon_text(fb, 28))
                                                .size(8.6)
                                                .color(theme.accent_orange),
                                        );
                                    }
                                });
                            } else {
                                for proj in vault_projects.iter().take(16) {
                                    let _has_geo = universal_canvas.world_index.get(&proj.rel_path).is_some();
                                    if Self::ribbon_tool_tile(
                                        ui,
                                        theme,
                                        AppIcon::Building,
                                        &truncate_ribbon_text(&proj.name, 11),
                                        false,
                                        theme.accent_green,
                                        &format!("Load '{}' onto Earth 3D", proj.name),
                                    )
                                    .clicked()
                                    {
                                        actions.open_vault_project = Some(proj.clone());
                                    }
                                }
                            }
                        });
                        Self::ribbon_group(ui, theme, "System", |ui| {
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Close,
                                "Done",
                                false,
                                theme.text_secondary,
                                "Close Vault Ribbon (Esc)",
                            )
                            .clicked()
                            {
                                close_vault = true;
                            }
                        });
                    }
                    VaultRibbonLayer::Files => {
                        let vault_files = InternalVault::list_vault_context_files(24);
                        Self::ribbon_group(ui, theme, "Vault Files (Tap to Attach @)", |ui| {
                            if vault_files.is_empty() {
                                ui.label(
                                    RichText::new("No files in Vault yet")
                                        .size(9.5)
                                        .color(theme.text_muted),
                                );
                            } else {
                                for vf in &vault_files {
                                    let att = AiContextAttachment::VaultFile {
                                        name: vf.name.clone(),
                                        category: vf.category.clone(),
                                        rel_path: vf.rel_path.clone(),
                                        size_bytes: vf.size_bytes,
                                    };
                                    let key = att.dedup_key();
                                    let active = self.attached_contexts.iter().any(|a| a.dedup_key() == key);
                                    if Self::ribbon_tool_tile(
                                        ui,
                                        theme,
                                        AppIcon::Document,
                                        &truncate_ribbon_text(&vf.name, 11),
                                        active,
                                        theme.accent_blue,
                                        &format!("{} ({} bytes) — Toggle @Context attachment", vf.rel_path, vf.size_bytes),
                                    )
                                    .clicked()
                                    {
                                        if active {
                                            self.detach_context(&key);
                                        } else {
                                            self.attach_context(att);
                                        }
                                    }
                                }
                            }
                        });
                    }
                    VaultRibbonLayer::PathConfig => {
                        Self::ribbon_group(ui, theme, "Mount Local Folder", |ui| {
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 4.0;
                                ui.add(
                                    TextEdit::singleline(&mut self.vault_ribbon_path_input)
                                        .desired_width(185.0)
                                        .hint_text("/path/to/EigenGraph_Vault"),
                                );
                                ui.label(
                                    RichText::new(truncate_ribbon_text(&status.location_label, 30))
                                        .size(8.6)
                                        .color(theme.text_muted),
                                );
                            });
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Folder,
                                "Connect",
                                false,
                                theme.accent_blue,
                                "Mount folder path as active Engineering Vault",
                            )
                            .clicked()
                            {
                                actions.connect_vault_path = Some(self.vault_ribbon_path_input.clone());
                            }
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Database,
                                "IndexedDB",
                                false,
                                theme.accent_green,
                                "Use browser-persistent IndexedDB Engineering Vault",
                            )
                            .clicked()
                            {
                                actions.connect_indexeddb_vault = Some("Browser IndexedDB Vault".to_string());
                            }
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Plus,
                                "Create",
                                false,
                                theme.accent_green,
                                "Open Layer 4: Create brand-new Vault folder",
                            )
                            .clicked()
                            {
                                next_layer = Some(VaultRibbonLayer::CreateNew);
                            }
                        });
                        if status.connected {
                            Self::ribbon_group(ui, theme, "Manage", |ui| {
                                if Self::ribbon_tool_tile(
                                    ui,
                                    theme,
                                    AppIcon::Undo,
                                    "Refresh",
                                    false,
                                    theme.accent_blue,
                                    "Refresh Vault files",
                                )
                                .clicked()
                                {
                                    actions.refresh_vault = true;
                                }
                                if Self::ribbon_tool_tile(
                                    ui,
                                    theme,
                                    AppIcon::Close,
                                    "Disconnect",
                                    false,
                                    theme.accent_red,
                                    "Disconnect active Vault",
                                )
                                .clicked()
                                {
                                    actions.disconnect_vault = true;
                                }
                            });
                        }
                    }
                    VaultRibbonLayer::CreateNew => {
                        Self::ribbon_group(ui, theme, "Create New Vault", |ui| {
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 4.0;
                                ui.add(
                                    TextEdit::singleline(&mut self.vault_ribbon_new_name_input)
                                        .desired_width(170.0)
                                        .hint_text("Vault folder name"),
                                );
                                ui.label(
                                    RichText::new("Creates obsidian-style .eigen vault")
                                        .size(8.6)
                                        .color(theme.text_muted),
                                );
                            });
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Database,
                                "Create",
                                false,
                                theme.accent_green,
                                "Create & mount new Engineering Vault",
                            )
                            .clicked()
                            {
                                let clean = self.vault_ribbon_new_name_input.trim();
                                let name = if clean.is_empty() { "EigenGraph_Vault" } else { clean };
                                actions.create_vault_path_and_name = Some((
                                    self.vault_ribbon_path_input.clone(),
                                    name.to_string(),
                                ));
                                next_layer = Some(VaultRibbonLayer::Root);
                            }
                        });
                    }
                }
            },
        );

        if let Some(nl) = next_layer {
            self.vault_ribbon_layer = nl;
        }
        if close_vault {
            self.vault_drawer_open = false;
            self.vault_path_popover_open = false;
            self.vault_ribbon_layer = VaultRibbonLayer::Root;
        }
    }

    // -------------------------------------------------------------------------
    // 5. Attach @Context Ribbon Deck (Layer 2)
    // -------------------------------------------------------------------------

    pub(super) fn render_context_picker_ribbon_deck(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        _universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
        vault_projects: &[crate::core::vault::PersonalVaultProjectEntry],
        actions: &mut SpatialHudActions,
        cap_w: f32,
    ) {
        if ui.ctx().input(|i| i.key_pressed(egui::Key::Escape)) {
            self.context_picker_open = false;
            return;
        }
        let deck_w = cap_w.max(165.0);
        let hdr = Self::render_ribbon_deck_row_a_header(
            ui,
            theme,
            deck_w,
            AppIcon::Plus,
            "Attach @Context",
            "Return to main Toolbox (Esc)",
            "Close Context Picker (Esc)",
            false,
        );
        if hdr.back_clicked || hdr.done_clicked {
            self.context_picker_open = false;
            return;
        }
        if hdr.minimize_clicked {
            self.collapse_dynamic_island();
            return;
        }
        if hdr.settings_clicked {
            actions.open_settings = true;
            return;
        }

        let q = self.context_search_query.trim().to_ascii_lowercase();
        let proj = &build_view.bim_bus.project;
        let vault_files = InternalVault::list_vault_context_files(14);

        Self::render_ribbon_tray_frame(
            ui,
            theme,
            deck_w,
            106.0,
            "layer2_context_picker_ribbon",
            |ui| {
                Self::ribbon_group(ui, theme, "Filter", |ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 4.0;
                        ui.add(
                            TextEdit::singleline(&mut self.context_search_query)
                                .desired_width(130.0)
                                .hint_text("Filter @Context..."),
                        );
                        ui.label(
                            RichText::new("Tap tiles to attach/detach")
                                .size(8.6)
                                .color(theme.text_muted),
                        );
                    });
                    if !self.context_search_query.is_empty()
                        && Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Close,
                            "Clear",
                            false,
                            theme.accent_orange,
                            "Clear search filter",
                        )
                        .clicked()
                    {
                        self.context_search_query.clear();
                    }
                });
                Self::ribbon_group(ui, theme, "Model Context", |ui| {
                    let domains = [
                        (AiContextAttachment::SelectedElement, "Selection", AppIcon::Target),
                        (AiContextAttachment::EarthSite, "Earth Site", AppIcon::Globe),
                        (AiContextAttachment::WorldPortfolio, "Portfolio", AppIcon::Layers),
                        (AiContextAttachment::BimGeometry, "BIM Model", AppIcon::Cube3D),
                        (AiContextAttachment::FemRedundancy, "FEM Audit", AppIcon::Bolt),
                        (AiContextAttachment::ScheduleAndCost, "4D/5D BoQ", AppIcon::Coins),
                        (AiContextAttachment::VaultWorkspace, "Vault", AppIcon::Folder),
                    ];
                    for (att, lbl, icon) in domains {
                        if !q.is_empty() && !lbl.to_ascii_lowercase().contains(&q) {
                            continue;
                        }
                        let key = att.dedup_key();
                        let active = self.attached_contexts.iter().any(|a| a.dedup_key() == key);
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            icon,
                            lbl,
                            active,
                            theme.accent_blue,
                            &format!(
                                "{lbl} — {} ({} cols, {} beams)",
                                if active { "Attached" } else { "Click to attach" },
                                proj.columns.len(),
                                proj.runs.len()
                            ),
                        )
                        .clicked()
                        {
                            if active {
                                self.detach_context(&key);
                            } else {
                                self.attach_context(att);
                            }
                        }
                    }
                });
                Self::ribbon_group(ui, theme, "Vault Files", |ui| {
                    let mut any = false;
                    for vp in vault_projects.iter().take(6) {
                        if !q.is_empty() && !vp.name.to_ascii_lowercase().contains(&q) {
                            continue;
                        }
                        any = true;
                        let att = AiContextAttachment::VaultFile {
                            name: vp.name.clone(),
                            category: vp.category.clone(),
                            rel_path: vp.rel_path.clone(),
                            size_bytes: vp.size_bytes,
                        };
                        let key = att.dedup_key();
                        let active = self.attached_contexts.iter().any(|a| a.dedup_key() == key);
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Document,
                            &truncate_ribbon_text(&vp.name, 11),
                            active,
                            theme.accent_green,
                            &vp.rel_path,
                        )
                        .clicked()
                        {
                            if active {
                                self.detach_context(&key);
                            } else {
                                self.attach_context(att);
                            }
                        }
                    }
                    for vf in vault_files.iter().take(8) {
                        if !q.is_empty() && !vf.name.to_ascii_lowercase().contains(&q) {
                            continue;
                        }
                        any = true;
                        let att = AiContextAttachment::VaultFile {
                            name: vf.name.clone(),
                            category: vf.category.clone(),
                            rel_path: vf.rel_path.clone(),
                            size_bytes: vf.size_bytes,
                        };
                        let key = att.dedup_key();
                        let active = self.attached_contexts.iter().any(|a| a.dedup_key() == key);
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Document,
                            &truncate_ribbon_text(&vf.name, 11),
                            active,
                            theme.accent_blue,
                            &vf.rel_path,
                        )
                        .clicked()
                        {
                            if active {
                                self.detach_context(&key);
                            } else {
                                self.attach_context(att);
                            }
                        }
                    }
                    if !any {
                        ui.label(
                            RichText::new("No Vault files")
                                .size(9.2)
                                .color(theme.text_muted),
                        );
                    }
                });
            },
        );
    }

    // -------------------------------------------------------------------------
    // 6. Conversation History Ribbon Deck (Layer 2)
    // -------------------------------------------------------------------------

    pub(super) fn render_history_ribbon_deck(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        ai_assistant: &mut AiAssistantView,
        actions: &mut SpatialHudActions,
        cap_w: f32,
    ) {
        if ui.ctx().input(|i| i.key_pressed(egui::Key::Escape)) {
            self.history_popover_open = false;
            return;
        }
        let deck_w = cap_w.max(165.0);
        let hdr = Self::render_ribbon_deck_row_a_header(
            ui,
            theme,
            deck_w,
            AppIcon::Clock,
            "Conversation History",
            "Return to main Toolbox (Esc)",
            "Close History (Esc)",
            false,
        );
        if hdr.back_clicked || hdr.done_clicked {
            self.history_popover_open = false;
            return;
        }
        if hdr.minimize_clicked {
            self.collapse_dynamic_island();
            return;
        }
        if hdr.settings_clicked {
            actions.open_settings = true;
            return;
        }

        let mut restore_idx: Option<usize> = None;
        let mut close_hist = false;

        Self::render_ribbon_tray_frame(
            ui,
            theme,
            deck_w,
            106.0,
            "layer2_history_ribbon",
            |ui| {
                Self::ribbon_group(ui, theme, "Session", |ui| {
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Plus,
                        "New Chat",
                        false,
                        theme.accent_blue,
                        "Archive current chat and start a fresh agent thread",
                    )
                    .clicked()
                    {
                        self.start_new_conversation(ai_assistant);
                        close_hist = true;
                    }
                    if Self::ribbon_tool_tile(
                        ui,
                        theme,
                        AppIcon::Close,
                        "Done",
                        false,
                        theme.text_secondary,
                        "Close Conversation History (Esc)",
                    )
                    .clicked()
                    {
                        close_hist = true;
                    }
                });
                Self::ribbon_group(ui, theme, "Archived Threads", |ui| {
                    if self.conversation_archives.is_empty() {
                        ui.label(
                            RichText::new("No archived chats yet. Click New Chat to start one.")
                                .size(9.5)
                                .color(theme.text_muted),
                        );
                    } else {
                        for (idx, thr) in self.conversation_archives.iter().enumerate().rev() {
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Bot,
                                &truncate_ribbon_text(&thr.title, 11),
                                false,
                                theme.accent_blue,
                                &format!("Restore '{}' ({} messages)", thr.title, thr.messages.len()),
                            )
                            .clicked()
                            {
                                restore_idx = Some(idx);
                            }
                        }
                    }
                });
            },
        );

        if let Some(idx) = restore_idx {
            let chosen = self.conversation_archives.remove(idx);
            self.conversation_title = chosen.title;
            ai_assistant.chat_history = chosen.messages;
            self.turn_metadata = chosen.turn_meta;
            self.history_popover_open = false;
            self.command_bar_expanded = true;
        } else if close_hist {
            self.history_popover_open = false;
        }
    }

    // -------------------------------------------------------------------------
    // 7. Gemini API Key Ribbon Deck (Layer 2 -> Layer 3)
    // -------------------------------------------------------------------------

    pub(super) fn render_api_key_ribbon_deck(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        actions: &mut SpatialHudActions,
        cap_w: f32,
    ) {
        if ui.ctx().input(|i| i.key_pressed(egui::Key::Escape)) {
            if let Some(parent) = self.api_key_ribbon_layer.parent() {
                self.api_key_ribbon_layer = parent;
            } else {
                self.api_key_popover_open = false;
            }
            return;
        }
        let deck_w = cap_w.max(165.0);
        let layer = self.api_key_ribbon_layer.clone();
        let hdr = Self::render_ribbon_deck_row_a_header(
            ui,
            theme,
            deck_w,
            layer.header_icon(),
            &layer.breadcrumb_title(),
            "Return to previous layer or main Toolbox (Esc)",
            "Close API Key Setup (Esc)",
            false,
        );
        if hdr.back_clicked {
            if let Some(parent) = layer.parent() {
                self.api_key_ribbon_layer = parent;
            } else {
                self.api_key_popover_open = false;
            }
            return;
        }
        if hdr.done_clicked {
            self.api_key_popover_open = false;
            self.api_key_ribbon_layer = ApiKeyRibbonLayer::Root;
            return;
        }
        if hdr.minimize_clicked {
            self.collapse_dynamic_island();
            return;
        }
        if hdr.settings_clicked {
            actions.open_settings = true;
            return;
        }

        let mut next_layer: Option<ApiKeyRibbonLayer> = None;
        let mut close_key = false;

        Self::render_ribbon_tray_frame(
            ui,
            theme,
            deck_w,
            106.0,
            ("layer2_api_key_ribbon", &layer),
            |ui| {
                match &layer {
                    ApiKeyRibbonLayer::Root => {
                        Self::ribbon_group(ui, theme, "Gemini API Key", |ui| {
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 4.0;
                                let edit = ui.add(
                                    TextEdit::singleline(&mut self.gemini_api_key_draft)
                                        .password(true)
                                        .hint_text("AIza... (local only)")
                                        .desired_width(175.0),
                                );
                                if self.remember_gemini_key && edit.changed() {
                                    crate::core::web_bridge::gemini_key_save_device_opt_in(
                                        true,
                                        &self.gemini_api_key_draft,
                                    );
                                }
                                ui.label(
                                    RichText::new("Empty falls back to offline EigenAI")
                                        .size(8.6)
                                        .color(theme.text_muted),
                                );
                            });
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::CheckCircle,
                                "Arm Key",
                                self.agent_model == AgentModelChoice::Gemini25Flash
                                    && !self.gemini_api_key_draft.trim().is_empty(),
                                theme.accent_green,
                                "Use Gemini 2.5 Flash REST API Key",
                            )
                            .clicked()
                            {
                                if !self.gemini_api_key_draft.trim().is_empty() {
                                    self.agent_model = AgentModelChoice::Gemini25Flash;
                                    self.push_trace("Gemini 2.5 Flash API Key armed", true);
                                }
                                if self.remember_gemini_key {
                                    crate::core::web_bridge::gemini_key_save_device_opt_in(
                                        true,
                                        &self.gemini_api_key_draft,
                                    );
                                }
                                close_key = true;
                            }
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Lock,
                                "Remember",
                                self.remember_gemini_key,
                                theme.accent_blue,
                                "Remember key in browser local storage (never exported)",
                            )
                            .clicked()
                            {
                                self.remember_gemini_key = !self.remember_gemini_key;
                                crate::core::web_bridge::gemini_key_save_device_opt_in(
                                    self.remember_gemini_key,
                                    &self.gemini_api_key_draft,
                                );
                            }
                            if !self.gemini_api_key_draft.is_empty()
                                && Self::ribbon_tool_tile(
                                    ui,
                                    theme,
                                    AppIcon::Trash,
                                    "Clear",
                                    false,
                                    theme.accent_red,
                                    "Clear Gemini API key and return to offline EigenAI",
                                )
                                .clicked()
                            {
                                self.gemini_api_key_draft.clear();
                                self.agent_model = AgentModelChoice::EigenAiProFem;
                                crate::core::web_bridge::gemini_key_save_device_opt_in(false, "");
                                self.push_trace("Cleared Gemini API key", true);
                            }
                        });
                        Self::ribbon_group(ui, theme, "Model & Tools", |ui| {
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Sparkles,
                                "Custom ID",
                                !self.custom_gemini_model_id.trim().is_empty(),
                                theme.accent_orange,
                                "Open Layer 3: Set optional custom Gemini model ID",
                            )
                            .clicked()
                            {
                                next_layer = Some(ApiKeyRibbonLayer::CustomModel);
                            }
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Wrench,
                                "Tools Loop",
                                self.gemini_native_tools_enabled,
                                theme.accent_green,
                                "Toggle Native Gemini Function Calling Loop",
                            )
                            .clicked()
                            {
                                self.gemini_native_tools_enabled = !self.gemini_native_tools_enabled;
                            }
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Close,
                                "Done",
                                false,
                                theme.text_secondary,
                                "Close API Key Ribbon (Esc)",
                            )
                            .clicked()
                            {
                                close_key = true;
                            }
                        });
                    }
                    ApiKeyRibbonLayer::CustomModel => {
                        Self::ribbon_group(ui, theme, "Custom Model ID", |ui| {
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 4.0;
                                ui.add(
                                    TextEdit::singleline(&mut self.custom_gemini_model_id)
                                        .desired_width(195.0)
                                        .hint_text("e.g. gemini-3.0-pro"),
                                );
                                ui.label(
                                    RichText::new("Leave blank for default preset")
                                        .size(8.6)
                                        .color(theme.text_muted),
                                );
                            });
                            if !self.custom_gemini_model_id.trim().is_empty()
                                && Self::ribbon_tool_tile(
                                    ui,
                                    theme,
                                    AppIcon::Undo,
                                    "Reset",
                                    false,
                                    theme.accent_orange,
                                    "Clear custom Gemini model ID",
                                )
                                .clicked()
                            {
                                self.custom_gemini_model_id.clear();
                                self.push_trace("Cleared custom Gemini model ID", true);
                            }
                        });
                    }
                }
            },
        );

        if let Some(nl) = next_layer {
            self.api_key_ribbon_layer = nl;
        }
        if close_key {
            self.api_key_popover_open = false;
            self.api_key_ribbon_layer = ApiKeyRibbonLayer::Root;
        }
    }

    /// Embedded End-to-End Structural Analysis, Editable Design Overrides & Calculation Trace Inspector.
    pub(super) fn render_calc_trace_ribbon_deck(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
        actions: &mut SpatialHudActions,
        cap_w: f32,
    ) {
        let max_w = (cap_w - 8.0).max(220.0);
        ui.set_max_width(max_w);

        // 1. 1-Click Pipeline Action + Inline Prerequisites
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(5.0, 4.0);
            if Self::glass_pill_button(
                ui,
                theme,
                Some(AppIcon::Bolt),
                "Site -> Frame -> Solve -> Audit",
                true,
                theme.accent_green,
                "Auto-create parcel & 3-story RC frame if blank, run SNI 1727 LRFD envelope, drift, slab audit & calculation trace",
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
                actions.sync_fem_and_earth = true;
                self.push_trace(rep.summary_verdict, rep.overall_passed);
            }

            let prereqs = crate::core::check_analysis_prerequisites(
                &build_view.bim_bus.project,
                universal_canvas.ground_origin_anchored,
            );
            for p in prereqs {
                let col = if p.ready {
                    theme.accent_green
                } else {
                    theme.accent_orange
                };
                crate::icons::pill_badge(
                    ui,
                    if p.ready {
                        AppIcon::CheckCircle
                    } else {
                        AppIcon::AlertTriangle
                    },
                    p.label,
                    col,
                );
            }
        });

        ui.add_space(4.0);

        // 2. Editable Design Loads, Modifiers, Releases & Material Grade
        let mut trigger_resolve = false;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
            let ov = &mut universal_canvas.design_overrides;
            if Self::glass_pill_button(
                ui,
                theme,
                Some(AppIcon::Shield),
                &format!("Code: {}", ov.design_code.short_badge()),
                true,
                theme.accent_blue,
                "Cycle active design code standard: SNI 1726/2847 -> ASCE 7-22/ACI 318 -> Eurocode 2/3/8",
            )
            .clicked()
            {
                ov.design_code = ov.design_code.cycle_next();
                trigger_resolve = true;
            }
            ui.label(RichText::new("SDL").size(9.0).color(theme.text_muted));
            ui.add(
                egui::DragValue::new(&mut ov.floor_sdl_kpa)
                    .range(0.0..=10.0)
                    .speed(0.1)
                    .suffix(" kPa"),
            );
            ui.label(RichText::new("LL").size(9.0).color(theme.text_muted));
            ui.add(
                egui::DragValue::new(&mut ov.floor_ll_kpa)
                    .range(0.5..=12.0)
                    .speed(0.1)
                    .suffix(" kPa"),
            );
            ui.label(RichText::new("R").size(9.0).color(theme.text_muted));
            ui.add(
                egui::DragValue::new(&mut ov.seismic_r_factor)
                    .range(1.5..=8.5)
                    .speed(0.1),
            );
            ui.label(RichText::new("Ie").size(9.0).color(theme.text_muted));
            ui.add(
                egui::DragValue::new(&mut ov.seismic_ie_factor)
                    .range(1.0..=1.5)
                    .speed(0.05),
            );
            ui.label(RichText::new("fc'").size(9.0).color(theme.text_muted));
            ui.add(
                egui::DragValue::new(&mut ov.fc_mpa)
                    .range(20.0..=60.0)
                    .speed(1.0)
                    .suffix(" MPa"),
            );
            ui.label(RichText::new("IgC").size(9.0).color(theme.text_muted));
            ui.add(
                egui::DragValue::new(&mut ov.col_ig_modifier)
                    .range(0.25..=1.0)
                    .speed(0.05),
            );
            ui.label(RichText::new("IgB").size(9.0).color(theme.text_muted));
            ui.add(
                egui::DragValue::new(&mut ov.beam_ig_modifier)
                    .range(0.25..=1.0)
                    .speed(0.05),
            );
            if Self::glass_pill_button(
                ui,
                theme,
                None,
                if ov.beam_end_pin_release {
                    "Beam Pin ON"
                } else {
                    "Beam Pin OFF"
                },
                ov.beam_end_pin_release,
                theme.accent_orange,
                "Toggle static-condensed beam end-pin release (M_end = 0)",
            )
            .clicked()
            {
                ov.beam_end_pin_release = !ov.beam_end_pin_release;
                trigger_resolve = true;
            }
            if Self::glass_pill_button(
                ui,
                theme,
                Some(AppIcon::Bolt),
                "Re-Solve",
                false,
                theme.accent_blue,
                "Re-run SNI 1727 LRFD envelope, drift, slab audit & calculation trace with updated overrides",
            )
            .clicked()
            {
                trigger_resolve = true;
            }
            let needs_fix = universal_canvas
                .last_e2e_audit
                .as_ref()
                .is_some_and(|r| !r.overall_passed);
            if Self::glass_pill_button(
                ui,
                theme,
                Some(AppIcon::Sparkles),
                "Auto-Size to PASS",
                needs_fix,
                if needs_fix {
                    theme.accent_orange
                } else {
                    theme.accent_blue
                },
                "Iteratively upsize failing columns, beams, slabs & footings until all 11 code checks pass",
            )
            .clicked()
            {
                let as_rep = universal_canvas.run_auto_size_to_pass(&mut build_view.bim_bus.project);
                actions.sync_fem_and_earth = true;
                self.push_trace(as_rep.summary, as_rep.converged_pass);
            }
            if Self::glass_pill_button(
                ui,
                theme,
                Some(AppIcon::Target),
                "Pareto 3x",
                false,
                theme.accent_blue,
                "Compare Min Cost, Min Carbon & Max Safety Margin design variants with 1-click Apply",
            )
            .clicked()
            {
                let p_rep =
                    universal_canvas.run_pareto_value_engineering(&build_view.bim_bus.project);
                self.push_trace(p_rep.summary, true);
            }
            if Self::glass_pill_button(
                ui,
                theme,
                Some(AppIcon::Printer),
                "S-123 SVG",
                false,
                theme.accent_blue,
                "Export pure-vector A3 Archival Sheet S-123 Site-to-Code 11-Step Audit Trace (.svg)",
            )
            .clicked()
            {
                actions.export_sheet_s123_site_audit = true;
            }
            if Self::glass_pill_button(
                ui,
                theme,
                Some(AppIcon::SaveDisk),
                "CSV",
                false,
                theme.accent_green,
                "Export 11-step site-to-code audit trace (.csv)",
            )
            .clicked()
            {
                actions.export_site_audit_csv = true;
            }
        });
        if trigger_resolve {
            let rep = universal_canvas.run_end_to_end_audit(&build_view.bim_bus.project);
            actions.sync_fem_and_earth = true;
            self.push_trace(rep.summary_verdict, rep.overall_passed);
        }

        ui.add_space(4.0);

        // 3. Verdict, Critical Members & Scrollable Step-by-Step Calculation Trace
        let mut apply_pareto_obj: Option<crate::core::ParetoObjective> = None;
        if let Some(ref rep) = universal_canvas.last_e2e_audit {
            let vcol = if rep.overall_passed {
                theme.accent_green
            } else {
                theme.accent_red
            };
            ui.label(
                RichText::new(&rep.summary_verdict)
                    .size(10.6)
                    .strong()
                    .color(vcol),
            );
            if let Some(ref as_rep) = universal_canvas.last_auto_size_report {
                ui.label(
                    RichText::new(&as_rep.summary)
                        .size(9.6)
                        .color(if as_rep.converged_pass {
                            theme.accent_green
                        } else {
                            theme.accent_orange
                        }),
                );
            }
            if let Some(ref prep) = universal_canvas.last_pareto_report {
                ui.add_space(2.0);
                let card_w = ((max_w - 24.0) / 3.0).clamp(112.0, 220.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                    for v in &prep.variants {
                        let is_rec = v.objective == prep.recommended_objective;
                        let border_col = if is_rec {
                            theme.accent_orange
                        } else if v.audit.overall_passed {
                            theme.accent_green.gamma_multiply(0.75)
                        } else {
                            theme.border_subtle
                        };
                        egui::Frame::new()
                            .fill(theme.bg_card.gamma_multiply(0.92))
                            .stroke(egui::Stroke::new(if is_rec { 1.3 } else { 0.9 }, border_col))
                            .corner_radius(egui::CornerRadius::same(6))
                            .inner_margin(egui::Margin::symmetric(6, 4))
                            .show(ui, |ui| {
                                ui.set_width(card_w);
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(v.objective.short_label())
                                            .size(9.6)
                                            .strong()
                                            .color(if is_rec {
                                                theme.accent_orange
                                            } else {
                                                theme.text_primary
                                            }),
                                    );
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        let badge = if v.audit.overall_passed { "PASS" } else { "WARN" };
                                        let bcol = if v.audit.overall_passed {
                                            theme.accent_green
                                        } else {
                                            theme.accent_orange
                                        };
                                        ui.label(
                                            RichText::new(badge).size(8.4).strong().color(bcol),
                                        );
                                    });
                                });
                                ui.label(
                                    RichText::new(format!(
                                        "DCR {:.1}% • IDR {:.1}M ({:+.0}%)",
                                        v.audit.max_dcr * 100.0,
                                        v.audit.total_cost_idr * 1e-6,
                                        v.cost_delta_pct,
                                    ))
                                    .size(8.6)
                                    .monospace()
                                    .color(theme.text_secondary),
                                );
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(format!(
                                            "{:.1} tCO2e ({:+.0}%)",
                                            v.audit.total_carbon_kgco2e * 1e-3,
                                            v.carbon_delta_pct,
                                        ))
                                        .size(8.4)
                                        .monospace()
                                        .color(theme.text_secondary),
                                    );
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if Self::glass_pill_button(
                                            ui,
                                            theme,
                                            None,
                                            "Apply",
                                            is_rec,
                                            if is_rec {
                                                theme.accent_orange
                                            } else {
                                                theme.accent_blue
                                            },
                                            "Apply this Pareto design variant to the active BIM model",
                                        )
                                        .clicked()
                                        {
                                            apply_pareto_obj = Some(v.objective);
                                        }
                                    });
                                });
                            });
                    }
                });
            }
            ScrollArea::vertical()
                .id_salt("eg_calc_trace_scroll")
                .max_height(240.0)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    ui.set_max_width((max_w - 8.0).max(180.0));
                    for step in &rep.calc_trace {
                        let scol = match step.status {
                            crate::core::CalcTraceStatus::Pass => theme.accent_green,
                            crate::core::CalcTraceStatus::Warn => theme.accent_orange,
                            crate::core::CalcTraceStatus::Fail => theme.accent_red,
                        };
                        theme.render_equation_card(
                            ui,
                            step.step_index,
                            &step.title,
                            &step.code_clause,
                            &step.formula,
                            &step.substitution,
                            &step.result_value,
                            &step.limit_value,
                            step.status.label(),
                            scol,
                        );
                        ui.add_space(4.0);
                    }

                    if !rep.top_critical_members.is_empty() {
                        ui.add_space(5.0);
                        ui.label(
                            RichText::new("Top Critical Members (Governing LRFD Envelope)")
                                .size(10.2)
                                .strong()
                                .color(theme.text_secondary),
                        );
                        for row in &rep.top_critical_members {
                            let rcol = if row.passed {
                                theme.accent_green
                            } else {
                                theme.accent_red
                            };
                            ui.label(
                                RichText::new(format!(
                                    "• {} | Pu {:.0} kN | Mu {:.1} kNm | DCR {:.1}%",
                                    row.member_name,
                                    row.pu_kn,
                                    row.mu_knm,
                                    row.dcr * 100.0
                                ))
                                .size(8.8)
                                .monospace()
                                .color(rcol),
                            );
                        }
                    }
                });
        } else {
            ui.label(
                RichText::new("Click 'Site -> Frame -> Solve -> Audit' to run the full SNI 1727/1726/2847 calculation trace.")
                    .size(9.2)
                    .color(theme.text_muted),
            );
        }
        if let Some(obj) = apply_pareto_obj {
            if let Some(msg) =
                universal_canvas.apply_pareto_variant(&mut build_view.bim_bus.project, obj)
            {
                actions.sync_fem_and_earth = true;
                self.push_trace(msg, true);
            }
        }
    }
}
