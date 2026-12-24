//! launchpad_ui.rs — Embedded Welcome / Quickstart Launchpad & 3-Step Checklist
//! rendered directly inside the unified Liquid Glass Dynamic Island (zero detached pop-ups).
//!
//! Typography & copy are intentionally crisp, readable (`11.5–14.5 px`), and concise across
//! Desktop (`1280px`), Tablet (`768px`), and Mobile (`390px`) viewports.

use egui::{
    Color32, Context, CornerRadius, Frame, Margin, Pos2, RichText, Stroke, Ui, Vec2,
};

use crate::core::starter_templates::{all_starter_templates, StarterTemplateId};
use crate::theme::MacTheme;

use super::{SpatialHudActions, SpatialWorkspaceState};

fn short_template_meta(id: StarterTemplateId) -> (&'static str, &'static str) {
    match id {
        StarterTemplateId::Residential2StoryRc => ("2F House", "12×9m · RC · DCR 0.54"),
        StarterTemplateId::MidRiseOffice6Story => ("6F Office", "21×14m · RC · DCR 0.72"),
        StarterTemplateId::ShearWallTower15Story => ("15F Tower", "24×18m · Core · DCR 0.81"),
        StarterTemplateId::SteelPortalWarehouse => ("Warehouse", "30×18m · Steel · DCR 0.64"),
        StarterTemplateId::CurvedPodiumMixedUse => ("Curved Podium", "24×16m · Arc · DCR 0.68"),
    }
}

impl SpatialWorkspaceState {
    /// Renders only the urgent crash-recovery banner outside the island (when an unclean prior
    /// session exists). The Welcome Launchpad and Quickstart checklist live inside the Dynamic Island.
    pub(crate) fn render_launchpad_overlay(
        &mut self,
        ctx: &Context,
        theme: &MacTheme,
        actions: &mut SpatialHudActions,
    ) {
        if self.vault_recovery.pending_crash_recovery.is_some() {
            self.render_crash_recovery_banner(ctx, theme, actions);
        }
    }

