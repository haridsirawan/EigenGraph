//! launchpad_ui.rs — `v1.0.3` Update `5/10`: Non-Blocking 60-Second FTUE Launchpad Card
//! & 3-Step Quickstart Micro-Checklist inside the Dynamic Island workspace.
//!
//! Clamped strictly to `ctx.content_rect()` so Desktop (`1280px`), Tablet (`768px`), and
//! Mobile (`390px`) viewports render cleanly with zero horizontal overflow.

use egui::{
    Align, Color32, Context, CornerRadius, Frame, Layout, Margin, Pos2, RichText, ScrollArea,
    Stroke, Ui, Vec2,
};

use crate::core::starter_templates::{all_starter_templates, StarterTemplateId};
use crate::theme::MacTheme;

use super::{SpatialHudActions, SpatialWorkspaceState};

impl SpatialWorkspaceState {
    /// Renders the non-blocking FTUE Launchpad card and/or compact 3-step Quickstart checklist.
    /// Does NOT push into `self.hud_rects` so existing docked Dynamic Island invariants stay intact.
    pub(crate) fn render_launchpad_overlay(
        &mut self,
        ctx: &Context,
        theme: &MacTheme,
        actions: &mut SpatialHudActions,
    ) {
        if self.launchpad.open {
            if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                self.launchpad.open = false;
            } else {
                self.render_launchpad_card(ctx, theme, actions);
            }
        }
        if self.vault_recovery.pending_crash_recovery.is_some() {
            self.render_crash_recovery_banner(ctx, theme, actions);
        }
        if self.launchpad.checklist.active && !self.launchpad.open {
            self.render_ftue_checklist_pill(ctx, theme, actions);
        }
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
        let w = (screen.width() - 24.0).clamp(260.0, 560.0);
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
                                    "Restore Unsaved Session? '{}' · Slot #{} · {} elems · {:.1} KB · SHA-256 {}",
                                    meta.project_name,
                                    meta.slot_id,
                                    meta.element_count,
                                    meta.size_bytes as f64 / 1024.0,
                                    meta.sha256_prefix
                                ))
                                .size(10.5)
                                .strong()
                                .color(Color32::WHITE),
                            );
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("Restore Session")
                                            .size(10.0)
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
                            if ui.small_button("Dismiss").clicked() {
                                self.vault_recovery.dismiss_crash_banner();
                                self.vault_recovery.mark_clean_shutdown();
                                crate::core::web_bridge::save_recovery_store(&self.vault_recovery);
                            }
                        });
                    });
            });
    }

    fn render_launchpad_card(
        &mut self,
        ctx: &Context,
        theme: &MacTheme,
        actions: &mut SpatialHudActions,
    ) {
        let screen = ctx.content_rect();
        let card_w = (screen.width() - 24.0).clamp(280.0, 560.0);
        let max_h = (screen.height() - 120.0).clamp(260.0, 520.0);
        let pos = Pos2::new(
            (screen.center().x - card_w * 0.5).max(screen.left() + 8.0),
            (screen.top() + 56.0).clamp(screen.top() + 8.0, (screen.bottom() - 240.0).max(8.0)),
        );

        egui::Area::new(egui::Id::new("eigengraph_ftue_launchpad_card"))
            .order(egui::Order::Foreground)
            .fixed_pos(pos)
            .show(ctx, |ui| {
                Frame::new()
                    .fill(theme.bg_card.gamma_multiply(0.97))
                    .stroke(Stroke::new(1.0, theme.accent_blue.linear_multiply(0.55)))
                    .corner_radius(CornerRadius::same(14))
                    .inner_margin(Margin::same(14))
                    .show(ui, |ui| {
                        ui.set_width(card_w - 28.0);
                        ui.set_max_height(max_h);

                        // Header
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new("Welcome to EigenGraph")
                                        .size(15.0)
                                        .strong()
                                        .color(theme.text_primary),
                                );
                                ui.label(
                                    RichText::new(
                                        "60-second Time-to-First-Insight · 100% Local-First Pure-Rust WebGPU BIM",
                                    )
                                    .size(10.5)
                                    .color(theme.text_secondary),
                                );
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui.small_button("✕").clicked() {
                                    self.launchpad.open = false;
                                }
                            });
                        });

                        ui.add_space(8.0);

                        // Hero 60s Quickstart button
                        let qs_btn = ui.add(
                            egui::Button::new(
                                RichText::new("▶ Start 60-Second Interactive Quickstart (6F Office + DCR + DED)")
                                    .size(11.5)
                                    .strong()
                                    .color(Color32::WHITE),
                            )
                            .fill(theme.accent_blue)
                            .corner_radius(CornerRadius::same(8))
                            .min_size(Vec2::new(ui.available_width(), 34.0)),
                        );
                        if qs_btn.clicked() {
                            self.launchpad.checklist.start_quickstart();
                            self.launchpad.open = false;
                            actions.load_starter_template =
                                Some(StarterTemplateId::MidRiseOffice6Story);
                            self.push_trace(
                                "Quickstart loaded: 6-Story Office RC · Follow 3-step checklist",
                                true,
                            );
                        }

                        ui.add_space(8.0);
                        ui.label(
                            RichText::new("Curated Parametric Starter Templates")
                                .size(11.0)
                                .strong()
                                .color(theme.text_primary),
                        );
                        ui.add_space(4.0);

                        // Scrollable template cards
                        ScrollArea::vertical()
                            .max_height((max_h - 195.0).max(120.0))
                            .auto_shrink([false, true])
                            .show(ui, |ui| {
                                for tpl in all_starter_templates() {
                                    let is_sel = self.launchpad.selected_template == tpl.id;
                                    let accent = match tpl.id {
                                        StarterTemplateId::MidRiseOffice6Story => theme.accent_blue,
                                        StarterTemplateId::CurvedPodiumMixedUse => theme.accent_green,
                                        StarterTemplateId::ShearWallTower15Story => theme.accent_orange,
                                        _ => theme.text_secondary,
                                    };
                                    Frame::new()
                                        .fill(if is_sel {
                                            accent.linear_multiply(0.14)
                                        } else {
                                            theme.bg_sidebar.gamma_multiply(0.65)
                                        })
                                        .stroke(Stroke::new(
                                            if is_sel { 1.1 } else { 0.6 },
                                            if is_sel {
                                                accent.linear_multiply(0.65)
                                            } else {
                                                theme.border_subtle
                                            },
                                        ))
                                        .corner_radius(CornerRadius::same(8))
                                        .inner_margin(Margin::symmetric(10, 7))
                                        .show(ui, |ui| {
                                            ui.horizontal_wrapped(|ui| {
                                                ui.vertical(|ui| {
                                                    ui.set_max_width(
                                                        (ui.available_width() - 78.0).max(140.0),
                                                    );
                                                    ui.label(
                                                        RichText::new(format!(
                                                            "[{}] {} · {}",
                                                            tpl.code, tpl.title, tpl.badge
                                                        ))
                                                        .size(11.0)
                                                        .strong()
                                                        .color(theme.text_primary),
                                                    );
                                                    ui.label(
                                                        RichText::new(format!(
                                                            "{} · {} · {} · Est DCR {:.2} · {:.0} tCO₂e",
                                                            tpl.subtitle,
                                                            tpl.footprint_label,
                                                            tpl.system_label,
                                                            tpl.est_dcr,
                                                            tpl.est_carbon_tco2e
                                                        ))
                                                        .size(9.5)
                                                        .color(theme.text_secondary),
                                                    );
                                                });
                                                ui.with_layout(
                                                    Layout::right_to_left(Align::Center),
                                                    |ui| {
                                                        if ui
                                                            .add(
                                                                egui::Button::new(
                                                                    RichText::new("Load")
                                                                        .size(10.5)
                                                                        .strong()
                                                                        .color(accent),
                                                                )
                                                                .fill(accent.linear_multiply(0.16))
                                                                .stroke(Stroke::new(
                                                                    0.8,
                                                                    accent.linear_multiply(0.55),
                                                                ))
                                                                .corner_radius(CornerRadius::same(6))
                                                                .min_size(Vec2::new(56.0, 26.0)),
                                                            )
                                                            .clicked()
                                                        {
                                                            self.launchpad.selected_template = tpl.id;
                                                            self.launchpad.open = false;
                                                            actions.load_starter_template =
                                                                Some(tpl.id);
                                                        }
                                                    },
                                                );
                                            });
                                        });
                                    ui.add_space(4.0);
                                }
                            });

                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            if ui.small_button("AI Design Brief").clicked() {
                                self.launchpad.open = false;
                                self.open_design_agent_drawer();
                            }
                            if ui.small_button("Open .ifcx / .eigen.json").clicked() {
                                self.launchpad.open = false;
                                actions.pick_local_context_file = true;
                            }
                            if ui.small_button("Blank Site").clicked() {
                                self.launchpad.open = false;
                            }
                        });

                        ui.add_space(4.0);
                        let mut dont_show = self.launchpad.checklist.dismissed_permanently;
                        if ui
                            .checkbox(
                                &mut dont_show,
                                RichText::new("Don't show automatically on startup")
                                    .size(10.0)
                                    .color(theme.text_muted),
                            )
                            .changed()
                        {
                            self.launchpad.checklist.dismissed_permanently = dont_show;
                            crate::core::web_bridge::save_launchpad_dismissed(dont_show);
                        }
                    });
            });
    }

    fn render_ftue_checklist_pill(
        &mut self,
        ctx: &Context,
        theme: &MacTheme,
        actions: &mut SpatialHudActions,
    ) {
        let screen = ctx.content_rect();
        let w = (screen.width() - 24.0).clamp(220.0, 310.0);
        let pos = Pos2::new(
            (screen.right() - w - 12.0).max(screen.left() + 8.0),
            (screen.top() + 56.0).max(screen.top() + 8.0),
        );
        egui::Area::new(egui::Id::new("eigengraph_ftue_checklist_pill"))
            .order(egui::Order::Foreground)
            .fixed_pos(pos)
            .show(ctx, |ui| {
                Frame::new()
                    .fill(theme.bg_card.gamma_multiply(0.94))
                    .stroke(Stroke::new(0.9, theme.accent_green.linear_multiply(0.55)))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(Margin::symmetric(10, 8))
                    .show(ui, |ui| {
                        ui.set_width(w - 20.0);
                        let done = self.launchpad.checklist.completed_count();
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!("Quickstart {done}/3"))
                                    .size(10.5)
                                    .strong()
                                    .color(theme.accent_green),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui.small_button("✕").clicked() {
                                    self.launchpad.checklist.active = false;
                                }
                            });
                        });
                        let row = |ui: &mut Ui, checked: bool, text: &str| {
                            ui.label(
                                RichText::new(format!("{} {text}", if checked { "✓" } else { "○" }))
                                    .size(9.8)
                                    .color(if checked {
                                        theme.accent_green
                                    } else {
                                        theme.text_secondary
                                    }),
                            );
                        };
                        row(
                            ui,
                            self.launchpad.checklist.step_model_edited,
                            "1. Edit member or toggle Fluid Draw",
                        );
                        row(
                            ui,
                            self.launchpad.checklist.step_audit_run,
                            "2. Toggle Info View / run SNI Drift",
                        );
                        row(
                            ui,
                            self.launchpad.checklist.step_sheet_exported,
                            "3. Export DED S-201 or V&V S-099",
                        );
                        if self.launchpad.checklist.is_complete() {
                            ui.label(
                                RichText::new("All steps complete — ready to design!")
                                    .size(9.5)
                                    .strong()
                                    .color(theme.accent_green),
                            );
                        } else if ui.small_button("Export S-200–S-205 (/ded)").clicked() {
                            self.launchpad.checklist.step_sheet_exported = true;
                            actions.export_ded_drawing_set = true;
                        }
                    });
            });
    }
}
