//! Single Unified Morphing Liquid Glass Dynamic Island HUD host, studio tabs, and active tool strips.

use super::*;
use egui::{
    Align, Align2, Area, Color32, CornerRadius, Frame, Id, Layout, Margin, Order, RichText,
    ScrollArea, Stroke, Ui, Vec2,
};

use crate::icons::{self, AppIcon};
use crate::models::{DatabaseComponent, ProjectItem, StructuralMember};
use crate::theme::MacTheme;
use crate::views::build::Ground3DAuthorTool;
use crate::views::universal_canvas::UniversalCanvasTool;
use crate::views::{AiAssistantView, BuildView, UniversalCanvasState};

impl SpatialWorkspaceState {
    /// Liquid Glass frosted translucent surface frame used for all spatial HUD overlays.
    pub(super) fn antigravity_glass_frame(theme: &MacTheme, corner_r: u8, pad: Margin) -> Frame {
        theme.glass_capsule_frame(corner_r, pad)
    }

    /// Renders a compact frosted glass pill button styled via `MacTheme::glass_chip_style`.
    pub(crate) fn glass_pill_button(
        ui: &mut Ui,
        theme: &MacTheme,
        icon: Option<AppIcon>,
        label: impl Into<String>,
        active: bool,
        accent: Color32,
        tooltip: &str,
    ) -> egui::Response {
        let (fg, bg, stroke) = theme.glass_chip_style(active, accent);
        let text = label.into();
        let resp = if let Some(ic) = icon {
            icons::icon_button(
                ui,
                ic,
                text,
                10.2,
                fg,
                bg,
                stroke,
                CornerRadius::same(7),
                Vec2::new(0.0, 20.0),
            )
        } else {
            ui.add(
                egui::Button::new(RichText::new(text).size(10.2).color(fg))
                    .min_size(Vec2::new(0.0, 20.0))
                    .fill(bg)
                    .stroke(stroke)
                    .corner_radius(CornerRadius::same(7)),
            )
        };
        if tooltip.is_empty() {
            resp
        } else {
            resp.on_hover_text(tooltip)
        }
    }

    /// Renders a minimalist icon-only frosted glass pill button with hover tooltip (no text label).
    pub(crate) fn glass_icon_button(
        ui: &mut Ui,
        theme: &MacTheme,
        icon: AppIcon,
        active: bool,
        accent: Color32,
        tooltip: &str,
    ) -> egui::Response {
        let (fg, bg, stroke) = theme.glass_chip_style(active, accent);
        icons::icon_only_button(
            ui,
            icon,
            fg,
            bg,
            stroke,
            CornerRadius::same(8),
            Vec2::splat(24.0),
            tooltip,
        )
    }