    /// Renders the Welcome Launchpad inline inside the Dynamic Island's frosted Layer-2 tray.
    pub(crate) fn render_launchpad_inline_in_island(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        tray_w: f32,
        actions: &mut SpatialHudActions,
    ) {
        let inner_w = (tray_w - 4.0).max(140.0);
        ui.set_max_width(inner_w);

        // Concise header + Quickstart hero action
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(10.0, 6.0);
            ui.label(
                RichText::new("Welcome to EigenGraph")
                    .size(14.5)
                    .strong()
                    .color(theme.text_primary),
            );
            ui.label(
                RichText::new("Local-first WebGPU BIM")
                    .size(12.0)
                    .color(theme.text_muted),
            );
        });
        ui.add_space(6.0);

        let qs_btn = ui.add(
            egui::Button::new(
                RichText::new("Start Quickstart (6F Office)")
                    .size(12.5)
                    .strong()
                    .color(Color32::WHITE),
            )
            .fill(theme.accent_blue)
            .corner_radius(CornerRadius::same(8))
            .min_size(Vec2::new(inner_w.min(260.0), 32.0)),
        );
        if qs_btn.clicked() {
            self.launchpad.checklist.start_quickstart();
            self.launchpad.open = false;
            actions.load_starter_template = Some(StarterTemplateId::MidRiseOffice6Story);
            self.push_trace("Quickstart loaded: 6F Office", true);
        }

        ui.add_space(8.0);
        ui.label(
            RichText::new("Starter Templates")
                .size(12.0)
                .strong()
                .color(theme.text_secondary),
        );
        ui.add_space(4.0);

        // Deterministic responsive grid (3 cols desktop / 2 cols tablet / 1 col mobile)
        // avoiding egui `right_to_left` expansion inside `horizontal_wrapped`.
        let cols: usize = if inner_w < 420.0 {
            1
        } else if inner_w < 700.0 {
            2
        } else {
            3
        };
        let gap = 8.0_f32;
        let card_w = ((inner_w - gap * (cols.saturating_sub(1) as f32)) / cols as f32).max(120.0);
        let card_inner_w = (card_w - 22.0).max(96.0);
        let templates = all_starter_templates();

        for row in templates.chunks(cols) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for tpl in row {
                    let (short_title, short_meta) = short_template_meta(tpl.id);
                    let is_sel = self.launchpad.selected_template == tpl.id;
                    let accent = match tpl.id {
                        StarterTemplateId::MidRiseOffice6Story => theme.accent_blue,
                        StarterTemplateId::CurvedPodiumMixedUse => theme.accent_green,
                        StarterTemplateId::ShearWallTower15Story => theme.accent_orange,
                        _ => theme.text_secondary,
                    };
                    Frame::new()
                        .fill(if is_sel {
                            accent.linear_multiply(0.16)
                        } else {
                            theme.bg_sidebar.gamma_multiply(0.75)
                        })
                        .stroke(Stroke::new(
                            if is_sel { 1.1 } else { 0.7 },
                            if is_sel {
                                accent.linear_multiply(0.70)
                            } else {
                                theme.border_subtle
                            },
                        ))
                        .corner_radius(CornerRadius::same(9))
                        .inner_margin(Margin::symmetric(10, 8))
                        .show(ui, |ui| {
                            ui.allocate_ui(Vec2::new(card_inner_w, 38.0), |ui| {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    let text_w = (card_inner_w - 56.0).max(40.0);
                                    ui.allocate_ui(Vec2::new(text_w, 38.0), |ui| {
                                        ui.vertical(|ui| {
                                            ui.spacing_mut().item_spacing.y = 2.0;
                                            ui.label(
                                                RichText::new(short_title)
                                                    .size(12.5)
                                                    .strong()
                                                    .color(theme.text_primary),
                                            );
                                            ui.label(
                                                RichText::new(short_meta)
                                                    .size(11.0)
                                                    .color(theme.text_muted),
                                            );
                                        });
                                    });
                                    if ui
                                        .add(
                                            egui::Button::new(
                                                RichText::new("Load")
                                                    .size(11.5)
                                                    .strong()
                                                    .color(accent),
                                            )
                                            .fill(accent.linear_multiply(0.16))
                                            .stroke(Stroke::new(0.8, accent.linear_multiply(0.55)))
                                            .corner_radius(CornerRadius::same(6))
                                            .min_size(Vec2::new(48.0, 26.0)),
                                        )
                                        .clicked()
                                    {
                                        self.launchpad.selected_template = tpl.id;
                                        self.launchpad.open = false;
                                        actions.load_starter_template = Some(tpl.id);
                                    }
                                });
                            });
                        });
                }
            });
            ui.add_space(gap);
        }

        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
            if ui
                .add(
                    egui::Button::new(
                        RichText::new("AI Brief")
                            .size(11.5)
                            .color(theme.text_primary),
                    )
                    .corner_radius(CornerRadius::same(6))
                    .min_size(Vec2::new(0.0, 26.0)),
                )
                .clicked()
            {
                self.launchpad.open = false;
                self.open_design_agent_drawer();
            }
            if ui
                .add(
                    egui::Button::new(
                        RichText::new("Open File")
                            .size(11.5)
                            .color(theme.text_primary),
                    )
                    .corner_radius(CornerRadius::same(6))
                    .min_size(Vec2::new(0.0, 26.0)),
                )
                .clicked()
            {
                self.launchpad.open = false;
                actions.pick_local_context_file = true;
            }
            if ui
                .add(
                    egui::Button::new(
                        RichText::new("Blank")
                            .size(11.5)
                            .color(theme.text_secondary),
                    )
                    .corner_radius(CornerRadius::same(6))
                    .min_size(Vec2::new(0.0, 26.0)),
                )
                .clicked()
            {
                self.launchpad.open = false;
            }

            let mut hide = self.launchpad.checklist.dismissed_permanently;
            if ui
                .checkbox(
                    &mut hide,
                    RichText::new("Hide on startup")
                        .size(11.5)
                        .color(theme.text_muted),
                )
                .changed()
            {
                self.launchpad.checklist.dismissed_permanently = hide;
                crate::core::web_bridge::save_launchpad_dismissed(hide);
            }
        });
    }

    /// Renders the compact 3-step Quickstart checklist bar inline inside the Dynamic Island.
    pub(crate) fn render_ftue_checklist_inline_in_island(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        actions: &mut SpatialHudActions,
    ) {
        let done = self.launchpad.checklist.completed_count();
        Frame::new()
            .fill(theme.bg_sidebar.gamma_multiply(0.80))
            .stroke(Stroke::new(0.8, theme.accent_green.linear_multiply(0.50)))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(Margin::symmetric(10, 6))
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(10.0, 4.0);
                    ui.label(
                        RichText::new(format!("Quickstart {done}/3"))
                            .size(11.5)
                            .strong()
                            .color(theme.accent_green),
                    );
                    let step = |ui: &mut Ui, ok: bool, lbl: &str| {
                        ui.label(
                            RichText::new(format!("{} {lbl}", if ok { "✓" } else { "○" }))
                                .size(11.5)
                                .color(if ok {
                                    theme.accent_green
                                } else {
                                    theme.text_secondary
                                }),
                        );
                    };
                    step(ui, self.launchpad.checklist.step_model_edited, "Edit");
                    step(ui, self.launchpad.checklist.step_audit_run, "Info View");
                    step(ui, self.launchpad.checklist.step_sheet_exported, "Export /ded");

                    if !self.launchpad.checklist.is_complete()
                        && ui
                            .add(
                                egui::Button::new(
                                    RichText::new("Export /ded")
                                        .size(11.0)
                                        .color(theme.accent_green),
                                )
                                .fill(theme.accent_green.linear_multiply(0.14))
                                .corner_radius(CornerRadius::same(6)),
                            )
                            .clicked()
                    {
                        self.launchpad.checklist.step_sheet_exported = true;
                        actions.export_ded_drawing_set = true;
                    }
                    if ui
                        .small_button(RichText::new("✕").size(11.0).color(theme.text_muted))
                        .clicked()
                    {
                        self.launchpad.checklist.active = false;
                    }
                });
            });
    }

    fn render_crash_recovery_banner(
        &mut self,
        ctx: &Context,
        theme: &MacTheme,
        actions: &mut SpatialHudActions,
    ) {
        let Some(meta) = self.vault_recovery.pending_crash_recovery.clone() else {
            return;
        };
        let screen = ctx.content_rect();
        let w = (screen.width() - 24.0).clamp(260.0, 520.0);
        let pos = Pos2::new(
            (screen.center().x - w * 0.5).max(screen.left() + 8.0),
            screen.top() + 10.0,
        );
        egui::Area::new(egui::Id::new("eigengraph_crash_recovery_banner"))
            .order(egui::Order::Foreground)
            .fixed_pos(pos)
            .show(ctx, |ui| {
                Frame::new()
                    .fill(Color32::from_rgba_unmultiplied(120, 53, 15, 240))
                    .stroke(Stroke::new(1.0, theme.accent_orange))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(Margin::symmetric(12, 8))
                    .show(ui, |ui| {
                        ui.set_width(w - 24.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                RichText::new(format!(
                                    "Restore '{}' (#{} · {} elems)?",
                                    meta.project_name, meta.slot_id, meta.element_count
                                ))
                                .size(12.0)
                                .strong()
                                .color(Color32::WHITE),
                            );
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("Restore")
                                            .size(11.5)
                                            .strong()
                                            .color(Color32::WHITE),
                                    )
                                    .fill(theme.accent_green)
                                    .corner_radius(CornerRadius::same(6)),
                                )
                                .clicked()
                            {
                                actions.restore_recovery_slot = Some(meta.slot_id);
                                self.vault_recovery.dismiss_crash_banner();
                            }
                            if ui
                                .small_button(RichText::new("Dismiss").size(11.5))
                                .clicked()
                            {
                                self.vault_recovery.dismiss_crash_banner();
                                self.vault_recovery.mark_clean_shutdown();
                                crate::core::web_bridge::save_recovery_store(&self.vault_recovery);
                            }
                        });
                    });
            });
    }
}
