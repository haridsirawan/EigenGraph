//! Pixel-identical fixed-height (`106.0px`) multi-layer horizontal-slide Ribbon Decks
//! for core structural & modeling studios (Update 4/10 -> `v0.9.6`):
//! - Story Drift & Irregularity Audit (`Layer 2 -> Layer 3`)
//! - Slab Deflection & Punching Audit (`Layer 2 -> Layer 3`)
//! - 3D Structural Grids & Level Elevations (`Layer 2 -> Layer 4`)
//! - RC Shear Wall & SBE Studio (`Layer 2 -> Layer 3`)
//! - Deep Foundation & Winkler Studio (`Layer 2 -> Layer 3`)

use super::ribbon_decks::truncate_ribbon_text;
use super::*;
use egui::{Color32, CornerRadius, DragValue, Margin, Pos2, Rect, RichText, Stroke, Ui, Vec2};

use crate::core::geotech::SoilType;
use crate::core::{
    BimCommand, BimProject, DriftRiskCategory, SlabComplianceStatus, SlabContourMetric,
    StoryComplianceStatus, P2,
};
use crate::icons::AppIcon;
use crate::theme::MacTheme;
use crate::views::{BuildView, UniversalCanvasState};

/// Shared compact Row-A header unwind/close boilerplate for studio Ribbon Decks.
pub(super) enum DeckHeaderAction {
    Continue,
    ReturnEarly,
}

pub(super) fn handle_studio_header_nav<L: Clone + Default + Eq>(
    ui: &Ui,
    open_flag: &mut bool,
    layer_state: &mut L,
    parent_opt: Option<L>,
    hdr: &RibbonHeaderOutcome,
    actions: &mut SpatialHudActions,
    state_collapse: &mut bool,
) -> DeckHeaderAction {
    if ui.ctx().input(|i| i.key_pressed(egui::Key::Escape)) {
        if let Some(parent) = parent_opt {
            *layer_state = parent;
        } else {
            *open_flag = false;
            *layer_state = L::default();
        }
        return DeckHeaderAction::ReturnEarly;
    }
    if hdr.back_clicked {
        if let Some(parent) = parent_opt {
            *layer_state = parent;
        } else {
            *open_flag = false;
            *layer_state = L::default();
        }
        return DeckHeaderAction::ReturnEarly;
    }
    if hdr.done_clicked {
        *open_flag = false;
        *layer_state = L::default();
        return DeckHeaderAction::ReturnEarly;
    }
    if hdr.minimize_clicked {
        *state_collapse = true;
        return DeckHeaderAction::ReturnEarly;
    }
    if hdr.settings_clicked {
        actions.open_settings = true;
        return DeckHeaderAction::ReturnEarly;
    }
    DeckHeaderAction::Continue
}