    /// Renders a sleek horizontal-slide frosted tray (matching the middle ribbon toolbox style)
    /// so Dynamic Island sub-panels, command tiles, context pills, and variant/IFCXQL cards slide
    /// sideways instead of stacking vertically over the 3D viewport.
    pub(super) fn horizontal_slide_tray(
        ui: &mut Ui,
        theme: &MacTheme,
        id_salt: impl std::hash::Hash + std::fmt::Debug,
        max_w: f32,
        max_h: f32,
        add_contents: impl FnOnce(&mut Ui),
    ) {
        let tray_bg = if matches!(theme.mode, crate::theme::ThemeMode::ProDark) {
            Color32::from_rgba_unmultiplied(22, 22, 25, 205)
        } else {
            Color32::from_rgba_unmultiplied(248, 248, 250, 218)
        };
        Frame::new()
            .fill(tray_bg)
            .corner_radius(CornerRadius::same(10))
            .stroke(Stroke::new(0.8, theme.border_subtle.gamma_multiply(0.7)))
            .inner_margin(Margin {
                left: 8,
                right: 8,
                top: 5,
                bottom: 4,
            })
            .show(ui, |ui| {
                let inner_w = (max_w - 18.0).max(145.0);
                ui.set_width(inner_w);
                ui.set_max_width(inner_w);
                let mut scroll_style = egui::style::ScrollStyle::solid();
                scroll_style.bar_width = 5.0;
                scroll_style.bar_inner_margin = 4.0;
                scroll_style.bar_outer_margin = 1.5;
                ui.style_mut().spacing.scroll = scroll_style;
                ScrollArea::horizontal()
                    .id_salt(id_salt)
                    .max_width(inner_w)
                    .max_height(max_h)
                    .auto_shrink([false, true])
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
                    .show(ui, |ui| {
                        ui.horizontal_top(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            add_contents(ui);
                        });
                    });
            });
    }

    /// Renders a live EigenThink WebGPU download/initialization progress card (or Retry card on error)
    /// constrained strictly to `outer_w` so right edges align with Dynamic Island across all viewports.
    pub(super) fn render_eigenthink_download_card(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        snap: &crate::core::web_bridge::WebLlmEngineSnapshot,
        outer_w: f32,
        compact: bool,
    ) {
        let is_error = snap.status == "error";
        let accent = if is_error {
            theme.accent_red
        } else {
            theme.accent_orange
        };
        let fill_tint = if is_error {
            theme.accent_red.gamma_multiply(0.11)
        } else {
            theme.accent_orange.gamma_multiply(0.10)
        };
        let inner = (outer_w - 22.0).max(110.0);
        Frame::new()
            .fill(fill_tint)
            .corner_radius(CornerRadius::same(9))
            .stroke(Stroke::new(1.0, accent.gamma_multiply(0.42)))
            .inner_margin(Margin::symmetric(10, 6))
            .show(ui, |ui| {
                ui.set_width(inner);
                ui.set_max_width(inner);
                ui.horizontal(|ui| {
                    let title = if is_error {
                        "EigenThink download failed"
                    } else if self.webllm_pending_prompt.is_some() {
                        "Downloading EigenThink — prompt queued..."
                    } else {
                        "Downloading EigenThink (Qwen 3.5 4B)..."
                    };
                    icons::icon_label(
                        ui,
                        if is_error {
                            AppIcon::AlertTriangle
                        } else {
                            AppIcon::Bolt
                        },
                        12.0,
                        accent,
                        title,
                        10.6,
                        accent,
                        true,
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if is_error {
                            if ui.small_button("Retry Download").clicked() {
                                crate::core::web_bridge::webllm_load_eigenthink();
                                self.push_trace("Retrying EigenThink WebGPU download...", true);
                            }
                        } else if self.webllm_pending_prompt.is_some()
                            && ui.small_button("Cancel").clicked()
                        {
                            self.webllm_pending_prompt = None;
                            self.webllm_pending_user_text = None;
                            self.push_trace("Cancelled queued EigenThink prompt", false);
                        }
                    });
                });
                if is_error {
                    if !snap.last_error.trim().is_empty() {
                        ui.add_space(2.0);
                        ui.add(
                            egui::Label::new(
                                RichText::new(snap.last_error.trim())
                                    .size(9.6)
                                    .color(theme.text_muted),
                            )
                            .wrap(),
                        );
                    }
                } else {
                    ui.add_space(3.0);
                    ui.add(
                        egui::ProgressBar::new(snap.progress.clamp(0.0, 1.0))
                            .desired_width((inner - 4.0).max(100.0))
                            .show_percentage(),
                    );
                    if !compact && !snap.progress_text.trim().is_empty() {
                        ui.add_space(2.0);
                        ui.add(
                            egui::Label::new(
                                RichText::new(snap.progress_text.trim())
                                    .size(9.6)
                                    .color(theme.text_muted),
                            )
                            .wrap(),
                        );
                    }
                }
            });
    }

    /// Renders a live Layer-2 frosted execution timeline card showing real-time `EigenThink`
    /// tool-loop hops, self-repairs, arguments, results, streaming preview, and 1-click Undo/Stop.
    pub(super) fn render_eigenthink_tool_timeline_card(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        webllm_snap: &crate::core::web_bridge::WebLlmEngineSnapshot,
        build_view: &mut BuildView,
        outer_w: f32,
        compact: bool,
    ) {
        let Some(tl_snap) = self.eigenthink_tool_timeline.clone().or_else(|| {
            self.webllm_inflight_req_id.map(|_| {
                EigenThinkToolTimeline::begin(
                    "",
                    &self.active_model_display_label(),
                    false,
                    Self::WEBLLM_MAX_TOOL_LOOP_DEPTH,
                )
            })
        }) else {
            return;
        };

        let expanded = self.eigenthink_timeline_expanded;
        let is_running = matches!(
            tl_snap.status,
            EigenThinkTimelineRunStatus::Queued | EigenThinkTimelineRunStatus::Thinking
        ) || self.webllm_inflight_req_id.is_some()
            || self.webllm_pending_prompt.is_some();
        let can_undo = tl_snap.any_bim_mutated
            && !is_running
            && !build_view.bim_bus.undo_stack.is_empty();

        let mut stop_clicked = false;
        let mut undo_clicked = false;
        let mut open_chat_clicked = false;
        let mut toggle_expand = false;
        let mut hide_clicked = false;

        Self::render_layer2_frosted_drawer_tray(ui, theme, outer_w, |ui, inner_w| {
            let (status_txt, status_col, status_icon) = match tl_snap.status {
                EigenThinkTimelineRunStatus::Queued => (
                    "QUEUED".to_string(),
                    theme.accent_orange,
                    AppIcon::Clock,
                ),
                EigenThinkTimelineRunStatus::Thinking => (
                    format!(
                        "THINKING • STEP {}/{}",
                        tl_snap.loop_depth.max(1),
                        tl_snap.max_loop_depth.max(1)
                    ),
                    theme.accent_blue,
                    AppIcon::Sparkles,
                ),
                EigenThinkTimelineRunStatus::Completed => (
                    format!("DONE • {} TOOLS", tl_snap.steps.len()),
                    if tl_snap.failed_count() > 0 {
                        theme.accent_orange
                    } else {
                        theme.accent_green
                    },
                    if tl_snap.failed_count() > 0 {
                        AppIcon::AlertTriangle
                    } else {
                        AppIcon::CheckCircle
                    },
                ),
                EigenThinkTimelineRunStatus::Cancelled => (
                    "STOPPED".to_string(),
                    theme.text_muted,
                    AppIcon::Close,
                ),
                EigenThinkTimelineRunStatus::Error => (
                    "ERROR".to_string(),
                    theme.accent_red,
                    AppIcon::AlertTriangle,
                ),
            };

            ui.horizontal_wrapped(|ui| {
                ui.set_max_width(inner_w);
                ui.spacing_mut().item_spacing = Vec2::new(5.0, 4.0);
                icons::icon_label(
                    ui,
                    AppIcon::Bolt,
                    12.0,
                    status_col,
                    "Agent Run",
                    10.2,
                    theme.text_primary,
                    true,
                );
                icons::pill_badge(ui, status_icon, &status_txt, status_col);
                if tl_snap.self_repair_count > 0 {
                    icons::pill_badge(
                        ui,
                        AppIcon::Wrench,
                        format!("REPAIR ×{}", tl_snap.self_repair_count),
                        theme.accent_orange,
                    );
                }
                if let (Some(elems), Some(rebar)) =
                    (tl_snap.last_model_elements, tl_snap.last_rebar_kg.as_ref())
                {
                    icons::pill_badge(
                        ui,
                        AppIcon::Cube3D,
                        format!("{elems} elems • {rebar} rebar"),
                        theme.accent_blue,
                    );
                }
                if is_running
                    && Self::glass_pill_button(
                        ui,
                        theme,
                        Some(AppIcon::Close),
                        "Stop",
                        false,
                        theme.accent_red,
                        "Stop in-flight EigenThink tool loop",
                    )
                    .clicked()
                {
                    stop_clicked = true;
                }
                if can_undo
                    && Self::glass_pill_button(
                        ui,
                        theme,
                        Some(AppIcon::Undo),
                        "Undo Turn",
                        false,
                        theme.accent_orange,
                        "Rollback BIM changes applied by this EigenThink turn",
                    )
                    .clicked()
                {
                    undo_clicked = true;
                }
                if compact
                    && Self::glass_pill_button(
                        ui,
                        theme,
                        Some(AppIcon::Bot),
                        "Chat",
                        false,
                        theme.accent_blue,
                        "Open full EigenThink Chat Drawer",
                    )
                    .clicked()
                {
                    open_chat_clicked = true;
                }
                if Self::glass_pill_button(
                    ui,
                    theme,
                    None,
                    if expanded { "Collapse" } else { "Details" },
                    expanded,
                    theme.accent_blue,
                    "Toggle EigenThink tool-call steps",
                )
                .clicked()
                {
                    toggle_expand = true;
                }
                if !is_running
                    && Self::glass_icon_button(
                        ui,
                        theme,
                        AppIcon::Close,
                        false,
                        theme.text_muted,
                        "Hide EigenThink tool timeline card",
                    )
                    .clicked()
                {
                    hide_clicked = true;
                }
            });

            if matches!(
                tl_snap.status,
                EigenThinkTimelineRunStatus::Queued | EigenThinkTimelineRunStatus::Thinking
            ) {
                let frac = if tl_snap.status == EigenThinkTimelineRunStatus::Queued {
                    0.12
                } else {
                    ((tl_snap.loop_depth as f32 + 0.5)
                        / (tl_snap.max_loop_depth.max(1) as f32))
                        .clamp(0.12, 0.96)
                };
                ui.add_space(4.0);
                ui.add(
                    egui::ProgressBar::new(frac)
                        .desired_width((inner_w - 4.0).max(100.0)),
                );
            }

            if !compact && expanded && !tl_snap.prompt_excerpt.is_empty() {
                ui.add_space(4.0);
                ui.add(
                    egui::Label::new(
                        RichText::new(format!("Prompt: {}", tl_snap.prompt_excerpt))
                            .size(9.6)
                            .color(theme.text_secondary),
                    )
                    .wrap(),
                );
            }

            if expanded && !tl_snap.steps.is_empty() {
                ui.add_space(4.0);
                let total_steps = tl_snap.steps.len();
                let start_idx = if compact && total_steps > 3 {
                    total_steps - 3
                } else {
                    0
                };
                if start_idx > 0 {
                    ui.label(
                        RichText::new(format!("+{start_idx} earlier step(s) in Chat Drawer"))
                            .size(9.0)
                            .color(theme.text_muted),
                    );
                    ui.add_space(2.0);
                }
                let step_w = (inner_w - 18.0).max(110.0);
                for (offset, step) in tl_snap.steps[start_idx..].iter().enumerate() {
                    let step_num = start_idx + offset + 1;
                    let (st_icon, st_col) = match step.status {
                        EigenThinkToolStepStatus::Running => (AppIcon::Clock, theme.accent_blue),
                        EigenThinkToolStepStatus::Succeeded => {
                            (AppIcon::CheckCircle, theme.accent_green)
                        }
                        EigenThinkToolStepStatus::Failed => {
                            (AppIcon::AlertTriangle, theme.accent_red)
                        }
                        EigenThinkToolStepStatus::SelfRepaired => {
                            (AppIcon::Wrench, theme.accent_orange)
                        }
                    };
                    theme
                        .glass_subpill_frame(8, Margin::symmetric(8, 4))
                        .show(ui, |ui| {
                            ui.set_width(step_w);
                            ui.set_max_width(step_w);
                            ui.horizontal_wrapped(|ui| {
                                ui.set_max_width(step_w);
                                ui.spacing_mut().item_spacing = Vec2::new(5.0, 2.0);
                                let _ = icons::draw_icon(ui, st_icon, 11.0, st_col);
                                ui.label(
                                    RichText::new(format!("#{step_num} / D{}", step.depth))
                                        .size(9.0)
                                        .strong()
                                        .color(theme.text_muted),
                                );
                                ui.label(
                                    RichText::new(&step.tool_name)
                                        .size(9.8)
                                        .monospace()
                                        .strong()
                                        .color(theme.text_primary),
                                );
                                if step.mutated_bim {
                                    icons::pill_badge(
                                        ui,
                                        AppIcon::Cube3D,
                                        "BIM",
                                        theme.accent_blue,
                                    );
                                }
                                if !step.timestamp.trim().is_empty() {
                                    ui.label(
                                        RichText::new(&step.timestamp)
                                            .size(8.8)
                                            .color(theme.text_muted),
                                    );
                                }
                            });
                            if !step.args_preview.trim().is_empty() {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&step.args_preview)
                                            .size(9.0)
                                            .monospace()
                                            .color(theme.text_secondary),
                                    )
                                    .wrap(),
                                );
                            }
                            if !step.summary.trim().is_empty() {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&step.summary)
                                            .size(9.4)
                                            .color(theme.text_primary),
                                    )
                                    .wrap(),
                                );
                            }
                        });
                    ui.add_space(3.0);
                }
            }

            if self.webllm_inflight_req_id.is_some()
                && !webllm_snap.streaming_text.trim().is_empty()
            {
                let (stream_vis, _) = crate::core::web_bridge::strip_qwen_think_blocks(
                    &webllm_snap.streaming_text,
                );
                if !stream_vis.is_empty() {
                    ui.add_space(3.0);
                    ui.add(
                        egui::Label::new(
                            RichText::new(stream_vis)
                                .size(10.2)
                                .color(theme.text_primary),
                        )
                        .wrap(),
                    );
                }
            }

            if tl_snap.status == EigenThinkTimelineRunStatus::Error {
                if let Some(err) = tl_snap.error_detail.as_deref() {
                    if !err.trim().is_empty() {
                        ui.add_space(3.0);
                        ui.add(
                            egui::Label::new(
                                RichText::new(err.trim())
                                    .size(9.6)
                                    .color(theme.accent_red),
                            )
                            .wrap(),
                        );
                    }
                }
            }
        });

        if stop_clicked {
            if self.webllm_inflight_req_id.is_some() {
                crate::core::web_bridge::webllm_interrupt_chat();
            }
            self.webllm_inflight_req_id = None;
            self.webllm_pending_prompt = None;
            self.webllm_pending_user_text = None;
            if let Some(tl) = self.eigenthink_tool_timeline.as_mut() {
                tl.status = EigenThinkTimelineRunStatus::Cancelled;
            }
            self.push_trace("Stopped EigenThink tool loop", false);
        }
        if undo_clicked && build_view.bim_bus.undo().is_some() {
            if let Some(tl) = self.eigenthink_tool_timeline.as_mut() {
                tl.any_bim_mutated = false;
            }
            self.push_trace("Undid last EigenThink BIM turn", true);
        }
        if open_chat_clicked {
            self.command_bar_expanded = true;
        }
        if toggle_expand {
            self.eigenthink_timeline_expanded = !self.eigenthink_timeline_expanded;
        }
        if hide_clicked {
            self.eigenthink_timeline_card_visible = false;
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_dynamic_island_resting_row(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
        members: &[StructuralMember],
        vault_connected: bool,
        vault_name: &str,
        cap_w: f32,
        is_mobile: bool,
        should_expand: bool,
        actions: &mut SpatialHudActions,
    ) {
        let prof_accent = match self.workspace_profile {
            WorkspaceProfile::CoreStructural => theme.accent_blue,
            WorkspaceProfile::ArchitectAndUrban => theme.accent_green,
            WorkspaceProfile::ResilienceAndResearch => theme.accent_orange,
            WorkspaceProfile::FullAecSuite => theme.text_secondary,
        };
        let prof_tip = format!("{} · Switch profile", self.workspace_profile.label());
        let vault_tip = if vault_connected {
            format!("Vault · {vault_name}")
        } else {
            "Mount vault".to_string()
        };
        let show_labels = cap_w >= 300.0;
        let show_glance = cap_w >= 320.0;

        let mut draw_left = |this: &mut Self, ui: &mut Ui, actions: &mut SpatialHudActions| {
            // 1. Vault icon
            if Self::glass_icon_button(
                ui,
                theme,
                AppIcon::Folder,
                if vault_connected {
                    this.vault_drawer_open
                } else {
                    false
                },
                if vault_connected {
                    theme.accent_green
                } else {
                    theme.accent_blue
                },
                &vault_tip,
            )
            .clicked()
            {
                if vault_connected {
                    this.toggle_exclusive_drawer("vault");
                } else {
                    actions.add_vault_folder = true;
                }
            }

            // 2. Icon-only Workspace Profile switcher (no "CORE" text)
            if Self::glass_icon_button(
                ui,
                theme,
                this.workspace_profile.icon(),
                this.workspace_profile_picker_open,
                prof_accent,
                &prof_tip,
            )
            .clicked()
            {
                this.toggle_exclusive_drawer("workspace_profile");
            }

            // 3. Smart 1-click context action button
            if universal_canvas.ortho_2d.is_active() {
                let clicked = if show_labels {
                    Self::glass_pill_button(
                        ui,
                        theme,
                        Some(AppIcon::Globe),
                        "3D",
                        false,
                        theme.accent_green,
                        "Return to 3D Earth",
                    )
                    .clicked()
                } else {
                    Self::glass_icon_button(
                        ui,
                        theme,
                        AppIcon::Globe,
                        false,
                        theme.accent_green,
                        "Return to 3D Earth",
                    )
                    .clicked()
                };
                if clicked {
                    universal_canvas.set_ortho_2d_view(
                        crate::views::universal_canvas::Ortho2DViewMode::Earth3D,
                        &build_view.bim_bus.project,
                    );
                }
            } else if universal_canvas.active_site_parcel.is_none() {
                let clicked = if show_labels {
                    Self::glass_pill_button(
                        ui,
                        theme,
                        Some(AppIcon::Target),
                        "Pick Lot",
                        universal_canvas.parcel_pick_active,
                        theme.accent_blue,
                        "Trace site boundary",
                    )
                    .clicked()
                } else {
                    Self::glass_icon_button(
                        ui,
                        theme,
                        AppIcon::Target,
                        universal_canvas.parcel_pick_active,
                        theme.accent_blue,
                        "Trace site boundary",
                    )
                    .clicked()
                };
                if clicked {
                    universal_canvas.start_site_parcel_pick();
                }
            } else if build_view.bim_bus.project.is_empty() {
                let clicked = if show_labels {
                    Self::glass_pill_button(
                        ui,
                        theme,
                        Some(AppIcon::Building),
                        "Frame",
                        false,
                        theme.accent_green,
                        "Generate site RC frame",
                    )
                    .clicked()
                } else {
                    Self::glass_icon_button(
                        ui,
                        theme,
                        AppIcon::Building,
                        false,
                        theme.accent_green,
                        "Generate site RC frame",
                    )
                    .clicked()
                };
                if clicked {
                    if let Some(parcel) = universal_canvas.active_site_parcel.clone() {
                        let proj = crate::core::gis::build_site_fitted_bim_project(
                            &parcel, 3, 6.0, 3.6,
                        );
                        build_view.bim_bus = crate::core::BimCommandBus::from_project(proj);
                        universal_canvas.hardware_shadows_enabled = true;
                        actions.sync_fem_and_earth = true;
                        actions.fit_camera = true;
                    }
                }
            } else if universal_canvas.last_e2e_audit.is_none() {
                let clicked = if show_labels {
                    Self::glass_pill_button(
                        ui,
                        theme,
                        Some(AppIcon::Bolt),
                        "Audit",
                        false,
                        theme.accent_orange,
                        "Solve & audit model",
                    )
                    .clicked()
                } else {
                    Self::glass_icon_button(
                        ui,
                        theme,
                        AppIcon::Bolt,
                        false,
                        theme.accent_orange,
                        "Solve & audit model",
                    )
                    .clicked()
                };
                if clicked {
                    let _ = universal_canvas.run_end_to_end_audit(&build_view.bim_bus.project);
                    this.toggle_exclusive_drawer("calc_trace");
                    actions.sync_fem_and_earth = true;
                }
            } else if let Some(ref rep) = universal_canvas.last_e2e_audit {
                let (lbl, col) = if rep.overall_passed {
                    ("PASS", theme.accent_green)
                } else {
                    ("FAIL", theme.accent_red)
                };
                let clicked = if show_labels {
                    Self::glass_pill_button(
                        ui,
                        theme,
                        Some(AppIcon::Clipboard),
                        lbl,
                        this.calc_trace_drawer_open,
                        col,
                        "Open calc trace",
                    )
                    .clicked()
                } else {
                    Self::glass_icon_button(
                        ui,
                        theme,
                        AppIcon::Clipboard,
                        this.calc_trace_drawer_open,
                        col,
                        "Open calc trace",
                    )
                    .clicked()
                };
                if clicked {
                    this.toggle_exclusive_drawer("calc_trace");
                }
            }

            // 4. Single live interactive glance chip (wide enough only)
            if show_glance {
                if universal_canvas.ortho_2d.is_active() {
                    let sheet_lbl = if universal_canvas.ortho_2d.mode
                        == crate::views::universal_canvas::Ortho2DViewMode::FloorPlan
                    {
                        let (_, lname, _) = universal_canvas
                            .ortho_2d
                            .resolved_active_level(&build_view.bim_bus.project);
                        format!("Plan · {lname}")
                    } else {
                        universal_canvas.ortho_2d.mode.short_label().to_string()
                    };
                    if Self::glass_pill_button(
                        ui,
                        theme,
                        Some(AppIcon::Layers),
                        sheet_lbl,
                        false,
                        theme.accent_blue,
                        "Switch view",
                    )
                    .clicked()
                    {
                        this.toggle_exclusive_drawer("view_modes");
                    }
                } else if universal_canvas.last_e2e_audit.is_some() && !members.is_empty() {
                    let max_dcr = members
                        .iter()
                        .map(|m| m.utilization)
                        .fold(0.0_f64, f64::max);
                    let dcr_col = if max_dcr >= 1.0 {
                        theme.accent_red
                    } else if max_dcr >= 0.75 {
                        theme.accent_orange
                    } else {
                        theme.accent_green
                    };
                    let dcr_active = universal_canvas.earth_bim_author.active_lens
                        == crate::views::universal_canvas::EarthBimLens::DcrHeatmap;
                    if Self::glass_pill_button(
                        ui,
                        theme,
                        Some(AppIcon::ChartLine),
                        format!("DCR {:.0}%", max_dcr * 100.0),
                        dcr_active,
                        dcr_col,
                        "Toggle DCR heatmap",
                    )
                    .clicked()
                    {
                        universal_canvas.earth_bim_author.active_lens = if dcr_active {
                            crate::views::universal_canvas::EarthBimLens::Clean
                        } else {
                            crate::views::universal_canvas::EarthBimLens::DcrHeatmap
                        };
                    }
                } else if let Some(ref parcel) = universal_canvas.active_site_parcel {
                    if Self::glass_pill_button(
                        ui,
                        theme,
                        Some(AppIcon::Target),
                        format!("Lot {:.0}m²", parcel.area_m2),
                        false,
                        theme.accent_green,
                        "Site tools",
                    )
                    .clicked()
                    {
                        this.enter_domain_layer(WorkspaceDomainLayer::SiteAndEarth);
                        this.active_ribbon_tab = RibbonCategoryTab::Planning;
                        this.mobile_deck_pinned = true;
                    }
                } else if universal_canvas.world_map.zoom_level >= 7.5
                    && universal_canvas.cursor_dem_elev_m.is_some()
                {
                    let el = universal_canvas.cursor_dem_elev_m.unwrap_or(0.0);
                    let dem_on = universal_canvas.earth_dem_cache.enabled;
                    if Self::glass_pill_button(
                        ui,
                        theme,
                        Some(AppIcon::Mountain),
                        format!("EL {el:+.0}m"),
                        dem_on,
                        theme.accent_green,
                        "Toggle 3D terrain",
                    )
                    .clicked()
                    {
                        universal_canvas.earth_dem_cache.enabled = !dem_on;
                    }
                } else {
                    let mode = universal_canvas.real_earth_basemap;
                    if Self::glass_pill_button(
                        ui,
                        theme,
                        Some(AppIcon::Globe),
                        mode.short_label(),
                        mode.uses_live_tiles(),
                        theme.accent_blue,
                        "Cycle basemap",
                    )
                    .clicked()
                    {
                        universal_canvas.real_earth_basemap = mode.cycle_next();
                    }
                }
            }
        };

        let draw_right = |this: &mut Self, ui: &mut Ui, reverse: bool| {
            let order = if reverse { [2, 1, 0] } else { [0, 1, 2] };
            for slot in order {
                match slot {
                    0 => {
                        if Self::glass_icon_button(
                            ui,
                            theme,
                            if this.context_picker_open {
                                AppIcon::Close
                            } else {
                                AppIcon::Plus
                            },
                            this.context_picker_open,
                            theme.accent_blue,
                            "Attach @context",
                        )
                        .clicked()
                        {
                            this.toggle_exclusive_drawer("context");
                        }
                    }
                    1 => {
                        if Self::glass_icon_button(
                            ui,
                            theme,
                            AppIcon::Clock,
                            this.history_popover_open,
                            theme.accent_blue,
                            "History",
                        )
                        .clicked()
                        {
                            this.toggle_exclusive_drawer("history");
                        }
                    }
                    _ => {
                        if !should_expand
                            && Self::glass_icon_button(
                                ui,
                                theme,
                                AppIcon::Layers,
                                false,
                                theme.accent_blue,
                                "Open Workspace Domains",
                            )
                            .clicked()
                        {
                            this.active_domain_layer = WorkspaceDomainLayer::Hub;
                            this.mobile_deck_pinned = true;
                        }
                    }
                }
            }
        };

        if is_mobile {
            ui.horizontal(|ui| {
                ui.set_width(cap_w);
                ui.spacing_mut().item_spacing.x = 5.0;
                draw_left(self, ui, actions);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    draw_right(self, ui, true);
                });
            });
        } else {
            ui.horizontal(|ui| {
                ui.set_width(cap_w);
                ui.spacing_mut().item_spacing.x = 6.0;
                draw_left(self, ui, actions);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    draw_right(self, ui, true);
                });
            });
        }
    }

    /// Renders all Antigravity floating HUD layers (legacy zero-vault wrapper kept compatible for tests).
    #[allow(clippy::too_many_arguments)]
    pub fn render_hud_overlays(
        &mut self,
        ctx: &egui::Context,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
        ai_assistant: &mut AiAssistantView,
        members: &[StructuralMember],
        projects: &[ProjectItem],
        db_components: &mut Vec<DatabaseComponent>,
    ) -> SpatialHudActions {
        self.render_hud_overlays_with_vault(
            ctx,
            theme,
            universal_canvas,
            build_view,
            ai_assistant,
            members,
            projects,
            db_components,
            &[],
        )
    }
}

