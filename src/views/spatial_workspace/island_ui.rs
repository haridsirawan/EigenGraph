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
                9.6,
                fg,
                bg,
                stroke,
                CornerRadius::same(7),
                Vec2::new(0.0, 20.0),
            )
        } else {
            ui.add(
                egui::Button::new(RichText::new(text).size(9.6).color(fg))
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

    /// Renders a width-clamped frosted Liquid Glass sub-pill container whose inner widgets
    /// wrap strictly within `max_w` so mobile viewports never overflow horizontally.
    pub(super) fn glass_subpill_group(
        ui: &mut Ui,
        theme: &MacTheme,
        corner_r: u8,
        pad: Margin,
        max_w: f32,
        add_contents: impl FnOnce(&mut Ui),
    ) {
        let clamped_max = max_w.min(ui.available_width().max(130.0));
        theme.glass_subpill_frame(corner_r, pad).show(ui, |ui| {
            let inner_max = (clamped_max - pad.left as f32 - pad.right as f32 - 4.0).max(130.0);
            ui.set_max_width(inner_max);
            ui.horizontal_wrapped(|ui| {
                ui.set_max_width(inner_max);
                add_contents(ui);
            });
        });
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

    /// Places two sub-pill groups side-by-side in equal width-bounded columns when `two_col`
    /// is true (wide screens), or in a horizontal-slide strip on narrower screens so vertical
    /// Dynamic Island height stays compact and never covers the 3D viewport.
    pub(super) fn width_first_pair(
        ui: &mut Ui,
        deck_w: f32,
        two_col: bool,
        mut render_side: impl FnMut(&mut Ui, bool, f32),
    ) {
        if two_col {
            let col_w = ((deck_w - 8.0) * 0.5).floor().max(220.0);
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                ui.vertical(|ui| {
                    ui.set_width(col_w);
                    ui.set_max_width(col_w);
                    render_side(ui, true, col_w);
                });
                ui.vertical(|ui| {
                    ui.set_width(col_w);
                    ui.set_max_width(col_w);
                    render_side(ui, false, col_w);
                });
            });
        } else {
            let card_w = (deck_w - 16.0).clamp(210.0, 340.0);
            let mut scroll_style = egui::style::ScrollStyle::solid();
            scroll_style.bar_width = 5.0;
            scroll_style.bar_inner_margin = 4.0;
            scroll_style.bar_outer_margin = 1.5;
            ui.style_mut().spacing.scroll = scroll_style;
            ScrollArea::horizontal()
                .id_salt(("width_first_pair_hslide", ui.next_auto_id()))
                .max_width(deck_w)
                .auto_shrink([false, true])
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
                .show(ui, |ui| {
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        ui.vertical(|ui| {
                            ui.set_width(card_w);
                            ui.set_max_width(card_w);
                            render_side(ui, true, card_w);
                        });
                        ui.vertical(|ui| {
                            ui.set_width(card_w);
                            ui.set_max_width(card_w);
                            render_side(ui, false, card_w);
                        });
                    });
                });
        }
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
                    "EIGENTHINK TIMELINE",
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

    pub(super) fn render_dynamic_island_row1_left(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        vault_connected: bool,
        vault_name: &str,
        zoning_overlay_visible: bool,
        program_overlay_visible: bool,
        massing_overlay_visible: bool,
        actions: &mut SpatialHudActions,
    ) {
        if vault_connected {
            if Self::glass_icon_button(
                ui,
                theme,
                AppIcon::Folder,
                self.vault_drawer_open,
                theme.accent_green,
                &format!("Vault: {vault_name} — Browse folders, notes & projects"),
            )
            .clicked()
            {
                self.toggle_exclusive_drawer("vault");
            }
        } else if Self::glass_icon_button(
            ui,
            theme,
            AppIcon::Folder,
            true,
            theme.accent_blue,
            "Select local folder to mount as Engineering Vault",
        )
        .clicked()
        {
            actions.add_vault_folder = true;
        }
        if Self::glass_icon_button(
            ui,
            theme,
            if self.context_picker_open {
                AppIcon::Close
            } else {
                AppIcon::Plus
            },
            self.context_picker_open,
            theme.accent_blue,
            "Attach element, Earth site, BIM, FEM, Vault file, or disk file (@)",
        )
        .clicked()
        {
            self.toggle_exclusive_drawer("context");
        }
        if Self::glass_icon_button(
            ui,
            theme,
            AppIcon::Compass,
            self.zoning_drawer_open || zoning_overlay_visible,
            theme.accent_blue,
            "Site Zoning & 3D Buildable Envelope (KDB / KLB / GSB / Sun Path)",
        )
        .clicked()
        {
            let was_open = self.zoning_drawer_open;
            self.toggle_exclusive_drawer("zoning");
            if !was_open {
                actions.run_zoning_agent = true;
            }
        }
        if Self::glass_icon_button(
            ui,
            theme,
            AppIcon::BoxPackage,
            self.program_drawer_open || program_overlay_visible,
            theme.accent_green,
            "Spatial Program, Adjacency & 3D Stack/Pack Studio",
        )
        .clicked()
        {
            let was_open = self.program_drawer_open;
            self.toggle_exclusive_drawer("program");
            if !was_open {
                actions.run_spatial_program = true;
            }
        }
        if Self::glass_icon_button(
            ui,
            theme,
            AppIcon::Building,
            self.massing_drawer_open || massing_overlay_visible,
            theme.accent_blue,
            "Multi-Option Massing Explorer & 1-Click Mass-to-BIM",
        )
        .clicked()
        {
            let was_open = self.massing_drawer_open;
            self.toggle_exclusive_drawer("massing");
            if !was_open {
                actions.run_massing_study = true;
            }
        }
    }

    pub(super) fn render_dynamic_island_row1_right(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        is_mobile: bool,
        should_expand: bool,
        reverse_order: bool,
    ) {
        let order = if reverse_order { [2, 1, 0] } else { [0, 1, 2] };
        for slot in order {
            match slot {
                0 => {
                    if Self::glass_icon_button(
                        ui,
                        theme,
                        AppIcon::Clock,
                        self.history_popover_open,
                        theme.accent_blue,
                        "Conversation History",
                    )
                    .clicked()
                    {
                        self.toggle_exclusive_drawer("history");
                    }
                }
                1 => {
                    if is_mobile
                        && !should_expand
                        && Self::glass_icon_button(
                            ui,
                            theme,
                            AppIcon::Layers,
                            true,
                            theme.accent_blue,
                            "Expand Studio Deck",
                        )
                        .clicked()
                    {
                        self.mobile_deck_pinned = true;
                    }
                }
                _ => {
                    if should_expand
                        && (is_mobile
                            || self.command_bar_expanded
                            || self.context_picker_open
                            || self.vault_drawer_open
                            || self.mobile_deck_pinned
                            || self.selected_target.is_some())
                        && icons::icon_only_button(
                            ui,
                            AppIcon::Close,
                            theme.text_secondary,
                            Color32::TRANSPARENT,
                            Stroke::NONE,
                            CornerRadius::same(8),
                            Vec2::splat(22.0),
                            "Collapse Dynamic Island",
                        )
                        .clicked()
                    {
                        self.collapse_dynamic_island();
                    }
                }
            }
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
            universal_canvas.globe_mode = true;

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
    /// Renders active lens badges, 4D slider, geodesic measure readouts, and precision manual
    /// drafting controls inside a recessed Liquid Glass sub-pill directly within Dynamic Island.
    fn render_active_lens_and_manual_tool_strip(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
        actions: &mut SpatialHudActions,
        cap_w: f32,
    ) {
        let has_active = self.active_lens != SpatialLens::Clean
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
        if !has_active {
            return;
        }
        ui.add_space(5.0);
        Self::glass_subpill_group(ui, theme, 10, Margin::symmetric(7, 3), cap_w, |ui| {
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
            if universal_canvas.active_tool.is_earth_tool() {
                ui.label(
                    RichText::new(format!(
                        "@ {:.3}°, {:.3}°",
                        universal_canvas.cursor_lat_lon.0, universal_canvas.cursor_lat_lon.1
                    ))
                    .size(9.2)
                    .monospace()
                    .color(theme.text_muted),
                );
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
            let (rst_fg, rst_bg, rst_st) = theme.glass_chip_style(false, theme.accent_red);
            if icons::icon_only_button(
                ui,
                AppIcon::Close,
                rst_fg,
                rst_bg,
                rst_st,
                CornerRadius::same(7),
                Vec2::splat(20.0),
                "Reset active lens & manual tool",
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
        });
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
        let has_smart_inspector = self.selected_target.is_some();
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
                || self.ifcx_diff_drawer_open
                || self.portfolio_drawer_open
                || self.ground_motion_drawer_open
                || self.shm_drawer_open
                || self.evacuation_drawer_open
                || self.collab_drawer_open
                || self.field_qaqc_drawer_open
                || self.eigenflow_drawer_open
                || self.extreme_events_drawer_open
                || self.isolation_drawer_open
                || self.wind_drawer_open
                || self.shear_wall_drawer_open
                || self.connection_drawer_open
                || self.prestress_drawer_open
                || self.composite_drawer_open
                || self.reliability_drawer_open
                || self.foundation_drawer_open
                || self.construction_lca_drawer_open
                || self.zoning_drawer_open
                || self.program_drawer_open
                || self.massing_drawer_open
                || self.design_agent_drawer_open
                || self.solar_drawer_open
                || self.daylight_drawer_open
                || self.mep_drawer_open
                || self.clash_drawer_open
                || self.utilities_drawer_open
                || self.city_hub_drawer_open
                || self.story_drift_drawer_open
                || self.datum_drawer_open
                || self.slab_audit_drawer_open,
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
                    let expand_max_h = if !self.island_height_expanded {
                        if is_mobile {
                            (vp.y * 0.26).clamp(128.0, 195.0)
                        } else {
                            (vp.y * 0.25).clamp(132.0, 210.0)
                        }
                    } else if is_mobile {
                        (vp.y * 0.42).clamp(155.0, 350.0)
                    } else if has_smart_inspector {
                        (vp.y * 0.52).clamp(190.0, 460.0)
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
                    if !self.project_browser_drawer_open && !self.properties_drawer_open {
                        if self.view_mode_menu_open {
                            self.render_view_modes_layer2_deck(
                                ui,
                                theme,
                                universal_canvas,
                                build_view,
                                &mut actions,
                                cap_w,
                            );
                            ui.separator();
                        }
                        if let Some(SmartSelectionTarget::EarthSite { lat, lon }) = self.selected_target {
                            let site_actions = self.render_earth_site_inspector_strip(
                                ui,
                                theme,
                                lat,
                                lon,
                                cap_w,
                                universal_canvas,
                                build_view,
                            );
                            actions.merge(site_actions);
                            ui.separator();
                        } else if let Some(target) = self.selected_target {
                            let smart_actions = self.render_embedded_smart_inspector_in_island(
                                ui,
                                theme,
                                target,
                                cap_w,
                                universal_canvas,
                                build_view,
                                ai_assistant,
                                members,
                                projects,
                                db_components,
                            );
                            actions.merge(smart_actions);
                            ui.add_space(4.0);
                            ui.separator();
                        }
                    }
                    if self.history_popover_open {
                        Self::render_layer2_frosted_drawer_tray(ui, theme, cap_w, |ui, hw| {
                                ui.horizontal(|ui| {
                                    icons::icon_label(
                                        ui,
                                        AppIcon::Clock,
                                        12.5,
                                        theme.accent_blue,
                                        "Recent Agent Sessions",
                                        11.0,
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
                                            Vec2::splat(18.0),
                                            "Close history",
                                        )
                                        .clicked()
                                        {
                                            self.history_popover_open = false;
                                        }
                                    });
                                });
                                ui.add_space(4.0);
                                if self.conversation_archives.is_empty() {
                                    ui.label(
                                        RichText::new(
                                            "No archived chats yet. Click + to start a new thread.",
                                        )
                                        .size(10.0)
                                        .color(theme.text_muted),
                                    );
                                } else {
                                    let mut restore_idx = None;
                                    Self::horizontal_slide_tray(
                                        ui,
                                        theme,
                                        "antigravity_history_hslide",
                                        hw,
                                        76.0,
                                        |ui| {
                                            for (idx, thr) in
                                                self.conversation_archives.iter().enumerate().rev()
                                            {
                                                Frame::new()
                                                    .fill(theme.bg_card.gamma_multiply(0.75))
                                                    .corner_radius(CornerRadius::same(8))
                                                    .stroke(Stroke::new(0.8, theme.border_subtle))
                                                    .inner_margin(Margin::same(6))
                                                    .show(ui, |ui| {
                                                        ui.set_width(165.0);
                                                        ui.set_max_width(165.0);
                                                        if ui
                                                            .button(
                                                                RichText::new(format!(
                                                                    "{}\n({} msgs)",
                                                                    thr.title,
                                                                    thr.messages.len()
                                                                ))
                                                                .size(10.0)
                                                                .color(theme.text_primary),
                                                            )
                                                            .clicked()
                                                        {
                                                            restore_idx = Some(idx);
                                                        }
                                                    });
                                            }
                                        },
                                    );
                                    if let Some(idx) = restore_idx {
                                        let chosen = self.conversation_archives.remove(idx);
                                        self.conversation_title = chosen.title;
                                        ai_assistant.chat_history = chosen.messages;
                                        self.turn_metadata = chosen.turn_meta;
                                        self.history_popover_open = false;
                                        self.command_bar_expanded = true;
                                    }
                                }
                            });
                        ui.separator();
                    }

                    if self.api_key_popover_open {
                        Self::render_layer2_frosted_drawer_tray(ui, theme, cap_w, |ui, kw| {
                                ui.horizontal(|ui| {
                                    icons::icon_label(
                                        ui,
                                        AppIcon::Lock,
                                        12.5,
                                        theme.accent_blue,
                                        "Gemini API Key (Quick Setup)",
                                        11.0,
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
                                            Vec2::splat(18.0),
                                            "Close API key setup",
                                        )
                                        .clicked()
                                        {
                                            self.api_key_popover_open = false;
                                        }
                                    });
                                });
                                ui.add_space(4.0);
                                ui.horizontal_wrapped(|ui| {
                                    let key_edit = ui.add(
                                        egui::TextEdit::singleline(&mut self.gemini_api_key_draft)
                                            .password(true)
                                            .hint_text("AIza... (synced with Settings)")
                                            .desired_width((kw - 165.0).max(120.0)),
                                    );
                                    if icons::icon_button(
                                        ui,
                                        AppIcon::CheckCircle,
                                        "Use Gemini 2.5",
                                        10.0,
                                        Color32::WHITE,
                                        theme.accent_green,
                                        Stroke::NONE,
                                        CornerRadius::same(7),
                                        Vec2::new(0.0, 22.0),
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
                                        self.api_key_popover_open = false;
                                    }
                                    if !self.gemini_api_key_draft.is_empty()
                                        && ui.small_button("Clear").clicked()
                                    {
                                        self.gemini_api_key_draft.clear();
                                        self.agent_model = AgentModelChoice::EigenAiProFem;
                                        crate::core::web_bridge::gemini_key_save_device_opt_in(
                                            false,
                                            "",
                                        );
                                        self.push_trace("Cleared Gemini API key (Offline EigenAI)", true);
                                    }
                                    if self.remember_gemini_key && key_edit.changed() {
                                        crate::core::web_bridge::gemini_key_save_device_opt_in(
                                            true,
                                            &self.gemini_api_key_draft,
                                        );
                                    }
                                });
                                let rem_cb = ui.checkbox(
                                    &mut self.remember_gemini_key,
                                    "Remember key on this device (local storage only, never exported in .eigen)",
                                );
                                if rem_cb.changed() {
                                    crate::core::web_bridge::gemini_key_save_device_opt_in(
                                        self.remember_gemini_key,
                                        &self.gemini_api_key_draft,
                                    );
                                }
                                ui.add_space(2.0);
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(
                                        RichText::new("Model ID:")
                                            .size(10.0)
                                            .color(theme.text_secondary),
                                    );
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.custom_gemini_model_id)
                                            .hint_text("Optional custom ID (e.g. gemini-3.0-pro)")
                                            .desired_width((kw - 140.0).max(110.0)),
                                    );
                                    if !self.custom_gemini_model_id.trim().is_empty()
                                        && ui.small_button("Reset").clicked()
                                    {
                                        self.custom_gemini_model_id.clear();
                                        self.push_trace("Cleared custom Gemini model ID", true);
                                    }
                                });
                                ui.checkbox(
                                    &mut self.gemini_native_tools_enabled,
                                    "Enable Native Gemini Function Calling (Auto-Verify Physics Tools)",
                                );
                                ui.label(
                                    RichText::new("Used only for live Google Gemini REST calls from Dynamic Island. Empty key automatically falls back to offline EigenAI Pro.")
                                        .size(9.5)
                                        .color(theme.text_muted),
                                );
                            });
                        ui.separator();
                    }

                    if self.ifcx_diff_drawer_open {
                        let diff_opt = universal_canvas.last_ifcx_visual_diff.clone();
                        Self::render_layer2_frosted_drawer_tray(ui, theme, cap_w, |ui, dw| {
                                ui.horizontal(|ui| {
                                    icons::icon_label(
                                        ui,
                                        AppIcon::Layers,
                                        12.5,
                                        theme.accent_blue,
                                        "Multi-Layer IFCX Visual Diff Inspector",
                                        11.0,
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
                                            Vec2::splat(18.0),
                                            "Close IFCX Visual Diff drawer",
                                        )
                                        .clicked()
                                        {
                                            self.ifcx_diff_drawer_open = false;
                                        }
                                    });
                                });
                                ui.add_space(4.0);
                                ui.horizontal_wrapped(|ui| {
                                    if Self::glass_pill_button(
                                        ui,
                                        theme,
                                        Some(AppIcon::Camera),
                                        "Snapshot Base",
                                        false,
                                        theme.accent_blue,
                                        "Capture current layered .ifcx graph as baseline",
                                    )
                                    .clicked()
                                    {
                                        actions.capture_ifcx_baseline = true;
                                    }
                                    let ov_on = universal_canvas.ifcx_diff_overlay_active;
                                    if Self::glass_pill_button(
                                        ui,
                                        theme,
                                        Some(AppIcon::Layers),
                                        "3D Overlay",
                                        ov_on,
                                        theme.accent_green,
                                        "Highlight Added/Modified/Deleted nodes in WebGPU (WGSL) 3D view",
                                    )
                                    .clicked()
                                    {
                                        universal_canvas.ifcx_diff_overlay_active = !ov_on;
                                        actions.run_ifcx_visual_diff = true;
                                    }
                                    if Self::glass_pill_button(
                                        ui,
                                        theme,
                                        None,
                                        format!("Filter: {}", universal_canvas.ifcx_diff_filter.short_label()),
                                        false,
                                        theme.accent_orange,
                                        "Cycle delta filter (Changes / +Added / ~Modified / -Deleted / All)",
                                    )
                                    .clicked()
                                    {
                                        universal_canvas.ifcx_diff_filter =
                                            universal_canvas.ifcx_diff_filter.cycle_next();
                                    }
                                    if Self::glass_pill_button(
                                        ui,
                                        theme,
                                        Some(AppIcon::Cube3D),
                                        "Diff .ifcx",
                                        false,
                                        theme.accent_green,
                                        "Export eigengraph::ifcx::diff_manifest .ifcx layer",
                                    )
                                    .clicked()
                                    {
                                        actions.export_ifcx_diff_manifest = true;
                                    }
                                    if Self::glass_pill_button(
                                        ui,
                                        theme,
                                        Some(AppIcon::Printer),
                                        "Dossier .svg",
                                        false,
                                        theme.accent_green,
                                        "Export A3 Pure-Vector SVG engineering dossier",
                                    )
                                    .clicked()
                                    {
                                        actions.export_vector_dossier_svg = true;
                                    }
                                });
                                ui.add_space(4.0);
                                if let Some(ref diff) = diff_opt {
                                    ui.horizontal_wrapped(|ui| {
                                        icons::pill_badge(
                                            ui,
                                            AppIcon::Plus,
                                            format!("+{} Added", diff.added),
                                            theme.accent_green,
                                        );
                                        icons::pill_badge(
                                            ui,
                                            AppIcon::Wrench,
                                            format!("~{} Modified", diff.modified),
                                            theme.accent_orange,
                                        );
                                        icons::pill_badge(
                                            ui,
                                            AppIcon::Trash,
                                            format!("-{} Deleted", diff.deleted),
                                            theme.accent_red,
                                        );
                                        icons::pill_badge(
                                            ui,
                                            AppIcon::CheckCircle,
                                            format!("={} Same", diff.unchanged),
                                            theme.text_muted,
                                        );
                                        for (layer, cnt) in &diff.layer_counts {
                                            icons::pill_badge(
                                                ui,
                                                AppIcon::Layers,
                                                format!("{layer}: {cnt}"),
                                                theme.accent_blue,
                                            );
                                        }
                                    });
                                    ui.add_space(4.0);
                                    let filtered = diff.filtered_entries(universal_canvas.ifcx_diff_filter);
                                    if filtered.is_empty() {
                                        ui.label(
                                            RichText::new("No .ifcx deltas match the selected filter (edit BIM or toggle SSI/Retrofit/CRC to see diffs).")
                                                .size(9.5)
                                                .color(theme.text_muted),
                                        );
                                    } else {
                                        ScrollArea::vertical()
                                            .id_salt("ifcx_diff_entries_scroll")
                                            .max_width(dw)
                                            .max_height(155.0)
                                            .auto_shrink([false, true])
                                            .show(ui, |ui| {
                                                for entry in filtered.into_iter().take(40) {
                                                    let (badge, col) = match entry.kind {
                                                        crate::core::ifcx::IfcxDiffKind::Added => {
                                                            ("+", theme.accent_green)
                                                        }
                                                        crate::core::ifcx::IfcxDiffKind::Modified => {
                                                            ("~", theme.accent_orange)
                                                        }
                                                        crate::core::ifcx::IfcxDiffKind::Deleted => {
                                                            ("-", theme.accent_red)
                                                        }
                                                        crate::core::ifcx::IfcxDiffKind::Unchanged => {
                                                            ("=", theme.text_muted)
                                                        }
                                                    };
                                                    let resp = ui.horizontal_wrapped(|ui| {
                                                        ui.label(
                                                            RichText::new(format!(
                                                                "[{badge} {} | {}]",
                                                                entry.class_code,
                                                                entry.layer_namespace
                                                            ))
                                                            .size(9.2)
                                                            .strong()
                                                            .color(col),
                                                        );
                                                        ui.label(
                                                            RichText::new(format!(
                                                                "{} ({})",
                                                                entry.path, entry.detail
                                                            ))
                                                            .size(9.0)
                                                            .monospace()
                                                            .color(theme.text_secondary),
                                                        );
                                                    });
                                                    if let Some((kind, id)) = entry.bim_element {
                                                        if resp.response.interact(egui::Sense::click()).clicked() {
                                                            universal_canvas.highlighted_bim_element = Some((kind, id));
                                                            self.push_trace(
                                                                format!("Focused {} #{}", entry.class_code, id),
                                                                true,
                                                            );
                                                        }
                                                    }
                                                }
                                            });
                                    }
                                } else {
                                    ui.label(
                                        RichText::new("No diff report yet — click 'Snapshot Base' or toggle overlays to compare IFCX layers.")
                                            .size(9.5)
                                            .color(theme.text_muted),
                                    );
                                }
                            });
                        ui.separator();
                    }

                    if self.portfolio_drawer_open {
                        let pf_opt = universal_canvas.last_portfolio_retrofit_report.clone();
                        Self::render_layer2_frosted_drawer_tray(ui, theme, cap_w, |ui, dw| {
                                ui.horizontal(|ui| {
                                    icons::icon_label(
                                        ui,
                                        AppIcon::ChartLine,
                                        12.5,
                                        theme.accent_green,
                                        "District Portfolio EigenGate Pareto Optimizer",
                                        11.0,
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
                                            Vec2::splat(18.0),
                                            "Close District Portfolio Pareto drawer",
                                        )
                                        .clicked()
                                        {
                                            self.portfolio_drawer_open = false;
                                        }
                                    });
                                });
                                ui.add_space(4.0);
                                ui.horizontal_wrapped(|ui| {
                                    if Self::glass_pill_button(
                                        ui,
                                        theme,
                                        None,
                                        "-$50k",
                                        false,
                                        theme.text_secondary,
                                        "Reduce district retrofit budget cap by $50,000",
                                    )
                                    .clicked()
                                    {
                                        universal_canvas.portfolio_retrofit_config.budget_cap_usd =
                                            (universal_canvas.portfolio_retrofit_config.budget_cap_usd - 50_000.0)
                                                .clamp(25_000.0, 50_000_000.0);
                                        actions.run_portfolio_retrofit = true;
                                    }
                                    ui.label(
                                        RichText::new(format!(
                                            "Budget ${:.0}k",
                                            universal_canvas.portfolio_retrofit_config.budget_cap_usd / 1000.0
                                        ))
                                        .size(9.5)
                                        .strong()
                                        .color(theme.text_primary),
                                    );
                                    if Self::glass_pill_button(
                                        ui,
                                        theme,
                                        None,
                                        "+$50k",
                                        false,
                                        theme.text_secondary,
                                        "Increase district retrofit budget cap by $50,000",
                                    )
                                    .clicked()
                                    {
                                        universal_canvas.portfolio_retrofit_config.budget_cap_usd =
                                            (universal_canvas.portfolio_retrofit_config.budget_cap_usd + 50_000.0)
                                                .clamp(25_000.0, 50_000_000.0);
                                        actions.run_portfolio_retrofit = true;
                                    }
                                    if Self::glass_pill_button(
                                        ui,
                                        theme,
                                        None,
                                        "-25t",
                                        false,
                                        theme.text_secondary,
                                        "Reduce embodied carbon cap by 25 tCO2e",
                                    )
                                    .clicked()
                                    {
                                        universal_canvas.portfolio_retrofit_config.carbon_cap_kg_co2e =
                                            (universal_canvas.portfolio_retrofit_config.carbon_cap_kg_co2e - 25_000.0)
                                                .clamp(10_000.0, 10_000_000.0);
                                        actions.run_portfolio_retrofit = true;
                                    }
                                    ui.label(
                                        RichText::new(format!(
                                            "CO2 {:.0}t",
                                            universal_canvas.portfolio_retrofit_config.carbon_cap_kg_co2e / 1000.0
                                        ))
                                        .size(9.5)
                                        .strong()
                                        .color(theme.text_primary),
                                    );
                                    if Self::glass_pill_button(
                                        ui,
                                        theme,
                                        None,
                                        "+25t",
                                        false,
                                        theme.text_secondary,
                                        "Increase embodied carbon cap by 25 tCO2e",
                                    )
                                    .clicked()
                                    {
                                        universal_canvas.portfolio_retrofit_config.carbon_cap_kg_co2e =
                                            (universal_canvas.portfolio_retrofit_config.carbon_cap_kg_co2e + 25_000.0)
                                                .clamp(10_000.0, 10_000_000.0);
                                        actions.run_portfolio_retrofit = true;
                                    }
                                    if Self::glass_pill_button(
                                        ui,
                                        theme,
                                        Some(AppIcon::Target),
                                        format!("Obj: {}", universal_canvas.portfolio_retrofit_config.objective.short_label()),
                                        false,
                                        theme.accent_blue,
                                        "Cycle optimization objective (EigenGate/$ / Balanced / Low-CO2 / Max EigenGate)",
                                    )
                                    .clicked()
                                    {
                                        universal_canvas.portfolio_retrofit_config.objective =
                                            universal_canvas.portfolio_retrofit_config.objective.cycle_next();
                                        actions.run_portfolio_retrofit = true;
                                    }
                                    let ov_on = universal_canvas.portfolio_retrofit_config.overlay_visible;
                                    if Self::glass_pill_button(
                                        ui,
                                        theme,
                                        Some(AppIcon::Layers),
                                        "3D Overlay",
                                        ov_on,
                                        theme.accent_green,
                                        "Toggle 3D WebGPU (WGSL) district retrofit crown overlays",
                                    )
                                    .clicked()
                                    {
                                        universal_canvas.portfolio_retrofit_config.overlay_visible = !ov_on;
                                        actions.run_portfolio_retrofit = true;
                                    }
                                    if Self::glass_pill_button(
                                        ui,
                                        theme,
                                        Some(AppIcon::Cube3D),
                                        "Portfolio .ifcx",
                                        false,
                                        theme.accent_green,
                                        "Export non-destructive eigengraph::portfolio::retrofit_plan .ifcx",
                                    )
                                    .clicked()
                                    {
                                        actions.export_portfolio_retrofit_ifcx = true;
                                    }
                                });
                                ui.add_space(4.0);
                                if let Some(ref rep) = pf_opt {
                                    // Pure-vector mini Pareto scatter chart (Cost $k vs District Avg EigenGate)
                                    let chart_w = dw.min(440.0);
                                    let chart_h = 92.0_f32;
                                    let (resp, painter) =
                                        ui.allocate_painter(Vec2::new(chart_w, chart_h), egui::Sense::hover());
                                    let r = resp.rect;
                                    painter.rect_filled(
                                        r,
                                        CornerRadius::same(6),
                                        theme.bg_card.gamma_multiply(0.55),
                                    );
                                    let max_cost_k = rep
                                        .pareto_frontier
                                        .iter()
                                        .map(|p| p.total_cost_usd / 1000.0)
                                        .fold(50.0_f64, f64::max)
                                        .max(50.0);
                                    let min_eigengate = rep.pre_district_avg_eigengate.min(0.40);
                                    let max_eigengate = rep
                                        .pareto_frontier
                                        .iter()
                                        .map(|p| p.district_avg_eigengate_after)
                                        .fold(0.85_f64, f64::max)
                                        .max(min_eigengate + 0.10);
                                    let pad_l = 32.0_f32;
                                    let pad_r = 12.0_f32;
                                    let pad_t = 12.0_f32;
                                    let pad_b = 18.0_f32;
                                    let plot_w = (r.width() - pad_l - pad_r).max(40.0);
                                    let plot_h = (r.height() - pad_t - pad_b).max(30.0);
                                    painter.line_segment(
                                        [
                                            egui::Pos2::new(r.left() + pad_l, r.top() + pad_t),
                                            egui::Pos2::new(r.left() + pad_l, r.bottom() - pad_b),
                                        ],
                                        Stroke::new(1.0, theme.border_card),
                                    );
                                    painter.line_segment(
                                        [
                                            egui::Pos2::new(r.left() + pad_l, r.bottom() - pad_b),
                                            egui::Pos2::new(r.right() - pad_r, r.bottom() - pad_b),
                                        ],
                                        Stroke::new(1.0, theme.border_card),
                                    );
                                    painter.text(
                                        egui::Pos2::new(r.left() + pad_l + 4.0, r.top() + 3.0),
                                        Align2::LEFT_TOP,
                                        "Pareto Frontier: Avg EigenGate vs Cost ($k)",
                                        egui::FontId::proportional(9.0),
                                        theme.text_muted,
                                    );
                                    let mut pts_screen = Vec::with_capacity(rep.pareto_frontier.len());
                                    for p in &rep.pareto_frontier {
                                        let nx = ((p.total_cost_usd / 1000.0) / max_cost_k).clamp(0.0, 1.0) as f32;
                                        let ny = ((p.district_avg_eigengate_after - min_eigengate) / (max_eigengate - min_eigengate)).clamp(0.0, 1.0) as f32;
                                        let px = r.left() + pad_l + nx * plot_w;
                                        let py = r.bottom() - pad_b - ny * plot_h;
                                        pts_screen.push(egui::Pos2::new(px, py));
                                    }
                                    for win in pts_screen.windows(2) {
                                        painter.line_segment(
                                            [win[0], win[1]],
                                            Stroke::new(1.5, theme.accent_blue.gamma_multiply(0.8)),
                                        );
                                    }
                                    for (idx, sp) in pts_screen.iter().enumerate() {
                                        let is_sel = idx == rep.selected_frontier_idx;
                                        let p = &rep.pareto_frontier[idx];
                                        let col = if p.total_cost_usd <= rep.config.budget_cap_usd + 1.0 {
                                            theme.accent_green
                                        } else {
                                            theme.accent_orange
                                        };
                                        painter.circle_filled(*sp, if is_sel { 5.0 } else { 3.5 }, col);
                                        if is_sel {
                                            painter.circle_stroke(*sp, 7.5, Stroke::new(1.4, theme.text_primary));
                                        }
                                    }
                                    ui.add_space(4.0);
                                    ui.horizontal_wrapped(|ui| {
                                        for (idx, pt) in rep.pareto_frontier.iter().enumerate() {
                                            let active = idx == rep.selected_frontier_idx;
                                            if Self::glass_pill_button(
                                                ui,
                                                theme,
                                                None,
                                                format!(
                                                    "F{} {} (${:.0}k | EigenGate {:.2})",
                                                    pt.frontier_id,
                                                    pt.label,
                                                    pt.total_cost_usd / 1000.0,
                                                    pt.district_avg_eigengate_after
                                                ),
                                                active,
                                                theme.accent_green,
                                                "Select Pareto frontier allocation point",
                                            )
                                            .clicked()
                                            {
                                                universal_canvas.portfolio_retrofit_config.active_frontier_index = idx;
                                                if let Some(ref mut rep_mut) =
                                                    universal_canvas.last_portfolio_retrofit_report
                                                {
                                                    rep_mut.selected_frontier_idx = idx;
                                                }
                                            }
                                        }
                                    });
                                    ui.add_space(4.0);
                                    if let Some(active_pt) = rep.active_frontier() {
                                        ScrollArea::vertical()
                                            .id_salt("portfolio_decisions_scroll")
                                            .max_width(dw)
                                            .max_height(130.0)
                                            .auto_shrink([false, true])
                                            .show(ui, |ui| {
                                                for d in &active_pt.decisions {
                                                    ui.horizontal_wrapped(|ui| {
                                                        let (badge, col) = if let Some(s) = d.selected_strategy {
                                                            (s.short_label(), theme.accent_green)
                                                        } else if d.pre_min_eigengate < rep.config.target_min_eigengate {
                                                            ("Deferred", theme.accent_red)
                                                        } else {
                                                            ("Safe", theme.text_muted)
                                                        };
                                                        icons::pill_badge(
                                                            ui,
                                                            AppIcon::Building,
                                                            format!("#{} {} [{}]", d.priority_rank, d.name, badge),
                                                            col,
                                                        );
                                                        ui.label(
                                                            RichText::new(format!(
                                                                "EigenGate {:.2}->{:.2} | ${:.0}k | {:.1}t",
                                                                d.pre_min_eigengate,
                                                                d.post_min_eigengate,
                                                                d.estimated_cost_usd / 1000.0,
                                                                d.embodied_carbon_kg_co2e / 1000.0
                                                            ))
                                                            .size(9.2)
                                                            .monospace()
                                                            .color(theme.text_secondary),
                                                        );
                                                        if Self::glass_pill_button(
                                                            ui,
                                                            theme,
                                                            Some(AppIcon::Target),
                                                            "Fly",
                                                            false,
                                                            theme.accent_blue,
                                                            "Fly Earth camera directly to building parcel",
                                                        )
                                                        .clicked()
                                                        {
                                                            self.active_canvas_mode = SpatialCanvasMode::EarthGlobe;
                                                            universal_canvas.globe_mode = true;
                                                            universal_canvas.earth_world.start_fly_to(
                                                                &universal_canvas.world_map,
                                                                d.lat,
                                                                d.lon,
                                                                17.5,
                                                                &d.name,
                                                            );
                                                            self.push_trace(
                                                                format!("Flying Earth -> {}", d.name),
                                                                true,
                                                            );
                                                        }
                                                    });
                                                }
                                            });
                                    }
                                } else {
                                    ui.label(
                                        RichText::new("Click Budget/Obj controls or run /portfolio to synthesize district Pareto frontier.")
                                            .size(9.5)
                                            .color(theme.text_muted),
                                    );
                                }
                            });
                        ui.separator();
                    }

                    if self.ground_motion_drawer_open {
                        Self::render_layer2_frosted_drawer_tray(ui, theme, cap_w, |ui, tray_w| {
                            self.render_ground_motion_replay_drawer(
                                ui,
                                theme,
                                universal_canvas,
                                build_view,
                                &mut actions,
                                tray_w,
                                is_mobile,
                            );
                        });
                        ui.separator();
                    }

                    if self.shm_drawer_open {
                        Self::render_layer2_frosted_drawer_tray(ui, theme, cap_w, |ui, tray_w| {
                            self.render_shm_digital_twin_drawer(
                                ui,
                                theme,
                                universal_canvas,
                                build_view,
                                &mut actions,
                                tray_w,
                                is_mobile,
                            );
                        });
                        ui.separator();
                    }

                    if self.evacuation_drawer_open {
                        Self::render_layer2_frosted_drawer_tray(ui, theme, cap_w, |ui, tray_w| {
                            self.render_evacuation_lifelines_drawer(
                                ui,
                                theme,
                                universal_canvas,
                                &mut actions,
                                tray_w,
                                is_mobile,
                            );
                        });
                        ui.separator();
                    }

                    if self.collab_drawer_open {
                        Self::render_layer2_frosted_drawer_tray(ui, theme, cap_w, |ui, tray_w| {
                            self.render_collab_and_risk_drawer(
                                ui,
                                theme,
                                universal_canvas,
                                &mut actions,
                                tray_w,
                                is_mobile,
                            );
                        });
                        ui.separator();
                    }

                    if self.field_qaqc_drawer_open {
                        Self::render_layer2_frosted_drawer_tray(ui, theme, cap_w, |ui, tray_w| {
                            self.render_field_qaqc_drawer(
                                ui,
                                theme,
                                universal_canvas,
                                &mut actions,
                                tray_w,
                                is_mobile,
                            );
                        });
                        ui.separator();
                    }

                    if self.eigenflow_drawer_open {
                        Self::render_layer2_frosted_drawer_tray(ui, theme, cap_w, |ui, tray_w| {
                            self.render_eigenflow_drawer(
                                ui,
                                theme,
                                universal_canvas,
                                &mut actions,
                                tray_w,
                                is_mobile,
                            );
                        });
                        ui.separator();
                    }

                    if self.extreme_events_drawer_open {
                        Self::render_layer2_frosted_drawer_tray(ui, theme, cap_w, |ui, tray_w| {
                            self.render_extreme_events_drawer(
                                ui,
                                theme,
                                universal_canvas,
                                &mut actions,
                                tray_w,
                                is_mobile,
                            );
                        });
                        ui.separator();
                    }

                    if self.isolation_drawer_open {
                        Self::render_layer2_frosted_drawer_tray(ui, theme, cap_w, |ui, tray_w| {
                            self.render_isolation_drawer(
                                ui,
                                theme,
                                universal_canvas,
                                &mut actions,
                                tray_w,
                                is_mobile,
                            );
                        });
                        ui.separator();
                    }

                    if self.wind_drawer_open {
                        Self::render_layer2_frosted_drawer_tray(ui, theme, cap_w, |ui, tray_w| {
                            self.render_wind_drawer(
                                ui,
                                theme,
                                universal_canvas,
                                &mut actions,
                                tray_w,
                                is_mobile,
                            );
                        });
                        ui.separator();
                    }

                    if self.shear_wall_drawer_open {
                        Self::render_layer2_frosted_drawer_tray(ui, theme, cap_w, |ui, tray_w| {
                            self.render_shear_wall_drawer(
                                ui,
                                theme,
                                universal_canvas,
                                &mut actions,
                                tray_w,
                                is_mobile,
                            );
                        });
                        ui.separator();
                    }

                    if self.connection_drawer_open {
                        Self::render_layer2_frosted_drawer_tray(ui, theme, cap_w, |ui, tray_w| {
                            self.render_connection_drawer(
                                ui,
                                theme,
                                universal_canvas,
                                &mut actions,
                                tray_w,
                                is_mobile,
                            );
                        });
                        ui.separator();
                    }

                    if self.prestress_drawer_open {
                        Self::render_layer2_frosted_drawer_tray(ui, theme, cap_w, |ui, tray_w| {
                            self.render_prestress_drawer(
                                ui,
                                theme,
                                universal_canvas,
                                &mut actions,
                                tray_w,
                                is_mobile,
                            );
                        });
                        ui.separator();
                    }

                    if self.composite_drawer_open {
                        Self::render_layer2_frosted_drawer_tray(ui, theme, cap_w, |ui, tray_w| {
                            self.render_composite_drawer(
                                ui,
                                theme,
                                universal_canvas,
                                &mut actions,
                                tray_w,
                                is_mobile,
                            );
                        });
                        ui.separator();
                    }

                    if self.reliability_drawer_open {
                        Self::render_layer2_frosted_drawer_tray(ui, theme, cap_w, |ui, tray_w| {
                            self.render_reliability_drawer(
                                ui,
                                theme,
                                universal_canvas,
                                &mut actions,
                                tray_w,
                                is_mobile,
                            );
                        });
                        ui.separator();
                    }

                    if self.foundation_drawer_open {
                        Self::render_layer2_frosted_drawer_tray(ui, theme, cap_w, |ui, tray_w| {
                            self.render_foundation_drawer(
                                ui,
                                theme,
                                universal_canvas,
                                &mut actions,
                                tray_w,
                                is_mobile,
                            );
                        });
                        ui.separator();
                    }

                    if self.construction_lca_drawer_open {
                        Self::render_layer2_frosted_drawer_tray(ui, theme, cap_w, |ui, tray_w| {
                            self.render_construction_lca_drawer(
                                ui,
                                theme,
                                universal_canvas,
                                &mut actions,
                                tray_w,
                                is_mobile,
                            );
                        });
                        ui.separator();
                    }

                    if self.zoning_drawer_open {
                        Self::render_layer2_frosted_drawer_tray(ui, theme, cap_w, |ui, tray_w| {
                            self.render_zoning_envelope_drawer(
                                ui,
                                theme,
                                universal_canvas,
                                &mut actions,
                                tray_w,
                                is_mobile,
                            );
                        });
                        ui.separator();
                    }

                    if self.program_drawer_open {
                        Self::render_layer2_frosted_drawer_tray(ui, theme, cap_w, |ui, tray_w| {
                            self.render_spatial_program_drawer(
                                ui,
                                theme,
                                universal_canvas,
                                &mut actions,
                                tray_w,
                                is_mobile,
                            );
                        });
                        ui.separator();
                    }

                    if self.massing_drawer_open {
                        Self::render_layer2_frosted_drawer_tray(ui, theme, cap_w, |ui, tray_w| {
                            self.render_massing_study_drawer(
                                ui,
                                theme,
                                universal_canvas,
                                &mut actions,
                                tray_w,
                                is_mobile,
                            );
                        });
                        ui.separator();
                    }

                    if self.design_agent_drawer_open {
                        Self::render_layer2_frosted_drawer_tray(ui, theme, cap_w, |ui, tray_w| {
                            self.render_design_agent_drawer(
                                ui,
                                theme,
                                universal_canvas,
                                &mut actions,
                                tray_w,
                                is_mobile,
                            );
                        });
                        ui.separator();
                    }

                    if self.solar_drawer_open {
                        Self::render_layer2_frosted_drawer_tray(ui, theme, cap_w, |ui, tray_w| {
                            self.render_solar_envelope_drawer(
                                ui,
                                theme,
                                universal_canvas,
                                &mut actions,
                                tray_w,
                                is_mobile,
                            );
                        });
                        ui.separator();
                    }

                    if self.daylight_drawer_open {
                        Self::render_layer2_frosted_drawer_tray(ui, theme, cap_w, |ui, tray_w| {
                            self.render_daylight_interior_drawer(
                                ui,
                                theme,
                                universal_canvas,
                                &mut actions,
                                tray_w,
                                is_mobile,
                            );
                        });
                        ui.separator();
                    }

                    if self.mep_drawer_open {
                        Self::render_layer2_frosted_drawer_tray(ui, theme, cap_w, |ui, tray_w| {
                            self.render_mep_systems_drawer(
                                ui,
                                theme,
                                universal_canvas,
                                &mut actions,
                                tray_w,
                                is_mobile,
                            );
                        });
                        ui.separator();
                    }

                    if self.clash_drawer_open {
                        Self::render_layer2_frosted_drawer_tray(ui, theme, cap_w, |ui, tray_w| {
                            self.render_clash_guardrail_drawer(
                                ui,
                                theme,
                                universal_canvas,
                                &mut actions,
                                tray_w,
                                is_mobile,
                            );
                        });
                        ui.separator();
                    }

                    if self.utilities_drawer_open {
                        Self::render_layer2_frosted_drawer_tray(ui, theme, cap_w, |ui, tray_w| {
                            self.render_urban_utilities_drawer(
                                ui,
                                theme,
                                universal_canvas,
                                &mut actions,
                                tray_w,
                                is_mobile,
                            );
                        });
                        ui.separator();
                    }

                    if self.city_hub_drawer_open {
                        Self::render_layer2_frosted_drawer_tray(ui, theme, cap_w, |ui, tray_w| {
                            self.render_city_hub_drawer(
                                ui,
                                theme,
                                universal_canvas,
                                &mut actions,
                                tray_w,
                                is_mobile,
                            );
                        });
                        ui.separator();
                    }

                    if self.story_drift_drawer_open {
                        Self::render_layer2_frosted_drawer_tray(ui, theme, cap_w, |ui, tray_w| {
                            self.render_story_drift_drawer(
                                ui,
                                theme,
                                universal_canvas,
                                build_view,
                                tray_w,
                                is_mobile,
                            );
                        });
                        ui.separator();
                    }

                    if self.datum_drawer_open {
                        Self::render_layer2_frosted_drawer_tray(ui, theme, cap_w, |ui, tray_w| {
                            self.render_datum_grid_levels_drawer(
                                ui,
                                theme,
                                universal_canvas,
                                build_view,
                                &mut actions,
                                tray_w,
                                is_mobile,
                            );
                        });
                        ui.separator();
                    }

                    if self.slab_audit_drawer_open {
                        Self::render_layer2_frosted_drawer_tray(ui, theme, cap_w, |ui, tray_w| {
                            self.render_slab_audit_drawer(
                                ui,
                                theme,
                                universal_canvas,
                                build_view,
                                tray_w,
                                is_mobile,
                            );
                        });
                        ui.separator();
                    }

                    if self.project_browser_drawer_open {
                        self.render_project_browser_drawer(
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
                            is_mobile,
                        );
                        ui.separator();
                    }

                    if self.properties_drawer_open {
                        self.render_properties_drawer(
                            ui,
                            theme,
                            universal_canvas,
                            build_view,
                            ai_assistant,
                            members,
                            projects,
                            db_components,
                            &mut actions,
                            cap_w,
                        );
                        ui.separator();
                    }

                    if self.vault_drawer_open || self.vault_path_popover_open {
                        let vault_act = Self::render_layer2_frosted_drawer_tray(ui, theme, cap_w, |ui, tray_w| {
                            self.render_vault_workspace_bar(
                                ui,
                                theme,
                                vault_projects,
                                universal_canvas,
                                tray_w,
                            )
                        });
                        actions.merge(vault_act);
                        ui.separator();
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
                    } else if self.context_picker_open {
                        let sub = Self::render_layer2_frosted_drawer_tray(ui, theme, cap_w, |ui, tray_w| {
                            self.render_context_picker_popover(
                                ui,
                                theme,
                                &build_view.bim_bus.project,
                                vault_projects,
                                tray_w,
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
                                        "Auto-Repair EigenGate",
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
                                self.render_active_lens_and_manual_tool_strip(
                                    ui,
                                    theme,
                                    universal_canvas,
                                    build_view,
                                    &mut actions,
                                    cap_w,
                                );
                            }
                        } else {
                            // Layer 0: Compact Resting Capsule (minimal icon-only chrome + thin prompt bar)
                            if is_mobile {
                                ui.horizontal_wrapped(|ui| {
                                    ui.set_max_width(cap_w);
                                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                                    self.render_dynamic_island_row1_left(
                                        ui,
                                        theme,
                                        vault_status.connected,
                                        &vault_status.vault_name,
                                        universal_canvas.zoning_overlay_visible,
                                        universal_canvas.program_overlay_visible,
                                        universal_canvas.massing_overlay_visible,
                                        &mut actions,
                                    );
                                    self.render_dynamic_island_row1_right(
                                        ui,
                                        theme,
                                        true,
                                        should_expand,
                                        false,
                                    );
                                });
                            } else {
                                ui.horizontal(|ui| {
                                    ui.set_width(cap_w);
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    self.render_dynamic_island_row1_left(
                                        ui,
                                        theme,
                                        vault_status.connected,
                                        &vault_status.vault_name,
                                        universal_canvas.zoning_overlay_visible,
                                        universal_canvas.program_overlay_visible,
                                        universal_canvas.massing_overlay_visible,
                                        &mut actions,
                                    );
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        ui.spacing_mut().item_spacing.x = 6.0;
                                        self.render_dynamic_island_row1_right(
                                            ui,
                                            theme,
                                            false,
                                            should_expand,
                                            true,
                                        );
                                    });
                                });
                            }
                            ui.add_space(4.0);
                        }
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

                            if !has_embedded_panel && !self.command_bar_expanded && !slash_mode {
                                let webllm_snap = crate::core::web_bridge::webllm_state_snapshot();
                                if self.is_eigenthink_downloading_snapshot(&webllm_snap)
                                    || (webllm_snap.supported && webllm_snap.status == "error")
                                {
                                    ui.add_space(4.0);
                                    self.render_eigenthink_download_card(
                                        ui,
                                        theme,
                                        &webllm_snap,
                                        cap_w,
                                        true,
                                    );
                                }
                                if self.eigenthink_timeline_card_visible {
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
                                        let _ = icons::draw_icon(ui, AppIcon::Sparkles, 13.0, theme.accent_blue);
                                        if let Some(mention) =
                                            self.active_context_mention(&build_view.bim_bus.project)
                                        {
                                            if Self::glass_icon_button(
                                                ui,
                                                theme,
                                                AppIcon::Target,
                                                false,
                                                theme.accent_blue,
                                                &format!("Attach {mention} as @Context"),
                                            )
                                            .clicked()
                                            {
                                                self.attach_context(
                                                    AiContextAttachment::SelectedElement,
                                                );
                                            }
                                        }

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
                                                "Execute Command or AI Prompt",
                                            )
                                            .clicked();

                                            if Self::glass_icon_button(
                                                ui,
                                                theme,
                                                AppIcon::Search,
                                                slash_mode,
                                                theme.accent_blue,
                                                "Slash commands (/zoning, /earth, /3d, /vault...)",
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
                                                "Upload Reference Photo (.jpg/.png/.webp) for EigenThink",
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

    #[allow(clippy::too_many_arguments)]
    fn render_ground_motion_replay_drawer(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
        actions: &mut SpatialHudActions,
        cap_w: f32,
        is_mobile: bool,
    ) {
        use crate::core::ground_motion_replay::{
            AsyncReplayJobPhase, GroundMotionReplayConfig, GroundMotionReplayReport,
        };
        use crate::core::nonlinear::PlasticHingeState;

        let rep_opt: Option<GroundMotionReplayReport> =
            universal_canvas.last_ground_motion_replay_report.clone();

        Frame::new()
            .fill(Color32::TRANSPARENT)
            .inner_margin(Margin::symmetric(2, 4))
            .show(ui, |ui| {
                let dw = (cap_w - 10.0).max(160.0);
                ui.set_width(dw);
                ui.set_max_width(dw);

                ui.horizontal(|ui| {
                    icons::icon_label(
                        ui,
                        AppIcon::Bolt,
                        12.5,
                        theme.accent_orange,
                        "Live Earthquake Replay, Tri-Dir .AT2 & FEMA P-58",
                        11.0,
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
                            Vec2::splat(18.0),
                            "Close Ground-Motion Replay drawer",
                        )
                        .clicked()
                        {
                            self.ground_motion_drawer_open = false;
                        }
                    });
                });
                ui.add_space(3.0);
                ui.horizontal_wrapped(|ui| {
                    for (tab_idx, tab_lbl) in [
                        (0_usize, "Time-History"),
                        (1_usize, "Spectrum & Fragility"),
                        (2_usize, "GPU Compute & MC"),
                    ] {
                        if Self::glass_pill_button(
                            ui,
                            theme,
                            None,
                            tab_lbl,
                            self.ground_motion_drawer_tab == tab_idx,
                            theme.accent_blue,
                            "Switch between 60 FPS time-history waveforms, response spectrum + FEMA P-58 fragility, and WebGPU @compute Monte Carlo",
                        )
                        .clicked()
                        {
                            self.ground_motion_drawer_tab = tab_idx;
                        }
                    }
                });
                ui.add_space(4.0);

                ui.horizontal_wrapped(|ui| {
                    let custom_active = universal_canvas
                        .ground_motion_replay_config
                        .custom_accelerogram
                        .is_some();
                    for rec in GroundMotionReplayConfig::ALL_RECORDS {
                        let active = !custom_active
                            && universal_canvas.ground_motion_replay_config.record == rec;
                        if Self::glass_pill_button(
                            ui,
                            theme,
                            None,
                            GroundMotionReplayConfig::record_short_label(rec),
                            active,
                            theme.accent_blue,
                            rec.label(),
                        )
                        .clicked()
                        {
                            universal_canvas
                                .ground_motion_replay_config
                                .custom_accelerogram = None;
                            universal_canvas.ground_motion_replay_config.record = rec;
                            self.apply_lens_to_views(
                                SpatialLens::TimeHistoryReplay,
                                build_view,
                                universal_canvas,
                            );
                            actions.run_async_ground_motion_replay = true;
                        }
                    }
                    if Self::glass_pill_button(
                        ui,
                        theme,
                        Some(AppIcon::Document),
                        "Load .at2/.csv",
                        false,
                        theme.accent_green,
                        "Upload custom PEER NGA (.at2) or 2/3-column (.csv) earthquake accelerogram",
                    )
                    .clicked()
                    {
                        actions.open_accelerogram_file_picker = true;
                    }
                    if Self::glass_pill_button(
                        ui,
                        theme,
                        None,
                        "Sample .at2",
                        false,
                        theme.accent_blue,
                        "Load built-in PEER NGA-West2 Northridge Sylmar .AT2 accelerogram sample",
                    )
                    .clicked()
                    {
                        if let Ok(acc) = crate::core::time_history::parse_custom_accelerogram(
                            crate::core::time_history::sample_peer_at2_text(),
                            "PEER_Sample_Northridge_Sylmar.at2",
                        ) {
                            universal_canvas
                                .ground_motion_replay_config
                                .custom_accelerogram = Some(acc);
                            self.apply_lens_to_views(
                                SpatialLens::TimeHistoryReplay,
                                build_view,
                                universal_canvas,
                            );
                            actions.run_async_ground_motion_replay = true;
                        }
                    }
                    if let Some(ref custom) =
                        universal_canvas.ground_motion_replay_config.custom_accelerogram
                    {
                        let custom_name = custom.name.clone();
                        icons::pill_badge(
                            ui,
                            AppIcon::Document,
                            format!("{custom_name} ({:.2}g)", custom.pga_x_g),
                            theme.accent_green,
                        );
                        if Self::glass_pill_button(
                            ui,
                            theme,
                            None,
                            "×",
                            false,
                            theme.accent_red,
                            "Clear custom accelerogram and revert to built-in benchmark suite",
                        )
                        .clicked()
                        {
                            universal_canvas
                                .ground_motion_replay_config
                                .custom_accelerogram = None;
                            actions.run_async_ground_motion_replay = true;
                        }
                    }
                    if Self::glass_pill_button(
                        ui,
                        theme,
                        None,
                        "-0.25x",
                        false,
                        theme.text_secondary,
                        "Decrease ground-motion scale factor by 0.25",
                    )
                    .clicked()
                    {
                        universal_canvas.ground_motion_replay_config.scale_factor =
                            (universal_canvas.ground_motion_replay_config.scale_factor - 0.25)
                                .clamp(0.50, 2.50);
                        actions.run_async_ground_motion_replay = true;
                    }
                    ui.label(
                        RichText::new(format!(
                            "SF {:.2}x",
                            universal_canvas.ground_motion_replay_config.scale_factor
                        ))
                        .size(9.4)
                        .strong()
                        .color(theme.text_primary),
                    );
                    if Self::glass_pill_button(
                        ui,
                        theme,
                        None,
                        "+0.25x",
                        false,
                        theme.text_secondary,
                        "Increase ground-motion scale factor by 0.25",
                    )
                    .clicked()
                    {
                        universal_canvas.ground_motion_replay_config.scale_factor =
                            (universal_canvas.ground_motion_replay_config.scale_factor + 0.25)
                                .clamp(0.50, 2.50);
                        actions.run_async_ground_motion_replay = true;
                    }
                    if Self::glass_pill_button(
                        ui,
                        theme,
                        None,
                        format!(
                            "Hyst: {}",
                            GroundMotionReplayConfig::hysteresis_short_label(
                                universal_canvas
                                    .ground_motion_replay_config
                                    .hysteresis_model
                            )
                        ),
                        false,
                        theme.accent_blue,
                        "Cycle hysteretic constitutive rule (Bouc-Wen / Takeda Pinch / Bilinear)",
                    )
                    .clicked()
                    {
                        universal_canvas
                            .ground_motion_replay_config
                            .hysteresis_model = GroundMotionReplayConfig::next_hysteresis(
                            universal_canvas
                                .ground_motion_replay_config
                                .hysteresis_model,
                        );
                        actions.run_async_ground_motion_replay = true;
                    }
                    if Self::glass_pill_button(
                        ui,
                        theme,
                        None,
                        format!(
                            "Tri-Dir: {}",
                            universal_canvas
                                .ground_motion_replay_config
                                .tridirectional_mode
                                .short_label()
                        ),
                        universal_canvas
                            .ground_motion_replay_config
                            .tridirectional_mode
                            != crate::core::ground_motion_replay::TriDirectionalMode::UniaxialX,
                        theme.accent_blue,
                        "Cycle seismic excitation coupling (1D X / 2D XY / 3D XYZ with vertical axial hinge modulation)",
                    )
                    .clicked()
                    {
                        universal_canvas
                            .ground_motion_replay_config
                            .tridirectional_mode = universal_canvas
                            .ground_motion_replay_config
                            .tridirectional_mode
                            .next();
                        actions.run_async_ground_motion_replay = true;
                    }
                    let match_on = universal_canvas.ground_motion_replay_config.auto_match_sa_t1;
                    if Self::glass_pill_button(
                        ui,
                        theme,
                        None,
                        "Match Sa(T1)",
                        match_on,
                        theme.accent_orange,
                        "Auto-scale record spectral acceleration Sa(T1) to match site SNI 1726 / ASCE 7-22 design spectrum",
                    )
                    .clicked()
                    {
                        universal_canvas.ground_motion_replay_config.auto_match_sa_t1 = !match_on;
                        actions.run_async_ground_motion_replay = true;
                    }
                    let frag_on = universal_canvas
                        .ground_motion_replay_config
                        .show_fragility_loss_overlay;
                    if Self::glass_pill_button(
                        ui,
                        theme,
                        None,
                        "Fragility 3D",
                        frag_on,
                        theme.accent_red,
                        "Toggle 3D translucent per-story FEMA P-58 repair-loss halo overlay",
                    )
                    .clicked()
                    {
                        universal_canvas
                            .ground_motion_replay_config
                            .show_fragility_loss_overlay = !frag_on;
                    }
                    let ssi_on = universal_canvas
                        .ground_motion_replay_config
                        .use_ssi_period_coupling;
                    if Self::glass_pill_button(
                        ui,
                        theme,
                        None,
                        "SSI",
                        ssi_on,
                        theme.accent_green,
                        "Couple Subsurface SSI lengthened period T1 into NL-THA",
                    )
                    .clicked()
                    {
                        universal_canvas
                            .ground_motion_replay_config
                            .use_ssi_period_coupling = !ssi_on;
                        actions.run_async_ground_motion_replay = true;
                    }
                    if Self::glass_pill_button(
                        ui,
                        theme,
                        Some(AppIcon::Bolt),
                        "Run Async",
                        universal_canvas.replay_async_manager.is_running(),
                        theme.accent_orange,
                        "Execute background WebWorker / Multi-Thread StructGNN-CRC + NL-THA",
                    )
                    .clicked()
                    {
                        self.apply_lens_to_views(
                            SpatialLens::TimeHistoryReplay,
                            build_view,
                            universal_canvas,
                        );
                        actions.run_async_ground_motion_replay = true;
                    }
                    if Self::glass_pill_button(
                        ui,
                        theme,
                        Some(AppIcon::Cube3D),
                        "Replay .ifcx",
                        false,
                        theme.accent_green,
                        "Export non-destructive eigengraph::analysis::time_history_replay .ifcx",
                    )
                    .clicked()
                    {
                        actions.export_ground_motion_replay_ifcx = true;
                    }
                    if Self::glass_pill_button(
                        ui,
                        theme,
                        Some(AppIcon::Shield),
                        "Fragility .ifcx",
                        false,
                        theme.accent_blue,
                        "Export non-destructive eigengraph::analysis::fema_p58_fragility .ifcx overlay",
                    )
                    .clicked()
                    {
                        actions.export_fragility_loss_ifcx = true;
                    }
                });

                if let AsyncReplayJobPhase::Running {
                    progress,
                    stage_label,
                    backend,
                    ..
                } = &universal_canvas.replay_async_manager.phase
                {
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        icons::pill_badge(
                            ui,
                            AppIcon::Bolt,
                            format!("{} • {:.0}%", backend, progress * 100.0),
                            theme.accent_orange,
                        );
                        ui.label(
                            RichText::new(stage_label)
                                .size(9.3)
                                .color(theme.text_secondary),
                        );
                    });
                }

                ui.add_space(4.0);
                if self.ground_motion_drawer_tab == 2 {
                    let max_scroll_h = if is_mobile { 240.0 } else { 310.0 };
                    ScrollArea::vertical()
                        .id_salt("gpu_compute_mc_scroll")
                        .max_height(max_scroll_h)
                        .show(ui, |ui| {
                            let panel_w = (dw - 6.0).max(150.0);
                            ui.set_width(panel_w);
                            self.render_gpu_compute_and_mc_panel(
                                ui,
                                theme,
                                universal_canvas,
                                actions,
                                panel_w,
                                is_mobile,
                            );
                        });
                } else if let Some(ref rep) = rep_opt {
                    ui.horizontal_wrapped(|ui| {
                        let playing = universal_canvas.replay_anim_playing;
                        if Self::glass_pill_button(
                            ui,
                            theme,
                            None,
                            if playing { "Pause" } else { "Play" },
                            playing,
                            theme.accent_green,
                            "Play or pause 60 FPS replay",
                        )
                        .clicked()
                        {
                            universal_canvas.replay_anim_playing = !playing;
                        }
                        if Self::glass_pill_button(
                            ui,
                            theme,
                            None,
                            format!("Peak {:.1}s", rep.peak_time_s),
                            false,
                            theme.accent_orange,
                            "Jump cursor to peak drift instant",
                        )
                        .clicked()
                        {
                            universal_canvas.replay_cursor_time_s = rep.peak_time_s;
                            universal_canvas.replay_anim_playing = false;
                        }
                        if Self::glass_pill_button(
                            ui,
                            theme,
                            None,
                            format!(
                                "{:.2}x",
                                universal_canvas.ground_motion_replay_config.playback_speed
                            ),
                            false,
                            theme.text_secondary,
                            "Cycle playback speed (0.25x / 0.5x / 1x / 2x)",
                        )
                        .clicked()
                        {
                            universal_canvas
                                .ground_motion_replay_config
                                .cycle_playback_speed();
                        }
                        ui.spacing_mut().slider_width = (dw - 220.0).clamp(80.0, 260.0);
                        ui.add(
                            egui::Slider::new(
                                &mut universal_canvas.replay_cursor_time_s,
                                0.0..=rep.total_duration_s.max(0.1),
                            )
                            .suffix("s")
                            .fixed_decimals(1),
                        );
                    });

                    ui.add_space(4.0);
                    let max_scroll_h = if is_mobile { 220.0 } else { 290.0 };
                    ScrollArea::vertical()
                        .id_salt("ground_motion_replay_scroll")
                        .max_height(max_scroll_h)
                        .show(ui, |ui| {
                            ui.set_width((dw - 4.0).max(150.0));
                            if self.ground_motion_drawer_tab == 1 {
                                self.paint_spectrum_and_fragility_vector_charts(
                                    ui,
                                    theme,
                                    rep,
                                    (dw - 6.0).max(150.0),
                                );
                            } else {
                                self.paint_ground_motion_vector_charts(
                                    ui,
                                    theme,
                                    rep,
                                    universal_canvas.replay_cursor_time_s,
                                    (dw - 6.0).max(150.0),
                                );
                                ui.add_space(5.0);
                                ui.horizontal_wrapped(|ui| {
                                    icons::pill_badge(
                                        ui,
                                        AppIcon::Shield,
                                        format!(
                                            "Async CRC: {}/{} pruned ({:.0}%, 100% recall, -{:.1}g CO2)",
                                            rep.async_crc.stage1_pruned,
                                            rep.async_crc.total_scenarios,
                                            rep.async_crc.scenario_reduction_pct,
                                            rep.async_crc.green_ai_co2_saved_g
                                        ),
                                        theme.accent_green,
                                    );
                                    icons::pill_badge(
                                        ui,
                                        AppIcon::Building,
                                        format!(
                                            "T1={:.2}s{} • {} • Drift {:.2}% ({})",
                                            rep.fundamental_period_t1_s,
                                            if rep.ssi_coupled { " SSI" } else { "" },
                                            rep.tridirectional_mode.short_label(),
                                            rep.peak_interstory_drift_ratio * 100.0,
                                            if rep.is_drift_compliant { "PASS" } else { ">2%" }
                                        ),
                                        if rep.is_drift_compliant {
                                            theme.accent_blue
                                        } else {
                                            theme.accent_red
                                        },
                                    );
                                    icons::pill_badge(
                                        ui,
                                        AppIcon::Coins,
                                        format!(
                                            "P-58 ${:.0}k ({:.1}% | {}d | {})",
                                            rep.fragility_loss.total_repair_cost_usd * 0.001,
                                            rep.fragility_loss.repair_loss_ratio * 100.0,
                                            rep.fragility_loss.downtime_days.round() as i64,
                                            rep.fragility_loss.achieved_redi_tier.label()
                                        ),
                                        theme.accent_orange,
                                    );
                                    ui.label(
                                        RichText::new(format!("Backend: {}", rep.async_crc.execution_backend))
                                            .size(9.0)
                                            .monospace()
                                            .color(theme.text_muted),
                                    );
                                });
                                if !rep.peak_hinges.is_empty() {
                                    ui.add_space(3.0);
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(
                                            RichText::new("Critical Hinges:")
                                                .size(9.2)
                                                .strong()
                                                .color(theme.text_secondary),
                                        );
                                        for h in rep.peak_hinges.iter().take(6) {
                                            let col = match h.state {
                                                PlasticHingeState::Elastic => theme.accent_green,
                                                PlasticHingeState::ImmediateOccupancy => {
                                                    Color32::from_rgb(10, 132, 255)
                                                }
                                                PlasticHingeState::LifeSafety => {
                                                    Color32::from_rgb(255, 159, 10)
                                                }
                                                PlasticHingeState::CollapsePrevention => {
                                                    Color32::from_rgb(255, 69, 58)
                                                }
                                                PlasticHingeState::Mechanism => {
                                                    Color32::from_rgb(191, 90, 242)
                                                }
                                            };
                                            let tag = match h.state {
                                                PlasticHingeState::Elastic => "EL",
                                                PlasticHingeState::ImmediateOccupancy => "IO",
                                                PlasticHingeState::LifeSafety => "LS",
                                                PlasticHingeState::CollapsePrevention => "CP",
                                                PlasticHingeState::Mechanism => "MECH",
                                            };
                                            icons::pill_badge(
                                                ui,
                                                AppIcon::Target,
                                                format!(
                                                    "{}.{} {} ({:.2})",
                                                    h.element_name,
                                                    if h.joint_end == 0 { "I" } else { "J" },
                                                    tag,
                                                    h.dcr_dynamic
                                                ),
                                                col,
                                            );
                                        }
                                    });
                                }
                            }
                        });
                } else {
                    ui.label(
                        RichText::new("Click 'Run Async', 'Sample .at2', or run /replay to stream Pure WebGPU & StructGNN-CRC nonlinear time-history.")
                            .size(9.5)
                            .color(theme.text_muted),
                    );
                }
            });
    }

    fn paint_ground_motion_vector_charts(
        &self,
        ui: &mut Ui,
        theme: &MacTheme,
        rep: &crate::core::ground_motion_replay::GroundMotionReplayReport,
        cursor_time_s: f64,
        avail_w: f32,
    ) {
        let two_col = avail_w >= 540.0;
        let cw = if two_col {
            ((avail_w - 8.0) * 0.5).max(180.0)
        } else {
            avail_w.max(150.0)
        };
        let ch = if two_col { 76.0_f32 } else { 66.0_f32 };

        let draw_accel = |ui: &mut Ui| {
            let (resp, p) = ui.allocate_painter(Vec2::new(cw, ch), egui::Sense::hover());
            let r = resp.rect;
            p.rect_filled(r, CornerRadius::same(6), theme.bg_card.gamma_multiply(0.55));
            p.text(
                egui::Pos2::new(r.left() + 6.0, r.top() + 3.0),
                Align2::LEFT_TOP,
                format!("Accelerogram ag(t) • PGA {:.2}g", rep.scaled_pga_g),
                egui::FontId::proportional(8.8),
                theme.text_muted,
            );
            let max_a = rep
                .frames
                .iter()
                .map(|f| f.ground_accel_g.abs())
                .fold(0.10_f64, f64::max);
            let t_max = rep.total_duration_s.max(1.0);
            let pad_t = 16.0_f32;
            let pad_b = 6.0_f32;
            let mid_y = r.top() + pad_t + (r.height() - pad_t - pad_b) * 0.5;
            let half_h = ((r.height() - pad_t - pad_b) * 0.46).max(8.0);
            p.line_segment(
                [egui::Pos2::new(r.left() + 6.0, mid_y), egui::Pos2::new(r.right() - 6.0, mid_y)],
                Stroke::new(0.8, theme.border_card),
            );
            let step = (rep.frames.len() / 160).max(1);
            let pts: Vec<egui::Pos2> = rep
                .frames
                .iter()
                .step_by(step)
                .map(|f| {
                    let nx = (f.time_s / t_max).clamp(0.0, 1.0) as f32;
                    let ny = (f.ground_accel_g / max_a).clamp(-1.0, 1.0) as f32;
                    egui::Pos2::new(
                        r.left() + 6.0 + nx * (r.width() - 12.0),
                        mid_y - ny * half_h,
                    )
                })
                .collect();
            for win in pts.windows(2) {
                p.line_segment([win[0], win[1]], Stroke::new(1.2, theme.accent_blue));
            }
            let cx = r.left() + 6.0 + ((cursor_time_s / t_max).clamp(0.0, 1.0) as f32) * (r.width() - 12.0);
            p.line_segment(
                [egui::Pos2::new(cx, r.top() + pad_t), egui::Pos2::new(cx, r.bottom() - pad_b)],
                Stroke::new(1.4, theme.accent_orange),
            );
        };

        let draw_drift = |ui: &mut Ui| {
            let (resp, p) = ui.allocate_painter(Vec2::new(cw, ch), egui::Sense::hover());
            let r = resp.rect;
            p.rect_filled(r, CornerRadius::same(6), theme.bg_card.gamma_multiply(0.55));
            p.text(
                egui::Pos2::new(r.left() + 6.0, r.top() + 3.0),
                Align2::LEFT_TOP,
                format!("Roof Drift % (Peak {:.2}% vs 2.0% Limit)", rep.peak_interstory_drift_ratio * 100.0),
                egui::FontId::proportional(8.8),
                theme.text_muted,
            );
            let max_d = (rep.peak_roof_drift_ratio * 100.0).max(2.2);
            let t_max = rep.total_duration_s.max(1.0);
            let pad_t = 16.0_f32;
            let pad_b = 6.0_f32;
            let mid_y = r.top() + pad_t + (r.height() - pad_t - pad_b) * 0.5;
            let half_h = ((r.height() - pad_t - pad_b) * 0.45).max(8.0);
            let lim_y_off = ((2.0 / max_d).clamp(0.0, 1.0) as f32) * half_h;
            for sy in [mid_y - lim_y_off, mid_y + lim_y_off] {
                p.line_segment(
                    [egui::Pos2::new(r.left() + 6.0, sy), egui::Pos2::new(r.right() - 6.0, sy)],
                    Stroke::new(0.8, theme.accent_red.gamma_multiply(0.65)),
                );
            }
            let step = (rep.frames.len() / 160).max(1);
            let pts: Vec<egui::Pos2> = rep
                .frames
                .iter()
                .step_by(step)
                .map(|f| {
                    let nx = (f.time_s / t_max).clamp(0.0, 1.0) as f32;
                    let ny = ((f.roof_drift_ratio * 100.0) / max_d).clamp(-1.0, 1.0) as f32;
                    egui::Pos2::new(
                        r.left() + 6.0 + nx * (r.width() - 12.0),
                        mid_y - ny * half_h,
                    )
                })
                .collect();
            for win in pts.windows(2) {
                p.line_segment([win[0], win[1]], Stroke::new(1.3, theme.accent_green));
            }
            let cx = r.left() + 6.0 + ((cursor_time_s / t_max).clamp(0.0, 1.0) as f32) * (r.width() - 12.0);
            p.line_segment(
                [egui::Pos2::new(cx, r.top() + pad_t), egui::Pos2::new(cx, r.bottom() - pad_b)],
                Stroke::new(1.4, theme.accent_orange),
            );
        };

        let draw_hysteresis = |ui: &mut Ui, hw: f32| {
            let (resp, p) = ui.allocate_painter(Vec2::new(hw, ch), egui::Sense::hover());
            let r = resp.rect;
            p.rect_filled(r, CornerRadius::same(6), theme.bg_card.gamma_multiply(0.55));
            p.text(
                egui::Pos2::new(r.left() + 6.0, r.top() + 3.0),
                Align2::LEFT_TOP,
                format!(
                    "Hysteresis Vb ({:.0} kN) vs Roof Disp ({:.0} mm)",
                    rep.peak_base_shear_kn, rep.peak_roof_disp_mm
                ),
                egui::FontId::proportional(8.8),
                theme.text_muted,
            );
            let max_u = rep.peak_roof_disp_mm.max(5.0);
            let max_v = rep.peak_base_shear_kn.max(50.0);
            let pad_t = 16.0_f32;
            let pad_b = 6.0_f32;
            let mid_x = r.center().x;
            let mid_y = r.top() + pad_t + (r.height() - pad_t - pad_b) * 0.5;
            let half_w = ((r.width() - 16.0) * 0.48).max(20.0);
            let half_h = ((r.height() - pad_t - pad_b) * 0.45).max(8.0);
            p.line_segment(
                [egui::Pos2::new(r.left() + 8.0, mid_y), egui::Pos2::new(r.right() - 8.0, mid_y)],
                Stroke::new(0.7, theme.border_card),
            );
            p.line_segment(
                [egui::Pos2::new(mid_x, r.top() + pad_t), egui::Pos2::new(mid_x, r.bottom() - pad_b)],
                Stroke::new(0.7, theme.border_card),
            );
            let step = (rep.frames.len() / 220).max(1);
            let pts: Vec<egui::Pos2> = rep
                .frames
                .iter()
                .step_by(step)
                .map(|f| {
                    let nx = (f.roof_disp_mm / max_u).clamp(-1.0, 1.0) as f32;
                    let ny = (f.base_shear_kn / max_v).clamp(-1.0, 1.0) as f32;
                    egui::Pos2::new(mid_x + nx * half_w, mid_y - ny * half_h)
                })
                .collect();
            for win in pts.windows(2) {
                p.line_segment(
                    [win[0], win[1]],
                    Stroke::new(1.1, theme.accent_blue),
                );
            }
            let cur = rep.sample_interpolated(cursor_time_s);
            let cur_pt = egui::Pos2::new(
                mid_x + (cur.roof_disp_mm / max_u).clamp(-1.0, 1.0) as f32 * half_w,
                mid_y - (cur.base_shear_kn / max_v).clamp(-1.0, 1.0) as f32 * half_h,
            );
            p.circle_filled(cur_pt, 3.8, theme.accent_orange);
        };

        if two_col {
            ui.horizontal(|ui| {
                draw_accel(ui);
                draw_drift(ui);
            });
            ui.add_space(4.0);
            draw_hysteresis(ui, avail_w.max(180.0));
        } else {
            ui.vertical(|ui| {
                draw_accel(ui);
                ui.add_space(3.0);
                draw_drift(ui);
                ui.add_space(3.0);
                draw_hysteresis(ui, cw);
            });
        }
    }

    fn paint_spectrum_and_fragility_vector_charts(
        &self,
        ui: &mut Ui,
        theme: &MacTheme,
        rep: &crate::core::ground_motion_replay::GroundMotionReplayReport,
        avail_w: f32,
    ) {
        let two_col = avail_w >= 540.0;
        let cw = if two_col {
            ((avail_w - 8.0) * 0.5).max(180.0)
        } else {
            avail_w.max(150.0)
        };
        let ch = if two_col { 86.0_f32 } else { 76.0_f32 };

        let draw_spectrum = |ui: &mut Ui| {
            let (resp, p) = ui.allocate_painter(Vec2::new(cw, ch), egui::Sense::hover());
            let r = resp.rect;
            p.rect_filled(r, CornerRadius::same(6), theme.bg_card.gamma_multiply(0.55));
            p.text(
                egui::Pos2::new(r.left() + 6.0, r.top() + 3.0),
                Align2::LEFT_TOP,
                format!(
                    "5% Spectrum Sa(T1={:.2}s) Rec {:.2}g vs Des {:.2}g ({:.2}x)",
                    rep.fundamental_period_t1_s,
                    rep.sa_record_t1_g,
                    rep.sa_design_t1_g,
                    rep.sa_match_ratio
                ),
                egui::FontId::proportional(8.6),
                theme.text_muted,
            );
            let t_max = rep
                .response_spectrum
                .iter()
                .map(|pt| pt.period_s)
                .fold(4.0_f64, f64::max)
                .max(1.0);
            let max_sa = rep
                .response_spectrum
                .iter()
                .map(|pt| pt.sa_record_g.max(pt.sa_design_g))
                .fold(0.5_f64, f64::max)
                .max(0.2);
            let pad_t = 17.0_f32;
            let pad_b = 7.0_f32;
            let h = (r.height() - pad_t - pad_b).max(12.0);
            let w = (r.width() - 12.0).max(20.0);
            let to_xy = |t: f64, sa: f64| -> egui::Pos2 {
                egui::Pos2::new(
                    r.left() + 6.0 + (t / t_max).clamp(0.0, 1.0) as f32 * w,
                    r.bottom() - pad_b - (sa / max_sa).clamp(0.0, 1.0) as f32 * h,
                )
            };
            let des_pts: Vec<egui::Pos2> = rep
                .response_spectrum
                .iter()
                .map(|pt| to_xy(pt.period_s, pt.sa_design_g))
                .collect();
            for win in des_pts.windows(2) {
                p.line_segment([win[0], win[1]], Stroke::new(1.2, theme.accent_orange));
            }
            let rec_pts: Vec<egui::Pos2> = rep
                .response_spectrum
                .iter()
                .map(|pt| to_xy(pt.period_s, pt.sa_record_g))
                .collect();
            for win in rec_pts.windows(2) {
                p.line_segment([win[0], win[1]], Stroke::new(1.5, theme.accent_blue));
            }
            let t1_x = r.left() + 6.0 + (rep.fundamental_period_t1_s / t_max).clamp(0.0, 1.0) as f32 * w;
            p.line_segment(
                [egui::Pos2::new(t1_x, r.top() + pad_t), egui::Pos2::new(t1_x, r.bottom() - pad_b)],
                Stroke::new(1.1, theme.accent_green),
            );
        };

        let draw_fragility = |ui: &mut Ui| {
            let (resp, p) = ui.allocate_painter(Vec2::new(cw, ch), egui::Sense::hover());
            let r = resp.rect;
            p.rect_filled(r, CornerRadius::same(6), theme.bg_card.gamma_multiply(0.55));
            p.text(
                egui::Pos2::new(r.left() + 6.0, r.top() + 3.0),
                Align2::LEFT_TOP,
                format!(
                    "FEMA P-58 Fragility P(DS|Sa) @ Sa(T1)={:.2}g (Pcol {:.1}%)",
                    rep.fragility_loss.sa_t1_g,
                    rep.fragility_loss.collapse_probability * 100.0
                ),
                egui::FontId::proportional(8.6),
                theme.text_muted,
            );
            let sa_max = rep
                .fragility_loss
                .fragility_curves
                .iter()
                .map(|c| c.sa_g)
                .fold(2.0_f64, f64::max)
                .max(0.5);
            let pad_t = 17.0_f32;
            let pad_b = 7.0_f32;
            let h = (r.height() - pad_t - pad_b).max(12.0);
            let w = (r.width() - 12.0).max(20.0);
            let to_pt = |sa: f64, prob: f64| -> egui::Pos2 {
                egui::Pos2::new(
                    r.left() + 6.0 + (sa / sa_max).clamp(0.0, 1.0) as f32 * w,
                    r.bottom() - pad_b - prob.clamp(0.0, 1.0) as f32 * h,
                )
            };
            let curves = [
                (
                    theme.accent_blue,
                    rep.fragility_loss
                        .fragility_curves
                        .iter()
                        .map(|c| to_pt(c.sa_g, c.p_io))
                        .collect::<Vec<_>>(),
                ),
                (
                    theme.accent_orange,
                    rep.fragility_loss
                        .fragility_curves
                        .iter()
                        .map(|c| to_pt(c.sa_g, c.p_ls))
                        .collect::<Vec<_>>(),
                ),
                (
                    theme.accent_red,
                    rep.fragility_loss
                        .fragility_curves
                        .iter()
                        .map(|c| to_pt(c.sa_g, c.p_cp))
                        .collect::<Vec<_>>(),
                ),
                (
                    Color32::from_rgb(191, 90, 242),
                    rep.fragility_loss
                        .fragility_curves
                        .iter()
                        .map(|c| to_pt(c.sa_g, c.p_collapse))
                        .collect::<Vec<_>>(),
                ),
            ];
            for (col, pts) in curves {
                for win in pts.windows(2) {
                    p.line_segment([win[0], win[1]], Stroke::new(1.3, col));
                }
            }
            let sa_x =
                r.left() + 6.0 + (rep.fragility_loss.sa_t1_g / sa_max).clamp(0.0, 1.0) as f32 * w;
            p.line_segment(
                [egui::Pos2::new(sa_x, r.top() + pad_t), egui::Pos2::new(sa_x, r.bottom() - pad_b)],
                Stroke::new(1.2, theme.accent_green),
            );
        };

        let draw_story_loss_bars = |ui: &mut Ui, bw: f32| {
            let n_rows = rep.fragility_loss.story_losses.len().clamp(1, 6);
            let bh = 20.0 + (n_rows as f32) * 11.5;
            let (resp, p) = ui.allocate_painter(Vec2::new(bw, bh), egui::Sense::hover());
            let r = resp.rect;
            p.rect_filled(r, CornerRadius::same(6), theme.bg_card.gamma_multiply(0.55));
            p.text(
                egui::Pos2::new(r.left() + 6.0, r.top() + 3.0),
                Align2::LEFT_TOP,
                format!(
                    "Story Repair Loss Breakdown (Total ${:.0}k • {:.1}% RV)",
                    rep.fragility_loss.total_repair_cost_usd * 0.001,
                    rep.fragility_loss.repair_loss_ratio * 100.0
                ),
                egui::FontId::proportional(8.6),
                theme.text_muted,
            );
            let max_lr = rep
                .fragility_loss
                .story_losses
                .iter()
                .map(|s| s.loss_ratio)
                .fold(0.05_f64, f64::max)
                .max(0.02);
            let bar_x0 = r.left() + 38.0;
            let bar_max_w = (r.width() - 122.0).max(24.0);
            for (i, st) in rep.fragility_loss.story_losses.iter().take(6).enumerate() {
                let y = r.top() + 18.0 + (i as f32) * 11.2;
                let frac = (st.loss_ratio / max_lr).clamp(0.03, 1.0) as f32;
                let col = if st.loss_ratio >= 0.15 {
                    theme.accent_red
                } else if st.loss_ratio >= 0.05 {
                    theme.accent_orange
                } else {
                    theme.accent_green
                };
                p.text(
                    egui::Pos2::new(r.left() + 6.0, y + 4.5),
                    Align2::LEFT_CENTER,
                    format!("L{:02}", st.story_number),
                    egui::FontId::monospace(8.4),
                    theme.text_secondary,
                );
                p.rect_filled(
                    Rect::from_min_size(egui::Pos2::new(bar_x0, y), Vec2::new(bar_max_w * frac, 7.5)),
                    CornerRadius::same(2),
                    col,
                );
                p.text(
                    egui::Pos2::new(bar_x0 + bar_max_w + 5.0, y + 4.0),
                    Align2::LEFT_CENTER,
                    format!("${:.0}k ({:.1}%)", st.repair_cost_usd * 0.001, st.loss_ratio * 100.0),
                    egui::FontId::monospace(8.2),
                    theme.text_muted,
                );
            }
        };

        if two_col {
            ui.horizontal(|ui| {
                draw_spectrum(ui);
                draw_fragility(ui);
            });
            ui.add_space(4.0);
            draw_story_loss_bars(ui, avail_w.max(180.0));
        } else {
            ui.vertical(|ui| {
                draw_spectrum(ui);
                ui.add_space(3.0);
                draw_fragility(ui);
                ui.add_space(3.0);
                draw_story_loss_bars(ui, cw);
            });
        }
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            icons::pill_badge(
                ui,
                AppIcon::Coins,
                format!(
                    "Repair ${:.0}k • Econ ${:.0}k",
                    rep.fragility_loss.total_repair_cost_usd * 0.001,
                    rep.fragility_loss.total_economic_loss_usd * 0.001
                ),
                theme.accent_orange,
            );
            icons::pill_badge(
                ui,
                AppIcon::Shield,
                format!(
                    "REDi {} • {:.0}d Downtime • {:.1}% Pcol",
                    rep.fragility_loss.achieved_redi_tier.label(),
                    rep.fragility_loss.downtime_days,
                    rep.fragility_loss.collapse_probability * 100.0
                ),
                if rep.fragility_loss.collapse_probability < 0.05 {
                    theme.accent_green
                } else {
                    theme.accent_red
                },
            );
            icons::pill_badge(
                ui,
                AppIcon::Leaf,
                format!(
                    "Repair Carbon {:.1}t CO2e",
                    rep.fragility_loss.repair_embodied_carbon_kg * 0.001
                ),
                theme.accent_blue,
            );
        });
    }

    fn render_gpu_compute_and_mc_panel(
        &self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        actions: &mut SpatialHudActions,
        avail_w: f32,
        is_mobile: bool,
    ) {
        ui.horizontal_wrapped(|ui| {
            let gp_on = universal_canvas.monte_carlo_config.gpu_particles_enabled;
            if Self::glass_pill_button(
                ui,
                theme,
                Some(AppIcon::Waves),
                if gp_on { "GPU Particles ON" } else { "GPU Particles OFF" },
                gp_on,
                theme.accent_blue,
                "Toggle 60 FPS WebGPU @compute multi-hazard seismic wavefield & Venturi obstacle particles",
            )
            .clicked()
            {
                universal_canvas.monte_carlo_config.gpu_particles_enabled = !gp_on;
                if universal_canvas.monte_carlo_config.gpu_particles_enabled
                    && !universal_canvas.district_hazard.any_active()
                {
                    universal_canvas.district_hazard.seismic_wave_active = true;
                    universal_canvas.district_hazard.venturi_wind_active = true;
                }
            }
            if Self::glass_pill_button(
                ui,
                theme,
                None,
                format!(
                    "Count: {}",
                    universal_canvas.monte_carlo_config.normalized_particle_count()
                ),
                false,
                theme.text_secondary,
                "Cycle @compute particle budget (512 / 1024 / 2048 / 4096)",
            )
            .clicked()
            {
                universal_canvas.monte_carlo_config.cycle_particle_count();
            }
            ui.separator();
            for n in [1024_u32, 4096, 16_384] {
                let lbl = format!("Run {}k MC", n / 1024);
                let act = universal_canvas
                    .last_monte_carlo_report
                    .as_ref()
                    .is_some_and(|r| r.sample_count == n);
                if Self::glass_pill_button(
                    ui,
                    theme,
                    Some(AppIcon::Bolt),
                    lbl,
                    act,
                    theme.accent_orange,
                    "Run FEMA P-58 Monte Carlo realizations on WebGPU @compute (CPU parity fallback in CI)",
                )
                .clicked()
                {
                    universal_canvas.monte_carlo_config.sample_count = n;
                    actions.run_gpu_monte_carlo = Some(n);
                }
            }
            if Self::glass_pill_button(
                ui,
                theme,
                Some(AppIcon::Cube3D),
                "MC .ifcx",
                false,
                theme.accent_green,
                "Export non-destructive eigengraph::analysis::gpu_monte_carlo_loss .ifcx overlay",
            )
            .clicked()
            {
                actions.export_monte_carlo_ifcx = true;
            }
        });

        ui.add_space(4.0);
        if let Some(ref mc) = universal_canvas.last_monte_carlo_report {
            ui.horizontal_wrapped(|ui| {
                icons::pill_badge(
                    ui,
                    AppIcon::Bolt,
                    format!("{} ({}x)", mc.backend.short_label(), mc.sample_count),
                    theme.accent_blue,
                );
                icons::pill_badge(
                    ui,
                    AppIcon::Coins,
                    format!(
                        "Mean ${:.0}k | P50 ${:.0}k | PML90 ${:.0}k | CVaR95 ${:.0}k",
                        mc.mean_loss_usd * 0.001,
                        mc.p50_loss_usd * 0.001,
                        mc.p90_loss_usd * 0.001,
                        mc.cvar95_loss_usd * 0.001,
                    ),
                    theme.accent_orange,
                );
                icons::pill_badge(
                    ui,
                    AppIcon::Shield,
                    format!(
                        "P90 {:.0}d | P(Col) {:.1}% | RedTag {:.1}%",
                        mc.p90_downtime_days, mc.collapse_prob_pct, mc.red_tag_prob_pct
                    ),
                    if mc.collapse_prob_pct < 2.0 {
                        theme.accent_green
                    } else {
                        theme.accent_red
                    },
                );
            });

            ui.add_space(4.0);
            let two_col = !is_mobile && avail_w >= 560.0;
            let cw = if two_col {
                ((avail_w - 10.0) * 0.5).floor().max(180.0)
            } else {
                avail_w.max(150.0)
            };
            let ch = if two_col { 92.0_f32 } else { 82.0_f32 };

            let draw_exceedance = |ui: &mut Ui| {
                let (resp, p) = ui.allocate_painter(Vec2::new(cw, ch), egui::Sense::hover());
                let r = resp.rect;
                p.rect_filled(r, CornerRadius::same(6), theme.bg_card.gamma_multiply(0.55));
                p.text(
                    egui::Pos2::new(r.left() + 6.0, r.top() + 3.0),
                    Align2::LEFT_TOP,
                    format!(
                        "Loss Exceedance (1-CDF) • P50 ${:.0}k | PML90 ${:.0}k",
                        mc.p50_loss_usd * 0.001,
                        mc.p90_loss_usd * 0.001
                    ),
                    egui::FontId::proportional(8.5),
                    theme.text_muted,
                );
                if mc.exceedance_curve.len() >= 2 {
                    let max_loss = mc
                        .exceedance_curve
                        .last()
                        .map(|pt| pt.loss_usd)
                        .unwrap_or(mc.p90_loss_usd)
                        .max(1.0);
                    let w = (r.width() - 12.0).max(20.0);
                    let h = (r.height() - 23.0).max(16.0);
                    let pts: Vec<egui::Pos2> = mc
                        .exceedance_curve
                        .iter()
                        .map(|pt| {
                            let x = r.left() + 6.0 + (pt.loss_usd / max_loss).clamp(0.0, 1.0) as f32 * w;
                            let y = r.bottom() - 6.0 - pt.exceedance_prob.clamp(0.0, 1.0) as f32 * h;
                            egui::Pos2::new(x, y)
                        })
                        .collect();
                    p.add(egui::Shape::line(pts, Stroke::new(1.6, theme.accent_orange)));
                    for (val, col) in [
                        (mc.p50_loss_usd, theme.accent_blue),
                        (mc.p90_loss_usd, theme.accent_red),
                    ] {
                        let mx = r.left() + 6.0 + (val / max_loss).clamp(0.0, 1.0) as f32 * w;
                        p.line_segment(
                            [egui::Pos2::new(mx, r.top() + 17.0), egui::Pos2::new(mx, r.bottom() - 6.0)],
                            Stroke::new(1.1, col),
                        );
                    }
                }
            };

            let draw_downtime_redi = |ui: &mut Ui| {
                let (resp, p) = ui.allocate_painter(Vec2::new(cw, ch), egui::Sense::hover());
                let r = resp.rect;
                p.rect_filled(r, CornerRadius::same(6), theme.bg_card.gamma_multiply(0.55));
                p.text(
                    egui::Pos2::new(r.left() + 6.0, r.top() + 3.0),
                    Align2::LEFT_TOP,
                    format!(
                        "Downtime Bins & REDi (P:{:.0}% G:{:.0}% S:{:.0}%)",
                        mc.redi_probs.platinum_pct,
                        mc.redi_probs.gold_pct,
                        mc.redi_probs.silver_pct
                    ),
                    egui::FontId::proportional(8.5),
                    theme.text_muted,
                );
                let max_p = mc
                    .downtime_bins
                    .iter()
                    .map(|b| b.probability_pct)
                    .fold(10.0_f64, f64::max)
                    .max(5.0);
                let n_bins = mc.downtime_bins.len().max(1);
                let w = (r.width() - 14.0).max(20.0);
                let h = (r.height() - 25.0).max(14.0);
                let step_w = w / (n_bins as f32);
                let bar_w = (step_w - 3.0).max(4.0);
                for (bi, bin) in mc.downtime_bins.iter().enumerate() {
                    let frac = (bin.probability_pct / max_p).clamp(0.03, 1.0) as f32;
                    let bh = frac * h;
                    let bx = r.left() + 7.0 + (bi as f32) * step_w;
                    let col = if bin.max_days <= 7.5 {
                        theme.accent_green
                    } else if bin.max_days <= 30.5 {
                        theme.accent_blue
                    } else if bin.max_days <= 60.5 {
                        theme.accent_orange
                    } else {
                        theme.accent_red
                    };
                    p.rect_filled(
                        Rect::from_min_size(egui::Pos2::new(bx, r.bottom() - 6.0 - bh), Vec2::new(bar_w, bh)),
                        CornerRadius::same(2),
                        col,
                    );
                }
            };

            if two_col {
                ui.horizontal(|ui| {
                    draw_exceedance(ui);
                    draw_downtime_redi(ui);
                });
            } else {
                draw_exceedance(ui);
                ui.add_space(4.0);
                draw_downtime_redi(ui);
            }
        } else {
            ui.label(
                RichText::new("Click 'Run 4k MC', '/mc', or toggle 'GPU Particles' to dispatch Pure WebGPU @compute WGSL shaders.")
                    .size(9.5)
                    .color(theme.text_muted),
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn render_shm_digital_twin_drawer(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
        actions: &mut SpatialHudActions,
        cap_w: f32,
        is_mobile: bool,
    ) {
        let avail_w = ui.available_width().min(cap_w - 16.0).max(180.0);
        let max_story = build_view.bim_bus.project.levels.len().saturating_sub(1).max(1);
        let mut config_changed = false;

        ui.horizontal_wrapped(|ui| {
            icons::pill_badge(
                ui,
                AppIcon::Shield,
                "Phase 76 SHM Digital Twin & ATC-20",
                theme.accent_green,
            );
            if let Some(ref rep) = universal_canvas.last_shm_twin_report {
                let [r, g, b] = rep.atc20_placard.badge_color_rgb();
                icons::pill_badge(
                    ui,
                    AppIcon::Target,
                    rep.atc20_placard.label(),
                    Color32::from_rgb(r, g, b),
                );
            }
            for (idx, lbl) in [
                (0usize, "Live Sensors & Modal Shift"),
                (1usize, "ATC-20 Placard Triage"),
                (2usize, "Live Stream & Watchdog"),
            ] {
                if Self::glass_pill_button(
                    ui,
                    theme,
                    None,
                    lbl,
                    self.shm_drawer_tab == idx,
                    theme.accent_blue,
                    "Switch SHM Digital Twin view",
                )
                .clicked()
                {
                    self.shm_drawer_tab = idx;
                }
            }
            if Self::glass_pill_button(
                ui,
                theme,
                Some(AppIcon::Close),
                "Close",
                false,
                theme.accent_red,
                "Close SHM & ATC-20 drawer",
            )
            .clicked()
            {
                self.shm_drawer_open = false;
            }
        });

        ui.add_space(4.0);

        if self.shm_drawer_tab == 0 {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Fault Scenario:").size(9.5).strong().color(theme.text_secondary));
                for &scen in crate::core::ShmFaultScenario::all() {
                    let active = universal_canvas.shm_twin_config.fault_scenario == scen;
                    if Self::glass_pill_button(
                        ui,
                        theme,
                        None,
                        scen.short_label(),
                        active,
                        if scen == crate::core::ShmFaultScenario::NominalIntact {
                            theme.accent_green
                        } else {
                            theme.accent_orange
                        },
                        scen.description(),
                    )
                    .clicked()
                    {
                        universal_canvas.shm_twin_config.fault_scenario = scen;
                        config_changed = true;
                    }
                }
            });

            ui.add_space(3.0);
            ui.horizontal_wrapped(|ui| {
                let mut sev = universal_canvas.shm_twin_config.severity_pct as f32;
                ui.label(RichText::new("Severity %:").size(9.2).color(theme.text_muted));
                ui.spacing_mut().slider_width = if is_mobile { 90.0 } else { 135.0 };
                let resp = ui.add(
                    egui::Slider::new(&mut sev, 0.0..=100.0)
                        .fixed_decimals(0)
                        .suffix("%"),
                );
                if resp.changed() {
                    universal_canvas.shm_twin_config.severity_pct = sev as f64;
                }
                if resp.drag_stopped() {
                    config_changed = true;
                }

                ui.label(
                    RichText::new(format!("Target Story: L{}", universal_canvas.shm_twin_config.target_story))
                        .size(9.2)
                        .color(theme.text_muted),
                );
                if Self::glass_pill_button(ui, theme, None, "-L", false, theme.accent_blue, "Lower target floor").clicked()
                    && universal_canvas.shm_twin_config.target_story > 1
                {
                    universal_canvas.shm_twin_config.target_story -= 1;
                    config_changed = true;
                }
                if Self::glass_pill_button(ui, theme, None, "+L", false, theme.accent_blue, "Raise target floor").clicked()
                    && universal_canvas.shm_twin_config.target_story < max_story
                {
                    universal_canvas.shm_twin_config.target_story += 1;
                    config_changed = true;
                }
            });

            ui.add_space(3.0);
            ui.horizontal_wrapped(|ui| {
                if Self::glass_pill_button(
                    ui,
                    theme,
                    Some(AppIcon::Bolt),
                    "Evaluate SHM",
                    false,
                    theme.accent_green,
                    "Run 6-DOF modal identification & ATC-20 evaluation",
                )
                .clicked()
                {
                    config_changed = true;
                }
                if Self::glass_pill_button(
                    ui,
                    theme,
                    Some(AppIcon::Document),
                    "Sample CSV",
                    false,
                    theme.accent_blue,
                    "Load deterministic 3-story triaxial SHM sensor stream",
                )
                .clicked()
                {
                    let csv = crate::core::sample_shm_telemetry_csv();
                    if let Ok(log) = crate::core::parse_shm_telemetry_log(&csv, "sample_shm.csv") {
                        universal_canvas.shm_twin_config.custom_telemetry = Some(log);
                        universal_canvas.shm_twin_config.fault_scenario =
                            crate::core::ShmFaultScenario::CustomTelemetryStream;
                        config_changed = true;
                    }
                }
                if Self::glass_pill_button(
                    ui,
                    theme,
                    Some(AppIcon::UploadImport),
                    "Upload CSV/JSON",
                    false,
                    theme.accent_orange,
                    "Upload recorded accelerometer/inclinometer telemetry log",
                )
                .clicked()
                {
                    actions.open_shm_telemetry_picker = true;
                }
                if Self::glass_pill_button(
                    ui,
                    theme,
                    Some(AppIcon::Cube3D),
                    "Export .ifcx",
                    false,
                    theme.accent_green,
                    "Export non-destructive SHM & ATC-20 IFCX schema overlay",
                )
                .clicked()
                {
                    actions.export_shm_atc20_ifcx = true;
                }
            });

            if config_changed {
                self.apply_lens_to_views(SpatialLens::ShmDigitalTwin, build_view, universal_canvas);
                actions.run_shm_digital_twin = true;
            }

            ui.add_space(4.0);
            if let Some(ref rep) = universal_canvas.last_shm_twin_report {
                ui.horizontal_wrapped(|ui| {
                    icons::pill_badge(
                        ui,
                        AppIcon::ChartLine,
                        format!(
                            "f1 {:.2}->{:.2}Hz ({:+.1}%)",
                            rep.baseline_freq_1_hz, rep.observed_freq_1_hz, rep.freq_shift_pct
                        ),
                        if rep.freq_shift_pct.abs() < 5.0 {
                            theme.accent_green
                        } else if rep.freq_shift_pct.abs() < 15.0 {
                            theme.accent_orange
                        } else {
                            theme.accent_red
                        },
                    );
                    icons::pill_badge(
                        ui,
                        AppIcon::Target,
                        format!("MAC1 {:.3} • K_ret {:.0}%", rep.mac_mode_1, rep.global_stiffness_retention_pct),
                        if rep.mac_mode_1 >= 0.90 {
                            theme.accent_green
                        } else if rep.mac_mode_1 >= 0.78 {
                            theme.accent_orange
                        } else {
                            theme.accent_red
                        },
                    );
                    icons::pill_badge(
                        ui,
                        AppIcon::Shield,
                        format!(
                            "Max Drift {:.2}% • Res EigenGate {:.2}",
                            rep.max_transient_drift_pct, rep.residual_eigengate
                        ),
                        theme.accent_blue,
                    );
                });

                ui.add_space(4.0);
                let two_col = !is_mobile && avail_w >= 460.0;
                let chart_w = if two_col {
                    ((avail_w - 8.0) * 0.5).max(160.0)
                } else {
                    (avail_w - 4.0).clamp(160.0, cap_w - 24.0)
                };

                let draw_psd = |ui: &mut Ui| {
                    let (resp, p) =
                        ui.allocate_painter(Vec2::new(chart_w, 96.0), egui::Sense::hover());
                    let r = resp.rect;
                    p.rect_filled(r, CornerRadius::same(6), theme.bg_card.gamma_multiply(0.55));
                    p.text(
                        egui::Pos2::new(r.left() + 6.0, r.top() + 3.0),
                        Align2::LEFT_TOP,
                        "Welch PSD (Dashed=Baseline, Solid=Observed)",
                        egui::FontId::proportional(8.6),
                        theme.text_muted,
                    );
                    let f_max = rep
                        .psd_spectrum
                        .last()
                        .map(|s| s.freq_hz)
                        .unwrap_or(10.0)
                        .max(1.0);
                    let psd_max = rep
                        .psd_spectrum
                        .iter()
                        .map(|s| s.baseline_psd_g2_hz.max(s.observed_psd_g2_hz))
                        .fold(1e-4_f64, f64::max);
                    let pad_t = 18.0_f32;
                    let pad_b = 6.0_f32;
                    let w = (r.width() - 12.0).max(24.0);
                    let h = (r.height() - pad_t - pad_b).max(18.0);
                    let to_pt = |f: f64, val: f64| -> egui::Pos2 {
                        egui::Pos2::new(
                            r.left() + 6.0 + (f / f_max).clamp(0.0, 1.0) as f32 * w,
                            r.bottom() - pad_b - (val / psd_max).sqrt().clamp(0.0, 1.0) as f32 * h,
                        )
                    };
                    let base_pts: Vec<_> = rep
                        .psd_spectrum
                        .iter()
                        .map(|pt| to_pt(pt.freq_hz, pt.baseline_psd_g2_hz))
                        .collect();
                    let obs_pts: Vec<_> = rep
                        .psd_spectrum
                        .iter()
                        .map(|pt| to_pt(pt.freq_hz, pt.observed_psd_g2_hz))
                        .collect();
                    for (idx, win) in base_pts.windows(2).enumerate() {
                        if idx % 2 == 0 {
                            p.line_segment([win[0], win[1]], Stroke::new(1.2, theme.accent_blue.gamma_multiply(0.8)));
                        }
                    }
                    let [cr, cg, cb] = rep.atc20_placard.badge_color_rgb();
                    let obs_col = Color32::from_rgb(cr, cg, cb);
                    for win in obs_pts.windows(2) {
                        p.line_segment([win[0], win[1]], Stroke::new(1.8, obs_col));
                    }
                };

                let draw_story_bars = |ui: &mut Ui| {
                    let n_rows = rep.story_health.len().clamp(1, 6);
                    let bh = 96.0_f32.max(22.0 + (n_rows as f32) * 12.0);
                    let (resp, p) = ui.allocate_painter(Vec2::new(chart_w, bh), egui::Sense::hover());
                    let r = resp.rect;
                    p.rect_filled(r, CornerRadius::same(6), theme.bg_card.gamma_multiply(0.55));
                    p.text(
                        egui::Pos2::new(r.left() + 6.0, r.top() + 3.0),
                        Align2::LEFT_TOP,
                        format!("Per-Story Stiffness Retention ({} sensors)", rep.sensors.len()),
                        egui::FontId::proportional(8.6),
                        theme.text_muted,
                    );
                    let bar_x0 = r.left() + 34.0;
                    let bar_max_w = (r.width() - 96.0).max(28.0);
                    for (i, st) in rep.story_health.iter().take(6).enumerate() {
                        let y = r.top() + 20.0 + (i as f32) * 12.0;
                        let frac = (st.observed_stiffness_pct / 100.0).clamp(0.05, 1.0) as f32;
                        let [sr, sg, sb] = st.story_placard.badge_color_rgb();
                        p.text(
                            egui::Pos2::new(r.left() + 6.0, y + 4.0),
                            Align2::LEFT_CENTER,
                            format!("L{:02}", st.story_number),
                            egui::FontId::monospace(8.4),
                            theme.text_secondary,
                        );
                        p.rect_filled(
                            Rect::from_min_size(
                                egui::Pos2::new(bar_x0, y),
                                Vec2::new(bar_max_w * frac, 7.5),
                            ),
                            CornerRadius::same(2),
                            Color32::from_rgb(sr, sg, sb),
                        );
                        p.text(
                            egui::Pos2::new(bar_x0 + bar_max_w + 4.0, y + 4.0),
                            Align2::LEFT_CENTER,
                            format!("{:.0}% | {:.1}%", st.observed_stiffness_pct, st.peak_transient_drift_pct),
                            egui::FontId::monospace(8.0),
                            theme.text_muted,
                        );
                    }
                };

                if two_col {
                    ui.horizontal(|ui| {
                        draw_psd(ui);
                        draw_story_bars(ui);
                    });
                } else {
                    ui.vertical(|ui| {
                        draw_psd(ui);
                        ui.add_space(4.0);
                        draw_story_bars(ui);
                    });
                }
            } else {
                ui.label(
                    RichText::new("Click Evaluate SHM or run /shm to synthesize live 6-DOF modal fingerprints & sensors.")
                        .size(9.5)
                        .color(theme.text_muted),
                );
            }
        } else if self.shm_drawer_tab == 1 {
            if let Some(ref rep) = universal_canvas.last_shm_twin_report {
            let [pr, pg, pb] = rep.atc20_placard.badge_color_rgb();
            let placard_col = Color32::from_rgb(pr, pg, pb);
            Frame::new()
                .fill(placard_col.gamma_multiply(0.14))
                .stroke(Stroke::new(1.2, placard_col))
                .corner_radius(CornerRadius::same(6))
                .inner_margin(Margin::same(6))
                .show(ui, |ui| {
                    ui.set_max_width(avail_w);
                    ui.label(
                        RichText::new(format!("ATC-20 POSTING: {}", rep.atc20_placard.label()))
                            .size(10.5)
                            .strong()
                            .color(placard_col),
                    );
                    ui.label(
                        RichText::new(rep.atc20_placard.guidance())
                            .size(9.0)
                            .color(theme.text_secondary),
                    );
                });
            ui.add_space(4.0);
            for item in &rep.atc20_checklist {
                let [cr, cg, cb] = item.outcome.badge_color_rgb();
                ui.horizontal_wrapped(|ui| {
                    ui.colored_label(
                        Color32::from_rgb(cr, cg, cb),
                        RichText::new(format!("[{}] {}", item.outcome.short_label(), item.code)).size(8.8).strong(),
                    );
                    ui.label(
                        RichText::new(format!("{} = {} ({})", item.criterion, item.observed_value, item.threshold_value))
                            .size(8.8)
                            .color(theme.text_secondary),
                    );
                });
            }
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                icons::pill_badge(ui, AppIcon::CheckCircle, format!("GREEN {}", rep.green_count), Color32::from_rgb(34, 197, 94));
                icons::pill_badge(ui, AppIcon::Bolt, format!("YELLOW {}", rep.yellow_count), Color32::from_rgb(245, 158, 11));
                icons::pill_badge(ui, AppIcon::Shield, format!("RED {}", rep.red_count), Color32::from_rgb(239, 68, 68));
                if Self::glass_pill_button(
                    ui,
                    theme,
                    Some(AppIcon::Cube3D),
                    "Export SHM + ATC-20 .ifcx",
                    false,
                    theme.accent_green,
                    "Export composed IFCX dossier with SHM sensors & ATC-20 posting",
                )
                .clicked()
                {
                    actions.export_shm_atc20_ifcx = true;
                }
            });
        } else {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Run ATC-20 Triage to classify active BIM & district portfolio.").size(9.5).color(theme.text_muted));
                if Self::glass_pill_button(ui, theme, Some(AppIcon::Shield), "Run ATC-20 Triage", false, theme.accent_green, "Evaluate ATC-20 safety posting").clicked() {
                    actions.run_shm_digital_twin = true;
                }
            });
        }
        } else {
            // Sub-Tab 2: Phase 78 Live WebSocket SHM Telemetry Streaming & Rolling-Window Watchdog
            use crate::core::shm_watchdog::{WatchdogAlertLevel, WatchdogSimMode};
            let [ar, ag, ab] = universal_canvas.shm_watchdog.alert_level.badge_color_rgb();
            let alert_col = Color32::from_rgb(ar, ag, ab);
            let mut sim_to_start: Option<WatchdogSimMode> = None;

            ui.horizontal_wrapped(|ui| {
                let wd = &mut universal_canvas.shm_watchdog;
                ui.label(RichText::new("WS Endpoint:").size(9.2).strong().color(theme.text_secondary));
                ui.add(
                    egui::TextEdit::singleline(&mut wd.config.ws_url)
                        .desired_width(if is_mobile { (avail_w - 130.0).max(110.0) } else { 250.0 }),
                );
                if wd.ws_connected {
                    if Self::glass_pill_button(
                        ui,
                        theme,
                        Some(AppIcon::Close),
                        "Disconnect",
                        true,
                        theme.accent_red,
                        "Close live WebSocket telemetry connection",
                    )
                    .clicked()
                    {
                        actions.disconnect_shm_ws = true;
                    }
                } else if Self::glass_pill_button(
                    ui,
                    theme,
                    Some(AppIcon::Bolt),
                    "Connect WS",
                    false,
                    theme.accent_green,
                    "Connect browser/native WebSocket stream (ws:// or wss://)",
                )
                .clicked()
                {
                    actions.connect_shm_ws = Some(wd.config.ws_url.clone());
                }

                ui.separator();
                ui.label(RichText::new("Live Sim:").size(9.2).color(theme.text_muted));
                for &m in WatchdogSimMode::all() {
                    if Self::glass_pill_button(
                        ui,
                        theme,
                        None,
                        m.short_label(),
                        wd.config.sim_mode == m && m != WatchdogSimMode::Off,
                        if m == WatchdogSimMode::AmbientNominal {
                            theme.accent_green
                        } else if m == WatchdogSimMode::Off {
                            theme.accent_red
                        } else {
                            theme.accent_orange
                        },
                        m.label(),
                    )
                    .clicked()
                    {
                        sim_to_start = Some(m);
                    }
                }
            });
            if let Some(m) = sim_to_start {
                universal_canvas.shm_watchdog.start_simulator(m);
                if m != WatchdogSimMode::Off {
                    self.apply_lens_to_views(
                        SpatialLens::ShmDigitalTwin,
                        build_view,
                        universal_canvas,
                    );
                }
            }

            ui.add_space(3.0);
            let wd = &mut universal_canvas.shm_watchdog;
            ui.horizontal_wrapped(|ui| {
                if Self::glass_pill_button(
                    ui,
                    theme,
                    None,
                    "Auto ATC-20",
                    wd.config.auto_update_atc20,
                    theme.accent_blue,
                    "Automatically re-evaluate ATC-20 placard when STA/LTA or f1 shift triggers",
                )
                .clicked()
                {
                    wd.config.auto_update_atc20 = !wd.config.auto_update_atc20;
                }
                if Self::glass_pill_button(
                    ui,
                    theme,
                    None,
                    "Auto Evac Reroute",
                    wd.config.auto_reroute_evacuation,
                    theme.accent_green,
                    "Automatically recompute A* evacuation routes when ATC-20 escalates to Yellow/Red",
                )
                .clicked()
                {
                    wd.config.auto_reroute_evacuation = !wd.config.auto_reroute_evacuation;
                }
                if Self::glass_pill_button(
                    ui,
                    theme,
                    Some(AppIcon::Cube3D),
                    "Watchdog .ifcx",
                    false,
                    theme.accent_green,
                    "Export non-destructive eigengraph::analysis::shm_watchdog .ifcx overlay",
                )
                .clicked()
                {
                    actions.export_watchdog_ifcx = true;
                }
                icons::pill_badge(ui, AppIcon::Shield, wd.alert_level.label(), alert_col);
                icons::pill_badge(
                    ui,
                    AppIcon::Waves,
                    format!("STA/LTA {:.2} (Pk {:.2})", wd.current_sta_lta, wd.peak_sta_lta),
                    if wd.current_sta_lta >= wd.config.sta_lta_trigger_ratio {
                        theme.accent_red
                    } else {
                        theme.accent_blue
                    },
                );
                icons::pill_badge(
                    ui,
                    AppIcon::ChartLine,
                    format!(
                        "f1 {:.2}Hz ({:+.1}%) • {} pkt • Reroutes {}",
                        wd.current_freq_1_hz,
                        wd.current_freq_shift_pct,
                        wd.total_packets_ingested,
                        wd.auto_reroute_count
                    ),
                    if wd.alert_level >= WatchdogAlertLevel::Warning {
                        theme.accent_orange
                    } else {
                        theme.accent_green
                    },
                );
            });

            ui.add_space(4.0);
            let two_col = !is_mobile && avail_w >= 620.0;
            let chart_w = if two_col {
                ((avail_w - 12.0) * 0.5).floor().max(180.0)
            } else {
                (avail_w - 4.0).clamp(160.0, cap_w - 24.0)
            };

            let wd_ro = &universal_canvas.shm_watchdog;
            let draw_wave = |ui: &mut Ui| {
                let (resp, p) = ui.allocate_painter(Vec2::new(chart_w, 92.0), egui::Sense::hover());
                let r = resp.rect;
                p.rect_filled(r, CornerRadius::same(6), theme.bg_card.gamma_multiply(0.55));
                p.text(
                    egui::Pos2::new(r.left() + 6.0, r.top() + 3.0),
                    Align2::LEFT_TOP,
                    "Rolling Triaxial Accel ax(t) & STA/LTA Ratio",
                    egui::FontId::proportional(8.6),
                    theme.text_muted,
                );
                if wd_ro.ring.len() >= 2 {
                    let t_min = wd_ro.ring.first().map(|s| s.time_s).unwrap_or(0.0);
                    let t_max = wd_ro.ring.last().map(|s| s.time_s).unwrap_or(1.0).max(t_min + 0.5);
                    let max_a = wd_ro
                        .ring
                        .iter()
                        .map(|s| s.accel_x_g.abs())
                        .fold(0.02_f64, f64::max);
                    let mid_y = r.center().y + 4.0;
                    let amp_h = (r.height() * 0.34).max(12.0);
                    let w = (r.width() - 12.0).max(20.0);
                    let pts: Vec<egui::Pos2> = wd_ro
                        .ring
                        .iter()
                        .map(|s| {
                            let x = r.left() + 6.0 + ((s.time_s - t_min) / (t_max - t_min)) as f32 * w;
                            let y = mid_y - (s.accel_x_g / max_a) as f32 * amp_h;
                            egui::Pos2::new(x, y)
                        })
                        .collect();
                    p.add(egui::Shape::line(pts, Stroke::new(1.5, theme.accent_blue)));

                    let sta_max = wd_ro
                        .sta_lta_history
                        .iter()
                        .map(|&(_, v)| v)
                        .fold(wd_ro.config.sta_lta_trigger_ratio * 1.4, f64::max)
                        .max(3.5);
                    let trig_y = r.bottom() - 6.0 - ((wd_ro.config.sta_lta_trigger_ratio / sta_max) as f32) * (r.height() - 24.0);
                    p.line_segment(
                        [egui::Pos2::new(r.left() + 6.0, trig_y), egui::Pos2::new(r.right() - 6.0, trig_y)],
                        Stroke::new(1.0, theme.accent_red.gamma_multiply(0.65)),
                    );
                    let sta_pts: Vec<egui::Pos2> = wd_ro
                        .sta_lta_history
                        .iter()
                        .map(|&(t, v)| {
                            let x = r.left() + 6.0 + ((t - t_min) / (t_max - t_min)).clamp(0.0, 1.0) as f32 * w;
                            let y = r.bottom() - 6.0 - (v / sta_max).clamp(0.0, 1.0) as f32 * (r.height() - 24.0);
                            egui::Pos2::new(x, y)
                        })
                        .collect();
                    if sta_pts.len() >= 2 {
                        p.add(egui::Shape::line(sta_pts, Stroke::new(1.3, theme.accent_orange)));
                    }
                }
            };

            let draw_freq = |ui: &mut Ui| {
                let (resp, p) = ui.allocate_painter(Vec2::new(chart_w, 92.0), egui::Sense::hover());
                let r = resp.rect;
                p.rect_filled(r, CornerRadius::same(6), theme.bg_card.gamma_multiply(0.55));
                p.text(
                    egui::Pos2::new(r.left() + 6.0, r.top() + 3.0),
                    Align2::LEFT_TOP,
                    "Rolling Fundamental Frequency f1(t) vs Baseline",
                    egui::FontId::proportional(8.6),
                    theme.text_muted,
                );
                if wd_ro.freq_history_hz.len() >= 2 {
                    let t_min = wd_ro.freq_history_hz.first().map(|x| x.0).unwrap_or(0.0);
                    let t_max = wd_ro.freq_history_hz.last().map(|x| x.0).unwrap_or(1.0).max(t_min + 0.5);
                    let f_max = (wd_ro.baseline_freq_1_hz * 1.15).max(1.0);
                    let f_min = (wd_ro.baseline_freq_1_hz * 0.55).max(0.2);
                    let w = (r.width() - 12.0).max(20.0);
                    let h = (r.height() - 24.0).max(16.0);
                    let base_y = r.bottom() - 6.0 - (((wd_ro.baseline_freq_1_hz - f_min) / (f_max - f_min)).clamp(0.0, 1.0) as f32) * h;
                    p.line_segment(
                        [egui::Pos2::new(r.left() + 6.0, base_y), egui::Pos2::new(r.right() - 6.0, base_y)],
                        Stroke::new(1.0, theme.accent_green.gamma_multiply(0.7)),
                    );
                    let pts: Vec<egui::Pos2> = wd_ro
                        .freq_history_hz
                        .iter()
                        .map(|&(t, f)| {
                            let x = r.left() + 6.0 + ((t - t_min) / (t_max - t_min)).clamp(0.0, 1.0) as f32 * w;
                            let y = r.bottom() - 6.0 - ((f - f_min) / (f_max - f_min)).clamp(0.0, 1.0) as f32 * h;
                            egui::Pos2::new(x, y)
                        })
                        .collect();
                    p.add(egui::Shape::line(pts, Stroke::new(1.6, alert_col)));
                }
            };

            if two_col {
                ui.horizontal(|ui| {
                    draw_wave(ui);
                    draw_freq(ui);
                });
            } else {
                draw_wave(ui);
                ui.add_space(4.0);
                draw_freq(ui);
            }

            ui.add_space(3.0);
            if wd_ro.events.is_empty() {
                ui.label(
                    RichText::new(format!("Status: {} — No Watchdog escalations yet.", wd_ro.ws_status))
                        .size(8.8)
                        .color(theme.text_muted),
                );
            } else {
                for ev in wd_ro.events.iter().rev().take(4) {
                    let [er, eg, eb] = ev.level.badge_color_rgb();
                    ui.horizontal_wrapped(|ui| {
                        ui.colored_label(
                            Color32::from_rgb(er, eg, eb),
                            RichText::new(format!("[#{} {}]", ev.seq, ev.level.short_label()))
                                .size(8.8)
                                .strong(),
                        );
                        ui.label(
                            RichText::new(format!(
                                "{} {}{}",
                                ev.summary,
                                ev.triggered_atc20
                                    .map(|p| format!("-> ATC-20 {}", p.short_label()))
                                    .unwrap_or_default(),
                                if ev.triggered_evac_reroute {
                                    " -> Evac Rerouted"
                                } else {
                                    ""
                                }
                            ))
                            .size(8.8)
                            .color(theme.text_secondary),
                        );
                    });
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn render_evacuation_lifelines_drawer(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        actions: &mut SpatialHudActions,
        cap_w: f32,
        is_mobile: bool,
    ) {
        use crate::core::evacuation_routing::{EvacuationMode, RoadEdgeStatus};
        use crate::core::shm_twin::Atc20Placard;

        let avail_w = ui.available_width().min(cap_w - 16.0).max(180.0);
        let mut recompute = false;

        ui.horizontal_wrapped(|ui| {
            icons::pill_badge(
                ui,
                AppIcon::Shield,
                "Phase 77 Evacuation & Emergency Lifelines",
                theme.accent_green,
            );
            if let Some(ref rep) = universal_canvas.last_evacuation_report {
                let conn_col = if rep.network_connectivity_pct >= 80.0 {
                    theme.accent_green
                } else if rep.network_connectivity_pct >= 55.0 {
                    theme.accent_orange
                } else {
                    theme.accent_red
                };
                icons::pill_badge(
                    ui,
                    AppIcon::Globe,
                    format!("Conn {:.0}%", rep.network_connectivity_pct),
                    conn_col,
                );
                icons::pill_badge(
                    ui,
                    AppIcon::Bolt,
                    format!("Responder {:.0}/100", rep.responder_accessibility_score),
                    if rep.responder_accessibility_score >= 70.0 {
                        theme.accent_blue
                    } else {
                        theme.accent_orange
                    },
                );
            }
            if Self::glass_pill_button(
                ui,
                theme,
                Some(AppIcon::Close),
                "Close",
                false,
                theme.accent_red,
                "Close Evacuation & Lifelines drawer",
            )
            .clicked()
            {
                self.evacuation_drawer_open = false;
            }
        });

        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Mode:").size(9.2).strong().color(theme.text_secondary));
            for &m in EvacuationMode::all() {
                if Self::glass_pill_button(
                    ui,
                    theme,
                    None,
                    m.short_label(),
                    universal_canvas.evacuation_config.mode == m,
                    theme.accent_blue,
                    m.label(),
                )
                .clicked()
                {
                    universal_canvas.evacuation_config.mode = m;
                    recompute = true;
                }
            }
            if Self::glass_pill_button(
                ui,
                theme,
                None,
                "Flood Gate",
                universal_canvas.evacuation_config.include_flood_blockage,
                theme.accent_orange,
                "Include 3D floodwater depth > 0.35 m road closures",
            )
            .clicked()
            {
                universal_canvas.evacuation_config.include_flood_blockage =
                    !universal_canvas.evacuation_config.include_flood_blockage;
                recompute = true;
            }
            if Self::glass_pill_button(
                ui,
                theme,
                None,
                "Liq Penalty",
                universal_canvas.evacuation_config.include_liquefaction_penalty,
                theme.accent_orange,
                "Include Seed-Idriss liquefaction lateral spreading & road settlement penalties",
            )
            .clicked()
            {
                universal_canvas.evacuation_config.include_liquefaction_penalty =
                    !universal_canvas.evacuation_config.include_liquefaction_penalty;
                recompute = true;
            }
            if Self::glass_pill_button(
                ui,
                theme,
                None,
                "Bridge Frag",
                universal_canvas.evacuation_config.include_bridge_fragility,
                theme.accent_red,
                "Include seismic pier fragility closures on IfcBridge spans",
            )
            .clicked()
            {
                universal_canvas.evacuation_config.include_bridge_fragility =
                    !universal_canvas.evacuation_config.include_bridge_fragility;
                recompute = true;
            }
        });

        ui.add_space(3.0);
        ui.horizontal_wrapped(|ui| {
            let mut df = universal_canvas.evacuation_config.debris_radius_factor as f32;
            ui.label(RichText::new("Debris Factor:").size(9.2).color(theme.text_muted));
            ui.spacing_mut().slider_width = if is_mobile { 84.0 } else { 120.0 };
            let sresp = ui.add(egui::Slider::new(&mut df, 0.20..=1.00).fixed_decimals(2));
            if sresp.changed() {
                universal_canvas.evacuation_config.debris_radius_factor = df as f64;
            }
            if sresp.drag_stopped() {
                recompute = true;
            }
            if Self::glass_pill_button(
                ui,
                theme,
                Some(AppIcon::Bolt),
                "Recompute A*",
                false,
                theme.accent_green,
                "Re-evaluate ATC-20 debris cordons, road closures, and A* lifeline routes",
            )
            .clicked()
            {
                recompute = true;
            }
            if Self::glass_pill_button(
                ui,
                theme,
                Some(AppIcon::Cube3D),
                "Export .ifcx",
                false,
                theme.accent_green,
                "Export non-destructive eigengraph::analysis::evacuation_lifelines .ifcx overlay",
            )
            .clicked()
            {
                actions.export_evacuation_ifcx = true;
            }
        });

        if recompute {
            actions.run_evacuation_routing = true;
        }

        ui.add_space(4.0);
        if let Some(ref rep) = universal_canvas.last_evacuation_report {
            ui.horizontal_wrapped(|ui| {
                icons::pill_badge(
                    ui,
                    AppIcon::CheckCircle,
                    format!("Open {}/{}", rep.open_edges, rep.total_edges),
                    theme.accent_green,
                );
                icons::pill_badge(
                    ui,
                    AppIcon::Bolt,
                    format!("Degraded {}", rep.degraded_edges),
                    theme.accent_orange,
                );
                icons::pill_badge(
                    ui,
                    AppIcon::Shield,
                    format!("Blocked {}", rep.blocked_edges),
                    theme.accent_red,
                );
                icons::pill_badge(
                    ui,
                    AppIcon::Target,
                    format!(
                        "Isolated {} • Bridges {}/{}",
                        rep.isolated_building_count,
                        rep.bridges_evaluated.saturating_sub(rep.bridges_compromised),
                        rep.bridges_evaluated
                    ),
                    theme.accent_blue,
                );
            });

            ui.add_space(4.0);
            let two_col = !is_mobile && avail_w >= 860.0;
            let map_w = if two_col {
                (avail_w * 0.48).clamp(240.0, 520.0)
            } else {
                avail_w
            };
            let map_h = if is_mobile { 125.0 } else { 148.0 };
            let draw_minimap = |ui: &mut Ui| {
                let (map_rect, _) = ui.allocate_exact_size(Vec2::new(map_w, map_h), egui::Sense::hover());
                let painter = ui.painter_at(map_rect);
                painter.rect_filled(map_rect, 8.0, theme.bg_sidebar.gamma_multiply(0.85));
                painter.rect_stroke(
                    map_rect,
                    8.0,
                    Stroke::new(1.0, theme.accent_blue.gamma_multiply(0.35)),
                    egui::StrokeKind::Inside,
                );

                let (mut min_x, mut max_x) = (-95.0_f64, 95.0_f64);
                let (mut min_y, mut max_y) = (-95.0_f64, 95.0_f64);
                for n in &rep.nodes {
                    min_x = min_x.min(n.pos_enu_m[0] - 10.0);
                    max_x = max_x.max(n.pos_enu_m[0] + 10.0);
                    min_y = min_y.min(n.pos_enu_m[1] - 10.0);
                    max_y = max_y.max(n.pos_enu_m[1] + 10.0);
                }
                let span = (max_x - min_x).max(max_y - min_y).max(40.0);
                let cx_w = 0.5 * (min_x + max_x);
                let cy_w = 0.5 * (min_y + max_y);
                let scale = ((map_rect.width() - 18.0).min(map_rect.height() - 18.0) as f64) / span;
                let to_pt = |p: [f64; 2]| -> egui::Pos2 {
                    egui::Pos2::new(
                        map_rect.center().x + ((p[0] - cx_w) * scale) as f32,
                        map_rect.center().y - ((p[1] - cy_w) * scale) as f32,
                    )
                };

                for e in &rep.edges {
                    if e.road_name == "Site Access Spur" {
                        continue;
                    }
                    if let (Some(nu), Some(nv)) = (rep.nodes.get(e.u), rep.nodes.get(e.v)) {
                        let col = match e.status {
                            RoadEdgeStatus::OpenSafe => theme.text_muted.gamma_multiply(0.55),
                            RoadEdgeStatus::DegradedDetour => Color32::from_rgb(245, 158, 11),
                            RoadEdgeStatus::BlockedClosed => Color32::from_rgb(239, 68, 68),
                        };
                        painter.line_segment(
                            [to_pt(nu.pos_enu_m), to_pt(nv.pos_enu_m)],
                            Stroke::new(if e.is_bridge { 2.6 } else { 1.6 }, col),
                        );
                    }
                }

                for c in &rep.cordons {
                    let col = match c.placard {
                        Atc20Placard::InspectedGreen => Color32::from_rgb(34, 197, 94),
                        Atc20Placard::RestrictedYellow => Color32::from_rgb(245, 158, 11),
                        Atc20Placard::UnsafeRed => Color32::from_rgb(239, 68, 68),
                    };
                    let rad_px = (c.cordon_radius_m * scale) as f32;
                    let center_px = to_pt(c.center_enu_m);
                    painter.circle_filled(center_px, rad_px.max(3.5), col.gamma_multiply(0.24));
                    painter.circle_stroke(center_px, rad_px.max(3.5), Stroke::new(1.2, col));
                }

                for r in &rep.routes {
                    if !r.reachable || r.waypoints_enu_m.len() < 2 {
                        continue;
                    }
                    let pts: Vec<egui::Pos2> = r.waypoints_enu_m.iter().map(|&p| to_pt(p)).collect();
                    let col = if r.is_responder_route {
                        Color32::from_rgb(56, 189, 248)
                    } else {
                        Color32::from_rgb(34, 211, 153)
                    };
                    painter.add(egui::Shape::line(
                        pts,
                        Stroke::new(if r.is_active_building { 2.6 } else { 1.5 }, col),
                    ));
                }

                for sp in &rep.safe_points {
                    let p = to_pt(sp.center_enu_m);
                    painter.circle_filled(p, 4.5, Color32::from_rgb(34, 197, 94));
                    painter.circle_stroke(p, 6.5, Stroke::new(1.1, Color32::WHITE));
                }
            };
            let draw_routes_list = |ui: &mut Ui| {
                for r in rep.routes.iter().take(4) {
                    let col = if !r.reachable {
                        theme.accent_red
                    } else if r.is_responder_route {
                        theme.accent_blue
                    } else {
                        theme.accent_green
                    };
                    ui.horizontal_wrapped(|ui| {
                        ui.colored_label(
                            col,
                            RichText::new(if r.is_responder_route {
                                "[RESPONDER]"
                            } else if r.reachable {
                                "[EGRESS]"
                            } else {
                                "[ISOLATED]"
                            })
                            .size(8.8)
                            .strong(),
                        );
                        ui.label(
                            RichText::new(format!(
                                "{} -> {} | {:.0} m ({:.0} s) | Safety {:.0}/100",
                                r.origin_label,
                                r.target_safe_zone,
                                r.distance_m,
                                r.estimated_time_sec,
                                r.safety_score_0_100
                            ))
                            .size(8.8)
                            .color(theme.text_secondary),
                        );
                    });
                }
            };

            if two_col {
                ui.horizontal(|ui| {
                    draw_minimap(ui);
                    ui.add_space(8.0);
                    ui.vertical(|ui| {
                        ui.set_max_width((avail_w - map_w - 26.0).max(160.0));
                        draw_routes_list(ui);
                    });
                });
            } else {
                draw_minimap(ui);
                ui.add_space(4.0);
                draw_routes_list(ui);
            }
        } else {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(
                        "Click 'Recompute A*' to evaluate post-disaster evacuation routes & lifeline connectivity.",
                    )
                    .size(9.5)
                    .color(theme.text_muted),
                );
            });
        }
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
                        "EIGENTHINK AUTOPILOT",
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
