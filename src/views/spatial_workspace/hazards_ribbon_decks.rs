//! Pixel-identical fixed-height (`106.0px`) multi-layer horizontal-slide Ribbon Decks
//! for the 7 Dynamic Hazard, Digital Twin, Nonlinear & Resilience studios (Update 6/10 -> `v0.9.6`):
//! - Multi-Layer IFCX Visual Diff (`Layer 2 -> Layer 3`)
//! - District Portfolio Pareto Optimizer (`Layer 2 -> Layer 3`)
//! - Live Earthquake Replay & FEMA P-58 / GPU Monte Carlo (`Layer 2 -> Layer 3`)
//! - SHM Digital Twin & ATC-20 Watchdog (`Layer 2 -> Layer 3`)
//! - Evacuation & Emergency Lifelines (`Layer 2 -> Layer 3`)
//! - EigenFlow Non-Linear & 4-Pillar Fusion (`Layer 2 -> Layer 3`)
//! - Extreme Events (Blast UFC 3-340-02 & Fire ISO 834) (`Layer 2 -> Layer 3`)

use super::ribbon_decks::truncate_ribbon_text;
use super::studio_ribbon_decks::{handle_studio_header_nav, DeckHeaderAction};
use super::*;
use egui::{Color32, CornerRadius, DragValue, Margin, Pos2, RichText, Stroke, TextEdit, Ui, Vec2};

use crate::core::blast::{BurstType, ExplosiveType};
use crate::core::eigen_fusion::FusionGateDecision;
use crate::core::eigenflow::EigenFlowCascadeVerdict;
use crate::core::evacuation_routing::{EvacuationMode, RoadEdgeStatus};
use crate::core::extreme_events::ExtremeEventMode;
use crate::core::fire::{FireCurveKind, FireProtectionKind};
use crate::core::ground_motion_replay::{
    AsyncReplayJobPhase, GroundMotionReplayConfig, TriDirectionalMode,
};
use crate::core::ifcx::IfcxDiffKind;
use crate::core::pushover::LateralLoadPattern;
use crate::core::shm_twin::Atc20Placard;
use crate::core::shm_watchdog::{WatchdogAlertLevel, WatchdogSimMode};
use crate::icons::AppIcon;
use crate::theme::MacTheme;
use crate::views::{BuildView, UniversalCanvasState};

impl SpatialWorkspaceState {
    // -------------------------------------------------------------------------
    // 1. Multi-Layer IFCX Visual Diff Ribbon Deck (Layer 2 -> Layer 3)
    // -------------------------------------------------------------------------