/// Host abstraction allowing `EigenGraphApp` to render full Settings, Engineering Module Sheets,
/// Vault Setup, Import Archive, and Shortcuts/Quick-Jump natively inside the single Dynamic Island
/// without detached pop-up windows or overlapping mutable borrows.
pub trait SpatialIslandHost {
    fn island_theme(&self) -> MacTheme;
    #[allow(clippy::type_complexity)]
    fn split_island_refs(
        &mut self,
    ) -> (
        &MacTheme,
        &mut UniversalCanvasState,
        &mut BuildView,
        &mut AiAssistantView,
        &[StructuralMember],
        &[ProjectItem],
        &mut Vec<DatabaseComponent>,
        &[crate::core::vault::PersonalVaultProjectEntry],
    );
}

pub(super) struct BorrowedIslandHost<'a> {
    pub(super) theme: &'a MacTheme,
    pub(super) universal_canvas: &'a mut UniversalCanvasState,
    pub(super) build_view: &'a mut BuildView,
    pub(super) ai_assistant: &'a mut AiAssistantView,
    pub(super) members: &'a [StructuralMember],
    pub(super) projects: &'a [ProjectItem],
    pub(super) db_components: &'a mut Vec<DatabaseComponent>,
    pub(super) vault_projects: &'a [crate::core::vault::PersonalVaultProjectEntry],
}

impl<'a> SpatialIslandHost for BorrowedIslandHost<'a> {
    fn island_theme(&self) -> MacTheme {
        self.theme.clone()
    }

    fn split_island_refs(
        &mut self,
    ) -> (
        &MacTheme,
        &mut UniversalCanvasState,
        &mut BuildView,
        &mut AiAssistantView,
        &[StructuralMember],
        &[ProjectItem],
        &mut Vec<DatabaseComponent>,
        &[crate::core::vault::PersonalVaultProjectEntry],
    ) {
        (
            self.theme,
            self.universal_canvas,
            self.build_view,
            self.ai_assistant,
            self.members,
            self.projects,
            self.db_components,
            self.vault_projects,
        )
    }
}

impl SpatialWorkspaceState {
    /// Renders the Single Unified Floating Dynamic Island HUD over the 100% Full-Canvas workspace
    /// (ZERO side panels, ZERO detached pop-ups, ZERO corner chrome).
    #[allow(clippy::too_many_arguments)]
    pub fn render_hud_overlays_with_vault(
        &mut self,
        ctx: &egui::Context,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
        ai_assistant: &mut AiAssistantView,
        members: &[StructuralMember],
        projects: &[ProjectItem],
        db_components: &mut Vec<DatabaseComponent>,
        vault_projects: &[crate::core::vault::PersonalVaultProjectEntry],
    ) -> SpatialHudActions {
        let mut host = BorrowedIslandHost {
            theme,
            universal_canvas,
            build_view,
            ai_assistant,
            members,
            projects,
            db_components,
            vault_projects,
        };
        self.render_hud_overlays_with_host(ctx, &mut host, None, |_, _| {})
    }

    /// Renders the Single Unified Dynamic Island HUD with an optional embedded wide panel
    /// (Settings, Engineering Module Sheet, Vault Setup, Import Archive, or Shortcuts/Quick-Jump)
    /// hosted seamlessly inside the exact same morphing Liquid Glass Dynamic Island frame.
    #[allow(clippy::too_many_arguments)]
    pub fn render_hud_overlays_with_host<H, F>(
        &mut self,
        ctx: &egui::Context,
        host: &mut H,
        embedded_panel: Option<(&str, AppIcon, &mut bool)>,
        render_embedded_panel: F,
    ) -> SpatialHudActions
    where
        H: SpatialIslandHost,
        F: FnOnce(&mut Ui, &mut H),
    {
        let mut actions = SpatialHudActions::default();
        self.hud_rects.clear();
        self.active_canvas_mode = SpatialCanvasMode::EarthGlobe;
        {
            let (_, universal_canvas, build_view, _, _, _, _, _) = host.split_island_refs();
            universal_canvas.globe_mode = !universal_canvas.ortho_2d.is_active();

            // Keep Earth 3D BIM Authoring Config synchronized with active Story & Element Dimensions
            let (sync_base_id, sync_top_id, _, _) =
                self.active_base_and_top_levels(&build_view.bim_bus.project);
            universal_canvas.earth_bim_author.base_level_id = sync_base_id;
            universal_canvas.earth_bim_author.top_level_id = sync_top_id;
            universal_canvas.earth_bim_author.col_width_mm = build_view.author_col_width_mm;
            universal_canvas.earth_bim_author.col_depth_mm = build_view.author_col_depth_mm;
            universal_canvas.earth_bim_author.beam_width_mm = build_view.author_beam_width_mm;
            universal_canvas.earth_bim_author.beam_depth_mm = build_view.author_beam_depth_mm;
            universal_canvas.earth_bim_author.wall_thickness_mm = build_view.author_wall_thickness_mm;
            universal_canvas.earth_bim_author.footing_size_mm = build_view.author_footing_size_mm;
            universal_canvas.earth_bim_author.erection_day_limit = self.active_4d_day as usize;
            universal_canvas.earth_bim_author.active_tool = match build_view.ground_author_tool {
                Ground3DAuthorTool::Orbit => {
                    if matches!(
                        universal_canvas.earth_bim_author.active_tool,
                        crate::views::universal_canvas::EarthBimTool::Slab
                            | crate::views::universal_canvas::EarthBimTool::Door
                            | crate::views::universal_canvas::EarthBimTool::Window
                            | crate::views::universal_canvas::EarthBimTool::Road
                            | crate::views::universal_canvas::EarthBimTool::Bridge
                            | crate::views::universal_canvas::EarthBimTool::Zone
                    ) {
                        universal_canvas.earth_bim_author.active_tool
                    } else {
                        crate::views::universal_canvas::EarthBimTool::None
                    }
                }
                Ground3DAuthorTool::Column => crate::views::universal_canvas::EarthBimTool::Column,
                Ground3DAuthorTool::Beam => crate::views::universal_canvas::EarthBimTool::Beam,
                Ground3DAuthorTool::Wall => crate::views::universal_canvas::EarthBimTool::Wall,
                Ground3DAuthorTool::Footing => crate::views::universal_canvas::EarthBimTool::Footing,
            };
            if let Some(earth_snap) = universal_canvas.earth_bim_author.hover_snap_mm {
                build_view.hover_3d_ground_snap_mm = Some(earth_snap);
            }
            if let Some(earth_start) = universal_canvas.earth_bim_author.pending_start_mm {
                build_view.pending_3d_start_mm = Some(earth_start);
            }
        }

        let vp = MacTheme::viewport_size(ctx);
        let is_mobile = vp.x < MacTheme::MOBILE_BREAKPOINT;

        // Alt+1..4 Quick Studio Tab Shortcuts (opens & switches Dynamic Island Segmented Deck)
        ctx.input_mut(|i| {
            let tab_hotkey = if i.consume_key(egui::Modifiers::ALT, egui::Key::Num1) {
                Some(DynamicIslandStudioTab::ViewAndLens)
            } else if i.consume_key(egui::Modifiers::ALT, egui::Key::Num2) {
                Some(DynamicIslandStudioTab::BimAndStory)
            } else if i.consume_key(egui::Modifiers::ALT, egui::Key::Num3) {
                Some(DynamicIslandStudioTab::GisAndSite)
            } else if i.consume_key(egui::Modifiers::ALT, egui::Key::Num4) {
                Some(DynamicIslandStudioTab::CadAndExport)
            } else {
                None
            };
            if let Some(tab) = tab_hotkey {
                self.studio_tab = tab;
                self.hover_more_tools_open = tab == DynamicIslandStudioTab::CadAndExport;
                self.active_ribbon_tab = match tab {
                    DynamicIslandStudioTab::ViewAndLens | DynamicIslandStudioTab::BimAndStory => {
                        RibbonCategoryTab::Modeling
                    }
                    DynamicIslandStudioTab::GisAndSite => RibbonCategoryTab::Planning,
                    DynamicIslandStudioTab::CadAndExport => RibbonCategoryTab::Export,
                };
                self.mobile_deck_pinned = true;
            }
        });

        // Unified Morphing Floating Dynamic Island (hosts ALL tools, drawers, Smart Inspector,
        // Settings, Vault Setup, Import, Shortcuts & Engineering Sheets in ONE single glass frame!)
        let island_actions = self.render_dynamic_island_with_host(
            ctx,
            host,
            vp,
            is_mobile,
            embedded_panel,
            render_embedded_panel,
        );
        actions.merge(island_actions);

        actions
    }