fn compute_datum_bounds(proj: &BimProject) -> (f64, f64, f64, f64) {
    let (mut min_x, mut max_x, mut min_y, mut max_y) =
        (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
    for g in &proj.grids {
        min_x = min_x.min(g.start.0).min(g.end.0);
        max_x = max_x.max(g.start.0).max(g.end.0);
        min_y = min_y.min(g.start.1).min(g.end.1);
        max_y = max_y.max(g.start.1).max(g.end.1);
    }
    for c in &proj.columns {
        min_x = min_x.min(c.pos.0);
        max_x = max_x.max(c.pos.0);
        min_y = min_y.min(c.pos.1);
        max_y = max_y.max(c.pos.1);
    }
    if !min_x.is_finite() {
        (-1500.0, 9000.0, -1500.0, 9000.0)
    } else {
        (min_x, max_x, min_y, max_y)
    }
}

impl SpatialWorkspaceState {
    // -------------------------------------------------------------------------
    // 1. Story Drift & Irregularity Audit Ribbon Deck (Layer 2 -> Layer 3)
    // -------------------------------------------------------------------------

    /// Renders the Story Drift, Torsional Irregularity, Soft-Story, and P-Delta Audit
    /// as a fixed-height (`106.0px`) multi-layer horizontal-slide Dynamic Island Ribbon Deck.
    pub(super) fn render_story_drift_ribbon_deck(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &BuildView,
        actions: &mut SpatialHudActions,
        cap_w: f32,
    ) {
        let deck_w = cap_w.max(165.0);
        let layer = self.story_drift_ribbon_layer.clone();
        let hdr = Self::render_ribbon_deck_row_a_header(
            ui,
            theme,
            deck_w,
            layer.header_icon(),
            &layer.breadcrumb_title(),
            "Return to previous Story Drift layer or main Toolbox (Esc)",
            "Close Story Drift & Irregularity Audit (Esc)",
            false,
        );
        let mut should_collapse = false;
        if matches!(
            handle_studio_header_nav(
                ui,
                &mut self.story_drift_drawer_open,
                &mut self.story_drift_ribbon_layer,
                layer.parent(),
                &hdr,
                actions,
                &mut should_collapse,
            ),
            DeckHeaderAction::ReturnEarly
        ) {
            if should_collapse {
                self.collapse_dynamic_island();
            }
            return;
        }

        let rep_opt = universal_canvas
            .ensure_story_drift_report(&build_view.bim_bus.project)
            .cloned();
        let mut next_layer: Option<StoryDriftRibbonLayer> = None;

        Self::render_ribbon_tray_frame(
            ui,
            theme,
            deck_w,
            106.0,
            ("layer2_story_drift_ribbon", &layer),
            |ui| match &layer {
                StoryDriftRibbonLayer::Root => {
                    Self::ribbon_group(ui, theme, "3D & Code", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Pulse,
                            if universal_canvas.show_story_drift_overlay {
                                "Bands ON"
                            } else {
                                "3D Bands"
                            },
                            universal_canvas.show_story_drift_overlay,
                            theme.accent_blue,
                            "Toggle 3D WebGPU story compliance bands & sway vectors",
                        )
                        .clicked()
                        {
                            universal_canvas.show_story_drift_overlay =
                                !universal_canvas.show_story_drift_overlay;
                        }
                        for (cat, lbl) in [
                            (DriftRiskCategory::CatI_II, "Cat I/II"),
                            (DriftRiskCategory::CatIII, "Cat III"),
                            (DriftRiskCategory::CatIV, "Cat IV"),
                        ] {
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Shield,
                                lbl,
                                universal_canvas.story_drift_config.risk_category == cat,
                                theme.accent_green,
                                cat.label(),
                            )
                            .clicked()
                            {
                                universal_canvas.story_drift_config.risk_category = cat;
                            }
                        }
                        let cd_lbl =
                            format!("Cd {:.1}", universal_canvas.story_drift_config.cd_factor);
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::SlidersPanel,
                            &cd_lbl,
                            false,
                            theme.accent_orange,
                            "Cycle deflection amplification factor Cd (3.0 / 4.5 / 5.5)",
                        )
                        .clicked()
                        {
                            let cur = universal_canvas.story_drift_config.cd_factor;
                            universal_canvas.story_drift_config.cd_factor = if cur < 3.8 {
                                4.5
                            } else if cur < 5.0 {
                                5.5
                            } else {
                                3.0
                            };
                        }
                    });

                    Self::ribbon_group(ui, theme, "Summary", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    if let Some(ref rep) = rep_opt {
                                        let pass_col = if rep.overall_pass {
                                            theme.accent_green
                                        } else {
                                            theme.accent_red
                                        };
                                        ui.label(
                                            RichText::new(if rep.overall_pass {
                                                "■ COMPLIANT (SNI 1726)"
                                            } else {
                                                "■ NON-COMPLIANT"
                                            })
                                            .size(9.2)
                                            .strong()
                                            .color(pass_col),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "Δ/h {:.2}% / {:.2}% · ηT {:.2}",
                                                rep.max_drift_ratio * 100.0,
                                                rep.allowable_drift_ratio * 100.0,
                                                rep.max_torsional_ratio,
                                            ))
                                            .size(8.6)
                                            .monospace()
                                            .color(theme.text_primary),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "P-Δ θ {:.3} · Soft {} · Tors {}",
                                                rep.max_pdelta_theta,
                                                rep.soft_story_count,
                                                rep.torsional_irregular_count,
                                            ))
                                            .size(8.4)
                                            .monospace()
                                            .color(theme.text_secondary),
                                        );
                                    } else {
                                        ui.label(
                                            RichText::new("Need >= 2 elevations")
                                                .size(9.0)
                                                .strong()
                                                .color(theme.accent_orange),
                                        );
                                        ui.label(
                                            RichText::new("Add stories to audit drift")
                                                .size(8.4)
                                                .color(theme.text_muted),
                                        );
                                    }
                                });
                            });
                    });

                    Self::ribbon_group(ui, theme, "Views & Export", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::ChartLine,
                            "Drift Chart",
                            false,
                            theme.accent_blue,
                            "Open Layer 3: Pure-Vector Inter-Story Drift Profile",
                        )
                        .clicked()
                        {
                            next_layer = Some(StoryDriftRibbonLayer::DriftProfile);
                        }
                        let st_lbl = rep_opt
                            .as_ref()
                            .map(|r| format!("Stories ({})", r.stories.len()))
                            .unwrap_or_else(|| "Stories".to_string());
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Clipboard,
                            &st_lbl,
                            false,
                            theme.accent_blue,
                            "Open Layer 3: Per-Story Drift, Torsion & P-Delta Breakdown",
                        )
                        .clicked()
                        {
                            next_layer = Some(StoryDriftRibbonLayer::StoryTable);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Printer,
                            "Sheet S-122",
                            false,
                            theme.accent_green,
                            "Export A3 Pure-Vector Archival Sheet S-122 (Drift & Slab Audit)",
                        )
                        .clicked()
                        {
                            actions.export_sheet_s122_drift_slab = true;
                        }
                    });
                }
                StoryDriftRibbonLayer::DriftProfile => {
                    Self::ribbon_group(ui, theme, "Drift Profile", |ui| {
                        if let Some(ref rep) = rep_opt {
                            let (chart_rect, _) =
                                ui.allocate_exact_size(Vec2::new(240.0, 50.0), egui::Sense::hover());
                            let p = ui.painter_at(chart_rect);
                            p.rect(
                                chart_rect,
                                CornerRadius::same(6),
                                theme.chart_surface_fill(),
                                Stroke::new(0.9, theme.border_subtle),
                                egui::StrokeKind::Inside,
                            );
                            let pad_l = 48.0_f32;
                            let pad_r = 10.0_f32;
                            let pad_y = 5.0_f32;
                            let inner_w = (chart_rect.width() - pad_l - pad_r).max(30.0);
                            let inner_h = (chart_rect.height() - pad_y * 2.0).max(16.0);
                            let max_scale_ratio = (rep.allowable_drift_ratio * 1.25)
                                .max(rep.max_drift_ratio * 1.15)
                                .max(0.005);
                            let limit_frac = (rep.allowable_drift_ratio / max_scale_ratio)
                                .clamp(0.05, 1.0)
                                as f32;
                            let limit_x = chart_rect.left() + pad_l + limit_frac * inner_w;
                            p.line_segment(
                                [
                                    Pos2::new(limit_x, chart_rect.top() + 3.0),
                                    Pos2::new(limit_x, chart_rect.bottom() - 3.0),
                                ],
                                Stroke::new(1.2, theme.accent_red.gamma_multiply(0.85)),
                            );
                            let n_st = rep.stories.len().max(1);
                            let row_h = (inner_h / n_st as f32).max(5.0);
                            for (idx, st) in rep.stories.iter().rev().enumerate() {
                                let y0 = chart_rect.top() + pad_y + idx as f32 * row_h + 1.0;
                                let bar_h = (row_h - 2.0).clamp(3.0, 11.0);
                                let frac =
                                    (st.drift_ratio / max_scale_ratio).clamp(0.01, 1.0) as f32;
                                let bar_col = match st.status {
                                    StoryComplianceStatus::Pass => Color32::from_rgb(52, 211, 153),
                                    StoryComplianceStatus::Warning => {
                                        Color32::from_rgb(250, 173, 36)
                                    }
                                    StoryComplianceStatus::Fail => Color32::from_rgb(244, 63, 94),
                                };
                                p.rect_filled(
                                    Rect::from_min_size(
                                        Pos2::new(chart_rect.left() + pad_l, y0),
                                        Vec2::new((frac * inner_w).max(3.0), bar_h),
                                    ),
                                    CornerRadius::same(2),
                                    bar_col,
                                );
                                p.text(
                                    Pos2::new(chart_rect.left() + 5.0, y0 + bar_h * 0.5),
                                    egui::Align2::LEFT_CENTER,
                                    format!("L{} {:.1}%", st.story_index, st.drift_ratio * 100.0),
                                    egui::FontId::monospace(8.0),
                                    theme.text_secondary,
                                );
                            }
                        } else {
                            ui.label(
                                RichText::new("No multi-story drift profile available.")
                                    .size(9.0)
                                    .color(theme.text_muted),
                            );
                        }
                    });
                    Self::ribbon_group(ui, theme, "Quick Controls", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Pulse,
                            if universal_canvas.show_story_drift_overlay {
                                "Bands ON"
                            } else {
                                "3D Bands"
                            },
                            universal_canvas.show_story_drift_overlay,
                            theme.accent_blue,
                            "Toggle 3D story drift overlay",
                        )
                        .clicked()
                        {
                            universal_canvas.show_story_drift_overlay =
                                !universal_canvas.show_story_drift_overlay;
                        }
                        let cat_lbl = match universal_canvas.story_drift_config.risk_category {
                            DriftRiskCategory::CatI_II => "Cat I/II",
                            DriftRiskCategory::CatIII => "Cat III",
                            DriftRiskCategory::CatIV => "Cat IV",
                        };
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Shield,
                            cat_lbl,
                            true,
                            theme.accent_green,
                            "Cycle Seismic Risk Category (I/II -> III -> IV)",
                        )
                        .clicked()
                        {
                            universal_canvas.story_drift_config.risk_category =
                                match universal_canvas.story_drift_config.risk_category {
                                    DriftRiskCategory::CatI_II => DriftRiskCategory::CatIII,
                                    DriftRiskCategory::CatIII => DriftRiskCategory::CatIV,
                                    DriftRiskCategory::CatIV => DriftRiskCategory::CatI_II,
                                };
                        }
                        let cd_lbl =
                            format!("Cd {:.1}", universal_canvas.story_drift_config.cd_factor);
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::SlidersPanel,
                            &cd_lbl,
                            false,
                            theme.accent_orange,
                            "Cycle Cd factor (3.0 / 4.5 / 5.5)",
                        )
                        .clicked()
                        {
                            let cur = universal_canvas.story_drift_config.cd_factor;
                            universal_canvas.story_drift_config.cd_factor = if cur < 3.8 {
                                4.5
                            } else if cur < 5.0 {
                                5.5
                            } else {
                                3.0
                            };
                        }
                    });
                }
                StoryDriftRibbonLayer::StoryTable => {
                    Self::ribbon_group(ui, theme, "Per-Story Audit", |ui| {
                        if let Some(ref rep) = rep_opt {
                            for st in rep.stories.iter().rev() {
                                let col = match st.status {
                                    StoryComplianceStatus::Pass => theme.accent_green,
                                    StoryComplianceStatus::Warning => theme.accent_orange,
                                    StoryComplianceStatus::Fail => theme.accent_red,
                                };
                                theme
                                    .glass_subpill_frame(7, Margin::symmetric(7, 4))
                                    .show(ui, |ui| {
                                        ui.vertical(|ui| {
                                            ui.spacing_mut().item_spacing.y = 1.5;
                                            ui.label(
                                                RichText::new(format!(
                                                    "L{} {} ({:.2}m) · {}",
                                                    st.story_index,
                                                    truncate_ribbon_text(&st.level_name, 8),
                                                    st.story_height_m,
                                                    st.status.label(),
                                                ))
                                                .size(8.8)
                                                .strong()
                                                .color(col),
                                            );
                                            ui.label(
                                                RichText::new(format!(
                                                    "Δ {:.1}mm ({:.2}%) · ηT {:.2}/Ax{:.2}",
                                                    st.design_drift_max_mm,
                                                    st.drift_ratio * 100.0,
                                                    st.torsional_ratio,
                                                    st.torsional_ax,
                                                ))
                                                .size(8.2)
                                                .monospace()
                                                .color(theme.text_primary),
                                            );
                                            let soft_txt = match st.stiffness_ratio_above {
                                                Some(r) => format!("{:.2}", r),
                                                None => "Top".to_string(),
                                            };
                                            ui.label(
                                                RichText::new(format!(
                                                    "K/K+ {} · P-Δ θ {:.3}",
                                                    soft_txt, st.pdelta_theta
                                                ))
                                                .size(8.1)
                                                .monospace()
                                                .color(theme.text_secondary),
                                            );
                                        });
                                    });
                            }
                        } else {
                            ui.label(
                                RichText::new("No story drift data available.")
                                    .size(9.0)
                                    .color(theme.text_muted),
                            );
                        }
                    });
                }
            },
        );

        if let Some(nl) = next_layer {
            self.story_drift_ribbon_layer = nl;
        }
    }

    // -------------------------------------------------------------------------
    // 2. Slab Deflection & Punching Audit Ribbon Deck (Layer 2 -> Layer 3)
    // -------------------------------------------------------------------------

    /// Renders the SNI 2847 / ACI 318 Slab Deflection, Crack-Width & Punching Shear (`b0`) Audit
    /// as a fixed-height (`106.0px`) multi-layer horizontal-slide Dynamic Island Ribbon Deck.
    pub(super) fn render_slab_audit_ribbon_deck(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &BuildView,
        actions: &mut SpatialHudActions,
        cap_w: f32,
    ) {
        let deck_w = cap_w.max(165.0);
        let layer = self.slab_audit_ribbon_layer.clone();
        let hdr = Self::render_ribbon_deck_row_a_header(
            ui,
            theme,
            deck_w,
            layer.header_icon(),
            &layer.breadcrumb_title(),
            "Return to previous Slab Audit layer or main Toolbox (Esc)",
            "Close Slab Deflection & Punching Audit (Esc)",
            false,
        );
        let mut should_collapse = false;
        if matches!(
            handle_studio_header_nav(
                ui,
                &mut self.slab_audit_drawer_open,
                &mut self.slab_audit_ribbon_layer,
                layer.parent(),
                &hdr,
                actions,
                &mut should_collapse,
            ),
            DeckHeaderAction::ReturnEarly
        ) {
            if should_collapse {
                self.collapse_dynamic_island();
            }
            return;
        }

        let rep_opt = universal_canvas
            .ensure_slab_audit_report(&build_view.bim_bus.project)
            .cloned();
        let mut next_layer: Option<SlabAuditRibbonLayer> = None;

        Self::render_ribbon_tray_frame(
            ui,
            theme,
            deck_w,
            106.0,
            ("layer2_slab_audit_ribbon", &layer),
            |ui| match &layer {
                SlabAuditRibbonLayer::Root => {
                    Self::ribbon_group(ui, theme, "3D & Metric", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Slab,
                            if universal_canvas.show_slab_audit_overlay {
                                "3D Map ON"
                            } else {
                                "3D Map"
                            },
                            universal_canvas.show_slab_audit_overlay,
                            theme.accent_orange,
                            "Toggle 3D WebGPU slab contour map & critical b0 punching rings",
                        )
                        .clicked()
                        {
                            universal_canvas.show_slab_audit_overlay =
                                !universal_canvas.show_slab_audit_overlay;
                        }
                        for (metric, lbl, icon) in [
                            (SlabContourMetric::Deflection, "Deflect", AppIcon::ChartLine),
                            (SlabContourMetric::CrackWidth, "Crack W", AppIcon::Pulse),
                            (SlabContourMetric::PunchingShear, "Punch b0", AppIcon::Target),
                        ] {
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                icon,
                                lbl,
                                universal_canvas.slab_audit_config.metric == metric,
                                theme.accent_blue,
                                "Switch 3D WebGPU contour scalar metric",
                            )
                            .clicked()
                            {
                                universal_canvas.slab_audit_config.metric = metric;
                                universal_canvas.show_slab_audit_overlay = true;
                            }
                        }
                    });

                    Self::ribbon_group(ui, theme, "Limits & f'c", |ui| {
                        for (limit, lbl) in [(240.0_f64, "L/240"), (360.0, "L/360")] {
                            let active = (universal_canvas.slab_audit_config.deflection_limit_ratio
                                - limit)
                                .abs()
                                < 1.0;
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::RulerSquare,
                                lbl,
                                active,
                                theme.accent_green,
                                "Select SNI 2847 / ACI 318 allowable deflection ratio",
                            )
                            .clicked()
                            {
                                universal_canvas.slab_audit_config.deflection_limit_ratio = limit;
                            }
                        }
                        let fc_cur = universal_canvas.slab_audit_config.fc_mpa;
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Cube3D,
                            &format!("f'c {fc_cur:.0}"),
                            false,
                            theme.accent_orange,
                            "Cycle concrete compressive strength f'c (25 / 30 / 35 / 40 MPa)",
                        )
                        .clicked()
                        {
                            universal_canvas.slab_audit_config.fc_mpa = if fc_cur < 27.5 {
                                30.0
                            } else if fc_cur < 32.5 {
                                35.0
                            } else if fc_cur < 37.5 {
                                40.0
                            } else {
                                25.0
                            };
                        }
                    });

                    Self::ribbon_group(ui, theme, "Summary", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    if let Some(ref rep) = rep_opt {
                                        let col = match rep.governing_status {
                                            SlabComplianceStatus::Pass => theme.accent_green,
                                            SlabComplianceStatus::Warning => theme.accent_orange,
                                            SlabComplianceStatus::Fail => theme.accent_red,
                                        };
                                        ui.label(
                                            RichText::new(format!(
                                                "■ {} ({}P/{}W/{}F)",
                                                rep.governing_status.label(),
                                                rep.pass_count,
                                                rep.warning_count,
                                                rep.fail_count,
                                            ))
                                            .size(9.1)
                                            .strong()
                                            .color(col),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "δ {:.1}mm · wk {:.2}mm",
                                                rep.max_deflection_mm, rep.max_crack_width_mm,
                                            ))
                                            .size(8.5)
                                            .monospace()
                                            .color(theme.text_primary),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "Max b0 DCR: {:.2}",
                                                rep.max_punching_dcr
                                            ))
                                            .size(8.4)
                                            .monospace()
                                            .color(col),
                                        );
                                    } else {
                                        ui.label(
                                            RichText::new("No slabs or footings")
                                                .size(9.0)
                                                .strong()
                                                .color(theme.accent_orange),
                                        );
                                        ui.label(
                                            RichText::new("Generate slabs to audit")
                                                .size(8.4)
                                                .color(theme.text_muted),
                                        );
                                    }
                                });
                            });
                    });

                    Self::ribbon_group(ui, theme, "Inspect & Export", |ui| {
                        let pan_lbl = rep_opt
                            .as_ref()
                            .map(|r| format!("Slabs ({})", r.panels.len()))
                            .unwrap_or_else(|| "Slabs".to_string());
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Grid,
                            &pan_lbl,
                            false,
                            theme.accent_blue,
                            "Open Layer 3: Per-Slab Deflection & Crack-Width Audit",
                        )
                        .clicked()
                        {
                            next_layer = Some(SlabAuditRibbonLayer::Panels);
                        }
                        let punch_lbl = rep_opt
                            .as_ref()
                            .map(|r| format!("Punch ({})", r.punching_zones.len()))
                            .unwrap_or_else(|| "Punch b0".to_string());
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Target,
                            &punch_lbl,
                            false,
                            theme.accent_orange,
                            "Open Layer 3: Critical Two-Way Punching Shear (b0) Zones",
                        )
                        .clicked()
                        {
                            next_layer = Some(SlabAuditRibbonLayer::PunchingZones);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Printer,
                            "Sheet S-122",
                            false,
                            theme.accent_green,
                            "Export A3 Pure-Vector Archival Sheet S-122 (Drift & Slab Audit)",
                        )
                        .clicked()
                        {
                            actions.export_sheet_s122_drift_slab = true;
                        }
                    });
                }
                SlabAuditRibbonLayer::Panels => {
                    Self::ribbon_group(ui, theme, "Slab Panels", |ui| {
                        if let Some(ref rep) = rep_opt {
                            if rep.panels.is_empty() {
                                ui.label(
                                    RichText::new("No slab panels found.")
                                        .size(9.0)
                                        .color(theme.text_muted),
                                );
                            } else {
                                for pan in &rep.panels {
                                    let col = match pan.status {
                                        SlabComplianceStatus::Pass => theme.accent_green,
                                        SlabComplianceStatus::Warning => theme.accent_orange,
                                        SlabComplianceStatus::Fail => theme.accent_red,
                                    };
                                    theme
                                        .glass_subpill_frame(7, Margin::symmetric(7, 4))
                                        .show(ui, |ui| {
                                            ui.vertical(|ui| {
                                                ui.spacing_mut().item_spacing.y = 1.5;
                                                ui.label(
                                                    RichText::new(format!(
                                                        "{} · {}",
                                                        truncate_ribbon_text(&pan.slab_name, 10),
                                                        pan.status.label()
                                                    ))
                                                    .size(8.8)
                                                    .strong()
                                                    .color(col),
                                                );
                                                ui.label(
                                                    RichText::new(format!(
                                                        "h={:.0}mm · {:.1}×{:.1}m",
                                                        pan.thickness_mm,
                                                        pan.span_x_m,
                                                        pan.span_y_m
                                                    ))
                                                    .size(8.2)
                                                    .monospace()
                                                    .color(theme.text_secondary),
                                                );
                                                ui.label(
                                                    RichText::new(format!(
                                                        "δ {:.1}mm (L/{:.0}) · wk {:.2} · b0 {:.2}",
                                                        pan.max_deflection_mm,
                                                        pan.span_over_deflection.min(9999.0),
                                                        pan.max_crack_width_mm,
                                                        pan.max_punching_dcr
                                                    ))
                                                    .size(8.1)
                                                    .monospace()
                                                    .color(theme.text_primary),
                                                );
                                            });
                                        });
                                }
                            }
                        } else {
                            ui.label(
                                RichText::new("No slab panels available.")
                                    .size(9.0)
                                    .color(theme.text_muted),
                            );
                        }
                    });
                }
                SlabAuditRibbonLayer::PunchingZones => {
                    Self::ribbon_group(ui, theme, "Critical b0 Zones", |ui| {
                        if let Some(ref rep) = rep_opt {
                            if rep.punching_zones.is_empty() {
                                ui.label(
                                    RichText::new("No punching shear zones detected.")
                                        .size(9.0)
                                        .color(theme.text_muted),
                                );
                            } else {
                                let mut sorted = rep.punching_zones.clone();
                                sorted.sort_by(|a, b| b.dcr.total_cmp(&a.dcr));
                                for z in sorted.iter().take(12) {
                                    let col = match z.status {
                                        SlabComplianceStatus::Pass => theme.accent_green,
                                        SlabComplianceStatus::Warning => theme.accent_orange,
                                        SlabComplianceStatus::Fail => theme.accent_red,
                                    };
                                    theme
                                        .glass_subpill_frame(7, Margin::symmetric(7, 4))
                                        .show(ui, |ui| {
                                            ui.vertical(|ui| {
                                                ui.spacing_mut().item_spacing.y = 1.5;
                                                ui.label(
                                                    RichText::new(format!(
                                                        "{} ({}) · DCR {:.2}",
                                                        truncate_ribbon_text(&z.support_name, 8),
                                                        truncate_ribbon_text(&z.support_kind, 6),
                                                        z.dcr,
                                                    ))
                                                    .size(8.8)
                                                    .strong()
                                                    .color(col),
                                                );
                                                ui.label(
                                                    RichText::new(format!("b0 {:.0} mm", z.b0_mm))
                                                        .size(8.2)
                                                        .monospace()
                                                        .color(theme.text_secondary),
                                                );
                                                ui.label(
                                                    RichText::new(format!(
                                                        "Vu {:.1} / φVc {:.1} kN",
                                                        z.vu_kn, z.phi_vc_kn
                                                    ))
                                                    .size(8.1)
                                                    .monospace()
                                                    .color(theme.text_primary),
                                                );
                                            });
                                        });
                                }
                            }
                        } else {
                            ui.label(
                                RichText::new("No punching zones available.")
                                    .size(9.0)
                                    .color(theme.text_muted),
                            );
                        }
                    });
                }
            },
        );

        if let Some(nl) = next_layer {
            self.slab_audit_ribbon_layer = nl;
        }
    }

    // -------------------------------------------------------------------------
    // 3. 3D Structural Grids & Level Elevations Ribbon Deck (Layer 2 -> Layer 4)
    // -------------------------------------------------------------------------

    /// Renders 3D Structural Grid Bubbles & Parametric Level Elevation Handles
    /// as a fixed-height (`106.0px`) multi-layer horizontal-slide Dynamic Island Ribbon Deck.
    pub(super) fn render_datum_ribbon_deck(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
        actions: &mut SpatialHudActions,
        cap_w: f32,
    ) {
        let deck_w = cap_w.max(165.0);
        let layer = self.datum_ribbon_layer.clone();
        let hdr = Self::render_ribbon_deck_row_a_header(
            ui,
            theme,
            deck_w,
            layer.header_icon(),
            &layer.breadcrumb_title(),
            "Return to previous Datum layer or main Toolbox (Esc)",
            "Close 3D Grids & Level Elevations (Esc)",
            false,
        );
        let mut should_collapse = false;
        if matches!(
            handle_studio_header_nav(
                ui,
                &mut self.datum_drawer_open,
                &mut self.datum_ribbon_layer,
                layer.parent(),
                &hdr,
                actions,
                &mut should_collapse,
            ),
            DeckHeaderAction::ReturnEarly
        ) {
            if should_collapse {
                self.collapse_dynamic_island();
            }
            return;
        }

        let mut next_layer: Option<DatumRibbonLayer> = None;
        let grids_snap = build_view.bim_bus.project.grids.clone();
        let levels_snap = build_view.bim_bus.project.levels.clone();
        let level_count = levels_snap.len();

        Self::render_ribbon_tray_frame(
            ui,
            theme,
            deck_w,
            106.0,
            ("layer2_datum_ribbon", &layer),
            |ui| match &layer {
                DatumRibbonLayer::Root => {
                    Self::ribbon_group(ui, theme, "3D & Add", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Grid,
                            if universal_canvas.show_3d_datum_overlay {
                                "Datum ON"
                            } else {
                                "3D Datum"
                            },
                            universal_canvas.show_3d_datum_overlay,
                            theme.accent_blue,
                            "Toggle 3D WebGPU structural grid bubbles & level elevation flags",
                        )
                        .clicked()
                        {
                            universal_canvas.show_3d_datum_overlay =
                                !universal_canvas.show_3d_datum_overlay;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Plus,
                            "+ Grid X",
                            false,
                            theme.accent_green,
                            "Append vertical X-axis structural grid (+5.0 m beyond max X)",
                        )
                        .clicked()
                        {
                            let (_, max_x, min_y, max_y) =
                                compute_datum_bounds(&build_view.bim_bus.project);
                            let next_x = ((max_x / 1000.0).ceil() * 1000.0) + 5000.0;
                            let lbl = format!("{}", build_view.bim_bus.project.grids.len() + 1);
                            if let Ok(msg) = build_view.bim_bus.execute(BimCommand::AddGridLine {
                                label: lbl,
                                start: P2(next_x, min_y - 1500.0),
                                end: P2(next_x, max_y + 1500.0),
                            }) {
                                universal_canvas.show_3d_datum_overlay = true;
                                actions.sync_fem_and_earth = true;
                                self.push_trace(msg, true);
                            }
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Plus,
                            "+ Grid Y",
                            false,
                            theme.accent_green,
                            "Append horizontal Y-axis structural grid (+5.0 m beyond max Y)",
                        )
                        .clicked()
                        {
                            let (min_x, max_x, _, max_y) =
                                compute_datum_bounds(&build_view.bim_bus.project);
                            let next_y = ((max_y / 1000.0).ceil() * 1000.0) + 5000.0;
                            let ch =
                                (b'A' + (build_view.bim_bus.project.grids.len() % 26) as u8) as char;
                            if let Ok(msg) = build_view.bim_bus.execute(BimCommand::AddGridLine {
                                label: ch.to_string(),
                                start: P2(min_x - 1500.0, next_y),
                                end: P2(max_x + 1500.0, next_y),
                            }) {
                                universal_canvas.show_3d_datum_overlay = true;
                                actions.sync_fem_and_earth = true;
                                self.push_trace(msg, true);
                            }
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Building,
                            "+ Story",
                            false,
                            theme.accent_orange,
                            "Add upper level story (+3.50 m above top floor)",
                        )
                        .clicked()
                            && self.add_story_above_top(build_view).is_ok()
                        {
                            universal_canvas.show_3d_datum_overlay = true;
                            actions.sync_fem_and_earth = true;
                        }
                    });

                    Self::ribbon_group(ui, theme, "Manage", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Grid,
                            &format!("Grids ({})", grids_snap.len()),
                            false,
                            theme.accent_blue,
                            "Open Layer 3: Inspect, move or delete structural grid axes",
                        )
                        .clicked()
                        {
                            next_layer = Some(DatumRibbonLayer::Grids);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Layers,
                            &format!("Levels ({})", levels_snap.len()),
                            false,
                            theme.accent_orange,
                            "Open Layer 3: Parametric story elevation handles",
                        )
                        .clicked()
                        {
                            next_layer = Some(DatumRibbonLayer::Levels);
                        }
                    });

                    Self::ribbon_group(ui, theme, "Active Level", |ui| {
                        let idx = self.active_story_idx.min(level_count.saturating_sub(1));
                        let active_lvl = levels_snap.get(idx);
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    if let Some(lvl) = active_lvl {
                                        ui.label(
                                            RichText::new(format!(
                                                "L{} · {}",
                                                idx,
                                                truncate_ribbon_text(&lvl.name, 12)
                                            ))
                                            .size(9.1)
                                            .strong()
                                            .color(theme.accent_orange),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "Elev {:+.2} m",
                                                lvl.elevation_mm * 1e-3
                                            ))
                                            .size(8.6)
                                            .monospace()
                                            .color(theme.text_primary),
                                        );
                                    } else {
                                        ui.label(
                                            RichText::new("No active levels")
                                                .size(9.0)
                                                .color(theme.text_muted),
                                        );
                                    }
                                });
                            });
                        if level_count > 1 {
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::ChevronDown,
                                "Prev Lvl",
                                false,
                                theme.accent_blue,
                                "Step down to lower story level",
                            )
                            .clicked()
                            {
                                let next_idx = idx.saturating_sub(1);
                                self.active_story_idx = next_idx;
                                universal_canvas.active_datum_story_idx = next_idx;
                            }
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::ChevronUp,
                                "Next Lvl",
                                false,
                                theme.accent_blue,
                                "Step up to upper story level",
                            )
                            .clicked()
                            {
                                let next_idx = (idx + 1).min(level_count - 1);
                                self.active_story_idx = next_idx;
                                universal_canvas.active_datum_story_idx = next_idx;
                            }
                        }
                    });
                }
                DatumRibbonLayer::Grids => {
                    Self::ribbon_group(ui, theme, "Add", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Plus,
                            "+ Grid X",
                            false,
                            theme.accent_green,
                            "Append vertical X-axis structural grid (+5.0 m)",
                        )
                        .clicked()
                        {
                            let (_, max_x, min_y, max_y) =
                                compute_datum_bounds(&build_view.bim_bus.project);
                            let next_x = ((max_x / 1000.0).ceil() * 1000.0) + 5000.0;
                            let lbl = format!("{}", build_view.bim_bus.project.grids.len() + 1);
                            if let Ok(msg) = build_view.bim_bus.execute(BimCommand::AddGridLine {
                                label: lbl,
                                start: P2(next_x, min_y - 1500.0),
                                end: P2(next_x, max_y + 1500.0),
                            }) {
                                universal_canvas.show_3d_datum_overlay = true;
                                actions.sync_fem_and_earth = true;
                                self.push_trace(msg, true);
                            }
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Plus,
                            "+ Grid Y",
                            false,
                            theme.accent_green,
                            "Append horizontal Y-axis structural grid (+5.0 m)",
                        )
                        .clicked()
                        {
                            let (min_x, max_x, _, max_y) =
                                compute_datum_bounds(&build_view.bim_bus.project);
                            let next_y = ((max_y / 1000.0).ceil() * 1000.0) + 5000.0;
                            let ch =
                                (b'A' + (build_view.bim_bus.project.grids.len() % 26) as u8) as char;
                            if let Ok(msg) = build_view.bim_bus.execute(BimCommand::AddGridLine {
                                label: ch.to_string(),
                                start: P2(min_x - 1500.0, next_y),
                                end: P2(max_x + 1500.0, next_y),
                            }) {
                                universal_canvas.show_3d_datum_overlay = true;
                                actions.sync_fem_and_earth = true;
                                self.push_trace(msg, true);
                            }
                        }
                    });
                    Self::ribbon_group(ui, theme, "Grid Axes", |ui| {
                        if grids_snap.is_empty() {
                            ui.label(
                                RichText::new("No structural grids yet.")
                                    .size(9.0)
                                    .color(theme.text_muted),
                            );
                        } else {
                            for g in &grids_snap {
                                let is_vert =
                                    (g.end.0 - g.start.0).abs() <= (g.end.1 - g.start.1).abs();
                                let coord_m = if is_vert {
                                    0.5 * (g.start.0 + g.end.0) * 1e-3
                                } else {
                                    0.5 * (g.start.1 + g.end.1) * 1e-3
                                };
                                let axis_tag = if is_vert { "X" } else { "Y" };
                                if Self::ribbon_tool_tile(
                                    ui,
                                    theme,
                                    AppIcon::Grid,
                                    &format!("[{}]", truncate_ribbon_text(&g.label, 6)),
                                    false,
                                    theme.accent_blue,
                                    &format!(
                                        "Grid [{}] ({axis_tag}={coord_m:+.2} m) — Open Layer 4 handle",
                                        g.label
                                    ),
                                )
                                .clicked()
                                {
                                    next_layer = Some(DatumRibbonLayer::GridDetail(g.id));
                                }
                            }
                        }
                    });
                }
                DatumRibbonLayer::GridDetail(grid_id) => {
                    if let Some(g) = grids_snap.iter().find(|g| g.id == *grid_id) {
                        let is_vert = (g.end.0 - g.start.0).abs() <= (g.end.1 - g.start.1).abs();
                        let coord_m = if is_vert {
                            0.5 * (g.start.0 + g.end.0) * 1e-3
                        } else {
                            0.5 * (g.start.1 + g.end.1) * 1e-3
                        };
                        let axis_tag = if is_vert { "X" } else { "Y" };
                        Self::ribbon_group(ui, theme, "Axis", |ui| {
                            theme
                                .glass_subpill_frame(7, Margin::symmetric(8, 4))
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 2.0;
                                        ui.label(
                                            RichText::new(format!("Grid [{}]", g.label))
                                                .size(9.4)
                                                .strong()
                                                .color(theme.accent_blue),
                                        );
                                        ui.label(
                                            RichText::new(format!("{axis_tag} = {coord_m:+.2} m"))
                                                .size(8.8)
                                                .monospace()
                                                .color(theme.text_primary),
                                        );
                                    });
                                });
                        });
                        Self::ribbon_group(ui, theme, "Move / Delete", |ui| {
                            for (lbl, delta_mm) in [("-0.5m", -500.0_f64), ("+0.5m", 500.0)] {
                                if Self::ribbon_tool_tile(
                                    ui,
                                    theme,
                                    AppIcon::SlidersPanel,
                                    lbl,
                                    false,
                                    theme.accent_blue,
                                    "Shift grid line and sync aligned structural elements",
                                )
                                .clicked()
                                {
                                    if let Ok(msg) =
                                        build_view.bim_bus.execute(BimCommand::MoveGridLine {
                                            grid_id: g.id,
                                            delta_mm,
                                            sync_hosted_elements: true,
                                        })
                                    {
                                        actions.sync_fem_and_earth = true;
                                        self.push_trace(msg, true);
                                    }
                                }
                            }
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Trash,
                                "Delete",
                                false,
                                theme.accent_red,
                                "Delete structural grid line",
                            )
                            .clicked()
                            {
                                if let Ok(msg) =
                                    build_view.bim_bus.execute(BimCommand::DeleteGridLine {
                                        grid_id: g.id,
                                    })
                                {
                                    actions.sync_fem_and_earth = true;
                                    self.push_trace(msg, true);
                                    next_layer = Some(DatumRibbonLayer::Grids);
                                }
                            }
                        });
                    } else {
                        next_layer = Some(DatumRibbonLayer::Grids);
                    }
                }
                DatumRibbonLayer::Levels => {
                    Self::ribbon_group(ui, theme, "Add", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Plus,
                            "+ Story",
                            false,
                            theme.accent_orange,
                            "Add upper level story (+3.50 m above top floor)",
                        )
                        .clicked()
                            && self.add_story_above_top(build_view).is_ok()
                        {
                            universal_canvas.show_3d_datum_overlay = true;
                            actions.sync_fem_and_earth = true;
                        }
                    });
                    Self::ribbon_group(ui, theme, "Storeys", |ui| {
                        for (idx, lvl) in levels_snap.iter().enumerate().rev() {
                            let is_active = idx == self.active_story_idx;
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Layers,
                                &format!("L{idx}"),
                                is_active,
                                theme.accent_orange,
                                &format!(
                                    "L{idx}: {:+.2} m ({}) — Open Layer 4 elevation handle",
                                    lvl.elevation_mm * 1e-3,
                                    lvl.name
                                ),
                            )
                            .clicked()
                            {
                                next_layer = Some(DatumRibbonLayer::LevelDetail(lvl.id));
                            }
                        }
                    });
                }
                DatumRibbonLayer::LevelDetail(level_id) => {
                    if let Some((idx, lvl)) =
                        levels_snap.iter().enumerate().find(|(_, l)| l.id == *level_id)
                    {
                        let is_active = idx == self.active_story_idx;
                        Self::ribbon_group(ui, theme, "Active", |ui| {
                            theme
                                .glass_subpill_frame(7, Margin::symmetric(8, 4))
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 2.0;
                                        ui.label(
                                            RichText::new(format!(
                                                "L{idx} · {}",
                                                truncate_ribbon_text(&lvl.name, 11)
                                            ))
                                            .size(9.2)
                                            .strong()
                                            .color(if is_active {
                                                theme.accent_orange
                                            } else {
                                                theme.text_primary
                                            }),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "Z = {:+.2} m",
                                                lvl.elevation_mm * 1e-3
                                            ))
                                            .size(8.6)
                                            .monospace()
                                            .color(theme.text_secondary),
                                        );
                                    });
                                });
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::CheckCircle,
                                if is_active { "Active" } else { "Set Active" },
                                is_active,
                                theme.accent_orange,
                                "Set active datum story level",
                            )
                            .clicked()
                            {
                                self.active_story_idx = idx;
                                universal_canvas.active_datum_story_idx = idx;
                            }
                        });
                        Self::ribbon_group(ui, theme, "Shift Elevation (Cascade)", |ui| {
                            for (lbl, dz_mm) in [
                                ("-0.5m", -500.0_f64),
                                ("-0.25m", -250.0),
                                ("+0.25m", 250.0),
                                ("+0.5m", 500.0),
                            ] {
                                if Self::ribbon_tool_tile(
                                    ui,
                                    theme,
                                    AppIcon::SlidersPanel,
                                    lbl,
                                    false,
                                    theme.accent_blue,
                                    "Shift level elevation and cascade upper stories",
                                )
                                .clicked()
                                {
                                    if let Ok(msg) = build_view.bim_bus.execute(
                                        BimCommand::ShiftLevelStoryHeight {
                                            level_id: lvl.id,
                                            new_elevation_mm: lvl.elevation_mm + dz_mm,
                                            cascade_upper_levels: true,
                                        },
                                    ) {
                                        actions.sync_fem_and_earth = true;
                                        self.push_trace(msg, true);
                                    }
                                }
                            }
                        });
                    } else {
                        next_layer = Some(DatumRibbonLayer::Levels);
                    }
                }
            },
        );

        if let Some(nl) = next_layer {
            self.datum_ribbon_layer = nl;
        }
    }

    // -------------------------------------------------------------------------
    // 4. RC Shear Wall & SBE Studio Ribbon Deck (Layer 2 -> Layer 3)
    // -------------------------------------------------------------------------

    /// Renders Special RC Shear Wall, SBE & Diagonal Coupling Beam Studio
    /// as a fixed-height (`106.0px`) multi-layer horizontal-slide Dynamic Island Ribbon Deck.
    pub(super) fn render_shear_wall_ribbon_deck(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        actions: &mut SpatialHudActions,
        cap_w: f32,
    ) {
        let deck_w = cap_w.max(165.0);
        let layer = self.shear_wall_ribbon_layer.clone();
        let hdr = Self::render_ribbon_deck_row_a_header(
            ui,
            theme,
            deck_w,
            layer.header_icon(),
            &layer.breadcrumb_title(),
            "Return to previous Shear Wall layer or main Toolbox (Esc)",
            "Close RC Shear Wall & SBE Studio (Esc)",
            false,
        );
        let mut should_collapse = false;
        if matches!(
            handle_studio_header_nav(
                ui,
                &mut self.shear_wall_drawer_open,
                &mut self.shear_wall_ribbon_layer,
                layer.parent(),
                &hdr,
                actions,
                &mut should_collapse,
            ),
            DeckHeaderAction::ReturnEarly
        ) {
            if should_collapse {
                self.collapse_dynamic_island();
            }
            return;
        }

        let mut next_layer: Option<ShearWallRibbonLayer> = None;

        Self::render_ribbon_tray_frame(
            ui,
            theme,
            deck_w,
            106.0,
            ("layer2_shear_wall_ribbon", &layer),
            |ui| match &layer {
                ShearWallRibbonLayer::Root => {
                    Self::ribbon_group(ui, theme, "3D & Export", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Layers,
                            if universal_canvas.shear_wall_overlay_visible {
                                "SBE 3D: ON"
                            } else {
                                "SBE 3D"
                            },
                            universal_canvas.shear_wall_overlay_visible,
                            theme.accent_blue,
                            "Toggle 3D Pure WebGPU Shear Wall SBE zones & X-Cage coupling beams",
                        )
                        .clicked()
                        {
                            actions.toggle_shear_wall_3d = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Document,
                            ".ifcx",
                            false,
                            theme.accent_blue,
                            "Export eigengraph::analysis::shear_wall_sbe IFCX",
                        )
                        .clicked()
                        {
                            actions.export_shear_wall_ifcx = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Printer,
                            "S-108",
                            false,
                            theme.accent_green,
                            "Export A3 Sheet S-108 Shear Wall & SBE Annex SVG",
                        )
                        .clicked()
                        {
                            actions.export_shear_wall_svg = true;
                        }
                    });

                    Self::ribbon_group(ui, theme, "Concrete & X-Bar", |ui| {
                        for (fc, lbl) in [(30.0_f64, "fc 30"), (35.0, "fc 35"), (45.0, "fc 45")] {
                            let active =
                                (universal_canvas.shear_wall_studio_config.fc_mpa - fc).abs() < 1.5;
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Cube3D,
                                lbl,
                                active,
                                theme.accent_blue,
                                "Concrete cylinder strength f'c (MPa)",
                            )
                            .clicked()
                            {
                                universal_canvas.shear_wall_studio_config.fc_mpa = fc;
                                actions.run_shear_wall_studio = true;
                            }
                        }
                        for (dia, lbl) in [(22.0_f64, "X-D22"), (25.0, "X-D25"), (29.0, "X-D29")] {
                            let active =
                                (universal_canvas.shear_wall_studio_config.cb_diag_bar_dia_mm
                                    - dia)
                                    .abs()
                                    < 1.0;
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Rebar,
                                lbl,
                                active,
                                theme.accent_orange,
                                "Coupling beam diagonal bar diameter",
                            )
                            .clicked()
                            {
                                universal_canvas.shear_wall_studio_config.cb_diag_bar_dia_mm =
                                    dia;
                                actions.run_shear_wall_studio = true;
                            }
                        }
                    });

                    Self::ribbon_group(ui, theme, "Studio Views", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::SlidersPanel,
                            "Geometry",
                            false,
                            theme.accent_blue,
                            "Open Layer 3: Web tw, Drift & Coupling Beam span sliders",
                        )
                        .clicked()
                        {
                            next_layer = Some(ShearWallRibbonLayer::GeometrySliders);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Layers,
                            "Pier & SBE",
                            false,
                            theme.accent_blue,
                            "Open Layer 3: SBE confinement schematic & pier flexure/shear",
                        )
                        .clicked()
                        {
                            self.shear_wall_drawer_tab = 0;
                            next_layer = Some(ShearWallRibbonLayer::PierAndSbe);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Shield,
                            "Coupling",
                            false,
                            theme.accent_green,
                            "Open Layer 3: Coupling Beam X-Cage & ACI 318/SNI 2847 audit",
                        )
                        .clicked()
                        {
                            self.shear_wall_drawer_tab = 1;
                            next_layer = Some(ShearWallRibbonLayer::CouplingAndAudit);
                        }
                    });

                    Self::ribbon_group(ui, theme, "Summary", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    if let Some(ref studio) = universal_canvas.last_shear_wall_report
                                    {
                                        let r = &studio.report;
                                        let be = &r.boundary_element;
                                        let sh = &r.in_plane_shear;
                                        let cb = &r.coupling_beam;
                                        let col = if be.is_confinement_adequate
                                            && sh.is_shear_adequate
                                            && cb.is_coupling_adequate
                                        {
                                            theme.accent_green
                                        } else {
                                            theme.accent_orange
                                        };
                                        ui.label(
                                            RichText::new(format!(
                                                "SBE {} · c={:.0}/{:.0}mm",
                                                if be.is_sbe_required { "REQ" } else { "OPT" },
                                                be.neutral_axis_c_mm,
                                                be.c_limit_mm,
                                            ))
                                            .size(8.9)
                                            .strong()
                                            .color(col),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "Flex {:.2} · Shear {:.2} · CB {:.2}",
                                                r.flexure_dcr, sh.shear_dcr, cb.coupling_dcr
                                            ))
                                            .size(8.3)
                                            .monospace()
                                            .color(theme.text_primary),
                                        );
                                    } else {
                                        ui.label(
                                            RichText::new("Evaluating Shear Wall...")
                                                .size(9.0)
                                                .color(theme.text_muted),
                                        );
                                    }
                                });
                            });
                    });
                }
                ShearWallRibbonLayer::GeometrySliders => {
                    Self::ribbon_group(ui, theme, "Wall & Coupling Parameters", |ui| {
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 4.0;
                            ui.horizontal(|ui| {
                                let mut tw =
                                    universal_canvas.shear_wall_studio_config.wall_thickness_mm;
                                ui.label(
                                    RichText::new("Web tw (mm):")
                                        .size(9.0)
                                        .color(theme.text_muted),
                                );
                                if ui
                                    .add(
                                        DragValue::new(&mut tw)
                                            .range(250.0..=600.0)
                                            .speed(10.0),
                                    )
                                    .changed()
                                {
                                    universal_canvas.shear_wall_studio_config.wall_thickness_mm =
                                        tw;
                                    actions.run_shear_wall_studio = true;
                                }
                                let mut drift_pct =
                                    universal_canvas.shear_wall_studio_config.design_drift_ratio
                                        * 100.0;
                                ui.label(
                                    RichText::new("Drift (%):").size(9.0).color(theme.text_muted),
                                );
                                if ui
                                    .add(
                                        DragValue::new(&mut drift_pct)
                                            .range(0.5..=2.5)
                                            .speed(0.05),
                                    )
                                    .changed()
                                {
                                    universal_canvas.shear_wall_studio_config.design_drift_ratio =
                                        drift_pct * 0.01;
                                    actions.run_shear_wall_studio = true;
                                }
                            });
                            ui.horizontal(|ui| {
                                let mut ln =
                                    universal_canvas.shear_wall_studio_config.cb_clear_span_m;
                                ui.label(
                                    RichText::new("CB ln (m):")
                                        .size(9.0)
                                        .color(theme.text_muted),
                                );
                                if ui
                                    .add(DragValue::new(&mut ln).range(1.0..=3.2).speed(0.05))
                                    .changed()
                                {
                                    universal_canvas.shear_wall_studio_config.cb_clear_span_m = ln;
                                    actions.run_shear_wall_studio = true;
                                }
                            });
                        });
                    });
                    Self::ribbon_group(ui, theme, "Recalculate", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Bolt,
                            "Run Audit",
                            false,
                            theme.accent_green,
                            "Recompute Shear Wall & Coupling Beam capacity",
                        )
                        .clicked()
                        {
                            actions.run_shear_wall_studio = true;
                        }
                    });
                }
                ShearWallRibbonLayer::PierAndSbe => {
                    if let Some(ref studio) = universal_canvas.last_shear_wall_report {
                        let r = &studio.report;
                        let be = &r.boundary_element;
                        let sh = &r.in_plane_shear;
                        Self::ribbon_group(ui, theme, "SBE Section", |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                let (rect, _) = ui.allocate_exact_size(
                                    Vec2::new(118.0, 48.0),
                                    egui::Sense::hover(),
                                );
                                let p = ui.painter_at(rect);
                                p.rect_filled(rect, 5.0, theme.chart_surface_fill());
                                let w_rect = Rect::from_min_size(
                                    Pos2::new(rect.left() + 8.0, rect.top() + 10.0),
                                    Vec2::new((rect.width() - 16.0).max(30.0), 28.0),
                                );
                                p.rect_filled(w_rect, 2.0, Color32::from_rgb(71, 85, 105));
                                let sbe_w = (w_rect.width()
                                    * ((be.provided_length_be_mm
                                        / r.geometry.length_lw_mm.max(500.0))
                                    .clamp(0.12, 0.34)
                                        as f32))
                                    .max(10.0);
                                let sbe_c = if be.is_confinement_adequate {
                                    theme.accent_green
                                } else {
                                    theme.accent_red
                                };
                                p.rect_filled(
                                    Rect::from_min_size(w_rect.min, Vec2::new(sbe_w, 28.0)),
                                    2.0,
                                    sbe_c,
                                );
                                p.rect_filled(
                                    Rect::from_min_size(
                                        Pos2::new(w_rect.right() - sbe_w, w_rect.top()),
                                        Vec2::new(sbe_w, 28.0),
                                    ),
                                    2.0,
                                    sbe_c,
                                );
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    ui.label(
                                        RichText::new(format!(
                                            "SBE {} · c={:.0} vs {:.0}mm",
                                            if be.is_sbe_required { "REQUIRED" } else { "OPTIONAL" },
                                            be.neutral_axis_c_mm,
                                            be.c_limit_mm,
                                        ))
                                        .size(8.7)
                                        .strong()
                                        .color(if be.is_confinement_adequate {
                                            theme.accent_green
                                        } else {
                                            theme.accent_red
                                        }),
                                    );
                                    ui.label(
                                        RichText::new(format!(
                                            "bE={:.0}mm @ s={:.0}mm",
                                            be.provided_length_be_mm, be.provided_tie_spacing_s_mm,
                                        ))
                                        .size(8.3)
                                        .monospace()
                                        .color(theme.text_primary),
                                    );
                                });
                            });
                        });
                        Self::ribbon_group(ui, theme, "Flexure & Shear", |ui| {
                            theme
                                .glass_subpill_frame(7, Margin::symmetric(8, 4))
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 2.0;
                                        ui.label(
                                            RichText::new(format!(
                                                "Mu={:.0}/{:.0} kNm (DCR={:.2}) · 2xCurtain: {}",
                                                r.demands.mu_knm,
                                                r.flexure_phi_mn_knm,
                                                r.flexure_dcr,
                                                if sh.is_double_curtain_required {
                                                    "YES"
                                                } else {
                                                    "NO"
                                                },
                                            ))
                                            .size(8.5)
                                            .monospace()
                                            .color(theme.accent_blue),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "Vu={:.0}/{:.0} kN (DCR={:.2}) · Ash/s={:.2}/{:.2}",
                                                sh.factored_shear_vu_kn,
                                                sh.phi_vn_kn,
                                                sh.shear_dcr,
                                                be.provided_ash_over_s_mm2_per_mm,
                                                be.req_ash_over_s_mm2_per_mm,
                                            ))
                                            .size(8.3)
                                            .monospace()
                                            .color(if sh.is_shear_adequate {
                                                theme.accent_green
                                            } else {
                                                theme.accent_red
                                            }),
                                        );
                                    });
                                });
                        });
                    } else {
                        Self::ribbon_group(ui, theme, "Status", |ui| {
                            ui.label(
                                RichText::new("Evaluating Special RC Shear Wall Studio...")
                                    .size(9.0)
                                    .color(theme.text_muted),
                            );
                        });
                    }
                }
                ShearWallRibbonLayer::CouplingAndAudit => {
                    if let Some(ref studio) = universal_canvas.last_shear_wall_report {
                        let r = &studio.report;
                        let be = &r.boundary_element;
                        let sh = &r.in_plane_shear;
                        let cb = &r.coupling_beam;
                        Self::ribbon_group(ui, theme, "X-Cage", |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                let (rect, _) = ui.allocate_exact_size(
                                    Vec2::new(108.0, 48.0),
                                    egui::Sense::hover(),
                                );
                                let p = ui.painter_at(rect);
                                p.rect_filled(rect, 5.0, theme.chart_surface_fill());
                                let bx = rect.left() + 10.0;
                                let by = rect.top() + 8.0;
                                let bw = (rect.width() - 20.0).max(30.0);
                                let bh = 32.0;
                                p.rect_stroke(
                                    Rect::from_min_size(Pos2::new(bx, by), Vec2::new(bw, bh)),
                                    2.0,
                                    Stroke::new(1.3, theme.text_secondary),
                                    egui::StrokeKind::Inside,
                                );
                                p.line_segment(
                                    [Pos2::new(bx, by), Pos2::new(bx + bw, by + bh)],
                                    Stroke::new(2.0, theme.accent_blue),
                                );
                                p.line_segment(
                                    [Pos2::new(bx, by + bh), Pos2::new(bx + bw, by)],
                                    Stroke::new(2.0, theme.accent_green),
                                );
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    ui.label(
                                        RichText::new(format!(
                                            "ln/h={:.2} · α={:.1}°",
                                            cb.aspect_ratio_ln_over_h, cb.diagonal_angle_deg
                                        ))
                                        .size(8.6)
                                        .monospace()
                                        .color(theme.text_primary),
                                    );
                                    ui.label(
                                        RichText::new(format!(
                                            "{} D{:.0}mm · DCR={:.2}",
                                            cb.num_bars_per_diagonal,
                                            cb.bar_dia_mm,
                                            cb.coupling_dcr
                                        ))
                                        .size(8.4)
                                        .monospace()
                                        .color(if cb.is_coupling_adequate {
                                            theme.accent_blue
                                        } else {
                                            theme.accent_red
                                        }),
                                    );
                                });
                            });
                        });
                        Self::ribbon_group(ui, theme, "ACI 318 / SNI 2847", |ui| {
                            theme
                                .glass_subpill_frame(7, Margin::symmetric(8, 4))
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 1.5;
                                        ui.horizontal(|ui| {
                                            for (nm, ok, dcr) in [
                                                ("Flex", r.is_flexure_adequate, r.flexure_dcr),
                                                ("Shear", sh.is_shear_adequate, sh.shear_dcr),
                                            ] {
                                                ui.label(
                                                    RichText::new(format!(
                                                        "[{}] {} {:.2}",
                                                        if ok { "PASS" } else { "FAIL" },
                                                        nm,
                                                        dcr
                                                    ))
                                                    .size(8.3)
                                                    .monospace()
                                                    .color(if ok {
                                                        theme.accent_green
                                                    } else {
                                                        theme.accent_red
                                                    }),
                                                );
                                            }
                                        });
                                        ui.horizontal(|ui| {
                                            for (nm, ok, dcr) in [
                                                ("SBE", be.is_confinement_adequate, be.dcr_confinement),
                                                ("X-Cage", cb.is_coupling_adequate, cb.coupling_dcr),
                                            ] {
                                                ui.label(
                                                    RichText::new(format!(
                                                        "[{}] {} {:.2}",
                                                        if ok { "PASS" } else { "FAIL" },
                                                        nm,
                                                        dcr
                                                    ))
                                                    .size(8.3)
                                                    .monospace()
                                                    .color(if ok {
                                                        theme.accent_green
                                                    } else {
                                                        theme.accent_red
                                                    }),
                                                );
                                            }
                                        });
                                    });
                                });
                        });
                    } else {
                        Self::ribbon_group(ui, theme, "Status", |ui| {
                            ui.label(
                                RichText::new("Evaluating Special RC Shear Wall Studio...")
                                    .size(9.0)
                                    .color(theme.text_muted),
                            );
                        });
                    }
                }
            },
        );

        if let Some(nl) = next_layer {
            self.shear_wall_ribbon_layer = nl;
        }
    }

    // -------------------------------------------------------------------------
    // 5. Deep Foundation & Winkler Studio Ribbon Deck (Layer 2 -> Layer 3)
    // -------------------------------------------------------------------------

    /// Renders Deep Foundation Pile Group, Winkler Springs & Punching Shear Studio
    /// as a fixed-height (`106.0px`) multi-layer horizontal-slide Dynamic Island Ribbon Deck.
    pub(super) fn render_foundation_ribbon_deck(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        actions: &mut SpatialHudActions,
        cap_w: f32,
    ) {
        let deck_w = cap_w.max(165.0);
        let layer = self.foundation_ribbon_layer.clone();
        let hdr = Self::render_ribbon_deck_row_a_header(
            ui,
            theme,
            deck_w,
            layer.header_icon(),
            &layer.breadcrumb_title(),
            "Return to previous Deep Foundation layer or main Toolbox (Esc)",
            "Close Deep Foundation & Winkler Studio (Esc)",
            false,
        );
        let mut should_collapse = false;
        if matches!(
            handle_studio_header_nav(
                ui,
                &mut self.foundation_drawer_open,
                &mut self.foundation_ribbon_layer,
                layer.parent(),
                &hdr,
                actions,
                &mut should_collapse,
            ),
            DeckHeaderAction::ReturnEarly
        ) {
            if should_collapse {
                self.collapse_dynamic_island();
            }
            return;
        }

        let mut next_layer: Option<FoundationRibbonLayer> = None;

        Self::render_ribbon_tray_frame(
            ui,
            theme,
            deck_w,
            106.0,
            ("layer2_foundation_ribbon", &layer),
            |ui| match &layer {
                FoundationRibbonLayer::Root => {
                    Self::ribbon_group(ui, theme, "Run & Export", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Bolt,
                            "Run Piles",
                            true,
                            theme.accent_green,
                            "Evaluate Converse-Labarre pile group, Winkler springs & punching shear",
                        )
                        .clicked()
                        {
                            actions.run_foundation_studio = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Layers,
                            if universal_canvas.foundation_overlay_visible {
                                "3D Piles: ON"
                            } else {
                                "3D Piles"
                            },
                            universal_canvas.foundation_overlay_visible,
                            theme.accent_blue,
                            "Toggle 3D Pure WebGPU deep pile caps, shafts & Winkler springs",
                        )
                        .clicked()
                        {
                            actions.toggle_foundation_3d = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Document,
                            ".ifcx",
                            false,
                            theme.accent_orange,
                            "Export non-destructive eigengraph::analysis::deep_foundation IFCX",
                        )
                        .clicked()
                        {
                            actions.export_foundation_ifcx = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Printer,
                            "S-113",
                            false,
                            theme.accent_blue,
                            "Export A3 Pure-Vector Sheet S-113 Deep Foundation Annex SVG",
                        )
                        .clicked()
                        {
                            actions.export_foundation_svg = true;
                        }
                    });

                    Self::ribbon_group(ui, theme, "Soil & Grid", |ui| {
                        for (st, lbl) in [
                            (SoilType::SoftClay, "Soft Clay"),
                            (SoilType::MediumSand, "Med Sand"),
                            (SoilType::DenseSand, "Dense Sand"),
                            (SoilType::Bedrock, "Bedrock"),
                        ] {
                            let active = universal_canvas.foundation_studio_config.soil_type == st;
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Mountain,
                                lbl,
                                active,
                                theme.accent_orange,
                                "Select bearing soil stratum",
                            )
                            .clicked()
                            {
                                universal_canvas.foundation_studio_config.soil_type = st;
                                actions.run_foundation_studio = true;
                            }
                        }
                        for (nx, ny, lbl) in [(2usize, 2usize, "2x2"), (3, 3, "3x3"), (4, 4, "4x4")]
                        {
                            let cfg = &universal_canvas.foundation_studio_config;
                            let active = cfg.piles_x == nx && cfg.piles_y == ny;
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Grid,
                                lbl,
                                active,
                                theme.accent_blue,
                                "Select pile group grid",
                            )
                            .clicked()
                            {
                                universal_canvas.foundation_studio_config.piles_x = nx;
                                universal_canvas.foundation_studio_config.piles_y = ny;
                                actions.run_foundation_studio = true;
                            }
                        }
                    });

                    Self::ribbon_group(ui, theme, "Studio Views", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::SlidersPanel,
                            "Sizing",
                            false,
                            theme.accent_blue,
                            "Open Layer 3: Pile geometry, cap thickness & column loads",
                        )
                        .clicked()
                        {
                            next_layer = Some(FoundationRibbonLayer::SizingAndLoads);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Layers,
                            "Pile Group",
                            false,
                            theme.accent_green,
                            "Open Layer 3: Converse-Labarre efficiency & building take-off",
                        )
                        .clicked()
                        {
                            self.foundation_drawer_tab = 0;
                            next_layer = Some(FoundationRibbonLayer::PileGroup);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Pulse,
                            "Winkler b0",
                            false,
                            theme.accent_orange,
                            "Open Layer 3: Winkler SSI springs & ACI 318 punching shear",
                        )
                        .clicked()
                        {
                            self.foundation_drawer_tab = 1;
                            next_layer = Some(FoundationRibbonLayer::WinklerAndPunching);
                        }
                    });

                    Self::ribbon_group(ui, theme, "Summary", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    if let Some(ref studio) =
                                        universal_canvas.last_foundation_report
                                    {
                                        let pg = &studio.pile_group;
                                        let col = if studio.is_overall_compliant {
                                            theme.accent_green
                                        } else {
                                            theme.accent_red
                                        };
                                        ui.label(
                                            RichText::new(format!(
                                                "{} · Eg={:.3} · DCR {:.3}",
                                                if studio.is_overall_compliant {
                                                    "PASS"
                                                } else {
                                                    "REVIEW"
                                                },
                                                pg.converse_labarre_efficiency,
                                                pg.governing_dcr,
                                            ))
                                            .size(8.9)
                                            .strong()
                                            .color(col),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "{} Caps / {} Piles · {:.1} m3",
                                                studio.caps_3d.len(),
                                                studio.total_piles_building,
                                                studio.total_concrete_m3,
                                            ))
                                            .size(8.3)
                                            .monospace()
                                            .color(theme.text_secondary),
                                        );
                                    } else {
                                        ui.label(
                                            RichText::new("Click 'Run Piles' to evaluate")
                                                .size(8.9)
                                                .color(theme.text_muted),
                                        );
                                    }
                                });
                            });
                    });
                }
                FoundationRibbonLayer::SizingAndLoads => {
                    let cfg = &mut universal_canvas.foundation_studio_config;
                    let mut changed = false;
                    Self::ribbon_group(ui, theme, "Pile Geometry", |ui| {
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 4.0;
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new("Dia (m):").size(9.0).color(theme.text_muted),
                                );
                                changed |= ui
                                    .add(
                                        DragValue::new(&mut cfg.pile_diameter_m)
                                            .range(0.35..=1.80)
                                            .speed(0.05),
                                    )
                                    .changed();
                                ui.label(
                                    RichText::new("Spacing (m):")
                                        .size(9.0)
                                        .color(theme.text_muted),
                                );
                                changed |= ui
                                    .add(
                                        DragValue::new(&mut cfg.pile_spacing_m)
                                            .range(1.20..=5.00)
                                            .speed(0.1),
                                    )
                                    .changed();
                            });
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new("Length (m):").size(9.0).color(theme.text_muted),
                                );
                                changed |= ui
                                    .add(
                                        DragValue::new(&mut cfg.pile_length_m)
                                            .range(6.0..=48.0)
                                            .speed(0.5),
                                    )
                                    .changed();
                                ui.label(
                                    RichText::new("Cap h (m):").size(9.0).color(theme.text_muted),
                                );
                                changed |= ui
                                    .add(
                                        DragValue::new(&mut cfg.cap_thickness_m)
                                            .range(0.60..=3.20)
                                            .speed(0.05),
                                    )
                                    .changed();
                            });
                        });
                    });
                    Self::ribbon_group(ui, theme, "Column Loads", |ui| {
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 4.0;
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new("Pu (kN):").size(9.0).color(theme.text_muted),
                                );
                                changed |= ui
                                    .add(
                                        DragValue::new(&mut cfg.column_pu_kn)
                                            .range(400.0..=24000.0)
                                            .speed(50.0),
                                    )
                                    .changed();
                            });
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new("Mux (kNm):")
                                        .size(9.0)
                                        .color(theme.text_muted),
                                );
                                changed |= ui
                                    .add(
                                        DragValue::new(&mut cfg.column_mux_knm)
                                            .range(0.0..=6000.0)
                                            .speed(25.0),
                                    )
                                    .changed();
                            });
                        });
                    });
                    if changed {
                        actions.run_foundation_studio = true;
                    }
                    Self::ribbon_group(ui, theme, "Evaluate", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Bolt,
                            "Run Piles",
                            false,
                            theme.accent_green,
                            "Run Deep Foundation & Winkler audit",
                        )
                        .clicked()
                        {
                            actions.run_foundation_studio = true;
                        }
                    });
                }
                FoundationRibbonLayer::PileGroup => {
                    if let Some(ref studio) = universal_canvas.last_foundation_report {
                        let pg = &studio.pile_group;
                        Self::ribbon_group(ui, theme, "Converse-Labarre", |ui| {
                            theme
                                .glass_subpill_frame(7, Margin::symmetric(8, 4))
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 2.0;
                                        ui.label(
                                            RichText::new(format!(
                                                "Eg={:.3} | {}x{} Cap {:.2}x{:.2}x{:.2}m",
                                                pg.converse_labarre_efficiency,
                                                pg.piles_count_x,
                                                pg.piles_count_y,
                                                pg.cap_width_m,
                                                pg.cap_length_m,
                                                pg.cap_thickness_m,
                                            ))
                                            .size(8.6)
                                            .monospace()
                                            .color(if pg.is_group_safe {
                                                theme.accent_green
                                            } else {
                                                theme.accent_red
                                            }),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "Max={:.0} kN | Min={:.0} kN | Gov DCR={:.3}",
                                                pg.max_pile_axial_load_kn,
                                                pg.min_pile_axial_load_kn,
                                                pg.governing_dcr,
                                            ))
                                            .size(8.4)
                                            .monospace()
                                            .color(theme.text_primary),
                                        );
                                    });
                                });
                        });
                        Self::ribbon_group(ui, theme, "Building Take-Off", |ui| {
                            theme
                                .glass_subpill_frame(7, Margin::symmetric(8, 4))
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 2.0;
                                        ui.label(
                                            RichText::new(format!(
                                                "Caps: {} | Total Piles: {}",
                                                studio.caps_3d.len(),
                                                studio.total_piles_building,
                                            ))
                                            .size(8.7)
                                            .strong()
                                            .color(theme.text_primary),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "Concrete: {:.1} m3 | {}",
                                                studio.total_concrete_m3,
                                                if studio.is_overall_compliant {
                                                    "PASS"
                                                } else {
                                                    "REVIEW"
                                                }
                                            ))
                                            .size(8.4)
                                            .monospace()
                                            .color(if studio.is_overall_compliant {
                                                theme.accent_green
                                            } else {
                                                theme.accent_red
                                            }),
                                        );
                                    });
                                });
                        });
                    } else {
                        Self::ribbon_group(ui, theme, "Status", |ui| {
                            ui.label(
                                RichText::new(
                                    "Click 'Run Piles' in Root to compute pile group distribution.",
                                )
                                .size(9.0)
                                .color(theme.text_muted),
                            );
                        });
                    }
                }
                FoundationRibbonLayer::WinklerAndPunching => {
                    if let Some(ref studio) = universal_canvas.last_foundation_report {
                        let ps = &studio.punching_shear;
                        let ssi = &studio.ssi_modal_shift;
                        Self::ribbon_group(ui, theme, "Winkler & SSI", |ui| {
                            theme
                                .glass_subpill_frame(7, Margin::symmetric(8, 4))
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 2.0;
                                        ui.label(
                                            RichText::new(format!(
                                                "Kz={:.1} MN/m | Kx={:.1} MN/m | Kry={:.1} MNm/rad",
                                                studio.winkler_springs.kz_trans_kn_m / 1000.0,
                                                studio.winkler_springs.kx_trans_kn_m / 1000.0,
                                                studio.winkler_springs.k_theta_y_knm_rad / 1000.0,
                                            ))
                                            .size(8.4)
                                            .monospace()
                                            .color(theme.accent_blue),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "SSI T={:.2}s->T~={:.2}s ({:.2}x) | Vb={:.0}% | Drift={:.2}x",
                                                ssi.fixed_base_period_t_s,
                                                ssi.flexible_ssi_period_t_tilde_s,
                                                ssi.period_lengthening_ratio,
                                                ssi.base_shear_reduction_ratio * 100.0,
                                                ssi.lateral_drift_amplification_ratio,
                                            ))
                                            .size(8.3)
                                            .monospace()
                                            .color(theme.text_secondary),
                                        );
                                    });
                                });
                        });
                        Self::ribbon_group(ui, theme, "ACI 318 Punching", |ui| {
                            theme
                                .glass_subpill_frame(7, Margin::symmetric(8, 4))
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 2.0;
                                        ui.label(
                                            RichText::new(format!(
                                                "bo={:.0} mm | {}",
                                                ps.critical_perimeter_bo_mm,
                                                if ps.is_punching_safe { "PASS" } else { "FAIL" },
                                            ))
                                            .size(8.8)
                                            .strong()
                                            .color(if ps.is_punching_safe {
                                                theme.accent_green
                                            } else {
                                                theme.accent_red
                                            }),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "vu={:.3} / φVc={:.3} MPa (DCR={:.3})",
                                                ps.punching_stress_vu_mpa,
                                                ps.concrete_capacity_phi_vc_mpa,
                                                ps.punching_dcr,
                                            ))
                                            .size(8.4)
                                            .monospace()
                                            .color(theme.text_primary),
                                        );
                                    });
                                });
                        });
                    } else {
                        Self::ribbon_group(ui, theme, "Status", |ui| {
                            ui.label(
                                RichText::new(
                                    "Click 'Run Piles' in Root to compute Winkler SSI & punching shear.",
                                )
                                .size(9.0)
                                .color(theme.text_muted),
                            );
                        });
                    }
                }
            },
        );

        if let Some(nl) = next_layer {
            self.foundation_ribbon_layer = nl;
        }
    }
}