    /// Renders Multi-Layer IFCX Visual Diff Inspector as a fixed-height (`106.0px`)
    /// multi-layer horizontal-slide Dynamic Island Ribbon Deck.
    pub(super) fn render_ifcx_diff_ribbon_deck(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        actions: &mut SpatialHudActions,
        cap_w: f32,
    ) {
        let deck_w = cap_w.max(165.0);
        let layer = self.ifcx_diff_ribbon_layer.clone();
        let hdr = Self::render_ribbon_deck_row_a_header(
            ui,
            theme,
            deck_w,
            layer.header_icon(),
            &layer.breadcrumb_title(),
            "Return to previous IFCX Visual Diff layer or main Toolbox (Esc)",
            "Close Multi-Layer IFCX Visual Diff (Esc)",
            false,
        );
        let mut should_collapse = false;
        if matches!(
            handle_studio_header_nav(
                ui,
                &mut self.ifcx_diff_drawer_open,
                &mut self.ifcx_diff_ribbon_layer,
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

        let diff_opt = universal_canvas.last_ifcx_visual_diff.clone();
        let mut next_layer: Option<IfcxDiffRibbonLayer> = None;

        Self::render_ribbon_tray_frame(
            ui,
            theme,
            deck_w,
            106.0,
            ("layer2_ifcx_diff_ribbon", &layer),
            |ui| match &layer {
                IfcxDiffRibbonLayer::Root => {
                    Self::ribbon_group(ui, theme, "Actions", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Camera,
                            "Snapshot",
                            false,
                            theme.accent_blue,
                            "Capture current layered .ifcx graph as baseline",
                        )
                        .clicked()
                        {
                            actions.capture_ifcx_baseline = true;
                        }
                        let ov_on = universal_canvas.ifcx_diff_overlay_active;
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Layers,
                            if ov_on { "3D Diff ON" } else { "3D Overlay" },
                            ov_on,
                            theme.accent_green,
                            "Highlight Added/Modified/Deleted nodes in WebGPU (WGSL) 3D view",
                        )
                        .clicked()
                        {
                            universal_canvas.ifcx_diff_overlay_active = !ov_on;
                            actions.run_ifcx_visual_diff = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::SlidersPanel,
                            universal_canvas.ifcx_diff_filter.short_label(),
                            false,
                            theme.accent_orange,
                            "Cycle delta filter (Changes / +Added / ~Modified / -Deleted / All)",
                        )
                        .clicked()
                        {
                            universal_canvas.ifcx_diff_filter =
                                universal_canvas.ifcx_diff_filter.cycle_next();
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Cube3D,
                            "Diff .ifcx",
                            false,
                            theme.accent_green,
                            "Export eigengraph::ifcx::diff_manifest .ifcx layer",
                        )
                        .clicked()
                        {
                            actions.export_ifcx_diff_manifest = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Printer,
                            "Dossier",
                            false,
                            theme.accent_blue,
                            "Export A3 Pure-Vector SVG engineering dossier",
                        )
                        .clicked()
                        {
                            actions.export_vector_dossier_svg = true;
                        }
                    });

                    Self::ribbon_group(ui, theme, "Summary", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    if let Some(ref diff) = diff_opt {
                                        ui.label(
                                            RichText::new(format!(
                                                "+{} Added · ~{} Mod · -{} Del · ={} Same",
                                                diff.added,
                                                diff.modified,
                                                diff.deleted,
                                                diff.unchanged
                                            ))
                                            .size(8.8)
                                            .strong()
                                            .color(theme.accent_blue),
                                        );
                                        let layers_txt: String = diff
                                            .layer_counts
                                            .iter()
                                            .take(3)
                                            .map(|(l, c)| format!("{l}:{c}"))
                                            .collect::<Vec<_>>()
                                            .join(" · ");
                                        ui.label(
                                            RichText::new(if layers_txt.is_empty() {
                                                "No active delta layers".to_string()
                                            } else {
                                                layers_txt
                                            })
                                            .size(8.2)
                                            .monospace()
                                            .color(theme.text_secondary),
                                        );
                                    } else {
                                        ui.label(
                                            RichText::new("No diff baseline yet")
                                                .size(9.0)
                                                .strong()
                                                .color(theme.accent_orange),
                                        );
                                        ui.label(
                                            RichText::new("Click Snapshot or toggle overlays")
                                                .size(8.2)
                                                .color(theme.text_muted),
                                        );
                                    }
                                });
                            });
                    });

                    Self::ribbon_group(ui, theme, "Inspect", |ui| {
                        let cnt = diff_opt
                            .as_ref()
                            .map(|d| d.filtered_entries(universal_canvas.ifcx_diff_filter).len())
                            .unwrap_or(0);
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Document,
                            &format!("Deltas ({cnt})"),
                            false,
                            theme.accent_blue,
                            "Open Layer 3: Inspect & focus changed IFCX nodes",
                        )
                        .clicked()
                        {
                            next_layer = Some(IfcxDiffRibbonLayer::Entries);
                        }
                    });
                }
                IfcxDiffRibbonLayer::Entries => {
                    Self::ribbon_group(ui, theme, "Filter", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::SlidersPanel,
                            universal_canvas.ifcx_diff_filter.short_label(),
                            false,
                            theme.accent_orange,
                            "Cycle delta filter",
                        )
                        .clicked()
                        {
                            universal_canvas.ifcx_diff_filter =
                                universal_canvas.ifcx_diff_filter.cycle_next();
                        }
                    });
                    Self::ribbon_group(ui, theme, "Delta Nodes", |ui| {
                        if let Some(ref diff) = diff_opt {
                            let filtered =
                                diff.filtered_entries(universal_canvas.ifcx_diff_filter);
                            if filtered.is_empty() {
                                ui.label(
                                    RichText::new("No .ifcx deltas match filter.")
                                        .size(9.0)
                                        .color(theme.text_muted),
                                );
                            } else {
                                for entry in filtered.into_iter().take(24) {
                                    let (badge, col) = match entry.kind {
                                        IfcxDiffKind::Added => ("+", theme.accent_green),
                                        IfcxDiffKind::Modified => ("~", theme.accent_orange),
                                        IfcxDiffKind::Deleted => ("-", theme.accent_red),
                                        IfcxDiffKind::Unchanged => ("=", theme.text_muted),
                                    };
                                    let card = theme
                                        .glass_subpill_frame(7, Margin::symmetric(7, 4))
                                        .show(ui, |ui| {
                                            ui.vertical(|ui| {
                                                ui.spacing_mut().item_spacing.y = 1.5;
                                                ui.label(
                                                    RichText::new(format!(
                                                        "[{badge} {}]",
                                                        truncate_ribbon_text(&entry.class_code, 14),
                                                    ))
                                                    .size(8.6)
                                                    .strong()
                                                    .color(col),
                                                );
                                                ui.label(
                                                    RichText::new(truncate_ribbon_text(
                                                        &entry.path,
                                                        20,
                                                    ))
                                                    .size(8.1)
                                                    .monospace()
                                                    .color(theme.text_primary),
                                                );
                                                ui.label(
                                                    RichText::new(truncate_ribbon_text(
                                                        &entry.detail,
                                                        20,
                                                    ))
                                                    .size(8.0)
                                                    .color(theme.text_secondary),
                                                );
                                            });
                                        });
                                    if let Some((kind, id)) = entry.bim_element {
                                        if card.response.interact(egui::Sense::click()).clicked() {
                                            universal_canvas.highlighted_bim_element =
                                                Some((kind, id));
                                            self.push_trace(
                                                format!("Focused {} #{}", entry.class_code, id),
                                                true,
                                            );
                                        }
                                    }
                                }
                            }
                        } else {
                            ui.label(
                                RichText::new("Capture a baseline snapshot in Root first.")
                                    .size(9.0)
                                    .color(theme.text_muted),
                            );
                        }
                    });
                }
            },
        );

        if let Some(nl) = next_layer {
            self.ifcx_diff_ribbon_layer = nl;
        }
    }

    // -------------------------------------------------------------------------
    // 2. District Portfolio Pareto Optimizer Ribbon Deck (Layer 2 -> Layer 3)
    // -------------------------------------------------------------------------

    /// Renders District Portfolio EigenGate Pareto Optimizer as a fixed-height (`106.0px`)
    /// multi-layer horizontal-slide Dynamic Island Ribbon Deck.
    pub(super) fn render_portfolio_ribbon_deck(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        actions: &mut SpatialHudActions,
        cap_w: f32,
    ) {
        let deck_w = cap_w.max(165.0);
        let layer = self.portfolio_ribbon_layer.clone();
        let hdr = Self::render_ribbon_deck_row_a_header(
            ui,
            theme,
            deck_w,
            layer.header_icon(),
            &layer.breadcrumb_title(),
            "Return to previous Portfolio Optimizer layer or main Toolbox (Esc)",
            "Close District Portfolio Pareto Optimizer (Esc)",
            false,
        );
        let mut should_collapse = false;
        if matches!(
            handle_studio_header_nav(
                ui,
                &mut self.portfolio_drawer_open,
                &mut self.portfolio_ribbon_layer,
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

        let pf_opt = universal_canvas.last_portfolio_retrofit_report.clone();
        let mut next_layer: Option<PortfolioRibbonLayer> = None;

        Self::render_ribbon_tray_frame(
            ui,
            theme,
            deck_w,
            106.0,
            ("layer2_portfolio_ribbon", &layer),
            |ui| match &layer {
                PortfolioRibbonLayer::Root => {
                    Self::ribbon_group(ui, theme, "Caps & Objective", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Minus,
                            "-$50k",
                            false,
                            theme.text_secondary,
                            "Reduce district retrofit budget cap by $50,000",
                        )
                        .clicked()
                        {
                            universal_canvas.portfolio_retrofit_config.budget_cap_usd =
                                (universal_canvas.portfolio_retrofit_config.budget_cap_usd
                                    - 50_000.0)
                                    .clamp(25_000.0, 50_000_000.0);
                            actions.run_portfolio_retrofit = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Plus,
                            "+$50k",
                            false,
                            theme.text_secondary,
                            "Increase district retrofit budget cap by $50,000",
                        )
                        .clicked()
                        {
                            universal_canvas.portfolio_retrofit_config.budget_cap_usd =
                                (universal_canvas.portfolio_retrofit_config.budget_cap_usd
                                    + 50_000.0)
                                    .clamp(25_000.0, 50_000_000.0);
                            actions.run_portfolio_retrofit = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Minus,
                            "-25t",
                            false,
                            theme.text_secondary,
                            "Reduce embodied carbon cap by 25 tCO2e",
                        )
                        .clicked()
                        {
                            universal_canvas.portfolio_retrofit_config.carbon_cap_kg_co2e =
                                (universal_canvas.portfolio_retrofit_config.carbon_cap_kg_co2e
                                    - 25_000.0)
                                    .clamp(10_000.0, 10_000_000.0);
                            actions.run_portfolio_retrofit = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Plus,
                            "+25t",
                            false,
                            theme.text_secondary,
                            "Increase embodied carbon cap by 25 tCO2e",
                        )
                        .clicked()
                        {
                            universal_canvas.portfolio_retrofit_config.carbon_cap_kg_co2e =
                                (universal_canvas.portfolio_retrofit_config.carbon_cap_kg_co2e
                                    + 25_000.0)
                                    .clamp(10_000.0, 10_000_000.0);
                            actions.run_portfolio_retrofit = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Target,
                            universal_canvas
                                .portfolio_retrofit_config
                                .objective
                                .short_label(),
                            false,
                            theme.accent_blue,
                            "Cycle optimization objective",
                        )
                        .clicked()
                        {
                            universal_canvas.portfolio_retrofit_config.objective =
                                universal_canvas.portfolio_retrofit_config.objective.cycle_next();
                            actions.run_portfolio_retrofit = true;
                        }
                        let ov_on = universal_canvas.portfolio_retrofit_config.overlay_visible;
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Layers,
                            if ov_on { "3D Crowns ON" } else { "3D Overlay" },
                            ov_on,
                            theme.accent_green,
                            "Toggle 3D WebGPU (WGSL) district retrofit crown overlays",
                        )
                        .clicked()
                        {
                            universal_canvas.portfolio_retrofit_config.overlay_visible = !ov_on;
                            actions.run_portfolio_retrofit = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Cube3D,
                            ".ifcx",
                            false,
                            theme.accent_green,
                            "Export non-destructive eigengraph::portfolio::retrofit_plan .ifcx",
                        )
                        .clicked()
                        {
                            actions.export_portfolio_retrofit_ifcx = true;
                        }
                    });

                    Self::ribbon_group(ui, theme, "Studio Views", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::ChartBar,
                            "Pareto",
                            false,
                            theme.accent_blue,
                            "Open Layer 3: Cost vs Avg EigenGate Pareto frontier",
                        )
                        .clicked()
                        {
                            next_layer = Some(PortfolioRibbonLayer::ParetoFrontier);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Building,
                            "Buildings",
                            false,
                            theme.accent_green,
                            "Open Layer 3: Parcel retrofit plan & camera fly-to",
                        )
                        .clicked()
                        {
                            next_layer = Some(PortfolioRibbonLayer::BuildingDecisions);
                        }
                    });

                    Self::ribbon_group(ui, theme, "Summary", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    ui.label(
                                        RichText::new(format!(
                                            "Budget ${:.0}k · CO2 {:.0}t",
                                            universal_canvas
                                                .portfolio_retrofit_config
                                                .budget_cap_usd
                                                / 1000.0,
                                            universal_canvas
                                                .portfolio_retrofit_config
                                                .carbon_cap_kg_co2e
                                                / 1000.0,
                                        ))
                                        .size(8.8)
                                        .strong()
                                        .color(theme.text_primary),
                                    );
                                    if let Some(ref rep) = pf_opt {
                                        if let Some(pt) = rep.active_frontier() {
                                            ui.label(
                                                RichText::new(format!(
                                                    "F{} {} (${:.0}k | EG {:.2})",
                                                    pt.frontier_id,
                                                    pt.label,
                                                    pt.total_cost_usd / 1000.0,
                                                    pt.district_avg_eigengate_after,
                                                ))
                                                .size(8.3)
                                                .monospace()
                                                .color(theme.accent_green),
                                            );
                                        }
                                    } else {
                                        ui.label(
                                            RichText::new("Run /portfolio to synthesize")
                                                .size(8.2)
                                                .color(theme.text_muted),
                                        );
                                    }
                                });
                            });
                    });
                }
                PortfolioRibbonLayer::ParetoFrontier => {
                    if let Some(ref rep) = pf_opt {
                        Self::ribbon_group(ui, theme, "Pareto Chart", |ui| {
                            let (resp, painter) = ui.allocate_painter(
                                Vec2::new(148.0, 48.0),
                                egui::Sense::hover(),
                            );
                            let r = resp.rect;
                            painter.rect_filled(
                                r,
                                CornerRadius::same(5),
                                theme.chart_surface_fill(),
                            );
                            let max_cost_k = rep
                                .pareto_frontier
                                .iter()
                                .map(|p| p.total_cost_usd / 1000.0)
                                .fold(50.0_f64, f64::max)
                                .max(50.0);
                            let min_eg = rep.pre_district_avg_eigengate.min(0.40);
                            let max_eg = rep
                                .pareto_frontier
                                .iter()
                                .map(|p| p.district_avg_eigengate_after)
                                .fold(0.85_f64, f64::max)
                                .max(min_eg + 0.10);
                            let pad = 8.0_f32;
                            let pw = (r.width() - pad * 2.0).max(20.0);
                            let ph = (r.height() - pad * 2.0).max(16.0);
                            let mut pts = Vec::with_capacity(rep.pareto_frontier.len());
                            for p in &rep.pareto_frontier {
                                let nx =
                                    ((p.total_cost_usd / 1000.0) / max_cost_k).clamp(0.0, 1.0)
                                        as f32;
                                let ny = ((p.district_avg_eigengate_after - min_eg)
                                    / (max_eg - min_eg))
                                    .clamp(0.0, 1.0)
                                    as f32;
                                pts.push(Pos2::new(
                                    r.left() + pad + nx * pw,
                                    r.bottom() - pad - ny * ph,
                                ));
                            }
                            for win in pts.windows(2) {
                                painter.line_segment(
                                    [win[0], win[1]],
                                    Stroke::new(1.4, theme.accent_blue.gamma_multiply(0.85)),
                                );
                            }
                            for (idx, sp) in pts.iter().enumerate() {
                                let is_sel = idx == rep.selected_frontier_idx;
                                let p = &rep.pareto_frontier[idx];
                                let col = if p.total_cost_usd <= rep.config.budget_cap_usd + 1.0 {
                                    theme.accent_green
                                } else {
                                    theme.accent_orange
                                };
                                painter.circle_filled(*sp, if is_sel { 4.2 } else { 2.8 }, col);
                            }
                        });
                        Self::ribbon_group(ui, theme, "Frontier Points", |ui| {
                            for (idx, pt) in rep.pareto_frontier.iter().enumerate() {
                                let active = idx == rep.selected_frontier_idx;
                                if Self::ribbon_tool_tile(
                                    ui,
                                    theme,
                                    AppIcon::Target,
                                    &format!("F{} ${:.0}k", pt.frontier_id, pt.total_cost_usd / 1000.0),
                                    active,
                                    theme.accent_green,
                                    &format!(
                                        "{} (${:.0}k | Avg EigenGate {:.2})",
                                        pt.label,
                                        pt.total_cost_usd / 1000.0,
                                        pt.district_avg_eigengate_after,
                                    ),
                                )
                                .clicked()
                                {
                                    universal_canvas
                                        .portfolio_retrofit_config
                                        .active_frontier_index = idx;
                                    if let Some(ref mut rep_mut) =
                                        universal_canvas.last_portfolio_retrofit_report
                                    {
                                        rep_mut.selected_frontier_idx = idx;
                                    }
                                }
                            }
                        });
                    } else {
                        Self::ribbon_group(ui, theme, "Status", |ui| {
                            ui.label(
                                RichText::new("Run /portfolio to synthesize Pareto frontier.")
                                    .size(9.0)
                                    .color(theme.text_muted),
                            );
                        });
                    }
                }
                PortfolioRibbonLayer::BuildingDecisions => {
                    Self::ribbon_group(ui, theme, "Parcel Retrofit Plan", |ui| {
                        if let Some(ref rep) = pf_opt {
                            if let Some(active_pt) = rep.active_frontier() {
                                for d in &active_pt.decisions {
                                    let (badge, col) = if let Some(s) = d.selected_strategy {
                                        (s.short_label(), theme.accent_green)
                                    } else if d.pre_min_eigengate < rep.config.target_min_eigengate {
                                        ("Deferred", theme.accent_red)
                                    } else {
                                        ("Safe", theme.text_muted)
                                    };
                                    theme
                                        .glass_subpill_frame(7, Margin::symmetric(7, 4))
                                        .show(ui, |ui| {
                                            ui.vertical(|ui| {
                                                ui.spacing_mut().item_spacing.y = 1.5;
                                                ui.horizontal(|ui| {
                                                    ui.label(
                                                        RichText::new(format!(
                                                            "#{} {} [{}]",
                                                            d.priority_rank,
                                                            truncate_ribbon_text(&d.name, 10),
                                                            badge
                                                        ))
                                                        .size(8.6)
                                                        .strong()
                                                        .color(col),
                                                    );
                                                    if Self::glass_pill_button(
                                                        ui,
                                                        theme,
                                                        None,
                                                        "Fly",
                                                        false,
                                                        theme.accent_blue,
                                                        "Fly Earth camera to building parcel",
                                                    )
                                                    .clicked()
                                                    {
                                                        self.active_canvas_mode =
                                                            SpatialCanvasMode::EarthGlobe;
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
                                                ui.label(
                                                    RichText::new(format!(
                                                        "EG {:.2}->{:.2} | ${:.0}k | {:.1}t",
                                                        d.pre_min_eigengate,
                                                        d.post_min_eigengate,
                                                        d.estimated_cost_usd / 1000.0,
                                                        d.embodied_carbon_kg_co2e / 1000.0,
                                                    ))
                                                    .size(8.1)
                                                    .monospace()
                                                    .color(theme.text_secondary),
                                                );
                                            });
                                        });
                                }
                            }
                        } else {
                            ui.label(
                                RichText::new("No portfolio decisions available.")
                                    .size(9.0)
                                    .color(theme.text_muted),
                            );
                        }
                    });
                }
            },
        );

        if let Some(nl) = next_layer {
            self.portfolio_ribbon_layer = nl;
        }
    }

    // -------------------------------------------------------------------------
    // 3. Earthquake Replay & FEMA P-58 Ribbon Deck (Layer 2 -> Layer 3)
    // -------------------------------------------------------------------------

    /// Renders Live Earthquake Replay, Tri-Dir .AT2 & FEMA P-58 / GPU Monte Carlo Studio
    /// as a fixed-height (`106.0px`) multi-layer horizontal-slide Dynamic Island Ribbon Deck.
    pub(super) fn render_ground_motion_ribbon_deck(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
        actions: &mut SpatialHudActions,
        cap_w: f32,
    ) {
        let deck_w = cap_w.max(165.0);
        let layer = self.ground_motion_ribbon_layer.clone();
        let hdr = Self::render_ribbon_deck_row_a_header(
            ui,
            theme,
            deck_w,
            layer.header_icon(),
            &layer.breadcrumb_title(),
            "Return to previous Earthquake Replay layer or main Toolbox (Esc)",
            "Close Earthquake Replay & FEMA P-58 (Esc)",
            false,
        );
        let mut should_collapse = false;
        if matches!(
            handle_studio_header_nav(
                ui,
                &mut self.ground_motion_drawer_open,
                &mut self.ground_motion_ribbon_layer,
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

        let rep_opt = universal_canvas.last_ground_motion_replay_report.clone();
        let mut next_layer: Option<GroundMotionRibbonLayer> = None;

        Self::render_ribbon_tray_frame(
            ui,
            theme,
            deck_w,
            106.0,
            ("layer2_ground_motion_ribbon", &layer),
            |ui| match &layer {
                GroundMotionRibbonLayer::Root => {
                    Self::ribbon_group(ui, theme, "Records & Run", |ui| {
                        let custom_active = universal_canvas
                            .ground_motion_replay_config
                            .custom_accelerogram
                            .is_some();
                        for rec in GroundMotionReplayConfig::ALL_RECORDS {
                            let active = !custom_active
                                && universal_canvas.ground_motion_replay_config.record == rec;
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Pulse,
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
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Document,
                            "Load .at2",
                            false,
                            theme.accent_green,
                            "Upload custom PEER NGA (.at2) or (.csv) accelerogram",
                        )
                        .clicked()
                        {
                            actions.open_accelerogram_file_picker = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::UploadImport,
                            "Sample .at2",
                            false,
                            theme.accent_blue,
                            "Load built-in Northridge Sylmar .AT2 accelerogram sample",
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
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Bolt,
                            "Run Async",
                            universal_canvas.replay_async_manager.is_running(),
                            theme.accent_orange,
                            "Execute StructGNN-CRC + NL-THA",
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
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Cube3D,
                            "Replay .ifcx",
                            false,
                            theme.accent_green,
                            "Export eigengraph::analysis::time_history_replay .ifcx",
                        )
                        .clicked()
                        {
                            actions.export_ground_motion_replay_ifcx = true;
                        }
                    });

                    Self::ribbon_group(ui, theme, "Model & Scale", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Minus,
                            "-0.25x",
                            false,
                            theme.text_secondary,
                            "Decrease scale factor",
                        )
                        .clicked()
                        {
                            universal_canvas.ground_motion_replay_config.scale_factor =
                                (universal_canvas.ground_motion_replay_config.scale_factor - 0.25)
                                    .clamp(0.50, 2.50);
                            actions.run_async_ground_motion_replay = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Plus,
                            "+0.25x",
                            false,
                            theme.text_secondary,
                            "Increase scale factor",
                        )
                        .clicked()
                        {
                            universal_canvas.ground_motion_replay_config.scale_factor =
                                (universal_canvas.ground_motion_replay_config.scale_factor + 0.25)
                                    .clamp(0.50, 2.50);
                            actions.run_async_ground_motion_replay = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::SlidersPanel,
                            GroundMotionReplayConfig::hysteresis_short_label(
                                universal_canvas.ground_motion_replay_config.hysteresis_model,
                            ),
                            false,
                            theme.accent_blue,
                            "Cycle hysteresis constitutive rule",
                        )
                        .clicked()
                        {
                            universal_canvas
                                .ground_motion_replay_config
                                .hysteresis_model = GroundMotionReplayConfig::next_hysteresis(
                                universal_canvas.ground_motion_replay_config.hysteresis_model,
                            );
                            actions.run_async_ground_motion_replay = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Compass,
                            universal_canvas
                                .ground_motion_replay_config
                                .tridirectional_mode
                                .short_label(),
                            universal_canvas
                                .ground_motion_replay_config
                                .tridirectional_mode
                                != TriDirectionalMode::UniaxialX,
                            theme.accent_blue,
                            "Cycle 1D X / 2D XY / 3D XYZ excitation",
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
                        let ssi_on = universal_canvas
                            .ground_motion_replay_config
                            .use_ssi_period_coupling;
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Layers,
                            "SSI",
                            ssi_on,
                            theme.accent_green,
                            "Couple Subsurface SSI period into NL-THA",
                        )
                        .clicked()
                        {
                            universal_canvas
                                .ground_motion_replay_config
                                .use_ssi_period_coupling = !ssi_on;
                            actions.run_async_ground_motion_replay = true;
                        }
                    });

                    Self::ribbon_group(ui, theme, "Studio Views", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::ChartLine,
                            "Waveforms",
                            false,
                            theme.accent_blue,
                            "Open Layer 3: 60 FPS waveforms & time scrubber",
                        )
                        .clicked()
                        {
                            self.ground_motion_drawer_tab = 0;
                            next_layer = Some(GroundMotionRibbonLayer::TimeHistory);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Shield,
                            "Spectrum",
                            false,
                            theme.accent_orange,
                            "Open Layer 3: Sa(T1), FEMA P-58 loss & Fragility 3D",
                        )
                        .clicked()
                        {
                            self.ground_motion_drawer_tab = 1;
                            next_layer = Some(GroundMotionRibbonLayer::SpectrumAndFragility);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Waves,
                            "GPU MC",
                            false,
                            theme.accent_green,
                            "Open Layer 3: WebGPU @compute particles & Monte Carlo",
                        )
                        .clicked()
                        {
                            self.ground_motion_drawer_tab = 2;
                            next_layer = Some(GroundMotionRibbonLayer::GpuMonteCarlo);
                        }
                    });

                    Self::ribbon_group(ui, theme, "Summary", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    if let AsyncReplayJobPhase::Running {
                                        progress,
                                        stage_label,
                                        backend,
                                        ..
                                    } = &universal_canvas.replay_async_manager.phase
                                    {
                                        ui.label(
                                            RichText::new(format!(
                                                "{backend} · {:.0}%",
                                                progress * 100.0
                                            ))
                                            .size(8.8)
                                            .strong()
                                            .color(theme.accent_orange),
                                        );
                                        ui.label(
                                            RichText::new(truncate_ribbon_text(stage_label, 24))
                                                .size(8.2)
                                                .color(theme.text_secondary),
                                        );
                                    } else if let Some(ref rep) = rep_opt {
                                        ui.label(
                                            RichText::new(format!(
                                                "SF {:.2}x · T1={:.2}s · Drift {:.2}% ({})",
                                                universal_canvas
                                                    .ground_motion_replay_config
                                                    .scale_factor,
                                                rep.fundamental_period_t1_s,
                                                rep.peak_interstory_drift_ratio * 100.0,
                                                if rep.is_drift_compliant { "PASS" } else { ">2%" },
                                            ))
                                            .size(8.6)
                                            .strong()
                                            .color(if rep.is_drift_compliant {
                                                theme.accent_green
                                            } else {
                                                theme.accent_red
                                            }),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "P-58 ${:.0}k ({}) · CRC -{:.0}%",
                                                rep.fragility_loss.total_repair_cost_usd * 0.001,
                                                rep.fragility_loss.achieved_redi_tier.label(),
                                                rep.async_crc.scenario_reduction_pct,
                                            ))
                                            .size(8.2)
                                            .monospace()
                                            .color(theme.text_secondary),
                                        );
                                    } else {
                                        ui.label(
                                            RichText::new("Click 'Run Async' or 'Sample .at2'")
                                                .size(8.8)
                                                .color(theme.text_muted),
                                        );
                                    }
                                });
                            });
                    });
                }
                GroundMotionRibbonLayer::TimeHistory => {
                    if let Some(ref rep) = rep_opt {
                        Self::ribbon_group(ui, theme, "Playback", |ui| {
                            let playing = universal_canvas.replay_anim_playing;
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                if playing { AppIcon::Pause } else { AppIcon::Play },
                                if playing { "Pause" } else { "Play" },
                                playing,
                                theme.accent_green,
                                "Play or pause 60 FPS replay",
                            )
                            .clicked()
                            {
                                universal_canvas.replay_anim_playing = !playing;
                            }
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Target,
                                &format!("Pk {:.1}s", rep.peak_time_s),
                                false,
                                theme.accent_orange,
                                "Jump cursor to peak drift instant",
                            )
                            .clicked()
                            {
                                universal_canvas.replay_cursor_time_s = rep.peak_time_s;
                                universal_canvas.replay_anim_playing = false;
                            }
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Clock,
                                &format!(
                                    "{:.2}x",
                                    universal_canvas.ground_motion_replay_config.playback_speed
                                ),
                                false,
                                theme.text_secondary,
                                "Cycle playback speed",
                            )
                            .clicked()
                            {
                                universal_canvas
                                    .ground_motion_replay_config
                                    .cycle_playback_speed();
                            }
                        });
                        Self::ribbon_group(ui, theme, "Waveform & Scrubber", |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                let (resp, p) = ui.allocate_painter(
                                    Vec2::new(146.0, 48.0),
                                    egui::Sense::hover(),
                                );
                                let r = resp.rect;
                                p.rect_filled(r, CornerRadius::same(5), theme.chart_surface_fill());
                                let max_a = rep
                                    .frames
                                    .iter()
                                    .map(|f| f.ground_accel_g.abs())
                                    .fold(0.10_f64, f64::max);
                                let t_max = rep.total_duration_s.max(1.0);
                                let mid_y = r.center().y;
                                let half_h = (r.height() * 0.40).max(6.0);
                                let step = (rep.frames.len() / 120).max(1);
                                let pts: Vec<Pos2> = rep
                                    .frames
                                    .iter()
                                    .step_by(step)
                                    .map(|f| {
                                        let nx = (f.time_s / t_max).clamp(0.0, 1.0) as f32;
                                        let ny = (f.ground_accel_g / max_a).clamp(-1.0, 1.0) as f32;
                                        Pos2::new(
                                            r.left() + 4.0 + nx * (r.width() - 8.0),
                                            mid_y - ny * half_h,
                                        )
                                    })
                                    .collect();
                                for win in pts.windows(2) {
                                    p.line_segment(
                                        [win[0], win[1]],
                                        Stroke::new(1.1, theme.accent_blue),
                                    );
                                }
                                let cx = r.left()
                                    + 4.0
                                    + ((universal_canvas.replay_cursor_time_s / t_max)
                                        .clamp(0.0, 1.0)
                                        as f32)
                                        * (r.width() - 8.0);
                                p.line_segment(
                                    [Pos2::new(cx, r.top() + 3.0), Pos2::new(cx, r.bottom() - 3.0)],
                                    Stroke::new(1.3, theme.accent_orange),
                                );
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 3.0;
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new("t(s):")
                                                .size(8.6)
                                                .color(theme.text_muted),
                                        );
                                        ui.add(
                                            DragValue::new(
                                                &mut universal_canvas.replay_cursor_time_s,
                                            )
                                            .range(0.0..=rep.total_duration_s.max(0.1))
                                            .speed(0.1),
                                        );
                                    });
                                    ui.label(
                                        RichText::new(format!(
                                            "PGA {:.2}g · Vb {:.0}kN · u {:.0}mm",
                                            rep.scaled_pga_g,
                                            rep.peak_base_shear_kn,
                                            rep.peak_roof_disp_mm,
                                        ))
                                        .size(8.2)
                                        .monospace()
                                        .color(theme.text_primary),
                                    );
                                });
                            });
                        });
                    } else {
                        Self::ribbon_group(ui, theme, "Status", |ui| {
                            ui.label(
                                RichText::new("Run Async or load Sample .at2 in Root first.")
                                    .size(9.0)
                                    .color(theme.text_muted),
                            );
                        });
                    }
                }
                GroundMotionRibbonLayer::SpectrumAndFragility => {
                    Self::ribbon_group(ui, theme, "Coupling & Export", |ui| {
                        let match_on = universal_canvas.ground_motion_replay_config.auto_match_sa_t1;
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Target,
                            "Match Sa",
                            match_on,
                            theme.accent_orange,
                            "Auto-scale record Sa(T1) to site design spectrum",
                        )
                        .clicked()
                        {
                            universal_canvas.ground_motion_replay_config.auto_match_sa_t1 =
                                !match_on;
                            actions.run_async_ground_motion_replay = true;
                        }
                        let frag_on = universal_canvas
                            .ground_motion_replay_config
                            .show_fragility_loss_overlay;
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Layers,
                            if frag_on { "Frag 3D ON" } else { "Frag 3D" },
                            frag_on,
                            theme.accent_red,
                            "Toggle 3D FEMA P-58 repair-loss halo overlay",
                        )
                        .clicked()
                        {
                            universal_canvas
                                .ground_motion_replay_config
                                .show_fragility_loss_overlay = !frag_on;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Shield,
                            "Frag .ifcx",
                            false,
                            theme.accent_blue,
                            "Export eigengraph::analysis::fema_p58_fragility .ifcx",
                        )
                        .clicked()
                        {
                            actions.export_fragility_loss_ifcx = true;
                        }
                    });
                    Self::ribbon_group(ui, theme, "FEMA P-58 & CRC", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    if let Some(ref rep) = rep_opt {
                                        ui.label(
                                            RichText::new(format!(
                                                "P-58 ${:.0}k ({:.1}% | {}d | {})",
                                                rep.fragility_loss.total_repair_cost_usd * 0.001,
                                                rep.fragility_loss.repair_loss_ratio * 100.0,
                                                rep.fragility_loss.downtime_days.round() as i64,
                                                rep.fragility_loss.achieved_redi_tier.label(),
                                            ))
                                            .size(8.6)
                                            .strong()
                                            .color(theme.accent_orange),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "CRC {}/{} ({:.0}%, -{:.1}g CO2) · {}",
                                                rep.async_crc.stage1_pruned,
                                                rep.async_crc.total_scenarios,
                                                rep.async_crc.scenario_reduction_pct,
                                                rep.async_crc.green_ai_co2_saved_g,
                                                truncate_ribbon_text(
                                                    &rep.async_crc.execution_backend,
                                                    18
                                                ),
                                            ))
                                            .size(8.2)
                                            .monospace()
                                            .color(theme.accent_green),
                                        );
                                    } else {
                                        ui.label(
                                            RichText::new("No spectrum/fragility report yet.")
                                                .size(9.0)
                                                .color(theme.text_muted),
                                        );
                                    }
                                });
                            });
                    });
                }
                GroundMotionRibbonLayer::GpuMonteCarlo => {
                    Self::ribbon_group(ui, theme, "GPU Particles", |ui| {
                        let gp_on = universal_canvas.monte_carlo_config.gpu_particles_enabled;
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Waves,
                            if gp_on { "Particles ON" } else { "Particles" },
                            gp_on,
                            theme.accent_blue,
                            "Toggle 60 FPS WebGPU @compute wavefield particles",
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
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::SlidersPanel,
                            &format!(
                                "{} pts",
                                universal_canvas
                                    .monte_carlo_config
                                    .normalized_particle_count()
                            ),
                            false,
                            theme.text_secondary,
                            "Cycle @compute particle budget",
                        )
                        .clicked()
                        {
                            universal_canvas.monte_carlo_config.cycle_particle_count();
                        }
                    });
                    Self::ribbon_group(ui, theme, "Monte Carlo", |ui| {
                        for n in [1024_u32, 4096, 16_384] {
                            let act = universal_canvas
                                .last_monte_carlo_report
                                .as_ref()
                                .is_some_and(|r| r.sample_count == n);
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Bolt,
                                &format!("{}k MC", n / 1024),
                                act,
                                theme.accent_orange,
                                "Run FEMA P-58 Monte Carlo on WebGPU @compute",
                            )
                            .clicked()
                            {
                                universal_canvas.monte_carlo_config.sample_count = n;
                                actions.run_gpu_monte_carlo = Some(n);
                            }
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Cube3D,
                            "MC .ifcx",
                            false,
                            theme.accent_green,
                            "Export gpu_monte_carlo_loss .ifcx",
                        )
                        .clicked()
                        {
                            actions.export_monte_carlo_ifcx = true;
                        }
                    });
                    Self::ribbon_group(ui, theme, "Loss Stats", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    if let Some(ref mc) = universal_canvas.last_monte_carlo_report
                                    {
                                        ui.label(
                                            RichText::new(format!(
                                                "{} ({}x) · Mean ${:.0}k",
                                                mc.backend.short_label(),
                                                mc.sample_count,
                                                mc.mean_loss_usd * 0.001,
                                            ))
                                            .size(8.6)
                                            .strong()
                                            .color(theme.accent_blue),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "P50 ${:.0}k · PML90 ${:.0}k · CVaR95 ${:.0}k",
                                                mc.p50_loss_usd * 0.001,
                                                mc.p90_loss_usd * 0.001,
                                                mc.cvar95_loss_usd * 0.001,
                                            ))
                                            .size(8.2)
                                            .monospace()
                                            .color(theme.text_primary),
                                        );
                                    } else {
                                        ui.label(
                                            RichText::new("Select 1k / 4k / 16k MC to run")
                                                .size(8.8)
                                                .color(theme.text_muted),
                                        );
                                    }
                                });
                            });
                    });
                }
            },
        );

        if let Some(nl) = next_layer {
            self.ground_motion_ribbon_layer = nl;
        }
    }

    // -------------------------------------------------------------------------
    // 4. SHM Digital Twin & ATC-20 Watchdog Ribbon Deck (Layer 2 -> Layer 3)
    // -------------------------------------------------------------------------

    /// Renders SHM Digital Twin, ATC-20 Placard Triage & Watchdog Stream as a fixed-height
    /// (`106.0px`) multi-layer horizontal-slide Dynamic Island Ribbon Deck.
    pub(super) fn render_shm_ribbon_deck(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
        actions: &mut SpatialHudActions,
        cap_w: f32,
    ) {
        let deck_w = cap_w.max(165.0);
        let layer = self.shm_ribbon_layer.clone();
        let hdr = Self::render_ribbon_deck_row_a_header(
            ui,
            theme,
            deck_w,
            layer.header_icon(),
            &layer.breadcrumb_title(),
            "Return to previous SHM Digital Twin layer or main Toolbox (Esc)",
            "Close SHM Digital Twin & ATC-20 (Esc)",
            false,
        );
        let mut should_collapse = false;
        if matches!(
            handle_studio_header_nav(
                ui,
                &mut self.shm_drawer_open,
                &mut self.shm_ribbon_layer,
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

        let max_story = build_view.bim_bus.project.levels.len().saturating_sub(1).max(1);
        let mut config_changed = false;
        let mut next_layer: Option<ShmRibbonLayer> = None;

        Self::render_ribbon_tray_frame(
            ui,
            theme,
            deck_w,
            106.0,
            ("layer2_shm_ribbon", &layer),
            |ui| match &layer {
                ShmRibbonLayer::Root => {
                    Self::ribbon_group(ui, theme, "Evaluate & I/O", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Bolt,
                            "Eval SHM",
                            false,
                            theme.accent_green,
                            "Run 6-DOF modal identification & ATC-20 evaluation",
                        )
                        .clicked()
                        {
                            config_changed = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Document,
                            "Sample CSV",
                            false,
                            theme.accent_blue,
                            "Load deterministic 3-story triaxial SHM sensor stream",
                        )
                        .clicked()
                        {
                            let csv = crate::core::sample_shm_telemetry_csv();
                            if let Ok(log) =
                                crate::core::parse_shm_telemetry_log(&csv, "sample_shm.csv")
                            {
                                universal_canvas.shm_twin_config.custom_telemetry = Some(log);
                                universal_canvas.shm_twin_config.fault_scenario =
                                    crate::core::ShmFaultScenario::CustomTelemetryStream;
                                config_changed = true;
                            }
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::UploadImport,
                            "Upload",
                            false,
                            theme.accent_orange,
                            "Upload recorded accelerometer/inclinometer telemetry log",
                        )
                        .clicked()
                        {
                            actions.open_shm_telemetry_picker = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Cube3D,
                            ".ifcx",
                            false,
                            theme.accent_green,
                            "Export SHM & ATC-20 IFCX schema overlay",
                        )
                        .clicked()
                        {
                            actions.export_shm_atc20_ifcx = true;
                        }
                    });

                    Self::ribbon_group(ui, theme, "Fault & Story", |ui| {
                        for &scen in crate::core::ShmFaultScenario::all() {
                            let active = universal_canvas.shm_twin_config.fault_scenario == scen;
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Pulse,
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
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 3.0;
                            ui.horizontal(|ui| {
                                let mut sev = universal_canvas.shm_twin_config.severity_pct;
                                ui.label(
                                    RichText::new("Sev%:")
                                        .size(8.6)
                                        .color(theme.text_muted),
                                );
                                if ui
                                    .add(DragValue::new(&mut sev).range(0.0..=100.0).speed(1.0))
                                    .changed()
                                {
                                    universal_canvas.shm_twin_config.severity_pct = sev;
                                    config_changed = true;
                                }
                            });
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(format!(
                                        "L{}",
                                        universal_canvas.shm_twin_config.target_story
                                    ))
                                    .size(8.8)
                                    .strong()
                                    .color(theme.accent_blue),
                                );
                                if Self::glass_pill_button(
                                    ui,
                                    theme,
                                    None,
                                    "-L",
                                    false,
                                    theme.accent_blue,
                                    "Lower target floor",
                                )
                                .clicked()
                                    && universal_canvas.shm_twin_config.target_story > 1
                                {
                                    universal_canvas.shm_twin_config.target_story -= 1;
                                    config_changed = true;
                                }
                                if Self::glass_pill_button(
                                    ui,
                                    theme,
                                    None,
                                    "+L",
                                    false,
                                    theme.accent_blue,
                                    "Raise target floor",
                                )
                                .clicked()
                                    && universal_canvas.shm_twin_config.target_story < max_story
                                {
                                    universal_canvas.shm_twin_config.target_story += 1;
                                    config_changed = true;
                                }
                            });
                        });
                    });

                    Self::ribbon_group(ui, theme, "Studio Views", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::ChartLine,
                            "PSD & Story",
                            false,
                            theme.accent_blue,
                            "Open Layer 3: Welch PSD & per-story stiffness retention",
                        )
                        .clicked()
                        {
                            self.shm_drawer_tab = 0;
                            next_layer = Some(ShmRibbonLayer::SensorsAndPsd);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Shield,
                            "ATC-20",
                            false,
                            theme.accent_green,
                            "Open Layer 3: ATC-20 safety posting & checklist",
                        )
                        .clicked()
                        {
                            self.shm_drawer_tab = 1;
                            next_layer = Some(ShmRibbonLayer::Atc20Triage);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Waves,
                            "Watchdog WS",
                            false,
                            theme.accent_orange,
                            "Open Layer 3: Live WebSocket SHM stream & STA/LTA watchdog",
                        )
                        .clicked()
                        {
                            self.shm_drawer_tab = 2;
                            next_layer = Some(ShmRibbonLayer::WatchdogStream);
                        }
                    });

                    Self::ribbon_group(ui, theme, "Summary", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    if let Some(ref rep) = universal_canvas.last_shm_twin_report {
                                        let [pr, pg, pb] = rep.atc20_placard.badge_color_rgb();
                                        ui.label(
                                            RichText::new(format!(
                                                "{} · f1 {:.2}->{:.2}Hz ({:+.1}%)",
                                                rep.atc20_placard.label(),
                                                rep.baseline_freq_1_hz,
                                                rep.observed_freq_1_hz,
                                                rep.freq_shift_pct,
                                            ))
                                            .size(8.6)
                                            .strong()
                                            .color(Color32::from_rgb(pr, pg, pb)),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "MAC1 {:.3} · K_ret {:.0}% · EG {:.2}",
                                                rep.mac_mode_1,
                                                rep.global_stiffness_retention_pct,
                                                rep.residual_eigengate,
                                            ))
                                            .size(8.2)
                                            .monospace()
                                            .color(theme.text_primary),
                                        );
                                    } else {
                                        ui.label(
                                            RichText::new("Click 'Eval SHM' or run /shm")
                                                .size(8.8)
                                                .color(theme.text_muted),
                                        );
                                    }
                                });
                            });
                    });
                }
                ShmRibbonLayer::SensorsAndPsd => {
                    if let Some(ref rep) = universal_canvas.last_shm_twin_report {
                        Self::ribbon_group(ui, theme, "Welch PSD", |ui| {
                            let (resp, p) = ui.allocate_painter(
                                Vec2::new(136.0, 48.0),
                                egui::Sense::hover(),
                            );
                            let r = resp.rect;
                            p.rect_filled(r, CornerRadius::same(5), theme.chart_surface_fill());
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
                            let w = (r.width() - 8.0).max(20.0);
                            let h = (r.height() - 8.0).max(14.0);
                            let to_pt = |f: f64, val: f64| -> Pos2 {
                                Pos2::new(
                                    r.left() + 4.0 + (f / f_max).clamp(0.0, 1.0) as f32 * w,
                                    r.bottom()
                                        - 4.0
                                        - (val / psd_max).sqrt().clamp(0.0, 1.0) as f32 * h,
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
                                    p.line_segment(
                                        [win[0], win[1]],
                                        Stroke::new(1.1, theme.accent_blue.gamma_multiply(0.8)),
                                    );
                                }
                            }
                            let [cr, cg, cb] = rep.atc20_placard.badge_color_rgb();
                            let obs_col = Color32::from_rgb(cr, cg, cb);
                            for win in obs_pts.windows(2) {
                                p.line_segment([win[0], win[1]], Stroke::new(1.6, obs_col));
                            }
                        });
                        Self::ribbon_group(ui, theme, "Story Stiffness", |ui| {
                            for st in rep.story_health.iter().take(6) {
                                let [sr, sg, sb] = st.story_placard.badge_color_rgb();
                                theme
                                    .glass_subpill_frame(7, Margin::symmetric(7, 4))
                                    .show(ui, |ui| {
                                        ui.vertical(|ui| {
                                            ui.spacing_mut().item_spacing.y = 1.5;
                                            ui.label(
                                                RichText::new(format!(
                                                    "L{:02} · K {:.0}%",
                                                    st.story_number, st.observed_stiffness_pct
                                                ))
                                                .size(8.6)
                                                .strong()
                                                .color(Color32::from_rgb(sr, sg, sb)),
                                            );
                                            ui.label(
                                                RichText::new(format!(
                                                    "Drift {:.2}%",
                                                    st.peak_transient_drift_pct
                                                ))
                                                .size(8.1)
                                                .monospace()
                                                .color(theme.text_secondary),
                                            );
                                        });
                                    });
                            }
                        });
                    } else {
                        Self::ribbon_group(ui, theme, "Status", |ui| {
                            ui.label(
                                RichText::new("Click 'Eval SHM' in Root first.")
                                    .size(9.0)
                                    .color(theme.text_muted),
                            );
                        });
                    }
                }
                ShmRibbonLayer::Atc20Triage => {
                    Self::ribbon_group(ui, theme, "Actions", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Shield,
                            "Run Triage",
                            false,
                            theme.accent_green,
                            "Evaluate ATC-20 safety posting",
                        )
                        .clicked()
                        {
                            actions.run_shm_digital_twin = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Cube3D,
                            "ATC-20 .ifcx",
                            false,
                            theme.accent_green,
                            "Export SHM & ATC-20 IFCX dossier",
                        )
                        .clicked()
                        {
                            actions.export_shm_atc20_ifcx = true;
                        }
                    });
                    if let Some(ref rep) = universal_canvas.last_shm_twin_report {
                        let [pr, pg, pb] = rep.atc20_placard.badge_color_rgb();
                        let pcol = Color32::from_rgb(pr, pg, pb);
                        Self::ribbon_group(ui, theme, "Posting", |ui| {
                            theme
                                .glass_subpill_frame(7, Margin::symmetric(8, 4))
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 2.0;
                                        ui.label(
                                            RichText::new(rep.atc20_placard.label())
                                                .size(8.9)
                                                .strong()
                                                .color(pcol),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "G:{} Y:{} R:{}",
                                                rep.green_count, rep.yellow_count, rep.red_count
                                            ))
                                            .size(8.3)
                                            .monospace()
                                            .color(theme.text_primary),
                                        );
                                    });
                                });
                        });
                        Self::ribbon_group(ui, theme, "Checklist", |ui| {
                            for item in &rep.atc20_checklist {
                                let [cr, cg, cb] = item.outcome.badge_color_rgb();
                                theme
                                    .glass_subpill_frame(7, Margin::symmetric(7, 4))
                                    .show(ui, |ui| {
                                        ui.vertical(|ui| {
                                            ui.spacing_mut().item_spacing.y = 1.5;
                                            ui.label(
                                                RichText::new(format!(
                                                    "[{}] {}",
                                                    item.outcome.short_label(),
                                                    item.code
                                                ))
                                                .size(8.5)
                                                .strong()
                                                .color(Color32::from_rgb(cr, cg, cb)),
                                            );
                                            ui.label(
                                                RichText::new(truncate_ribbon_text(
                                                    &item.criterion,
                                                    18,
                                                ))
                                                .size(8.1)
                                                .color(theme.text_primary),
                                            );
                                            ui.label(
                                                RichText::new(format!(
                                                    "{} / {}",
                                                    item.observed_value, item.threshold_value
                                                ))
                                                .size(8.0)
                                                .monospace()
                                                .color(theme.text_secondary),
                                            );
                                        });
                                    });
                            }
                        });
                    }
                }
                ShmRibbonLayer::WatchdogStream => {
                    let mut sim_to_start: Option<WatchdogSimMode> = None;
                    Self::ribbon_group(ui, theme, "WebSocket", |ui| {
                        let wd = &mut universal_canvas.shm_watchdog;
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 3.0;
                            ui.add(
                                TextEdit::singleline(&mut wd.config.ws_url).desired_width(126.0),
                            );
                            ui.horizontal(|ui| {
                                if wd.ws_connected {
                                    if Self::glass_pill_button(
                                        ui,
                                        theme,
                                        None,
                                        "Disconnect",
                                        true,
                                        theme.accent_red,
                                        "Close WebSocket connection",
                                    )
                                    .clicked()
                                    {
                                        actions.disconnect_shm_ws = true;
                                    }
                                } else if Self::glass_pill_button(
                                    ui,
                                    theme,
                                    None,
                                    "Connect WS",
                                    false,
                                    theme.accent_green,
                                    "Connect WebSocket telemetry stream",
                                )
                                .clicked()
                                {
                                    actions.connect_shm_ws = Some(wd.config.ws_url.clone());
                                }
                                if Self::glass_pill_button(
                                    ui,
                                    theme,
                                    None,
                                    "WD .ifcx",
                                    false,
                                    theme.accent_green,
                                    "Export shm_watchdog .ifcx overlay",
                                )
                                .clicked()
                                {
                                    actions.export_watchdog_ifcx = true;
                                }
                            });
                        });
                        let auto_atc = wd.config.auto_update_atc20;
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Shield,
                            "Auto ATC",
                            auto_atc,
                            theme.accent_blue,
                            "Auto re-evaluate ATC-20 placard on STA/LTA trigger",
                        )
                        .clicked()
                        {
                            wd.config.auto_update_atc20 = !auto_atc;
                        }
                        let auto_evac = wd.config.auto_reroute_evacuation;
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Globe,
                            "Auto Evac",
                            auto_evac,
                            theme.accent_green,
                            "Auto recompute A* evacuation routes on Yellow/Red",
                        )
                        .clicked()
                        {
                            wd.config.auto_reroute_evacuation = !auto_evac;
                        }
                    });
                    Self::ribbon_group(ui, theme, "Live Sim & Telemetry", |ui| {
                        let wd = &universal_canvas.shm_watchdog;
                        for &m in WatchdogSimMode::all() {
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Waves,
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
                        let [ar, ag, ab] = wd.alert_level.badge_color_rgb();
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    ui.label(
                                        RichText::new(format!(
                                            "{} · STA/LTA {:.2} (Pk {:.2})",
                                            wd.alert_level.label(),
                                            wd.current_sta_lta,
                                            wd.peak_sta_lta,
                                        ))
                                        .size(8.6)
                                        .strong()
                                        .color(Color32::from_rgb(ar, ag, ab)),
                                    );
                                    ui.label(
                                        RichText::new(format!(
                                            "f1 {:.2}Hz ({:+.1}%) · {} pkt · Reroutes {}",
                                            wd.current_freq_1_hz,
                                            wd.current_freq_shift_pct,
                                            wd.total_packets_ingested,
                                            wd.auto_reroute_count,
                                        ))
                                        .size(8.1)
                                        .monospace()
                                        .color(if wd.alert_level >= WatchdogAlertLevel::Warning {
                                            theme.accent_orange
                                        } else {
                                            theme.text_primary
                                        }),
                                    );
                                });
                            });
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
                }
            },
        );

        if config_changed {
            self.apply_lens_to_views(SpatialLens::ShmDigitalTwin, build_view, universal_canvas);
            actions.run_shm_digital_twin = true;
        }
        if let Some(nl) = next_layer {
            self.shm_ribbon_layer = nl;
        }
    }

    // -------------------------------------------------------------------------
    // 5. Evacuation & Emergency Lifelines Ribbon Deck (Layer 2 -> Layer 3)
    // -------------------------------------------------------------------------

    /// Renders Post-Disaster Evacuation & Emergency Lifelines as a fixed-height (`106.0px`)
    /// multi-layer horizontal-slide Dynamic Island Ribbon Deck.
    pub(super) fn render_evacuation_ribbon_deck(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        actions: &mut SpatialHudActions,
        cap_w: f32,
    ) {
        let deck_w = cap_w.max(165.0);
        let layer = self.evacuation_ribbon_layer.clone();
        let hdr = Self::render_ribbon_deck_row_a_header(
            ui,
            theme,
            deck_w,
            layer.header_icon(),
            &layer.breadcrumb_title(),
            "Return to previous Evacuation layer or main Toolbox (Esc)",
            "Close Evacuation & Emergency Lifelines (Esc)",
            false,
        );
        let mut should_collapse = false;
        if matches!(
            handle_studio_header_nav(
                ui,
                &mut self.evacuation_drawer_open,
                &mut self.evacuation_ribbon_layer,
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

        let mut recompute = false;
        let mut next_layer: Option<EvacuationRibbonLayer> = None;

        Self::render_ribbon_tray_frame(
            ui,
            theme,
            deck_w,
            106.0,
            ("layer2_evacuation_ribbon", &layer),
            |ui| match &layer {
                EvacuationRibbonLayer::Root => {
                    Self::ribbon_group(ui, theme, "Run & Export", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Bolt,
                            "Run A*",
                            false,
                            theme.accent_green,
                            "Re-evaluate ATC-20 debris cordons & A* lifeline routes",
                        )
                        .clicked()
                        {
                            recompute = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Cube3D,
                            ".ifcx",
                            false,
                            theme.accent_green,
                            "Export eigengraph::analysis::evacuation_lifelines .ifcx",
                        )
                        .clicked()
                        {
                            actions.export_evacuation_ifcx = true;
                        }
                    });

                    Self::ribbon_group(ui, theme, "Mode & Hazards", |ui| {
                        for &m in EvacuationMode::all() {
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Shield,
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
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Waves,
                            "Flood",
                            universal_canvas.evacuation_config.include_flood_blockage,
                            theme.accent_orange,
                            "Include floodwater road closures",
                        )
                        .clicked()
                        {
                            universal_canvas.evacuation_config.include_flood_blockage =
                                !universal_canvas.evacuation_config.include_flood_blockage;
                            recompute = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Mountain,
                            "Liq Pen",
                            universal_canvas
                                .evacuation_config
                                .include_liquefaction_penalty,
                            theme.accent_orange,
                            "Include liquefaction lateral spreading penalties",
                        )
                        .clicked()
                        {
                            universal_canvas
                                .evacuation_config
                                .include_liquefaction_penalty = !universal_canvas
                                .evacuation_config
                                .include_liquefaction_penalty;
                            recompute = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::BridgeSpan,
                            "Bridge",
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
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.label(
                                RichText::new("Debris x")
                                    .size(8.6)
                                    .color(theme.text_muted),
                            );
                            if ui
                                .add(
                                    DragValue::new(
                                        &mut universal_canvas
                                            .evacuation_config
                                            .debris_radius_factor,
                                    )
                                    .range(0.20..=1.00)
                                    .speed(0.05),
                                )
                                .changed()
                            {
                                recompute = true;
                            }
                        });
                    });

                    Self::ribbon_group(ui, theme, "Studio Views", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Globe,
                            "Network",
                            false,
                            theme.accent_blue,
                            "Open Layer 3: Lifeline road, bridge & cordon minimap",
                        )
                        .clicked()
                        {
                            next_layer = Some(EvacuationRibbonLayer::NetworkMap);
                        }
                        let rcnt = universal_canvas
                            .last_evacuation_report
                            .as_ref()
                            .map(|r| r.routes.len())
                            .unwrap_or(0);
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Target,
                            &format!("Routes ({rcnt})"),
                            false,
                            theme.accent_green,
                            "Open Layer 3: Egress & emergency responder A* routes",
                        )
                        .clicked()
                        {
                            next_layer = Some(EvacuationRibbonLayer::RoutesList);
                        }
                    });

                    Self::ribbon_group(ui, theme, "Summary", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    if let Some(ref rep) = universal_canvas.last_evacuation_report
                                    {
                                        ui.label(
                                            RichText::new(format!(
                                                "Conn {:.0}% · Responder {:.0}/100",
                                                rep.network_connectivity_pct,
                                                rep.responder_accessibility_score,
                                            ))
                                            .size(8.7)
                                            .strong()
                                            .color(if rep.network_connectivity_pct >= 80.0 {
                                                theme.accent_green
                                            } else {
                                                theme.accent_orange
                                            }),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "Open {}/{} · Deg {} · Blk {}",
                                                rep.open_edges,
                                                rep.total_edges,
                                                rep.degraded_edges,
                                                rep.blocked_edges,
                                            ))
                                            .size(8.2)
                                            .monospace()
                                            .color(theme.text_secondary),
                                        );
                                    } else {
                                        ui.label(
                                            RichText::new("Click 'Run A*' to evaluate lifelines")
                                                .size(8.8)
                                                .color(theme.text_muted),
                                        );
                                    }
                                });
                            });
                    });
                }
                EvacuationRibbonLayer::NetworkMap => {
                    if let Some(ref rep) = universal_canvas.last_evacuation_report {
                        Self::ribbon_group(ui, theme, "Lifeline Minimap", |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                let (map_rect, _) = ui.allocate_exact_size(
                                    Vec2::new(148.0, 48.0),
                                    egui::Sense::hover(),
                                );
                                let painter = ui.painter_at(map_rect);
                                painter.rect_filled(
                                    map_rect,
                                    5.0,
                                    theme.bg_sidebar.gamma_multiply(0.85),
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
                                let scale = ((map_rect.width() - 10.0)
                                    .min(map_rect.height() - 10.0)
                                    as f64)
                                    / span;
                                let to_pt = |p: [f64; 2]| -> Pos2 {
                                    Pos2::new(
                                        map_rect.center().x + ((p[0] - cx_w) * scale) as f32,
                                        map_rect.center().y - ((p[1] - cy_w) * scale) as f32,
                                    )
                                };
                                for e in &rep.edges {
                                    if e.road_name == "Site Access Spur" {
                                        continue;
                                    }
                                    if let (Some(nu), Some(nv)) =
                                        (rep.nodes.get(e.u), rep.nodes.get(e.v))
                                    {
                                        let col = match e.status {
                                            RoadEdgeStatus::OpenSafe => {
                                                theme.text_muted.gamma_multiply(0.55)
                                            }
                                            RoadEdgeStatus::DegradedDetour => {
                                                Color32::from_rgb(245, 158, 11)
                                            }
                                            RoadEdgeStatus::BlockedClosed => {
                                                Color32::from_rgb(239, 68, 68)
                                            }
                                        };
                                        painter.line_segment(
                                            [to_pt(nu.pos_enu_m), to_pt(nv.pos_enu_m)],
                                            Stroke::new(if e.is_bridge { 2.0 } else { 1.2 }, col),
                                        );
                                    }
                                }
                                for c in &rep.cordons {
                                    let col = match c.placard {
                                        Atc20Placard::InspectedGreen => {
                                            Color32::from_rgb(34, 197, 94)
                                        }
                                        Atc20Placard::RestrictedYellow => {
                                            Color32::from_rgb(245, 158, 11)
                                        }
                                        Atc20Placard::UnsafeRed => Color32::from_rgb(239, 68, 68),
                                    };
                                    let rad_px = (c.cordon_radius_m * scale) as f32;
                                    painter.circle_stroke(
                                        to_pt(c.center_enu_m),
                                        rad_px.max(2.5),
                                        Stroke::new(1.0, col),
                                    );
                                }
                                for r in &rep.routes {
                                    if !r.reachable || r.waypoints_enu_m.len() < 2 {
                                        continue;
                                    }
                                    let pts: Vec<Pos2> =
                                        r.waypoints_enu_m.iter().map(|&p| to_pt(p)).collect();
                                    let col = if r.is_responder_route {
                                        Color32::from_rgb(56, 189, 248)
                                    } else {
                                        Color32::from_rgb(34, 211, 153)
                                    };
                                    painter.add(egui::Shape::line(pts, Stroke::new(1.5, col)));
                                }
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    ui.label(
                                        RichText::new(format!(
                                            "Isolated: {} · Bridges: {}/{}",
                                            rep.isolated_building_count,
                                            rep.bridges_evaluated
                                                .saturating_sub(rep.bridges_compromised),
                                            rep.bridges_evaluated,
                                        ))
                                        .size(8.6)
                                        .strong()
                                        .color(theme.accent_blue),
                                    );
                                    ui.label(
                                        RichText::new(format!(
                                            "Safe Zones: {} · Cordons: {}",
                                            rep.safe_points.len(),
                                            rep.cordons.len(),
                                        ))
                                        .size(8.2)
                                        .monospace()
                                        .color(theme.text_secondary),
                                    );
                                });
                            });
                        });
                    } else {
                        Self::ribbon_group(ui, theme, "Status", |ui| {
                            ui.label(
                                RichText::new("Click 'Run A*' in Root first.")
                                    .size(9.0)
                                    .color(theme.text_muted),
                            );
                        });
                    }
                }
                EvacuationRibbonLayer::RoutesList => {
                    Self::ribbon_group(ui, theme, "A* Lifeline Routes", |ui| {
                        if let Some(ref rep) = universal_canvas.last_evacuation_report {
                            if rep.routes.is_empty() {
                                ui.label(
                                    RichText::new("No evacuation routes generated.")
                                        .size(9.0)
                                        .color(theme.text_muted),
                                );
                            } else {
                                for r in rep.routes.iter().take(8) {
                                    let col = if !r.reachable {
                                        theme.accent_red
                                    } else if r.is_responder_route {
                                        theme.accent_blue
                                    } else {
                                        theme.accent_green
                                    };
                                    theme
                                        .glass_subpill_frame(7, Margin::symmetric(7, 4))
                                        .show(ui, |ui| {
                                            ui.vertical(|ui| {
                                                ui.spacing_mut().item_spacing.y = 1.5;
                                                ui.label(
                                                    RichText::new(if r.is_responder_route {
                                                        "[RESPONDER]"
                                                    } else if r.reachable {
                                                        "[EGRESS]"
                                                    } else {
                                                        "[ISOLATED]"
                                                    })
                                                    .size(8.5)
                                                    .strong()
                                                    .color(col),
                                                );
                                                ui.label(
                                                    RichText::new(format!(
                                                        "{} -> {}",
                                                        truncate_ribbon_text(&r.origin_label, 10),
                                                        truncate_ribbon_text(
                                                            &r.target_safe_zone,
                                                            10
                                                        ),
                                                    ))
                                                    .size(8.1)
                                                    .color(theme.text_primary),
                                                );
                                                ui.label(
                                                    RichText::new(format!(
                                                        "{:.0}m ({:.0}s) · Safe {:.0}",
                                                        r.distance_m,
                                                        r.estimated_time_sec,
                                                        r.safety_score_0_100,
                                                    ))
                                                    .size(8.0)
                                                    .monospace()
                                                    .color(theme.text_secondary),
                                                );
                                            });
                                        });
                                }
                            }
                        } else {
                            ui.label(
                                RichText::new("Click 'Run A*' in Root first.")
                                    .size(9.0)
                                    .color(theme.text_muted),
                            );
                        }
                    });
                }
            },
        );

        if recompute {
            actions.run_evacuation_routing = true;
        }
        if let Some(nl) = next_layer {
            self.evacuation_ribbon_layer = nl;
        }
    }

    // -------------------------------------------------------------------------
    // 6. EigenFlow Non-Linear & 4-Pillar Fusion Ribbon Deck (Layer 2 -> Layer 3)
    // -------------------------------------------------------------------------

    /// Renders EigenFlow Non-Linear Studio & 4-Pillar Eigen-Fusion as a fixed-height
    /// (`106.0px`) multi-layer horizontal-slide Dynamic Island Ribbon Deck.
    pub(super) fn render_eigenflow_ribbon_deck(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        actions: &mut SpatialHudActions,
        cap_w: f32,
    ) {
        let deck_w = cap_w.max(165.0);
        let layer = self.eigenflow_ribbon_layer.clone();
        let hdr = Self::render_ribbon_deck_row_a_header(
            ui,
            theme,
            deck_w,
            layer.header_icon(),
            &layer.breadcrumb_title(),
            "Return to previous EigenFlow layer or main Toolbox (Esc)",
            "Close EigenFlow Non-Linear Studio (Esc)",
            false,
        );
        let mut should_collapse = false;
        if matches!(
            handle_studio_header_nav(
                ui,
                &mut self.eigenflow_drawer_open,
                &mut self.eigenflow_ribbon_layer,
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

        let rep_opt = universal_canvas.last_eigenflow_report.clone();
        let mut next_layer: Option<EigenFlowRibbonLayer> = None;

        Self::render_ribbon_tray_frame(
            ui,
            theme,
            deck_w,
            106.0,
            ("layer2_eigenflow_ribbon", &layer),
            |ui| match &layer {
                EigenFlowRibbonLayer::Root => {
                    Self::ribbon_group(ui, theme, "3D & Export", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Target,
                            if universal_canvas.eigenflow_overlay_visible {
                                "EF 3D: ON"
                            } else {
                                "EF 3D"
                            },
                            universal_canvas.eigenflow_overlay_visible,
                            theme.accent_blue,
                            "Toggle 3D Pure WebGPU P1->P2 conduits & Pushover hinges",
                        )
                        .clicked()
                        {
                            actions.toggle_eigenflow_3d = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Cube3D,
                            if universal_canvas.eigen_fusion_overlay_visible {
                                "Fusion 3D"
                            } else {
                                "Fusion 3D"
                            },
                            universal_canvas.eigen_fusion_overlay_visible,
                            theme.accent_orange,
                            "Toggle 3D WebGPU Eigen-Fusion 4-pillar overlay",
                        )
                        .clicked()
                        {
                            actions.toggle_eigen_fusion_3d = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Document,
                            ".ifcx",
                            false,
                            theme.accent_blue,
                            "Export eigengraph::eigenflow IFCX layer",
                        )
                        .clicked()
                        {
                            actions.export_eigenflow_ifcx = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Printer,
                            "S-104",
                            false,
                            theme.accent_green,
                            "Export A3 Sheet S-104 Pure-Vector EigenFlow Annex",
                        )
                        .clicked()
                        {
                            actions.export_eigenflow_svg = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Printer,
                            "S-119",
                            false,
                            theme.accent_blue,
                            "Export A3 Sheet S-119 Pure-Vector Eigen-Fusion Proof",
                        )
                        .clicked()
                        {
                            actions.export_eigen_fusion_s119 = true;
                        }
                    });

                    Self::ribbon_group(ui, theme, "Studio Views", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Bolt,
                            "Woodbury",
                            false,
                            theme.accent_orange,
                            "Open Layer 3: Woodbury P1->P2 force redistribution",
                        )
                        .clicked()
                        {
                            self.eigenflow_drawer_tab = 0;
                            next_layer = Some(EigenFlowRibbonLayer::WoodburyP1P2);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::ChartLine,
                            "Pushover",
                            false,
                            theme.accent_blue,
                            "Open Layer 3: Nonlinear Pushover & ADRS capacity spectrum",
                        )
                        .clicked()
                        {
                            self.eigenflow_drawer_tab = 1;
                            next_layer = Some(EigenFlowRibbonLayer::PushoverAdrs);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::AlertTriangle,
                            "Cascade",
                            false,
                            theme.accent_red,
                            "Open Layer 3: Sequential progressive collapse cascade",
                        )
                        .clicked()
                        {
                            self.eigenflow_drawer_tab = 2;
                            next_layer = Some(EigenFlowRibbonLayer::CascadeRetrofit);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Sparkles,
                            "Fusion",
                            false,
                            theme.accent_green,
                            "Open Layer 3: 4-Pillar EigenGraph->EigenGate->EigenFlow->EigenThink",
                        )
                        .clicked()
                        {
                            self.eigenflow_drawer_tab = 3;
                            next_layer = Some(EigenFlowRibbonLayer::EigenFusion);
                        }
                    });

                    Self::ribbon_group(ui, theme, "Summary", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    if let Some(ref rep) = rep_opt {
                                        let wb = &rep.woodbury;
                                        ui.label(
                                            RichText::new(format!(
                                                "Lin {:.3} -> NL {:.3} | P1 #{}",
                                                rep.linear_eigengate_system,
                                                rep.non_linear_eigenflow_system,
                                                wb.disrupted_element_id,
                                            ))
                                            .size(8.7)
                                            .strong()
                                            .color(theme.accent_blue),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "m_s={:.3} · RRR={:.2} · {}",
                                                wb.stability_margin_ms,
                                                rep.cascade.final_residual_reserve_rrr,
                                                rep.cascade.verdict.label(),
                                            ))
                                            .size(8.2)
                                            .monospace()
                                            .color(match rep.cascade.verdict {
                                                EigenFlowCascadeVerdict::Arrested => {
                                                    theme.accent_green
                                                }
                                                EigenFlowCascadeVerdict::PartialCollapse => {
                                                    theme.accent_orange
                                                }
                                                EigenFlowCascadeVerdict::GlobalMechanism => {
                                                    theme.accent_red
                                                }
                                            }),
                                        );
                                    } else {
                                        ui.label(
                                            RichText::new("Evaluating EigenFlow Studio...")
                                                .size(9.0)
                                                .color(theme.text_muted),
                                        );
                                    }
                                });
                            });
                    });
                }
                EigenFlowRibbonLayer::WoodburyP1P2 => {
                    Self::ribbon_group(ui, theme, "Damage λ & P1", |ui| {
                        for (lam, lbl) in
                            [(0.0_f64, "0.00 Cut"), (0.25, "0.25 Sev"), (0.50, "0.50 Yld")]
                        {
                            let active = (universal_canvas
                                .eigenflow_config
                                .stiffness_retention_lambda
                                - lam)
                                .abs()
                                < 0.05;
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::SlidersPanel,
                                lbl,
                                active,
                                theme.accent_orange,
                                "Set P1 residual stiffness lambda",
                            )
                            .clicked()
                            {
                                actions.eigenflow_set_lambda = Some(lam);
                            }
                        }
                        if let Some(ref rep) = rep_opt {
                            for (eid, ename) in rep.woodbury.available_elements.iter().take(4) {
                                let active = rep.woodbury.disrupted_element_id == *eid;
                                let short =
                                    format!("#{eid} {}", ename.chars().take(5).collect::<String>());
                                if Self::ribbon_tool_tile(
                                    ui,
                                    theme,
                                    AppIcon::Target,
                                    &short,
                                    active,
                                    theme.accent_red,
                                    &format!("Disrupt Element #{eid} ({ename})"),
                                )
                                .clicked()
                                {
                                    actions.eigenflow_select_element = Some(*eid);
                                }
                            }
                        }
                    });
                    Self::ribbon_group(ui, theme, "P1->P2 Shed Forces", |ui| {
                        if let Some(ref rep) = rep_opt {
                            let wb = &rep.woodbury;
                            theme
                                .glass_subpill_frame(7, Margin::symmetric(8, 4))
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 2.0;
                                        ui.label(
                                            RichText::new(format!(
                                                "h_e={:.3} · m_s={:.3} · RRR={:.3} · μ={:.2}",
                                                wb.svd_leverage_he,
                                                wb.stability_margin_ms,
                                                wb.residual_reserve_ratio_rrr,
                                                wb.max_ductility_mu,
                                            ))
                                            .size(8.4)
                                            .monospace()
                                            .color(theme.accent_blue),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "Shed {:.1} kN · {}",
                                                wb.total_shed_force_kn,
                                                truncate_ribbon_text(
                                                    &wb.prescriptive_recommendation,
                                                    28
                                                ),
                                            ))
                                            .size(8.1)
                                            .color(if wb.is_mechanism {
                                                theme.accent_red
                                            } else {
                                                theme.text_primary
                                            }),
                                        );
                                    });
                                });
                            for m in wb.redistributed_p2.iter().take(4) {
                                let col = if m.is_critical_overload {
                                    theme.accent_red
                                } else if m.post_yield_dcr > 0.72 {
                                    theme.accent_orange
                                } else {
                                    theme.accent_blue
                                };
                                theme
                                    .glass_subpill_frame(7, Margin::symmetric(7, 4))
                                    .show(ui, |ui| {
                                        ui.vertical(|ui| {
                                            ui.spacing_mut().item_spacing.y = 1.5;
                                            ui.label(
                                                RichText::new(format!(
                                                    "#{} · {:.1} kN",
                                                    m.element_id, m.delta_n_kn
                                                ))
                                                .size(8.5)
                                                .strong()
                                                .color(col),
                                            );
                                            ui.label(
                                                RichText::new(format!(
                                                    "{:.0}% · DCR {:.2}",
                                                    m.share_pct, m.post_yield_dcr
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
                                RichText::new("Evaluating Woodbury P1->P2...")
                                    .size(9.0)
                                    .color(theme.text_muted),
                            );
                        }
                    });
                }
                EigenFlowRibbonLayer::PushoverAdrs => {
                    let n_steps = rep_opt
                        .as_ref()
                        .map(|r| r.pushover_csm.raw_pushover.steps.len().max(1))
                        .unwrap_or(12);
                    Self::ribbon_group(ui, theme, "Load & Step", |ui| {
                        for (pat, lbl) in [
                            (LateralLoadPattern::FirstModeModal, "1stMode"),
                            (LateralLoadPattern::UniformMass, "Uniform"),
                            (LateralLoadPattern::InvertedTriangular, "Triang"),
                        ] {
                            let active = universal_canvas.eigenflow_config.load_pattern == pat;
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Bolt,
                                lbl,
                                active,
                                theme.accent_blue,
                                pat.label(),
                            )
                            .clicked()
                            {
                                actions.eigenflow_set_pattern = Some(pat);
                            }
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::SkipBack,
                            "Prev",
                            false,
                            theme.accent_blue,
                            "Previous pushover step",
                        )
                        .clicked()
                        {
                            universal_canvas.eigenflow_pushover_playing = false;
                            universal_canvas.eigenflow_config.active_step_idx = universal_canvas
                                .eigenflow_config
                                .active_step_idx
                                .saturating_sub(1);
                        }
                        let play_lbl = if universal_canvas.eigenflow_pushover_playing {
                            "Pause"
                        } else {
                            "Play"
                        };
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            if universal_canvas.eigenflow_pushover_playing {
                                AppIcon::Pause
                            } else {
                                AppIcon::Play
                            },
                            play_lbl,
                            universal_canvas.eigenflow_pushover_playing,
                            theme.accent_green,
                            "Animate Pushover steps & 3D hinges",
                        )
                        .clicked()
                        {
                            universal_canvas.eigenflow_pushover_playing =
                                !universal_canvas.eigenflow_pushover_playing;
                            if universal_canvas.eigenflow_pushover_playing {
                                universal_canvas.eigenflow_overlay_visible = true;
                            }
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::SkipNext,
                            "Next",
                            false,
                            theme.accent_blue,
                            "Next pushover step",
                        )
                        .clicked()
                        {
                            universal_canvas.eigenflow_pushover_playing = false;
                            universal_canvas.eigenflow_config.active_step_idx = (universal_canvas
                                .eigenflow_config
                                .active_step_idx
                                + 1)
                            .min(n_steps.saturating_sub(1));
                        }
                    });
                    if let Some(ref rep) = rep_opt {
                        let raw = &rep.pushover_csm.raw_pushover;
                        let perf = &rep.pushover_csm.performance_point;
                        Self::ribbon_group(ui, theme, "Pushover & ADRS", |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                // Mini Pushover Curve
                                let (rect, _) = ui.allocate_exact_size(
                                    Vec2::new(88.0, 48.0),
                                    egui::Sense::hover(),
                                );
                                let p = ui.painter_at(rect);
                                p.rect_filled(rect, 4.0, theme.chart_surface_fill());
                                let max_d = raw
                                    .steps
                                    .iter()
                                    .map(|s| s.roof_drift_mm)
                                    .fold(perf.target_displacement_dt_mm, f64::max)
                                    .max(5.0)
                                    * 1.1;
                                let max_v = raw
                                    .steps
                                    .iter()
                                    .map(|s| s.base_shear_kn)
                                    .fold(perf.target_base_shear_vt_kn, f64::max)
                                    .max(10.0)
                                    * 1.15;
                                let to_pt = |d: f64, v: f64| -> Pos2 {
                                    Pos2::new(
                                        rect.left()
                                            + 5.0
                                            + ((d / max_d).clamp(0.0, 1.0) as f32)
                                                * (rect.width() - 10.0),
                                        rect.bottom()
                                            - 5.0
                                            - ((v / max_v).clamp(0.0, 1.0) as f32)
                                                * (rect.height() - 10.0),
                                    )
                                };
                                let mut pts = vec![to_pt(0.0, 0.0)];
                                for st in &raw.steps {
                                    pts.push(to_pt(st.roof_drift_mm, st.base_shear_kn));
                                }
                                if pts.len() >= 2 {
                                    p.add(egui::Shape::line(
                                        pts,
                                        Stroke::new(1.6, theme.accent_blue),
                                    ));
                                }
                                if let Some(st) =
                                    raw.steps.get(universal_canvas.eigenflow_config.active_step_idx)
                                {
                                    p.circle_filled(
                                        to_pt(st.roof_drift_mm, st.base_shear_kn),
                                        3.2,
                                        theme.accent_green,
                                    );
                                }
                                // Mini ADRS Curve
                                let (arect, _) = ui.allocate_exact_size(
                                    Vec2::new(88.0, 48.0),
                                    egui::Sense::hover(),
                                );
                                let ap = ui.painter_at(arect);
                                ap.rect_filled(arect, 4.0, theme.chart_surface_fill());
                                let cap_pts = &rep.pushover_csm.capacity_spectrum.points;
                                let red_pts =
                                    &rep.pushover_csm.demand_spectrum.reduced_inelastic_points;
                                let max_sd = cap_pts
                                    .iter()
                                    .chain(red_pts.iter())
                                    .map(|pt| pt.sd_mm())
                                    .fold(perf.sd_star_m * 1000.0, f64::max)
                                    .max(20.0)
                                    * 1.1;
                                let max_sa = cap_pts
                                    .iter()
                                    .chain(red_pts.iter())
                                    .map(|pt| pt.sa_g)
                                    .fold(perf.sa_star_g, f64::max)
                                    .max(0.25)
                                    * 1.15;
                                let to_adrs = |sd_mm: f64, sa_g: f64| -> Pos2 {
                                    Pos2::new(
                                        arect.left()
                                            + 5.0
                                            + ((sd_mm / max_sd).clamp(0.0, 1.0) as f32)
                                                * (arect.width() - 10.0),
                                        arect.bottom()
                                            - 5.0
                                            - ((sa_g / max_sa).clamp(0.0, 1.0) as f32)
                                                * (arect.height() - 10.0),
                                    )
                                };
                                let red_line: Vec<_> =
                                    red_pts.iter().map(|pt| to_adrs(pt.sd_mm(), pt.sa_g)).collect();
                                if red_line.len() >= 2 {
                                    ap.add(egui::Shape::line(
                                        red_line,
                                        Stroke::new(1.3, theme.accent_red),
                                    ));
                                }
                                let cap_line: Vec<_> =
                                    cap_pts.iter().map(|pt| to_adrs(pt.sd_mm(), pt.sa_g)).collect();
                                if cap_line.len() >= 2 {
                                    ap.add(egui::Shape::line(
                                        cap_line,
                                        Stroke::new(1.6, theme.accent_blue),
                                    ));
                                }
                                ap.circle_filled(
                                    to_adrs(perf.sd_star_m * 1000.0, perf.sa_star_g),
                                    3.2,
                                    theme.accent_green,
                                );
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 1.5;
                                    ui.label(
                                        RichText::new(format!(
                                            "Vy={:.0}kN · Vu={:.0}kN · Step {}/{}",
                                            raw.yield_base_shear_kn,
                                            raw.ultimate_base_shear_kn,
                                            universal_canvas.eigenflow_config.active_step_idx + 1,
                                            n_steps,
                                        ))
                                        .size(8.4)
                                        .monospace()
                                        .color(theme.text_primary),
                                    );
                                    ui.label(
                                        RichText::new(format!(
                                            "Sd*={:.1}mm · Sa*={:.3}g · Teff={:.2}s",
                                            perf.sd_star_m * 1000.0,
                                            perf.sa_star_g,
                                            perf.effective_period_teff_s,
                                        ))
                                        .size(8.2)
                                        .monospace()
                                        .color(theme.accent_blue),
                                    );
                                    ui.label(
                                        RichText::new(perf.performance_level.label())
                                            .size(8.2)
                                            .strong()
                                            .color(theme.accent_green),
                                    );
                                });
                            });
                        });
                    }
                }
                EigenFlowRibbonLayer::CascadeRetrofit => {
                    let n_waves = rep_opt
                        .as_ref()
                        .map(|r| r.cascade.waves.len().max(1))
                        .unwrap_or(1);
                    let active_wave = universal_canvas.eigenflow_active_cascade_wave;
                    Self::ribbon_group(ui, theme, "Collapse Waves", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::SkipBack,
                            "Wave -",
                            false,
                            theme.accent_blue,
                            "Step backward through collapse waves",
                        )
                        .clicked()
                        {
                            universal_canvas.eigenflow_active_cascade_wave =
                                active_wave.saturating_sub(1);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::SkipNext,
                            "Wave +",
                            false,
                            theme.accent_orange,
                            "Step forward through sequential collapse waves",
                        )
                        .clicked()
                        {
                            universal_canvas.eigenflow_active_cascade_wave =
                                (active_wave + 1).min(n_waves.saturating_sub(1));
                            universal_canvas.eigenflow_overlay_visible = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Bolt,
                            "Run Sens",
                            false,
                            theme.accent_green,
                            "Recompute Cascade + EigenGate Retrofit Advisor",
                        )
                        .clicked()
                        {
                            actions.run_eigenflow_studio = true;
                        }
                        if let Some(ref rep) = rep_opt {
                            for w in &rep.cascade.waves {
                                let is_cur = w.wave_index == active_wave;
                                if Self::ribbon_tool_tile(
                                    ui,
                                    theme,
                                    AppIcon::AlertTriangle,
                                    &format!("W{} (+{})", w.wave_index, w.failed_element_ids.len()),
                                    is_cur,
                                    theme.accent_orange,
                                    &format!("Wave {} | m_s={:.2}", w.wave_index, w.residual_stability_margin_ms),
                                )
                                .clicked()
                                {
                                    universal_canvas.eigenflow_active_cascade_wave = w.wave_index;
                                    universal_canvas.eigenflow_overlay_visible = true;
                                }
                            }
                        }
                    });
                    if let Some(ref rep) = rep_opt {
                        let cas = &rep.cascade;
                        Self::ribbon_group(ui, theme, "Cascade Audit", |ui| {
                            theme
                                .glass_subpill_frame(7, Margin::symmetric(8, 4))
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 2.0;
                                        ui.label(
                                            RichText::new(format!(
                                                "Init #{} · Failed {}/{} ({:.1}%) · DIF={:.2}x",
                                                cas.initiating_element_id,
                                                cas.total_failed_elements,
                                                cas.total_elements,
                                                cas.damage_ratio_pct,
                                                cas.ufc_dynamic_increase_factor,
                                            ))
                                            .size(8.4)
                                            .monospace()
                                            .color(theme.text_primary),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "{} · m_s={:.3} · RRR={:.2}",
                                                cas.verdict.label(),
                                                cas.final_stability_margin_ms,
                                                cas.final_residual_reserve_rrr,
                                            ))
                                            .size(8.3)
                                            .strong()
                                            .color(match cas.verdict {
                                                EigenFlowCascadeVerdict::Arrested => {
                                                    theme.accent_green
                                                }
                                                EigenFlowCascadeVerdict::PartialCollapse => {
                                                    theme.accent_orange
                                                }
                                                EigenFlowCascadeVerdict::GlobalMechanism => {
                                                    theme.accent_red
                                                }
                                            }),
                                        );
                                    });
                                });
                        });
                    }
                }
                EigenFlowRibbonLayer::EigenFusion => {
                    Self::ribbon_group(ui, theme, "Closed-Loop", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Bolt,
                            "Run Fusion",
                            false,
                            theme.accent_blue,
                            "Execute 4-pillar EigenGraph -> EigenGate -> EigenFlow audit",
                        )
                        .clicked()
                        {
                            actions.run_eigen_fusion_audit = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::CheckCircle,
                            "Auto-Conv",
                            false,
                            theme.accent_green,
                            "Auto-apply optimal Delta .ifcx retrofits until convergence",
                        )
                        .clicked()
                        {
                            actions.run_eigen_fusion_auto_converge = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Cube3D,
                            if universal_canvas.eigen_fusion_overlay_visible {
                                "3D ON"
                            } else {
                                "Fusion 3D"
                            },
                            universal_canvas.eigen_fusion_overlay_visible,
                            theme.accent_orange,
                            "Toggle 3D WebGPU Eigen-Fusion overlay",
                        )
                        .clicked()
                        {
                            actions.toggle_eigen_fusion_3d = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Document,
                            "LaTeX",
                            false,
                            theme.accent_orange,
                            "Export verification table (.tex)",
                        )
                        .clicked()
                        {
                            actions.export_eigen_fusion_latex = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Document,
                            "CSV",
                            false,
                            theme.accent_blue,
                            "Export telemetry (.csv)",
                        )
                        .clicked()
                        {
                            actions.export_eigen_fusion_csv = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Layers,
                            "Fusion .ifcx",
                            false,
                            theme.accent_green,
                            "Export eigengraph::fusion overlay (.ifcx)",
                        )
                        .clicked()
                        {
                            actions.export_eigen_fusion_ifcx = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Printer,
                            "S-119",
                            false,
                            theme.accent_blue,
                            "Export Sheet S-119 Proof",
                        )
                        .clicked()
                        {
                            actions.export_eigen_fusion_s119 = true;
                        }
                    });
                    Self::ribbon_group(ui, theme, "4-Pillar Trace", |ui| {
                        if let Some(ref fusion) = universal_canvas.last_eigen_fusion_report {
                            let overlay = fusion.to_ifcx_overlay();
                            let gate_col = match fusion.final_gate_decision {
                                FusionGateDecision::PassLinear => theme.accent_green,
                                FusionGateDecision::EscalateNonlinear => theme.accent_orange,
                                FusionGateDecision::KinematicReject => theme.accent_red,
                            };
                            theme
                                .glass_subpill_frame(7, Margin::symmetric(8, 4))
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 2.0;
                                        ui.label(
                                            RichText::new(format!(
                                                "{} · Gate {}->{} · Sav {:.1}%",
                                                if fusion.converged {
                                                    "Converged"
                                                } else {
                                                    "Review"
                                                },
                                                fusion.initial_gate_decision.short_code(),
                                                fusion.final_gate_decision.short_code(),
                                                fusion.compute_savings_pct,
                                            ))
                                            .size(8.6)
                                            .strong()
                                            .color(gate_col),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "ARI {:.3}->{:.3} · DCR {:.1}%->{:.1}%",
                                                overlay.baseline_min_ari,
                                                overlay.final_min_ari,
                                                overlay.baseline_max_dcr_pct,
                                                overlay.final_max_dcr_pct,
                                            ))
                                            .size(8.2)
                                            .monospace()
                                            .color(theme.text_primary),
                                        );
                                    });
                                });
                            for rec in fusion.iterations.iter().take(4) {
                                theme
                                    .glass_subpill_frame(7, Margin::symmetric(7, 4))
                                    .show(ui, |ui| {
                                        ui.vertical(|ui| {
                                            ui.spacing_mut().item_spacing.y = 1.5;
                                            ui.label(
                                                RichText::new(format!(
                                                    "Iter {} · {}",
                                                    rec.iteration,
                                                    rec.gate_decision.short_code(),
                                                ))
                                                .size(8.5)
                                                .strong()
                                                .color(theme.accent_blue),
                                            );
                                            ui.label(
                                                RichText::new(format!(
                                                    "ARI {:.3} · DCR {:.1}%",
                                                    rec.min_eigengate_ari, rec.max_dcr_pct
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
                                RichText::new("Click 'Run Fusion' or 'Auto-Conv' to evaluate.")
                                    .size(9.0)
                                    .color(theme.text_muted),
                            );
                        }
                    });
                }
            },
        );

        if let Some(nl) = next_layer {
            self.eigenflow_ribbon_layer = nl;
        }
    }

    // -------------------------------------------------------------------------
    // 7. Extreme Events (Blast & Fire) Ribbon Deck (Layer 2 -> Layer 3)
    // -------------------------------------------------------------------------

    /// Renders Extreme Events Studio (Blast `UFC 3-340-02` & Structural Fire `ISO 834/EC`)
    /// as a fixed-height (`106.0px`) multi-layer horizontal-slide Dynamic Island Ribbon Deck.
    pub(super) fn render_extreme_events_ribbon_deck(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        actions: &mut SpatialHudActions,
        cap_w: f32,
    ) {
        let deck_w = cap_w.max(165.0);
        let layer = self.extreme_events_ribbon_layer.clone();
        let hdr = Self::render_ribbon_deck_row_a_header(
            ui,
            theme,
            deck_w,
            layer.header_icon(),
            &layer.breadcrumb_title(),
            "Return to previous Extreme Events layer or main Toolbox (Esc)",
            "Close Extreme Events (Blast & Fire) (Esc)",
            false,
        );
        let mut should_collapse = false;
        if matches!(
            handle_studio_header_nav(
                ui,
                &mut self.extreme_events_drawer_open,
                &mut self.extreme_events_ribbon_layer,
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

        let mut next_layer: Option<ExtremeEventsRibbonLayer> = None;

        Self::render_ribbon_tray_frame(
            ui,
            theme,
            deck_w,
            106.0,
            ("layer2_extreme_events_ribbon", &layer),
            |ui| match &layer {
                ExtremeEventsRibbonLayer::Root => {
                    Self::ribbon_group(ui, theme, "3D & Export", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Target,
                            if universal_canvas.extreme_events_overlay_visible {
                                "Ext 3D: ON"
                            } else {
                                "Ext 3D"
                            },
                            universal_canvas.extreme_events_overlay_visible,
                            theme.accent_blue,
                            "Toggle 3D Pure WebGPU Blast shockwave & Fire plume",
                        )
                        .clicked()
                        {
                            actions.toggle_extreme_events_3d = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Document,
                            ".ifcx",
                            false,
                            theme.accent_blue,
                            "Export eigengraph::hazard::extreme_events IFCX",
                        )
                        .clicked()
                        {
                            actions.export_extreme_events_ifcx = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Printer,
                            "S-105",
                            false,
                            theme.accent_green,
                            "Export A3 Sheet S-105 Extreme Events Annex SVG",
                        )
                        .clicked()
                        {
                            actions.export_extreme_events_svg = true;
                        }
                    });

                    Self::ribbon_group(ui, theme, "Studio Views", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::AlertTriangle,
                            "Blast UFC",
                            false,
                            theme.accent_orange,
                            "Open Layer 3: Kingery-Bulmash Blast UFC 3-340-02",
                        )
                        .clicked()
                        {
                            self.extreme_events_drawer_tab = 0;
                            if universal_canvas.extreme_events_config.mode
                                != ExtremeEventMode::Combined
                            {
                                universal_canvas.extreme_events_config.mode =
                                    ExtremeEventMode::Blast;
                            }
                            actions.run_extreme_events = true;
                            next_layer = Some(ExtremeEventsRibbonLayer::BlastWave);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Flame,
                            "Fire ISO",
                            false,
                            theme.accent_red,
                            "Open Layer 3: Structural Fire ISO 834 / Eurocode",
                        )
                        .clicked()
                        {
                            self.extreme_events_drawer_tab = 1;
                            if universal_canvas.extreme_events_config.mode
                                != ExtremeEventMode::Combined
                            {
                                universal_canvas.extreme_events_config.mode =
                                    ExtremeEventMode::StructuralFire;
                            }
                            actions.run_extreme_events = true;
                            next_layer = Some(ExtremeEventsRibbonLayer::StructuralFire);
                        }
                    });

                    Self::ribbon_group(ui, theme, "Summary", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    if let Some(ref rep) =
                                        universal_canvas.last_extreme_events_report
                                    {
                                        let bw = &rep.blast_report.blast_wave;
                                        let fc = &rep.fire_compartment;
                                        ui.label(
                                            RichText::new(format!(
                                                "Blast: Z={:.2} · Pr={:.0}kPa · {}",
                                                bw.scaled_distance_z,
                                                bw.peak_reflected_overpressure_kpa,
                                                rep.worst_blast_damage.label(),
                                            ))
                                            .size(8.6)
                                            .strong()
                                            .color(theme.accent_orange),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "Fire {}: Tg={:.0}C · kE={:.2} · FRR={:.0}m",
                                                fc.story_label,
                                                fc.gas_temp_c,
                                                fc.ke_factor,
                                                fc.frr_minutes,
                                            ))
                                            .size(8.2)
                                            .monospace()
                                            .color(theme.text_primary),
                                        );
                                    } else {
                                        ui.label(
                                            RichText::new("Evaluating Extreme Events...")
                                                .size(9.0)
                                                .color(theme.text_muted),
                                        );
                                    }
                                });
                            });
                    });
                }
                ExtremeEventsRibbonLayer::BlastWave => {
                    Self::ribbon_group(ui, theme, "Charge & Standoff", |ui| {
                        for (ex, lbl) in [
                            (ExplosiveType::Tnt, "TNT"),
                            (ExplosiveType::Anfo, "ANFO"),
                            (ExplosiveType::C4, "C-4"),
                        ] {
                            let active =
                                universal_canvas.extreme_events_config.explosive_type == ex;
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::AlertTriangle,
                                lbl,
                                active,
                                theme.accent_red,
                                ex.label(),
                            )
                            .clicked()
                            {
                                universal_canvas.extreme_events_config.explosive_type = ex;
                                universal_canvas.extreme_events_config.mode =
                                    ExtremeEventMode::Blast;
                                actions.run_extreme_events = true;
                            }
                        }
                        for (kg, lbl) in [(100.0_f64, "100kg"), (250.0, "250kg"), (500.0, "500kg")]
                        {
                            let active = (universal_canvas
                                .extreme_events_config
                                .explosive_mass_kg
                                - kg)
                                .abs()
                                < 10.0;
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::BoxPackage,
                                lbl,
                                active,
                                theme.accent_orange,
                                "Charge mass W",
                            )
                            .clicked()
                            {
                                universal_canvas.extreme_events_config.explosive_mass_kg = kg;
                                actions.run_extreme_events = true;
                            }
                        }
                        for (r_m, lbl) in [(8.0_f64, "R 8m"), (12.0, "R 12m"), (20.0, "R 20m")] {
                            let active = (universal_canvas
                                .extreme_events_config
                                .standoff_distance_m
                                - r_m)
                                .abs()
                                < 1.0;
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::RulerSquare,
                                lbl,
                                active,
                                theme.accent_blue,
                                "Standoff distance R",
                            )
                            .clicked()
                            {
                                universal_canvas.extreme_events_config.standoff_distance_m = r_m;
                                actions.run_extreme_events = true;
                            }
                        }
                        let burst_lbl = match universal_canvas.extreme_events_config.burst_type {
                            BurstType::SurfaceBurst => "Surface",
                            BurstType::FreeAirBurst => "FreeAir",
                        };
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Globe,
                            burst_lbl,
                            false,
                            theme.accent_blue,
                            "Toggle Surface / FreeAir burst",
                        )
                        .clicked()
                        {
                            universal_canvas.extreme_events_config.burst_type =
                                match universal_canvas.extreme_events_config.burst_type {
                                    BurstType::SurfaceBurst => BurstType::FreeAirBurst,
                                    BurstType::FreeAirBurst => BurstType::SurfaceBurst,
                                };
                            actions.run_extreme_events = true;
                        }
                    });
                    if let Some(ref rep) = universal_canvas.last_extreme_events_report {
                        let bw = &rep.blast_report.blast_wave;
                        let be = &rep.blast_eigenflow;
                        Self::ribbon_group(ui, theme, "Blast P(t) & P1", |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                let (rect, _) = ui.allocate_exact_size(
                                    Vec2::new(104.0, 48.0),
                                    egui::Sense::hover(),
                                );
                                let p = ui.painter_at(rect);
                                p.rect_filled(rect, 4.0, theme.chart_surface_fill());
                                let th = &rep.blast_report.time_history_samples;
                                let max_t = th
                                    .iter()
                                    .map(|s| s.time_ms)
                                    .fold(1.0_f64, f64::max)
                                    .max(1.0);
                                let max_p = th
                                    .iter()
                                    .map(|s| s.blast_pressure_kpa.max(0.0))
                                    .fold(bw.peak_reflected_overpressure_kpa, f64::max)
                                    .max(10.0);
                                let max_y = th
                                    .iter()
                                    .map(|s| s.displacement_mm.abs())
                                    .fold(1.0_f64, f64::max);
                                let to_p = |t: f64, v: f64, vmax: f64| -> Pos2 {
                                    Pos2::new(
                                        rect.left()
                                            + 5.0
                                            + ((t / max_t).clamp(0.0, 1.0) as f32)
                                                * (rect.width() - 10.0),
                                        rect.bottom()
                                            - 5.0
                                            - ((v / vmax).clamp(0.0, 1.0) as f32)
                                                * (rect.height() - 10.0),
                                    )
                                };
                                let p_pts: Vec<_> = th
                                    .iter()
                                    .map(|s| to_p(s.time_ms, s.blast_pressure_kpa.max(0.0), max_p))
                                    .collect();
                                if p_pts.len() >= 2 {
                                    p.add(egui::Shape::line(
                                        p_pts,
                                        Stroke::new(1.5, theme.accent_red),
                                    ));
                                }
                                let y_pts: Vec<_> = th
                                    .iter()
                                    .map(|s| to_p(s.time_ms, s.displacement_mm.abs(), max_y))
                                    .collect();
                                if y_pts.len() >= 2 {
                                    p.add(egui::Shape::line(
                                        y_pts,
                                        Stroke::new(1.4, theme.accent_blue),
                                    ));
                                }
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    ui.label(
                                        RichText::new(format!(
                                            "Z={:.2} · Pso={:.0} · Pr={:.0}kPa · μ={:.2}",
                                            bw.scaled_distance_z,
                                            bw.peak_incident_overpressure_kpa,
                                            bw.peak_reflected_overpressure_kpa,
                                            rep.blast_report.dynamic_ductility_ratio,
                                        ))
                                        .size(8.4)
                                        .monospace()
                                        .color(theme.accent_orange),
                                    );
                                    ui.label(
                                        RichText::new(format!(
                                            "P1 #{} (λ={:.2}) -> m_s={:.3} · EF {:.3}",
                                            be.critical_p1_element_id,
                                            be.derived_lambda,
                                            be.woodbury_ms,
                                            be.eigenflow_score,
                                        ))
                                        .size(8.2)
                                        .monospace()
                                        .color(if be.is_progressive_collapse_risk {
                                            theme.accent_red
                                        } else {
                                            theme.accent_green
                                        }),
                                    );
                                });
                            });
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Bolt,
                                "Send P1",
                                false,
                                theme.accent_blue,
                                "Open EigenFlow Woodbury P1->P2 with blast-damaged lambda",
                            )
                            .clicked()
                            {
                                actions.extreme_send_to_eigenflow =
                                    Some((be.critical_p1_element_id, be.derived_lambda));
                            }
                        });
                    }
                }
                ExtremeEventsRibbonLayer::StructuralFire => {
                    Self::ribbon_group(ui, theme, "Curve & Protection", |ui| {
                        for (cv, lbl) in [
                            (FireCurveKind::Iso834Standard, "ISO 834"),
                            (FireCurveKind::AstmE119, "ASTM"),
                            (FireCurveKind::EurocodeHydrocarbon, "HC"),
                        ] {
                            let active = universal_canvas.extreme_events_config.fire_curve == cv;
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Flame,
                                lbl,
                                active,
                                theme.accent_red,
                                cv.label(),
                            )
                            .clicked()
                            {
                                universal_canvas.extreme_events_config.fire_curve = cv;
                                universal_canvas.extreme_events_config.mode =
                                    ExtremeEventMode::StructuralFire;
                                actions.run_extreme_events = true;
                            }
                        }
                        for (pr, lbl) in [
                            (FireProtectionKind::Unprotected, "Bare"),
                            (FireProtectionKind::SprayedMineralFiber, "SFRM"),
                            (FireProtectionKind::IntumescentCoating, "Intum"),
                        ] {
                            let active =
                                universal_canvas.extreme_events_config.protection_kind == pr;
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Shield,
                                lbl,
                                active,
                                theme.accent_orange,
                                pr.label(),
                            )
                            .clicked()
                            {
                                universal_canvas.extreme_events_config.protection_kind = pr;
                                actions.run_extreme_events = true;
                            }
                        }
                        for st_idx in 0..3usize {
                            let active =
                                universal_canvas.extreme_events_config.fire_story_idx == st_idx;
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Building,
                                &format!("L{}", st_idx + 1),
                                active,
                                theme.accent_blue,
                                "Select ignited story",
                            )
                            .clicked()
                            {
                                universal_canvas.extreme_events_config.fire_story_idx = st_idx;
                                actions.run_extreme_events = true;
                            }
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::SkipBack,
                            "-15m",
                            false,
                            theme.accent_blue,
                            "Step fire exposure -15 min",
                        )
                        .clicked()
                        {
                            universal_canvas.fire_sim_playing = false;
                            universal_canvas.extreme_events_config.exposure_minutes =
                                (universal_canvas.extreme_events_config.exposure_minutes - 15.0)
                                    .max(0.0);
                            actions.run_extreme_events = true;
                        }
                        let fplay = if universal_canvas.fire_sim_playing {
                            "Pause"
                        } else {
                            "Play"
                        };
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            if universal_canvas.fire_sim_playing {
                                AppIcon::Pause
                            } else {
                                AppIcon::Play
                            },
                            fplay,
                            universal_canvas.fire_sim_playing,
                            theme.accent_green,
                            "Animate 0..180 min fire curve",
                        )
                        .clicked()
                        {
                            universal_canvas.fire_sim_playing = !universal_canvas.fire_sim_playing;
                            if universal_canvas.fire_sim_playing {
                                universal_canvas.extreme_events_overlay_visible = true;
                                universal_canvas.extreme_events_config.mode =
                                    ExtremeEventMode::StructuralFire;
                            }
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::SkipNext,
                            "+15m",
                            false,
                            theme.accent_blue,
                            "Step fire exposure +15 min",
                        )
                        .clicked()
                        {
                            universal_canvas.fire_sim_playing = false;
                            universal_canvas.extreme_events_config.exposure_minutes =
                                (universal_canvas.extreme_events_config.exposure_minutes + 15.0)
                                    .min(180.0);
                            actions.run_extreme_events = true;
                        }
                    });
                    if let Some(ref rep) = universal_canvas.last_extreme_events_report {
                        let fc = &rep.fire_compartment;
                        let fe = &rep.fire_eigenflow;
                        Self::ribbon_group(ui, theme, "Thermal & P1", |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                let (rect, _) = ui.allocate_exact_size(
                                    Vec2::new(104.0, 48.0),
                                    egui::Sense::hover(),
                                );
                                let p = ui.painter_at(rect);
                                p.rect_filled(rect, 4.0, theme.chart_surface_fill());
                                let fs = &rep.fire_report.time_history_samples;
                                let max_t = fs
                                    .iter()
                                    .map(|s| s.time_minutes)
                                    .fold(180.0_f64, f64::max)
                                    .max(30.0);
                                let max_temp = fs
                                    .iter()
                                    .map(|s| s.gas_temp_c)
                                    .fold(1100.0_f64, f64::max)
                                    .max(600.0);
                                let to_ft = |t: f64, val: f64, vmax: f64| -> Pos2 {
                                    Pos2::new(
                                        rect.left()
                                            + 5.0
                                            + ((t / max_t).clamp(0.0, 1.0) as f32)
                                                * (rect.width() - 10.0),
                                        rect.bottom()
                                            - 5.0
                                            - ((val / vmax).clamp(0.0, 1.0) as f32)
                                                * (rect.height() - 10.0),
                                    )
                                };
                                let tg_line: Vec<_> = fs
                                    .iter()
                                    .map(|s| to_ft(s.time_minutes, s.gas_temp_c, max_temp))
                                    .collect();
                                if tg_line.len() >= 2 {
                                    p.add(egui::Shape::line(
                                        tg_line,
                                        Stroke::new(1.5, theme.accent_red),
                                    ));
                                }
                                let tm_line: Vec<_> = fs
                                    .iter()
                                    .map(|s| to_ft(s.time_minutes, s.member_temp_c, max_temp))
                                    .collect();
                                if tm_line.len() >= 2 {
                                    p.add(egui::Shape::line(
                                        tm_line,
                                        Stroke::new(1.4, theme.accent_orange),
                                    ));
                                }
                                let mx = rect.left()
                                    + 5.0
                                    + ((rep.config.exposure_minutes / max_t).clamp(0.0, 1.0)
                                        as f32)
                                        * (rect.width() - 10.0);
                                p.line_segment(
                                    [
                                        Pos2::new(mx, rect.top() + 3.0),
                                        Pos2::new(mx, rect.bottom() - 3.0),
                                    ],
                                    Stroke::new(1.2, theme.accent_green),
                                );
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    ui.label(
                                        RichText::new(format!(
                                            "{} @ {:.0}m: Tg={:.0}C · Tm={:.0}C",
                                            fc.story_label,
                                            rep.config.exposure_minutes,
                                            fc.gas_temp_c,
                                            fc.member_temp_c,
                                        ))
                                        .size(8.4)
                                        .monospace()
                                        .color(theme.accent_orange),
                                    );
                                    ui.label(
                                        RichText::new(format!(
                                            "kE={:.2} · ky={:.2} · FRR={:.0}m · m_s={:.3}",
                                            fc.ke_factor,
                                            fc.ky_factor,
                                            fc.frr_minutes,
                                            fe.woodbury_ms,
                                        ))
                                        .size(8.2)
                                        .monospace()
                                        .color(if fe.is_progressive_collapse_risk {
                                            theme.accent_red
                                        } else {
                                            theme.accent_green
                                        }),
                                    );
                                });
                            });
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Bolt,
                                "Therm P1",
                                false,
                                theme.accent_blue,
                                "Open EigenFlow with thermal stiffness retention kE(T)",
                            )
                            .clicked()
                            {
                                actions.extreme_send_to_eigenflow =
                                    Some((fe.critical_p1_element_id, fe.derived_lambda));
                            }
                        });
                    }
                }
            },
        );

        if let Some(nl) = next_layer {
            self.extreme_events_ribbon_layer = nl;
        }
    }
}