    #[allow(clippy::too_many_arguments)]
    /// Renders a sleek single-row horizontal-scrollable context strip inside the Dynamic Island
    /// combining active lens/tool readouts with clickable Real Earth, 2D sheet, Site, Seismic,
    /// DCR, Audit, North-reset, and Coordinate pills.
    fn render_active_lens_and_manual_tool_strip(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
        members: &[StructuralMember],
        actions: &mut SpatialHudActions,
        cap_w: f32,
    ) {
        let has_lens_or_tool = self.active_lens != SpatialLens::Clean
            || universal_canvas.earth_fem_cache.n1_simulation.is_some()
            || universal_canvas.district_hazard.any_active()
            || universal_canvas.subsurface_ssi.ssi_coupling_enabled
            || universal_canvas.subsurface_ssi.xray_subsurface_visible
            || universal_canvas.ifcx_diff_overlay_active
            || universal_canvas.portfolio_retrofit_config.overlay_visible
            || universal_canvas.last_retrofit_report.is_some()
            || universal_canvas.last_crc_cascade_report.is_some()
            || universal_canvas.replay_async_manager.is_running()
            || universal_canvas.last_ground_motion_replay_report.is_some()
            || build_view.ground_author_tool != Ground3DAuthorTool::Orbit
            || universal_canvas.earth_bim_author.active_tool
                != crate::views::universal_canvas::EarthBimTool::None
            || universal_canvas.placing_unlocated_rel_path.is_some()
            || universal_canvas.active_tool != UniversalCanvasTool::SelectPan
            || universal_canvas.measure_active;
        let has_strip = has_lens_or_tool
            || universal_canvas.globe_mode
            || universal_canvas.ortho_2d.is_active();
        if !has_strip {
            return;
        }
        ui.add_space(2.0);
        let clamped_w = cap_w.min(ui.available_width().max(130.0));
        theme
            .glass_subpill_frame(10, Margin::symmetric(6, 2))
            .show(ui, |ui| {
                let inner_w = (clamped_w - 14.0).max(120.0);
                ui.set_width(inner_w);
                ui.set_max_width(inner_w);
                let mut scroll_style = egui::style::ScrollStyle::floating();
                scroll_style.bar_width = 3.5;
                scroll_style.bar_inner_margin = 2.0;
                scroll_style.bar_outer_margin = 1.0;
                ui.style_mut().spacing.scroll = scroll_style;
                ScrollArea::horizontal()
                    .id_salt("island_context_strip")
                    .max_width(inner_w)
                    .max_height(26.0)
                    .auto_shrink([false, true])
                    .scroll_bar_visibility(
                        egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded,
                    )
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 5.0;
            if let Some(n1) = universal_canvas.earth_fem_cache.n1_simulation.clone() {
                let status_col = if n1.report.is_kinematic_mechanism {
                    theme.accent_red
                } else if n1.report.post_max_dcr >= 0.85 {
                    theme.accent_orange
                } else {
                    theme.accent_green
                };
                icons::pill_badge(
                    ui,
                    AppIcon::Bolt,
                    if n1.report.is_kinematic_mechanism {
                        format!("N-1 {} • MECHANISM", n1.removed_name)
                    } else {
                        format!("N-1 {} • EigenGate {:.2}", n1.removed_name, n1.report.residual_eigengate)
                    },
                    status_col,
                );
                ui.label(
                    RichText::new(format!(
                        "DCR {:.0}%→{:.0}% • Δ {:.1}→{:.1}mm • +{} Crit",
                        n1.report.baseline_max_dcr * 100.0,
                        n1.report.post_max_dcr * 100.0,
                        n1.report.baseline_max_disp_mm,
                        n1.report.post_max_disp_mm,
                        n1.report.newly_critical_fem_ids.len()
                    ))
                    .size(9.3)
                    .monospace()
                    .color(theme.text_primary),
                );
                if Self::glass_pill_button(
                    ui,
                    theme,
                    Some(AppIcon::CheckCircle),
                    "Restore",
                    false,
                    theme.accent_green,
                    "Restore removed member and return to intact 6-DOF equilibrium",
                )
                .clicked()
                {
                    actions.restore_n1_simulation = true;
                }
            }
            if let Some(rel) = universal_canvas.placing_unlocated_rel_path.clone() {
                let short_n = rel.split('/').next_back().unwrap_or(&rel);
                icons::pill_badge(
                    ui,
                    AppIcon::Target,
                    format!(
                        "Place '{}' • {:.0}°",
                        short_n, universal_canvas.placing_heading_deg
                    ),
                    theme.accent_orange,
                );
                if Self::glass_pill_button(
                    ui,
                    theme,
                    None,
                    "-15°",
                    false,
                    theme.accent_blue,
                    "Rotate North azimuth -15 deg (Q)",
                )
                .clicked()
                {
                    universal_canvas.placing_heading_deg =
                        (universal_canvas.placing_heading_deg - 15.0).rem_euclid(360.0);
                }
                if Self::glass_pill_button(
                    ui,
                    theme,
                    None,
                    "+15°",
                    false,
                    theme.accent_blue,
                    "Rotate North azimuth +15 deg (E)",
                )
                .clicked()
                {
                    universal_canvas.placing_heading_deg =
                        (universal_canvas.placing_heading_deg + 15.0).rem_euclid(360.0);
                }
                if let Some(az) = universal_canvas.active_vector_snap_az_deg {
                    if Self::glass_pill_button(
                        ui,
                        theme,
                        None,
                        format!("Align {az:.0}° [A]"),
                        false,
                        theme.accent_green,
                        "Align building azimuth directly to snapped vector road/parcel boundary",
                    )
                    .clicked()
                    {
                        universal_canvas.placing_heading_deg = az.rem_euclid(360.0);
                    }
                }
                if Self::glass_pill_button(ui, theme, None, "Cancel", false, theme.accent_red, "")
                    .clicked()
                {
                    universal_canvas.placing_unlocated_rel_path = None;
                    universal_canvas.placing_hover_lat_lon = None;
                }
            }
            if self.active_lens != SpatialLens::Clean {
                icons::pill_badge(
                    ui,
                    AppIcon::Target,
                    format!("Lens: {}", self.active_lens.label()),
                    theme.accent_blue,
                );
                if self.active_lens == SpatialLens::Erection4D {
                    ui.spacing_mut().slider_width = if cap_w < 380.0 { 88.0 } else { 140.0 };
                    ui.add(egui::Slider::new(&mut self.active_4d_day, 1..=180).text("Day"));
                    build_view.simulation_4d_day = self.active_4d_day as usize;
                } else if self.active_lens == SpatialLens::DeformedShape {
                    ui.spacing_mut().slider_width = if cap_w < 380.0 { 76.0 } else { 118.0 };
                    ui.add(
                        egui::Slider::new(&mut universal_canvas.earth_bim_author.deform_scale, 1.0..=150.0)
                            .suffix("x")
                            .fixed_decimals(0),
                    );
                    let fc = &universal_canvas.earth_fem_cache;
                    ui.label(
                        RichText::new(format!(
                            "Δ={:.1}mm • Drift={:.2}% • Vb={:.0}kN",
                            fc.max_disp_mm,
                            fc.max_story_drift_ratio * 100.0,
                            fc.seismic_base_shear_kn.max(fc.wind_base_shear_kn)
                        ))
                        .size(9.3)
                        .monospace()
                        .color(theme.text_primary),
                    );
                } else if self.active_lens == SpatialLens::ModalVibration {
                    let mode_cnt = universal_canvas.earth_fem_cache.modal_modes.len().clamp(1, 3);
                    for m_idx in 0..mode_cnt {
                        let act = universal_canvas.earth_bim_author.active_modal_mode == m_idx;
                        if Self::glass_pill_button(
                            ui,
                            theme,
                            None,
                            format!("M{}", m_idx + 1),
                            act,
                            theme.accent_blue,
                            "Select dynamic natural vibration eigenmode",
                        )
                        .clicked()
                        {
                            universal_canvas.earth_bim_author.active_modal_mode = m_idx;
                        }
                    }
                    let playing = universal_canvas.earth_bim_author.modal_anim_playing;
                    if Self::glass_pill_button(
                        ui,
                        theme,
                        None,
                        if playing { "Pause" } else { "Play" },
                        playing,
                        theme.accent_green,
                        "Toggle live sinusoidal eigenmode animation",
                    )
                    .clicked()
                    {
                        universal_canvas.earth_bim_author.modal_anim_playing = !playing;
                    }
                    ui.spacing_mut().slider_width = if cap_w < 380.0 { 64.0 } else { 96.0 };
                    ui.add(
                        egui::Slider::new(&mut universal_canvas.earth_bim_author.deform_scale, 5.0..=120.0)
                            .suffix("x")
                            .fixed_decimals(0),
                    );
                    let m_slot = universal_canvas
                        .earth_bim_author
                        .active_modal_mode
                        .min(universal_canvas.earth_fem_cache.modal_modes.len().saturating_sub(1));
                    if let Some(m) = universal_canvas.earth_fem_cache.modal_modes.get(m_slot) {
                        ui.label(
                            RichText::new(format!(
                                "T={:.2}s • f={:.2}Hz • Mx={:.0}%",
                                m.period_s, m.frequency_hz, m.mass_participation_ratio_x
                            ))
                            .size(9.3)
                            .monospace()
                            .color(theme.text_primary),
                        );
                    }
                } else if self.active_lens == SpatialLens::TimeHistoryReplay {
                    let playing = universal_canvas.replay_anim_playing;
                    if Self::glass_pill_button(
                        ui,
                        theme,
                        None,
                        if playing { "Pause" } else { "Play" },
                        playing,
                        theme.accent_green,
                        "Toggle live 60 FPS earthquake ground-motion replay",
                    )
                    .clicked()
                    {
                        universal_canvas.replay_anim_playing = !playing;
                    }
                    if let Some(ref rep) = universal_canvas.last_ground_motion_replay_report {
                        if Self::glass_pill_button(
                            ui,
                            theme,
                            None,
                            "Peak t*",
                            false,
                            theme.accent_orange,
                            "Jump to peak seismic inter-story drift instant",
                        )
                        .clicked()
                        {
                            universal_canvas.replay_cursor_time_s = rep.peak_time_s;
                            universal_canvas.replay_anim_playing = false;
                        }
                        let fr = rep.sample_interpolated(universal_canvas.replay_cursor_time_s);
                        ui.label(
                            RichText::new(format!(
                                "t={:.1}/{:.0}s • Drift {:.2}% • Hinges IO:{} LS:{} CP:{} M:{}",
                                fr.time_s,
                                rep.total_duration_s,
                                fr.roof_drift_ratio * 100.0,
                                fr.count_io,
                                fr.count_ls,
                                fr.count_cp,
                                fr.count_mechanism
                            ))
                            .size(9.2)
                            .monospace()
                            .color(theme.text_primary),
                        );
                    }
                    if Self::glass_pill_button(
                        ui,
                        theme,
                        None,
                        "Replay UI",
                        self.ground_motion_drawer_open,
                        theme.accent_blue,
                        "Open Live Earthquake Replay & Async StructGNN-CRC drawer",
                    )
                    .clicked()
                    {
                        self.toggle_exclusive_drawer("ground_motion");
                    }
                } else if self.active_lens == SpatialLens::ShmDigitalTwin {
                    if let Some(ref shm) = universal_canvas.last_shm_twin_report {
                        let [pr, pg, pb] = shm.atc20_placard.badge_color_rgb();
                        ui.label(
                            RichText::new(format!(
                                "ATC-20 {} • f1 {:.2}Hz ({:+.1}%) • MAC {:.2} • K_ret {:.0}%",
                                shm.atc20_placard.short_label(),
                                shm.observed_freq_1_hz,
                                shm.freq_shift_pct,
                                shm.mac_mode_1,
                                shm.global_stiffness_retention_pct
                            ))
                            .size(9.2)
                            .monospace()
                            .color(Color32::from_rgb(pr, pg, pb)),
                        );
                    }
                    if Self::glass_pill_button(
                        ui,
                        theme,
                        None,
                        "SHM UI",
                        self.shm_drawer_open,
                        theme.accent_green,
                        "Open Live SHM Digital Twin & ATC-20 Placard drawer",
                    )
                    .clicked()
                    {
                        self.toggle_exclusive_drawer("shm");
                    }
                }
                if universal_canvas.evacuation_config.overlay_visible {
                    if let Some(ref evac) = universal_canvas.last_evacuation_report {
                        let col = if evac.isolated_building_count > 0
                            || evac.network_connectivity_pct < 60.0
                        {
                            theme.accent_red
                        } else if evac.degraded_edges > 0 || evac.blocked_edges > 0 {
                            theme.accent_orange
                        } else {
                            theme.accent_green
                        };
                        ui.label(
                            RichText::new(format!(
                                "Evac Conn {:.0}% • Resp {:.0}/100 • Iso {}",
                                evac.network_connectivity_pct,
                                evac.responder_accessibility_score,
                                evac.isolated_building_count
                            ))
                            .size(9.2)
                            .monospace()
                            .color(col),
                        );
                        if Self::glass_pill_button(
                            ui,
                            theme,
                            None,
                            "Evac UI",
                            self.evacuation_drawer_open,
                            theme.accent_green,
                            "Open Evacuation Routing & Emergency Lifelines drawer",
                        )
                        .clicked()
                        {
                            self.toggle_exclusive_drawer("evacuation");
                        }
                    }
                }
                if universal_canvas.shm_watchdog.is_streaming()
                    || universal_canvas.shm_watchdog.total_packets_ingested > 0
                {
                    let wd = &universal_canvas.shm_watchdog;
                    let [wr, wg, wb] = wd.alert_level.badge_color_rgb();
                    let mode_tag = if wd.ws_connected { "LIVE WS" } else { "SIM" };
                    ui.label(
                        RichText::new(format!(
                            "{mode_tag} {} • STA/LTA {:.2} • {} pkt",
                            wd.alert_level.short_label(),
                            wd.current_sta_lta,
                            wd.total_packets_ingested
                        ))
                        .size(9.2)
                        .monospace()
                        .color(Color32::from_rgb(wr, wg, wb)),
                    );
                    if Self::glass_pill_button(
                        ui,
                        theme,
                        None,
                        "Watchdog",
                        self.shm_drawer_open && self.shm_drawer_tab == 2,
                        Color32::from_rgb(wr, wg, wb),
                        "Open Live WebSocket SHM Watchdog & Rolling Anomaly Stream",
                    )
                    .clicked()
                    {
                        self.shm_drawer_tab = 2;
                        self.open_shm_drawer();
                    }
                }
                if universal_canvas.collab_state.config.risk_heatmap_visible {
                    let metric_lbl = universal_canvas.collab_state.config.risk_metric.short_label();
                    if Self::glass_pill_button(
                        ui,
                        theme,
                        Some(AppIcon::Flame),
                        format!("Risk Map: {metric_lbl}"),
                        self.collab_drawer_open && self.collab_drawer_tab == 1,
                        theme.accent_red,
                        "Open 3D District Risk Field Heatmap & Hotspot drawer",
                    )
                    .clicked()
                    {
                        self.open_collab_drawer(1);
                    }
                }
            }
            if let crate::core::ground_motion_replay::AsyncReplayJobPhase::Running {
                progress,
                stage_label,
                ..
            } = &universal_canvas.replay_async_manager.phase
            {
                icons::pill_badge(
                    ui,
                    AppIcon::Bolt,
                    format!("Async CRC {:.0}% • {}", progress * 100.0, stage_label),
                    theme.accent_orange,
                );
                ui.ctx().request_repaint();
            }
            if universal_canvas.ortho_2d.is_active() {
                let sheet_lbl = if universal_canvas.ortho_2d.mode
                    == crate::views::universal_canvas::Ortho2DViewMode::FloorPlan
                {
                    let (_, lname, _) = universal_canvas
                        .ortho_2d
                        .resolved_active_level(&build_view.bim_bus.project);
                    format!("Plan · {lname}")
                } else {
                    universal_canvas.ortho_2d.mode.short_label().to_string()
                };
                if Self::glass_pill_button(
                    ui,
                    theme,
                    Some(AppIcon::Layers),
                    sheet_lbl,
                    false,
                    theme.accent_blue,
                    "Switch view",
                )
                .clicked()
                {
                    self.toggle_exclusive_drawer("view_modes");
                }
                if Self::glass_pill_button(
                    ui,
                    theme,
                    Some(AppIcon::Globe),
                    "Earth 3D",
                    false,
                    theme.accent_green,
                    "Return to 3D Earth",
                )
                .clicked()
                {
                    universal_canvas.set_ortho_2d_view(
                        crate::views::universal_canvas::Ortho2DViewMode::Earth3D,
                        &build_view.bim_bus.project,
                    );
                }
            }
            if universal_canvas.globe_mode {
                // 1. Basemap switcher
                let bm = universal_canvas.real_earth_basemap;
                if Self::glass_pill_button(
                    ui,
                    theme,
                    Some(AppIcon::Globe),
                    bm.short_label(),
                    bm.uses_live_tiles(),
                    theme.accent_blue,
                    "Cycle basemap",
                )
                .clicked()
                {
                    universal_canvas.real_earth_basemap = bm.cycle_next();
                }

                // 2. 3D Terrain DEM toggle
                if universal_canvas.world_map.zoom_level >= 7.5 {
                    let dem_on = universal_canvas.earth_dem_cache.enabled;
                    let dem_lbl = if !dem_on {
                        "DEM Off".to_string()
                    } else if let Some(el) = universal_canvas.cursor_dem_elev_m {
                        format!("EL {el:+.0}m")
                    } else {
                        "DEM".to_string()
                    };
                    if Self::glass_pill_button(
                        ui,
                        theme,
                        Some(AppIcon::Mountain),
                        dem_lbl,
                        dem_on,
                        theme.accent_green,
                        "Toggle 3D terrain",
                    )
                    .clicked()
                    {
                        universal_canvas.earth_dem_cache.enabled = !dem_on;
                    }
                }

                // 3. 3D OSM buildings toggle
                if universal_canvas.world_map.zoom_level >= crate::core::gis::OSM_MIN_DISPLAY_ZOOM {
                    let osm_on = universal_canvas.earth_osm_cache.enabled;
                    let osm_lbl = if !osm_on {
                        "OSM Off".to_string()
                    } else if universal_canvas.earth_osm_cache.in_flight_count() > 0 {
                        "OSM...".to_string()
                    } else {
                        let b_cnt = universal_canvas.earth_osm_cache.total_buildings_cached();
                        if b_cnt > 0 {
                            format!("OSM {b_cnt}")
                        } else {
                            "OSM".to_string()
                        }
                    };
                    if Self::glass_pill_button(
                        ui,
                        theme,
                        Some(AppIcon::Building),
                        osm_lbl,
                        osm_on,
                        theme.accent_blue,
                        "Toggle 3D buildings",
                    )
                    .clicked()
                    {
                        universal_canvas.earth_osm_cache.enabled = !osm_on;
                    }
                }

                // 4. Site Lot / Pick Lot
                if let Some(ref parcel) = universal_canvas.active_site_parcel {
                    if Self::glass_pill_button(
                        ui,
                        theme,
                        Some(AppIcon::Target),
                        format!("Lot {:.0}m²", parcel.area_m2),
                        false,
                        theme.accent_green,
                        "Site tools",
                    )
                    .clicked()
                    {
                        self.enter_domain_layer(WorkspaceDomainLayer::SiteAndEarth);
                        self.active_ribbon_tab = RibbonCategoryTab::Planning;
                        self.mobile_deck_pinned = true;
                    }
                } else if universal_canvas.world_map.zoom_level >= 14.5
                    && Self::glass_pill_button(
                        ui,
                        theme,
                        Some(AppIcon::Target),
                        "Pick Lot",
                        universal_canvas.parcel_pick_active,
                        theme.accent_blue,
                        "Trace site boundary",
                    )
                    .clicked()
                {
                    universal_canvas.start_site_parcel_pick();
                }

                // 5. Seismic spectrum (clickable -> Calc Trace)
                if universal_canvas.ground_origin_anchored || !build_view.bim_bus.project.is_empty() {
                    let spec = universal_canvas.active_sni1726_spectrum();
                    let sdc_col = if spec.sdc == "D" {
                        theme.accent_orange
                    } else {
                        theme.accent_green
                    };
                    if Self::glass_pill_button(
                        ui,
                        theme,
                        Some(AppIcon::Shield),
                        format!("Sds {:.2}g · {}", spec.sds_g, spec.sdc),
                        self.calc_trace_drawer_open,
                        sdc_col,
                        "Open calc trace",
                    )
                    .clicked()
                    {
                        self.toggle_exclusive_drawer("calc_trace");
                    }
                }

                // 6. DCR utilization heatmap toggle
                if !members.is_empty() {
                    let max_dcr = members
                        .iter()
                        .map(|m| m.utilization)
                        .fold(0.0_f64, f64::max);
                    let dcr_col = if max_dcr >= 1.0 {
                        theme.accent_red
                    } else if max_dcr >= 0.75 {
                        theme.accent_orange
                    } else {
                        theme.accent_green
                    };
                    let dcr_active = universal_canvas.earth_bim_author.active_lens
                        == crate::views::universal_canvas::EarthBimLens::DcrHeatmap;
                    if Self::glass_pill_button(
                        ui,
                        theme,
                        Some(AppIcon::ChartLine),
                        format!("DCR {:.0}%", max_dcr * 100.0),
                        dcr_active,
                        dcr_col,
                        "Toggle DCR heatmap",
                    )
                    .clicked()
                    {
                        universal_canvas.earth_bim_author.active_lens = if dcr_active {
                            crate::views::universal_canvas::EarthBimLens::Clean
                        } else {
                            crate::views::universal_canvas::EarthBimLens::DcrHeatmap
                        };
                    }
                }

                // 7. Audit status pill
                if let Some(ref rep) = universal_canvas.last_e2e_audit {
                    let (lbl, col) = if rep.overall_passed {
                        ("PASS", theme.accent_green)
                    } else {
                        ("FAIL", theme.accent_red)
                    };
                    if Self::glass_pill_button(
                        ui,
                        theme,
                        Some(AppIcon::Clipboard),
                        lbl,
                        self.calc_trace_drawer_open,
                        col,
                        "Open calc trace",
                    )
                    .clicked()
                    {
                        self.toggle_exclusive_drawer("calc_trace");
                    }
                }

                // 8. GSB setback alert (click to dismiss)
                if universal_canvas.last_parcel_setback_warning.is_some()
                    && Self::glass_pill_button(
                        ui,
                        theme,
                        Some(AppIcon::AlertTriangle),
                        "GSB!",
                        true,
                        theme.accent_orange,
                        "Dismiss setback alert",
                    )
                    .clicked()
                {
                    universal_canvas.last_parcel_setback_warning = None;
                }

                // 9. North reset pill
                let hdg = universal_canvas.earth_world.camera.heading_deg.rem_euclid(360.0);
                if hdg > 1.5 && hdg < 358.5
                    && Self::glass_pill_button(
                        ui,
                        theme,
                        Some(AppIcon::Compass),
                        format!("N {hdg:.0}°"),
                        false,
                        theme.accent_blue,
                        "Reset North (N)",
                    )
                    .clicked()
                    {
                        universal_canvas.earth_world.camera.reset_north_smooth();
                    }

                // 10. Coordinates (click -> prefill /fly )
                let (lat, lon) = universal_canvas.cursor_lat_lon;
                let coord_lbl = if universal_canvas.world_map.zoom_level >= 13.0 {
                    format!("{lat:.3}, {lon:.3}")
                } else {
                    format!("{lat:.2}, {lon:.2}")
                };
                if Self::glass_pill_button(
                    ui,
                    theme,
                    Some(AppIcon::MapPin),
                    coord_lbl,
                    false,
                    theme.text_muted,
                    "Jump to place (/fly)",
                )
                .clicked()
                {
                    self.command_input = "/fly ".to_string();
                    self.request_focus_command = true;
                }
            }
            if universal_canvas.district_hazard.any_active() {
                let rep = &universal_canvas.district_hazard_report;
                let res_col = if rep.resilience_score >= 75.0 {
                    theme.accent_green
                } else if rep.resilience_score >= 45.0 {
                    theme.accent_orange
                } else {
                    theme.accent_red
                };
                icons::pill_badge(
                    ui,
                    AppIcon::AlertTriangle,
                    format!(
                        "Resilience {:.0}/100 • Sds {:.2}g • Wind {:.0}m/s • Flood {:.0}%",
                        rep.resilience_score,
                        rep.spectral_sds_g,
                        rep.effective_wind_ms,
                        rep.flood.inundated_area_pct
                    ),
                    res_col,
                );
            }
            if let Some(ref rep) = universal_canvas.last_retrofit_report {
                let badge_col = if universal_canvas.viewing_pre_retrofit_baseline {
                    theme.accent_orange
                } else {
                    theme.accent_green
                };
                icons::pill_badge(
                    ui,
                    AppIcon::Shield,
                    format!(
                        "Retrofit: EigenGate {:.2}→{:.2} • DCR {:.0}%→{:.0}% • +{} BRB +{} Jkt • ${:.1}k",
                        rep.before_min_eigengate,
                        rep.after_min_eigengate,
                        rep.before_max_dcr_pct,
                        rep.after_max_dcr_pct,
                        rep.added_brb_braces,
                        rep.jacketed_columns,
                        rep.estimated_cost_usd / 1000.0
                    ),
                    badge_col,
                );
                if Self::glass_pill_button(
                    ui,
                    theme,
                    None,
                    if universal_canvas.viewing_pre_retrofit_baseline {
                        "View: Before"
                    } else {
                        "View: After"
                    },
                    !universal_canvas.viewing_pre_retrofit_baseline,
                    theme.accent_blue,
                    "Toggle Before vs. After Retrofit 3D structural comparison",
                )
                .clicked()
                {
                    actions.toggle_retrofit_before_after = true;
                }
                if Self::glass_pill_button(
                    ui,
                    theme,
                    Some(AppIcon::Cube3D),
                    "Delta .ifcx",
                    false,
                    theme.accent_green,
                    "Export non-destructive eigengraph::bim::retrofit_delta .ifcx layer",
                )
                .clicked()
                {
                    actions.export_retrofit_delta_ifcx = true;
                }
            }
            if let Some(crc_rep) = universal_canvas.last_crc_cascade_report.clone() {
                let total_steps = crc_rep.total_steps.max(1);
                let cur_step = universal_canvas.active_cascade_step.clamp(1, total_steps);
                let status_col = match crc_rep.cascade_status {
                    crate::core::cascade::CollapseStatus::ArrestedSafe => theme.accent_green,
                    crate::core::cascade::CollapseStatus::ArrestedPartialCollapse => theme.accent_orange,
                    crate::core::cascade::CollapseStatus::CatastrophicCollapse => theme.accent_red,
                };
                icons::pill_badge(
                    ui,
                    AppIcon::Bolt,
                    format!(
                        "CRC -{:.0}% • Recall {:.0}% • PVI {:.2}",
                        crc_rep.scenario_reduction_pct,
                        crc_rep.safety_recall_pct,
                        crc_rep.pvi
                    ),
                    status_col,
                );
                if Self::glass_pill_button(
                    ui,
                    theme,
                    None,
                    "◀ Step",
                    false,
                    theme.accent_blue,
                    "Rewind 3D progressive collapse domino animation step",
                )
                .clicked()
                {
                    universal_canvas.active_cascade_step = cur_step.saturating_sub(1).max(1);
                }
                ui.label(
                    RichText::new(format!("Step {cur_step}/{total_steps}"))
                        .size(9.3)
                        .monospace()
                        .color(theme.text_primary),
                );
                if Self::glass_pill_button(
                    ui,
                    theme,
                    None,
                    "Step ▶",
                    false,
                    theme.accent_orange,
                    "Advance 3D progressive collapse domino propagation step",
                )
                .clicked()
                {
                    universal_canvas.active_cascade_step = (cur_step + 1).min(total_steps);
                }
                if Self::glass_pill_button(
                    ui,
                    theme,
                    Some(AppIcon::Cube3D),
                    "CRC .ifcx",
                    false,
                    theme.accent_green,
                    "Export non-destructive eigengraph::analysis::crc_cascade .ifcx overlay",
                )
                .clicked()
                {
                    actions.export_crc_cascade_ifcx = true;
                }
            }
            if universal_canvas.subsurface_ssi.ssi_coupling_enabled
                || universal_canvas.subsurface_ssi.xray_subsurface_visible
            {
                if let Some(ref rep) = universal_canvas.last_subsurface_ssi_report {
                    let ssi_col = if rep.is_liquefaction_critical {
                        theme.accent_red
                    } else if rep.period_lengthening_pct >= 15.0 {
                        theme.accent_orange
                    } else {
                        theme.accent_green
                    };
                    icons::pill_badge(
                        ui,
                        AppIcon::Layers,
                        format!(
                            "SSI {:?} • Vs30 {:.0}m/s • T̃ {:.2}s (+{:.0}%)",
                            rep.site_class,
                            rep.vs30_m_s,
                            rep.ssi_coupled_period_t1_s,
                            rep.period_lengthening_pct
                        ),
                        ssi_col,
                    );
                    ui.label(
                        RichText::new(format!(
                            "Lpile {:.0}m • FS_L {:.2} • δ {:.1}mm",
                            rep.recommended_pile_depth_m,
                            rep.min_liquefaction_fs,
                            rep.max_foundation_settlement_mm
                        ))
                        .size(9.3)
                        .monospace()
                        .color(theme.text_primary),
                    );
                } else {
                    icons::pill_badge(
                        ui,
                        AppIcon::Layers,
                        format!(
                            "SSI • {}",
                            universal_canvas.subsurface_ssi.borehole_preset.short_label()
                        ),
                        theme.accent_blue,
                    );
                }
                if universal_canvas.subsurface_ssi.xray_subsurface_visible {
                    if Self::glass_pill_button(
                        ui,
                        theme,
                        None,
                        "GWT -0.5m",
                        false,
                        theme.text_secondary,
                        "Raise groundwater table depth by 0.5m closer to ground surface",
                    )
                    .clicked()
                    {
                        universal_canvas.subsurface_ssi.groundwater_depth_m =
                            (universal_canvas.subsurface_ssi.groundwater_depth_m - 0.5)
                                .clamp(0.5, 15.0);
                        actions.run_subsurface_ssi_sync = true;
                    }
                    if Self::glass_pill_button(
                        ui,
                        theme,
                        None,
                        "GWT +0.5m",
                        false,
                        theme.text_secondary,
                        "Lower groundwater table depth by 0.5m",
                    )
                    .clicked()
                    {
                        universal_canvas.subsurface_ssi.groundwater_depth_m =
                            (universal_canvas.subsurface_ssi.groundwater_depth_m + 0.5)
                                .clamp(0.5, 15.0);
                        actions.run_subsurface_ssi_sync = true;
                    }
                }
            }
            if universal_canvas.ifcx_diff_overlay_active {
                let diff_badge = if let Some(ref d) = universal_canvas.last_ifcx_visual_diff {
                    format!("IFCX Diff +{} ~{} -{}", d.added, d.modified, d.deleted)
                } else {
                    "IFCX Diff Ready".to_string()
                };
                icons::pill_badge(ui, AppIcon::Layers, diff_badge, theme.accent_blue);
                if Self::glass_pill_button(
                    ui,
                    theme,
                    None,
                    "Inspect",
                    self.ifcx_diff_drawer_open,
                    theme.accent_blue,
                    "Open Multi-Layer IFCX Visual Diff Inspector inside Dynamic Island",
                )
                .clicked()
                {
                    self.toggle_exclusive_drawer("ifcx_diff");
                    actions.run_ifcx_visual_diff = true;
                }
            }
            if universal_canvas.portfolio_retrofit_config.overlay_visible {
                let pf_badge = if let Some(pt) = universal_canvas
                    .last_portfolio_retrofit_report
                    .as_ref()
                    .and_then(|r| r.active_frontier().map(|p| (r.pre_district_avg_eigengate, p)))
                {
                    let (pre_avg, p) = pt;
                    format!(
                        "Portfolio {}/{} • EigenGate {:.2}→{:.2} • ${:.0}k",
                        p.retrofitted_buildings,
                        p.total_buildings,
                        pre_avg,
                        p.district_avg_eigengate_after,
                        p.total_cost_usd / 1000.0
                    )
                } else {
                    "Portfolio Pareto Ready".to_string()
                };
                icons::pill_badge(ui, AppIcon::ChartLine, pf_badge, theme.accent_green);
                if Self::glass_pill_button(
                    ui,
                    theme,
                    None,
                    "Pareto",
                    self.portfolio_drawer_open,
                    theme.accent_blue,
                    "Open District Portfolio EigenGate Pareto Optimizer inside Dynamic Island",
                )
                .clicked()
                {
                    self.toggle_exclusive_drawer("portfolio");
                    actions.run_portfolio_retrofit = true;
                }
            }
            if Self::glass_pill_button(
                ui,
                theme,
                Some(AppIcon::SlidersPanel),
                "Param",
                self.parametric_edit_strip_open || universal_canvas.section_box.enabled,
                theme.accent_blue,
                "Toggle Parametric Edit box above the toolbox",
            )
            .clicked()
            {
                self.parametric_edit_strip_open = !self.parametric_edit_strip_open;
            }
            if has_lens_or_tool {
                let (rst_fg, rst_bg, rst_st) = theme.glass_chip_style(false, theme.accent_red);
                if icons::icon_only_button(
                    ui,
                    AppIcon::Close,
                    rst_fg,
                    rst_bg,
                    rst_st,
                    CornerRadius::same(7),
                    Vec2::splat(20.0),
                    "Reset lens & tool",
                )
                .clicked()
                {
                    self.apply_lens_to_views(SpatialLens::Clean, build_view, universal_canvas);
                    self.reset_manual_tools_to_orbit(build_view, universal_canvas);
                    universal_canvas.district_hazard.seismic_wave_active = false;
                    universal_canvas.district_hazard.pounding_overlay_active = false;
                    universal_canvas.district_hazard.venturi_wind_active = false;
                    universal_canvas.district_hazard.flood_plane_active = false;
                    universal_canvas.last_retrofit_report = None;
                    universal_canvas.viewing_pre_retrofit_baseline = false;
                    universal_canvas.last_crc_cascade_report = None;
                    universal_canvas.active_cascade_step = 1;
                    universal_canvas.subsurface_ssi.ssi_coupling_enabled = false;
                    universal_canvas.subsurface_ssi.xray_subsurface_visible = false;
                    universal_canvas.subsurface_ssi.liquefaction_trigger_active = false;
                    universal_canvas.last_subsurface_ssi_report = None;
                    universal_canvas.ifcx_diff_overlay_active = false;
                    self.ifcx_diff_drawer_open = false;
                    universal_canvas.portfolio_retrofit_config.overlay_visible = false;
                    self.portfolio_drawer_open = false;
                    universal_canvas.last_ground_motion_replay_report = None;
                    universal_canvas.replay_cursor_time_s = 0.0;
                    self.ground_motion_drawer_open = false;
                    universal_canvas.last_shm_twin_report = None;
                    self.shm_drawer_open = false;
                    universal_canvas.evacuation_config.overlay_visible = false;
                    universal_canvas.last_evacuation_report = None;
                    self.evacuation_drawer_open = false;
                    universal_canvas.collab_state.config.risk_heatmap_visible = false;
                    self.collab_drawer_open = false;
                    actions.sync_fem_and_earth = true;
                }
            }
                        });
                    });
            });
    }

    /// Renders the compact Parametric Edit & Section Box strip directly **above** the main/middle toolbox.
    fn render_parametric_edit_strip_above_toolbox(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
        actions: &mut SpatialHudActions,
        cap_w: f32,
    ) {
        let show_sec = universal_canvas.section_box.enabled;
        let show_param = self.parametric_edit_strip_open;
        if !show_sec && !show_param {
            return;
        }
        let clamped_w = cap_w.min(ui.available_width().max(130.0));
        theme
            .glass_subpill_frame(10, Margin::symmetric(6, 3))
            .show(ui, |ui| {
                let inner_w = (clamped_w - 14.0).max(120.0);
                ui.set_width(inner_w);
                ui.set_max_width(inner_w);
                let mut scroll_style = egui::style::ScrollStyle::floating();
                scroll_style.bar_width = 3.5;
                scroll_style.bar_inner_margin = 2.0;
                scroll_style.bar_outer_margin = 1.0;
                ui.style_mut().spacing.scroll = scroll_style;
                ScrollArea::horizontal()
                    .id_salt("island_parametric_edit_strip")
                    .max_width(inner_w)
                    .max_height(28.0)
                    .auto_shrink([false, true])
                    .scroll_bar_visibility(
                        egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded,
                    )
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 5.0;
                            if show_param {
                                icons::icon_label(
                                    ui,
                                    AppIcon::SlidersPanel,
                                    11.5,
                                    theme.accent_blue,
                                    "Parametric",
                                    10.0,
                                    theme.text_primary,
                                    true,
                                );
                                ui.label(RichText::new("F").size(9.2).color(theme.text_muted));
                                ui.add(
                                    egui::DragValue::new(&mut universal_canvas.site_frame_config.stories)
                                        .range(1..=40)
                                        .speed(0.2),
                                );
                                ui.label(RichText::new("Bay").size(9.2).color(theme.text_muted));
                                ui.add(
                                    egui::DragValue::new(&mut universal_canvas.site_frame_config.bay_span_m)
                                        .range(3.0..=12.0)
                                        .speed(0.2)
                                        .max_decimals(1)
                                        .suffix("m"),
                                );
                                ui.label(RichText::new("f'c").size(9.2).color(theme.text_muted));
                                ui.add(
                                    egui::DragValue::new(&mut universal_canvas.design_overrides.fc_mpa)
                                        .range(20.0..=60.0)
                                        .speed(1.0)
                                        .max_decimals(0),
                                );
                                ui.label(RichText::new("fy").size(9.2).color(theme.text_muted));
                                ui.add(
                                    egui::DragValue::new(&mut universal_canvas.design_overrides.fy_mpa)
                                        .range(280.0..=550.0)
                                        .speed(10.0)
                                        .max_decimals(0),
                                );
                                ui.label(RichText::new("SDL").size(9.2).color(theme.text_muted));
                                ui.add(
                                    egui::DragValue::new(&mut universal_canvas.design_overrides.floor_sdl_kpa)
                                        .range(0.0..=10.0)
                                        .speed(0.1)
                                        .max_decimals(1),
                                );
                                ui.label(RichText::new("LL").size(9.2).color(theme.text_muted));
                                ui.add(
                                    egui::DragValue::new(&mut universal_canvas.design_overrides.floor_ll_kpa)
                                        .range(0.5..=12.0)
                                        .speed(0.1)
                                        .max_decimals(1),
                                );
                                if let Some(parcel) = universal_canvas.active_site_parcel.clone() {
                                    if Self::glass_pill_button(
                                        ui,
                                        theme,
                                        Some(AppIcon::Building),
                                        "Frame",
                                        false,
                                        theme.accent_green,
                                        "Regenerate site-fitted BIM frame from current parameters",
                                    )
                                    .clicked()
                                    {
                                        let (proj, rep) =
                                            crate::core::gis::build_site_fitted_bim_project_with_config(
                                                &parcel,
                                                &universal_canvas.site_frame_config,
                                            );
                                        build_view.bim_bus = crate::core::BimCommandBus::from_project(proj);
                                        universal_canvas.last_site_frame_report = Some(rep);
                                        actions.sync_fem_and_earth = true;
                                        self.push_trace("Regenerated parametric site frame", true);
                                    }
                                }
                                if Self::glass_pill_button(
                                    ui,
                                    theme,
                                    Some(AppIcon::Shield),
                                    &format!("Code: {}", universal_canvas.design_overrides.design_code.short_badge()),
                                    false,
                                    theme.accent_blue,
                                    "Cycle design code standard (SNI / ASCE-ACI / Eurocode 2-8)",
                                )
                                .clicked()
                                {
                                    universal_canvas.design_overrides.design_code =
                                        universal_canvas.design_overrides.design_code.cycle_next();
                                    let lbl = universal_canvas.design_overrides.design_code.label();
                                    self.push_trace(format!("Design code set to {lbl}"), true);
                                }
                                if Self::glass_pill_button(
                                    ui,
                                    theme,
                                    Some(AppIcon::Bolt),
                                    "Solve",
                                    false,
                                    theme.accent_orange,
                                    "Run 11-step site-to-code audit with updated parameters",
                                )
                                .clicked()
                                {
                                    let rep = universal_canvas.run_end_to_end_audit(&build_view.bim_bus.project);
                                    self.toggle_exclusive_drawer("calc_trace");
                                    actions.sync_fem_and_earth = true;
                                    self.push_trace(rep.summary_verdict, rep.overall_passed);
                                }
                                if Self::glass_icon_button(
                                    ui,
                                    theme,
                                    AppIcon::Close,
                                    false,
                                    theme.text_secondary,
                                    "Hide Parametric Edit strip",
                                )
                                .clicked()
                                {
                                    self.parametric_edit_strip_open = false;
                                }
                            }
                            if show_param && show_sec {
                                ui.separator();
                            }
                            if show_sec {
                                let lvl_cut = universal_canvas.section_box.level_cut_mode;
                                icons::icon_label(
                                    ui,
                                    if lvl_cut {
                                        AppIcon::Layers
                                    } else {
                                        AppIcon::SectionCut
                                    },
                                    11.5,
                                    theme.accent_blue,
                                    if lvl_cut { "Level Cut" } else { "Section Box" },
                                    10.0,
                                    theme.text_primary,
                                    true,
                                );
                                let mut axis_drag = |lbl: &str, val: &mut f32, range: std::ops::RangeInclusive<f32>| {
                                    ui.label(RichText::new(lbl).size(9.2).color(theme.text_secondary));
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
                                    ui.label(RichText::new("Off").size(9.2).color(theme.text_secondary));
                                    if ui
                                        .add(
                                            egui::DragValue::new(&mut universal_canvas.section_box.cut_plane_offset_m)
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
                            }
                        });
                    });
            });
        ui.add_space(3.0);
    }

    /// Renders the single unified Morphing Liquid Glass Dynamic Island at bottom-center:
    /// - Compact Idle Pill when pointer is away on the Earth/BIM canvas (0 side panels, 0 detached pop-ups)
    /// - Smooth Hover-Expanded Studio Deck exposing Vault, Context, AI, Manual Drawing & IFCX City-Builder
    /// - Automatic Wide Expansion when hosting Settings, Engineering Module Sheets, Vault Setup,
    ///   Import Archive, Shortcuts/Quick-Jump, or the Smart Element Inspector inside ONE single capsule.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_dynamic_island_with_host<H, F>(
        &mut self,
        ctx: &egui::Context,
        host: &mut H,
        vp: Vec2,
        is_mobile: bool,
        mut embedded_panel: Option<(&str, AppIcon, &mut bool)>,
        render_embedded_panel: F,
    ) -> SpatialHudActions
    where
        H: SpatialIslandHost,
        F: FnOnce(&mut Ui, &mut H),
    {
        let mut actions = SpatialHudActions::default();
        let slash_mode = self.command_input.trim_start().starts_with('/');
        let vault_status = crate::core::InternalVault::connection_status();
        let has_embedded_panel = embedded_panel.is_some();
        let active_focus_is_ribbon_deck = self.is_active_focus_ribbon_deck(slash_mode);

        let should_expand = has_embedded_panel || self.is_dynamic_island_expanded(ctx);
        let focus_layer_info = self.active_focus_layer_info(slash_mode);
        self.island_expanded_prev = should_expand;
        let expand_t = ctx.animate_bool(
            Id::new("eigengraph_dynamic_island_expand"),
            should_expand,
        );
        let wide_t = ctx.animate_bool(
            Id::new("eigengraph_dynamic_island_wide"),
            (has_embedded_panel && !self.embedded_uses_ribbon_deck)
                || (self.sheet_preview.open && !slash_mode),
        );

        let max_allowed_w = (vp.x - 16.0).max(200.0);
        let max_desktop_w = (vp.x - 24.0).max(200.0);
        let compact_w = if is_mobile {
            max_allowed_w.min(360.0)
        } else {
            (vp.x * 0.34).clamp(320.0, 420.0).min(max_allowed_w)
        };
        let expanded_w = if is_mobile {
            max_allowed_w.min(420.0)
        } else {
            (vp.x * 0.78).clamp(540.0, 1260.0).min(max_desktop_w)
        };
        let wide_w = if is_mobile {
            max_allowed_w.min(420.0)
        } else {
            (vp.x * 0.80).clamp(600.0, 1280.0).min(max_desktop_w)
        };
        let base_w = egui::lerp(compact_w..=expanded_w, expand_t);
        let dock_w = egui::lerp(base_w..=wide_w, wide_t).min(max_allowed_w);
        let max_island_h = (vp.y - 28.0).max(120.0);

        let frame_theme = host.island_theme();
        let mut render_embedded_opt = Some(render_embedded_panel);
        let island_left_x = ((vp.x - dock_w) * 0.5).max(8.0);
        let dock_resp = Area::new(Id::new("antigravity_ai_command_dock"))
            .order(Order::Foreground)
            .anchor(Align2::LEFT_BOTTOM, Vec2::new(island_left_x, -14.0))
            .default_width(dock_w)
            .constrain(true)
            .show(ctx, |ui| {
                ui.set_width(dock_w);
                ui.set_max_width(dock_w);
                ui.set_max_height(max_island_h);
                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);

                ui.vertical(|ui| {
                    // A. ONE UNIFIED GROWING LIQUID GLASS DYNAMIC ISLAND (uniform symmetric padding on all 4 edges)
                    let island_glass = Self::antigravity_glass_frame(&frame_theme, 20, Margin::same(8)).show(
                        ui,
                        |ui| {
                            let cap_w = (dock_w - 18.0).max(160.0);
                            ui.set_width(cap_w);
                            ui.set_max_width(cap_w);

                    if self.vault_recovery.pending_crash_recovery.is_some() {
                        self.render_crash_recovery_inline_in_island(
                            ui,
                            &frame_theme,
                            cap_w,
                            &mut actions,
                        );
                        ui.add_space(4.0);
                    }

                    // 0. Embedded Full Panel inside Dynamic Island (rendered BEFORE splitting host refs so host has full mutable access!)
                    if let Some((panel_title, panel_icon, ref mut close_panel)) = embedded_panel {
                        if self.embedded_uses_ribbon_deck {
                            let _ = (panel_title, panel_icon, &*close_panel);
                            if let Some(render_fn) = render_embedded_opt.take() {
                                render_fn(ui, host);
                            }
                            ui.add_space(4.0);
                        } else {
                            let panel_max_h = if !self.island_height_expanded {
                                if is_mobile {
                                    (vp.y * 0.30).clamp(145.0, 230.0)
                                } else {
                                    (vp.y * 0.30).clamp(155.0, 260.0)
                                }
                            } else if is_mobile {
                                (vp.y * 0.46).clamp(165.0, 380.0)
                            } else {
                                (vp.y * 0.58).clamp(210.0, 500.0)
                            };
                            Self::render_layer2_frosted_drawer_tray(ui, &frame_theme, cap_w, |ui, pw| {
                                ui.horizontal(|ui| {
                                    if Self::glass_pill_button(
                                        ui,
                                        &frame_theme,
                                        Some(AppIcon::ChevronLeft),
                                        "Ribbon",
                                        false,
                                        frame_theme.accent_blue,
                                        "Return to Categorized Ribbon Deck",
                                    )
                                    .clicked()
                                    {
                                        self.close_focus_layer_return_to_ribbon();
                                        **close_panel = true;
                                    }
                                    ui.separator();
                                    icons::icon_label(
                                        ui,
                                        panel_icon,
                                        13.5,
                                        frame_theme.accent_blue,
                                        panel_title,
                                        10.8,
                                        frame_theme.text_primary,
                                        true,
                                    );
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if icons::icon_only_button(
                                            ui,
                                            AppIcon::Close,
                                            frame_theme.text_secondary,
                                            Color32::TRANSPARENT,
                                            Stroke::NONE,
                                            CornerRadius::same(6),
                                            Vec2::splat(22.0),
                                            "Close panel (Esc)",
                                        )
                                        .clicked()
                                        {
                                            **close_panel = true;
                                        }
                                        let tall_lbl = if self.island_height_expanded {
                                            "Compact"
                                        } else {
                                            "Tall"
                                        };
                                        if Self::glass_pill_button(
                                            ui,
                                            &frame_theme,
                                            None,
                                            tall_lbl,
                                            self.island_height_expanded,
                                            frame_theme.accent_blue,
                                            "Toggle Compact horizontal-slide vs Tall reading height",
                                        )
                                        .clicked()
                                        {
                                            self.island_height_expanded =
                                                !self.island_height_expanded;
                                        }
                                    });
                                });
                                ui.separator();
                                ui.add_space(4.0);
                                ScrollArea::vertical()
                                    .id_salt(("dynamic_island_embedded_panel_scroll", panel_title))
                                    .max_width(pw)
                                    .max_height(panel_max_h)
                                    .auto_shrink([false, true])
                                    .show(ui, |ui| {
                                        ui.set_width(pw);
                                        ui.set_max_width(pw);
                                        if let Some(render_fn) = render_embedded_opt.take() {
                                            render_fn(ui, host);
                                        }
                                    });
                            });
                            ui.add_space(6.0);
                            ui.separator();
                        }
                    }

                    let (
                        theme,
                        universal_canvas,
                        build_view,
                        ai_assistant,
                        members,
                        projects,
                        db_components,
                        vault_projects,
                    ) = host.split_island_refs();

                    let active_ctx_tool =
                        self.active_contextual_tool_info(build_view, universal_canvas);
                    self.contextual_tool_layer_active = active_ctx_tool.is_some();
                    universal_canvas.active_datum_story_idx = self.active_story_idx;

                    if !has_embedded_panel {
                    if active_focus_is_ribbon_deck {
                        self.render_active_focus_ribbon_deck(
                            ui,
                            theme,
                            universal_canvas,
                            build_view,
                            ai_assistant,
                            members,
                            projects,
                            db_components,
                            vault_projects,
                            &mut actions,
                            cap_w,
                        );
                        ui.add_space(4.0);
                    } else if let Some((layer_title, layer_icon)) = focus_layer_info {
                    self.render_smart_layer2_header(
                        ui,
                        theme,
                        layer_title,
                        layer_icon,
                        cap_w,
                        None,
                        Some(&mut actions.open_settings),
                    );
                    let expand_max_h = if self.sheet_preview.open && !slash_mode {
                        if is_mobile {
                            (vp.y * 0.56).clamp(220.0, 440.0)
                        } else {
                            (vp.y * 0.62).clamp(260.0, 520.0)
                        }
                    } else if self.launchpad.open {
                        if is_mobile {
                            (vp.y * 0.44).clamp(180.0, 340.0)
                        } else {
                            (vp.y * 0.46).clamp(210.0, 380.0)
                        }
                    } else if !self.island_height_expanded {
                        if is_mobile {
                            (vp.y * 0.26).clamp(128.0, 195.0)
                        } else {
                            (vp.y * 0.25).clamp(132.0, 210.0)
                        }
                    } else if is_mobile {
                        (vp.y * 0.42).clamp(155.0, 350.0)
                    } else {
                        (vp.y * 0.48).clamp(180.0, 420.0)
                    };
                    ScrollArea::vertical()
                        .id_salt("dynamic_island_expand_scroll")
                        .max_width(cap_w)
                        .max_height(expand_max_h)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                    ui.set_max_width(cap_w);
                    if self.launchpad.open && !slash_mode {
                        Self::render_layer2_frosted_drawer_tray(ui, theme, cap_w, |ui, tray_w| {
                            self.render_launchpad_inline_in_island(
                                ui,
                                theme,
                                (tray_w - 4.0).max(160.0),
                                &mut actions,
                            );
                        });
                        ui.add_space(4.0);
                    }
                    if self.sheet_preview.open && !slash_mode {
                        let canvas_h = if is_mobile {
                            (vp.y * 0.34).clamp(150.0, 260.0)
                        } else {
                            (vp.y * 0.44).clamp(190.0, 380.0)
                        };
                        let site_ctx = universal_canvas.build_ded_site_context();
                        Self::render_layer2_frosted_drawer_tray(ui, theme, cap_w, |ui, tray_w| {
                            self.render_sheet_preview_inline_in_island(
                                ui,
                                theme,
                                &build_view.bim_bus.project,
                                site_ctx.as_ref(),
                                (tray_w - 4.0).max(160.0),
                                canvas_h,
                                &mut actions,
                            );
                        });
                        ui.add_space(4.0);
                    }
                    if slash_mode {
                        let sub = Self::render_layer2_frosted_drawer_tray(ui, theme, cap_w, |ui, tray_w| {
                            self.render_slash_palette_box(
                                ui,
                                theme,
                                universal_canvas,
                                build_view,
                                ai_assistant,
                                members,
                                projects,
                                db_components,
                                (tray_w - 4.0).max(140.0),
                                (vp.y * 0.30).clamp(140.0, 230.0),
                                "antigravity_slash_palette_scroll",
                            )
                        });
                        actions.merge(sub);
                        ui.separator();
                    }

                    if self.command_bar_expanded && !slash_mode {
                        let chat_h = if !self.island_height_expanded {
                            (vp.y * 0.20).clamp(90.0, 155.0)
                        } else {
                            (vp.y * 0.30).clamp(120.0, 240.0)
                        };
                        Self::render_layer2_frosted_drawer_tray(ui, theme, cap_w, |ui, chat_w| {
                            ui.horizontal(|ui| {
                                icons::icon_label(
                                    ui,
                                    AppIcon::Bot,
                                    14.0,
                                    theme.accent_blue,
                                    &self.conversation_title,
                                    12.0,
                                    theme.text_primary,
                                    true,
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if icons::icon_only_button(
                                        ui,
                                        AppIcon::Close,
                                        theme.text_secondary,
                                        Color32::TRANSPARENT,
                                        Stroke::NONE,
                                        CornerRadius::same(6),
                                        Vec2::splat(20.0),
                                        "Collapse Chat Drawer",
                                    )
                                    .clicked()
                                    {
                                        self.command_bar_expanded = false;
                                    }
                                    if icons::icon_button(
                                        ui,
                                        AppIcon::Wrench,
                                        "Auto-Repair",
                                        9.8,
                                        Color32::WHITE,
                                        theme.accent_green,
                                        Stroke::NONE,
                                        CornerRadius::same(6),
                                        Vec2::new(0.0, 20.0),
                                    )
                                    .clicked()
                                    {
                                        actions.run_auto_repair = true;
                                        self.push_trace("Auto-Repaired Critical Members", true);
                                    }
                                    if icons::icon_only_button(
                                        ui,
                                        AppIcon::Plus,
                                        theme.text_primary,
                                        theme.bg_card,
                                        Stroke::new(0.8, theme.border_subtle),
                                        CornerRadius::same(6),
                                        Vec2::splat(20.0),
                                        "New Chat",
                                    )
                                    .clicked()
                                    {
                                        self.start_new_conversation(ai_assistant);
                                    }
                                });
                            });
                            ui.add_space(4.0);
                            ScrollArea::vertical()
                                .id_salt("antigravity_chat_scroll")
                                .max_height(chat_h)
                                .stick_to_bottom(true)
                                .show(ui, |ui| {
                                    let inner_w = (chat_w - 14.0).max(160.0);
                                    ui.set_max_width(inner_w);
                                    let webllm_snap = crate::core::web_bridge::webllm_state_snapshot();
                                    let show_download_card = self
                                        .is_eigenthink_downloading_snapshot(&webllm_snap)
                                        || (webllm_snap.supported && webllm_snap.status == "error");
                                    for (idx, msg) in
                                        ai_assistant.chat_history.iter().enumerate()
                                    {
                                        if idx == 0
                                            && !msg.is_user
                                            && ai_assistant.chat_history.len() == 1
                                            && show_download_card
                                        {
                                            continue;
                                        }
                                        let meta =
                                            self.turn_metadata.iter().find(|m| m.msg_index == idx);
                                        if msg.is_user {
                                            Frame::new()
                                                .fill(theme.user_chat_bubble_fill())
                                                .corner_radius(CornerRadius::same(10))
                                                .stroke(Stroke::new(
                                                    1.0,
                                                    theme.accent_blue.gamma_multiply(0.32),
                                                ))
                                                .inner_margin(Margin::symmetric(10, 6))
                                                .show(ui, |ui| {
                                                    ui.set_width(
                                                        (inner_w - 14.0).max(140.0),
                                                    );
                                                    if let Some(m) = meta {
                                                        if !m.context_chips.is_empty() {
                                                            ui.horizontal_wrapped(|ui| {
                                                                for chip in &m.context_chips {
                                                                    icons::pill_badge(
                                                                        ui,
                                                                        AppIcon::Target,
                                                                        chip.clone(),
                                                                        theme.accent_blue,
                                                                    );
                                                                }
                                                            });
                                                            ui.add_space(3.0);
                                                        }
                                                    }
                                                    ui.label(
                                                        RichText::new(&msg.message)
                                                            .size(11.2)
                                                            .color(theme.text_primary),
                                                    );
                                                });
                                        } else {
                                            Frame::new()
                                                .fill(theme.bg_card)
                                                .corner_radius(CornerRadius::same(10))
                                                .stroke(Stroke::new(1.0, theme.border_subtle))
                                                .inner_margin(Margin::symmetric(10, 6))
                                                .show(ui, |ui| {
                                                    ui.set_width(
                                                        (inner_w - 14.0).max(140.0),
                                                    );
                                                    if let Some(m) = meta {
                                                        if !m.trace_steps.is_empty() {
                                                            ui.horizontal_wrapped(|ui| {
                                                                for st in &m.trace_steps {
                                                                    icons::pill_badge(
                                                                        ui,
                                                                        AppIcon::CheckCircle,
                                                                        st.clone(),
                                                                        theme.accent_green,
                                                                    );
                                                                }
                                                            });
                                                            ui.add_space(3.0);
                                                        }
                                                    }
                                                    ui.label(
                                                        RichText::new(&msg.message)
                                                            .size(11.0)
                                                            .color(theme.text_primary),
                                                    );
                                                    if idx > 0 {
                                                        ui.horizontal(|ui| {
                                                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                                                if ui
                                                                    .small_button("Save Note")
                                                                    .on_hover_text("Save response to Obsidian Vault KnowledgeBase/*.md")
                                                                    .clicked()
                                                                {
                                                                    let title = format!("AI_Audit_{idx}");
                                                                    if let Ok(rel) = crate::core::InternalVault::save_markdown_note(&title, &msg.message) {
                                                                        self.vault_feedback = Some(format!("Saved AI reply -> {rel}"));
                                                                        actions.refresh_vault = true;
                                                                    }
                                                                }
                                                            });
                                                        });
                                                    }
                                                });
                                        }
                                        ui.add_space(4.0);
                                    }

                                    if show_download_card {
                                        self.render_eigenthink_download_card(
                                            ui,
                                            theme,
                                            &webllm_snap,
                                            (inner_w - 8.0).max(140.0),
                                            false,
                                        );
                                        ui.add_space(4.0);
                                    }

                                    if (self.eigenthink_timeline_card_visible
                                        && self.eigenthink_tool_timeline.is_some())
                                        || self.webllm_inflight_req_id.is_some()
                                    {
                                        self.render_eigenthink_tool_timeline_card(
                                            ui,
                                            theme,
                                            &webllm_snap,
                                            build_view,
                                            (inner_w - 4.0).max(165.0),
                                            false,
                                        );
                                        ui.add_space(4.0);
                                    }

                                    if self.gemini_inflight_req_id.is_some()
                                        && self.webllm_inflight_req_id.is_none()
                                    {
                                        Frame::new()
                                            .fill(theme.accent_blue.gamma_multiply(0.12))
                                            .corner_radius(CornerRadius::same(9))
                                            .stroke(Stroke::new(1.0, theme.accent_blue.gamma_multiply(0.4)))
                                            .inner_margin(Margin::symmetric(10, 6))
                                            .show(ui, |ui| {
                                                let card_w = (inner_w - 14.0).max(140.0);
                                                ui.set_width(card_w);
                                                ui.set_max_width(card_w);
                                                ui.horizontal(|ui| {
                                                    icons::icon_label(
                                                        ui,
                                                        AppIcon::Sparkles,
                                                        12.0,
                                                        theme.accent_blue,
                                                        format!("{} is thinking...", self.active_model_display_label()),
                                                        10.8,
                                                        theme.accent_blue,
                                                        true,
                                                    );
                                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                                        if ui.small_button("Stop").clicked() {
                                                            self.gemini_inflight_req_id = None;
                                                            self.push_trace("Cancelled AI request", false);
                                                        }
                                                    });
                                                });
                                            });
                                        ui.add_space(4.0);
                                    }

                                    let mut apply_id: Option<u64> = None;
                                    let mut reject_id: Option<u64> = None;
                                    for prop in &self.pending_proposals {
                                        let border_col = match prop.status {
                                            ProposalStatus::Pending => theme.accent_orange.gamma_multiply(0.65),
                                            ProposalStatus::Applied => theme.accent_green.gamma_multiply(0.6),
                                            ProposalStatus::Rejected => theme.border_subtle,
                                        };
                                        Frame::new()
                                            .fill(theme.bg_sidebar)
                                            .corner_radius(CornerRadius::same(10))
                                            .stroke(Stroke::new(1.0, border_col))
                                            .inner_margin(Margin::symmetric(10, 7))
                                            .show(ui, |ui| {
                                                ui.set_width((inner_w - 14.0).max(140.0));
                                                ui.horizontal_wrapped(|ui| {
                                                    icons::icon_label(
                                                        ui,
                                                        AppIcon::Wrench,
                                                        12.0,
                                                        theme.accent_orange,
                                                        &prop.title,
                                                        10.8,
                                                        theme.text_primary,
                                                        true,
                                                    );
                                                    match prop.status {
                                                        ProposalStatus::Pending => icons::pill_badge(
                                                            ui,
                                                            AppIcon::Clock,
                                                            "PLANNING REVIEW",
                                                            theme.accent_orange,
                                                        ),
                                                        ProposalStatus::Applied => icons::pill_badge(
                                                            ui,
                                                            AppIcon::CheckCircle,
                                                            "APPLIED",
                                                            theme.accent_green,
                                                        ),
                                                        ProposalStatus::Rejected => icons::pill_badge(
                                                            ui,
                                                            AppIcon::Close,
                                                            "REJECTED",
                                                            theme.text_muted,
                                                        ),
                                                    }
                                                });
                                                ui.label(
                                                    RichText::new(&prop.rationale)
                                                        .size(10.0)
                                                        .color(theme.text_secondary),
                                                );
                                                ui.label(
                                                    RichText::new(&prop.action_preview)
                                                        .size(9.8)
                                                        .monospace()
                                                        .color(theme.accent_blue),
                                                );
                                                if prop.status == ProposalStatus::Pending {
                                                    ui.add_space(4.0);
                                                    ui.horizontal_wrapped(|ui| {
                                                        if icons::icon_button(
                                                            ui,
                                                            AppIcon::CheckCircle,
                                                            "Apply Changes",
                                                            10.0,
                                                            Color32::WHITE,
                                                            theme.accent_green,
                                                            Stroke::NONE,
                                                            CornerRadius::same(7),
                                                            Vec2::new(0.0, 22.0),
                                                        )
                                                        .clicked()
                                                        {
                                                            apply_id = Some(prop.id);
                                                        }
                                                        if icons::icon_button(
                                                            ui,
                                                            AppIcon::Close,
                                                            "Reject",
                                                            10.0,
                                                            theme.text_secondary,
                                                            theme.bg_card,
                                                            Stroke::new(0.9, theme.border_subtle),
                                                            CornerRadius::same(7),
                                                            Vec2::new(0.0, 22.0),
                                                        )
                                                        .clicked()
                                                        {
                                                            reject_id = Some(prop.id);
                                                        }
                                                    });
                                                }
                                            });
                                        ui.add_space(4.0);
                                    }
                                    if let Some(pid) = apply_id {
                                        let sub = self.apply_proposal_by_id(
                                            pid,
                                            universal_canvas,
                                            build_view,
                                            ai_assistant,
                                        );
                                        actions.merge(sub);
                                    }
                                    if let Some(pid) = reject_id {
                                        self.reject_proposal_by_id(pid, ai_assistant);
                                    }
                                });
                        });
                        ui.separator();
                    }

                        });
                        } else if should_expand || active_ctx_tool.is_some() {
                            // 1. Box Info directly ABOVE the main/middle toolbox
                            self.render_active_lens_and_manual_tool_strip(
                                ui,
                                theme,
                                universal_canvas,
                                build_view,
                                members,
                                &mut actions,
                                cap_w,
                            );
                            // 2. Parametric Edit & Section Box directly ABOVE the main/middle toolbox
                            self.render_parametric_edit_strip_above_toolbox(
                                ui,
                                theme,
                                universal_canvas,
                                build_view,
                                &mut actions,
                                cap_w,
                            );
                            // 3. Main / Middle Toolbox (with top-bar icons relocated inside)
                            if let Some((tool_title, tool_icon)) = active_ctx_tool {
                                self.render_contextual_tool_layer2_deck(
                                    ui,
                                    theme,
                                    universal_canvas,
                                    build_view,
                                    &mut actions,
                                    cap_w,
                                    tool_title,
                                    tool_icon,
                                );
                            } else {
                                self.render_categorized_ribbon_deck(
                                    ui,
                                    theme,
                                    universal_canvas,
                                    build_view,
                                    members,
                                    vault_status.connected,
                                    &vault_status.vault_name,
                                    &mut actions,
                                    cap_w,
                                    is_mobile,
                                );
                            }
                        } else {
                            // Layer 0: Smart Resting Capsule (Vault, Profile icon, 1-click context action, glance chip)
                            self.render_dynamic_island_resting_row(
                                ui,
                                theme,
                                universal_canvas,
                                build_view,
                                members,
                                vault_status.connected,
                                &vault_status.vault_name,
                                cap_w,
                                is_mobile,
                                should_expand,
                                &mut actions,
                            );
                            ui.add_space(4.0);
                        }
                    }

                    if !has_embedded_panel
                        && !self.launchpad.open
                        && self.launchpad.checklist.active
                    {
                        self.render_ftue_checklist_inline_in_island(ui, theme, &mut actions);
                        ui.add_space(4.0);
                    }

                    if !has_embedded_panel
                        && self.autonomous_pipeline_card_visible
                        && self.active_autonomous_pipeline.is_some()
                    {
                        self.render_autonomous_pipeline_progress_card(
                            ui,
                            theme,
                            universal_canvas,
                            &mut actions,
                            cap_w,
                        );
                    }

                            // Row 3: Attached `@Context` Chips (if any)
                            if !self.attached_contexts.is_empty() {
                                ui.add_space(5.0);
                                let mut detach_key: Option<String> = None;
                                ui.horizontal_wrapped(|ui| {
                                    for att in &self.attached_contexts {
                                        let lbl = att.chip_label(
                                            &build_view.bim_bus.project,
                                            self.selected_target,
                                        );
                                        let key = att.dedup_key();
                                        if icons::icon_button(
                                            ui,
                                            att.icon(),
                                            format!("{lbl} ×"),
                                            9.8,
                                            theme.accent_blue,
                                            theme.accent_blue.gamma_multiply(0.14),
                                            Stroke::new(
                                                0.8,
                                                theme.accent_blue.gamma_multiply(0.45),
                                            ),
                                            CornerRadius::same(10),
                                            Vec2::new(0.0, 20.0),
                                        )
                                        .on_hover_text("Click to detach context")
                                        .clicked()
                                        {
                                            detach_key = Some(key);
                                        }
                                    }
                                });
                                if let Some(k) = detach_key {
                                    self.detach_context(&k);
                                }
                            }

                            if !has_embedded_panel
                                && !self.command_bar_expanded
                                && !slash_mode
                                && self.eigenthink_timeline_card_visible
                            {
                                let webllm_snap = crate::core::web_bridge::webllm_state_snapshot();
                                let show_compact_tl = self
                                    .eigenthink_tool_timeline
                                    .as_ref()
                                    .is_some_and(|tl| {
                                        matches!(
                                            tl.status,
                                            EigenThinkTimelineRunStatus::Queued
                                                | EigenThinkTimelineRunStatus::Thinking
                                                | EigenThinkTimelineRunStatus::Error
                                        ) || !tl.steps.is_empty()
                                    });
                                if show_compact_tl {
                                    ui.add_space(4.0);
                                    self.render_eigenthink_tool_timeline_card(
                                        ui,
                                        theme,
                                        &webllm_snap,
                                        build_view,
                                        cap_w,
                                        true,
                                    );
                                }
                            }

                            ui.add_space(5.0);

                            // Row 4: Frosted Cloudflare Liquid Glass Prompt & `/` Slash Command Composer
                            let (composer_fill, composer_stroke) =
                                theme.composer_surface(self.composer_had_focus);
                            Frame::new()
                                .fill(composer_fill)
                                .corner_radius(CornerRadius::same(12))
                                .stroke(Stroke::new(1.0, composer_stroke))
                                .inner_margin(Margin::same(6))
                                .show(ui, |ui| {
                                    let row_w = (cap_w - 14.0).max(160.0);
                                    ui.set_width(row_w);
                                    ui.horizontal(|ui| {
                                        ui.set_width(row_w);
                                        ui.spacing_mut().item_spacing.x = 6.0;
                                        let active_mention =
                                            self.active_context_mention(&build_view.bim_bus.project);
                                        let prompt_icon = if universal_canvas.ortho_2d.is_active() {
                                            AppIcon::Layers
                                        } else if self.selected_target.is_some() {
                                            AppIcon::Cube3D
                                        } else {
                                            AppIcon::Globe
                                        };
                                        let _ = icons::draw_icon(
                                            ui,
                                            prompt_icon,
                                            13.0,
                                            theme.accent_blue,
                                        );
                                        if let Some(ref mention) = active_mention {
                                            if Self::glass_icon_button(
                                                ui,
                                                theme,
                                                AppIcon::Target,
                                                false,
                                                theme.accent_blue,
                                                &format!("Attach {mention}"),
                                            )
                                            .clicked()
                                            {
                                                self.attach_context(
                                                    AiContextAttachment::SelectedElement,
                                                );
                                            }
                                        }

                                        let hint_text = if let Some(ref mention) = active_mention {
                                            format!("Command or edit {mention}...")
                                        } else if universal_canvas.ortho_2d.is_active() {
                                            "Command, /view2d, /ded...".to_string()
                                        } else if universal_canvas.active_site_parcel.is_some() {
                                            "Command, /solve-audit, /site-sheets...".to_string()
                                        } else {
                                            "Place, /fly, or /command...".to_string()
                                        };

                                        let bare_enter = self.composer_had_focus
                                            && !slash_mode
                                            && ui.ctx().input(|i| !i.modifiers.shift)
                                            && ui.ctx().input_mut(|i| {
                                                i.consume_key(
                                                    egui::Modifiers::NONE,
                                                    egui::Key::Enter,
                                                )
                                            });

                                        let trailing_reserve = 90.0;
                                        let input_w =
                                            (ui.available_width() - trailing_reserve).max(40.0);
                                        let edit_resp = ui.add(
                                            egui::TextEdit::singleline(&mut self.command_input)
                                                .hint_text(hint_text)
                                                .desired_width(input_w)
                                                .frame(Frame::NONE),
                                        );
                                        self.composer_had_focus = edit_resp.has_focus();
                                        if std::mem::take(&mut self.request_focus_command) {
                                            edit_resp.request_focus();
                                        }

                                        let cur_len = self.command_input.len();
                                        if cur_len > self.last_command_len
                                            && self.command_input.ends_with('@')
                                        {
                                            self.context_picker_open = true;
                                        }
                                        self.last_command_len = cur_len;

                                        let enter_singleline = edit_resp.lost_focus()
                                            && ui.input(|i| i.key_pressed(egui::Key::Enter));

                                        let has_ref_image = self.attached_contexts.iter().any(|c| {
                                            matches!(c, AiContextAttachment::ReferenceImage { .. })
                                        });
                                        let has_text = !self.command_input.trim().is_empty();
                                        let mut send_clicked = false;
                                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                            ui.spacing_mut().item_spacing.x = 6.0;
                                            send_clicked = icons::icon_only_button(
                                                ui,
                                                AppIcon::ArrowRight,
                                                Color32::WHITE,
                                                if has_text {
                                                    theme.accent_blue
                                                } else {
                                                    theme.accent_blue.gamma_multiply(0.45)
                                                },
                                                Stroke::NONE,
                                                CornerRadius::same(9),
                                                Vec2::splat(24.0),
                                                "Run (Enter)",
                                            )
                                            .clicked();

                                            if Self::glass_icon_button(
                                                ui,
                                                theme,
                                                AppIcon::Search,
                                                slash_mode,
                                                theme.accent_blue,
                                                "Commands (/)",
                                            )
                                            .clicked()
                                            {
                                                if self.command_input.trim_start().starts_with('/') {
                                                    self.command_input.clear();
                                                } else {
                                                    self.command_input = "/".to_string();
                                                    self.context_picker_open = false;
                                                    self.request_focus_command = true;
                                                }
                                            }

                                            if Self::glass_icon_button(
                                                ui,
                                                theme,
                                                AppIcon::UploadImport,
                                                has_ref_image,
                                                theme.accent_green,
                                                "Attach image",
                                            )
                                            .clicked()
                                            {
                                                actions.pick_reference_image = true;
                                                self.context_picker_open = false;
                                            }
                                        });

                                        if (bare_enter || enter_singleline || send_clicked)
                                            && has_text
                                        {
                                            let submitted = std::mem::take(&mut self.command_input);
                                            self.last_command_len = 0;
                                            let sub = self.execute_spatial_input(
                                                &submitted,
                                                universal_canvas,
                                                build_view,
                                                ai_assistant,
                                                members,
                                                projects,
                                                db_components,
                                            );
                                            actions.merge(sub);
                                        }
                                    });
                                });
                        },
                    );
                    frame_theme.paint_glass_specular_sheen(
                        ui.painter(),
                        island_glass.response.rect,
                        20.0,
                    );
                });
            });

        self.dynamic_island_rect = dock_resp.response.rect;
        self.hud_rects.push(dock_resp.response.rect);

        actions
    }

    fn render_autonomous_pipeline_progress_card(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        actions: &mut SpatialHudActions,
        cap_w: f32,
    ) {
        let Some(rep) = self.active_autonomous_pipeline.clone() else {
            return;
        };
        let mut close_card = false;
        let mut open_fusion_tab = false;

        ui.add_space(4.0);
        Self::render_layer2_frosted_drawer_tray(ui, theme, cap_w, |ui, inner_w| {

                // Header Row
                ui.horizontal_wrapped(|ui| {
                    ui.set_max_width(inner_w);
                    icons::icon_label(
                        ui,
                        AppIcon::Sparkles,
                        12.0,
                        theme.accent_blue,
                        "Autopilot",
                        10.2,
                        theme.text_primary,
                        true,
                    );
                    ui.label(
                        RichText::new(&rep.resolved_site_label)
                            .size(9.6)
                            .color(theme.text_secondary),
                    );
                    let completed_count = rep
                        .steps
                        .iter()
                        .filter(|s| {
                            s.status == crate::core::eigen_pipeline::AutonomousStepStatus::Completed
                        })
                        .count();
                    let all_ok = completed_count == rep.steps.len();
                    let status_col = if all_ok {
                        theme.accent_green
                    } else {
                        theme.accent_orange
                    };
                    let badge_txt = if all_ok {
                        format!("{}/{} COMPLETE", completed_count, rep.steps.len())
                    } else {
                        "COMPLETED W/ WARN".to_string()
                    };
                    icons::pill_badge(
                        ui,
                        if all_ok {
                            AppIcon::CheckCircle
                        } else {
                            AppIcon::AlertTriangle
                        },
                        &badge_txt,
                        status_col,
                    );
                    if icons::icon_only_button(
                        ui,
                        AppIcon::Close,
                        theme.text_muted,
                        Color32::TRANSPARENT,
                        Stroke::NONE,
                        CornerRadius::same(6),
                        Vec2::splat(18.0),
                        "Hide Autopilot stepper card",
                    )
                    .clicked()
                    {
                        close_card = true;
                    }
                });

                ui.add_space(4.0);

                // 4-Stage Stepper Pills (responsive wrapping across Desktop / Tablet / Mobile)
                let cols = if inner_w >= 620.0 {
                    4
                } else if inner_w >= 340.0 {
                    2
                } else {
                    1
                };
                let step_w = (((inner_w - ((cols - 1) as f32) * 6.0) / (cols as f32)).floor())
                    .max(120.0);
                ui.horizontal_wrapped(|ui| {
                    ui.set_max_width(inner_w);
                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                    for step in &rep.steps {
                        let (st_icon, st_col) = match step.status {
                            crate::core::eigen_pipeline::AutonomousStepStatus::Completed => {
                                (AppIcon::CheckCircle, theme.accent_green)
                            }
                            crate::core::eigen_pipeline::AutonomousStepStatus::Warning => {
                                (AppIcon::AlertTriangle, theme.accent_orange)
                            }
                            _ => (AppIcon::Clock, theme.text_muted),
                        };
                        Frame::new()
                            .fill(theme.bg_card.gamma_multiply(0.85))
                            .stroke(Stroke::new(0.85, st_col.gamma_multiply(0.45)))
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(Margin::symmetric(7, 4))
                            .show(ui, |ui| {
                                let sw = (step_w - 16.0).max(96.0);
                                ui.set_width(sw);
                                ui.set_max_width(sw);
                                ui.horizontal_wrapped(|ui| {
                                    let _ = icons::draw_icon(ui, st_icon, 10.5, st_col);
                                    ui.label(
                                        RichText::new(format!("{}. {}", step.index, step.title))
                                            .size(9.6)
                                            .strong()
                                            .color(theme.text_primary),
                                    );
                                });
                                ui.label(
                                    RichText::new(&step.detail)
                                        .size(8.6)
                                        .color(theme.text_secondary),
                                );
                            });
                    }
                });

                ui.add_space(5.0);

                // Quick 1-click footer actions
                ui.horizontal_wrapped(|ui| {
                    ui.set_max_width(inner_w);
                    ui.spacing_mut().item_spacing = Vec2::new(5.0, 4.0);
                    if Self::glass_pill_button(
                        ui,
                        theme,
                        Some(AppIcon::Bolt),
                        if universal_canvas.eigen_fusion_overlay_visible {
                            "Fusion 3D: ON"
                        } else {
                            "Fusion 3D"
                        },
                        universal_canvas.eigen_fusion_overlay_visible,
                        theme.accent_blue,
                        "Toggle 3D WebGPU Eigen-Fusion structural lens",
                    )
                    .clicked()
                    {
                        actions.toggle_eigen_fusion_3d = true;
                    }
                    if Self::glass_pill_button(
                        ui,
                        theme,
                        Some(AppIcon::Printer),
                        "Sheet S-119 .svg",
                        false,
                        theme.accent_green,
                        "Export Pure-Vector Sheet S-119 Eigen-Fusion Proof",
                    )
                    .clicked()
                    {
                        actions.export_eigen_fusion_s119 = true;
                    }
                    if Self::glass_pill_button(
                        ui,
                        theme,
                        Some(AppIcon::Layers),
                        "Master S-000 .svg",
                        false,
                        theme.accent_blue,
                        "Export 20-Sheet Master Dossier Index S-000",
                    )
                    .clicked()
                    {
                        actions.export_master_dossier_svg = true;
                    }
                    if Self::glass_pill_button(
                        ui,
                        theme,
                        Some(AppIcon::SlidersPanel),
                        "Fusion Cockpit",
                        self.eigenflow_drawer_open && self.eigenflow_drawer_tab == 3,
                        theme.accent_orange,
                        "Open 4-Pillar Eigen-Fusion Cockpit Tab",
                    )
                    .clicked()
                    {
                        open_fusion_tab = true;
                    }
                });
            });

        if close_card {
            self.autonomous_pipeline_card_visible = false;
        }
        if open_fusion_tab {
            self.open_eigenflow_drawer(3);
        }
    }
}
