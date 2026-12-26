//! Pixel-identical fixed-height (`106.0px`) multi-layer horizontal-slide Ribbon Decks
//! for the final 7 MEP, Urban Infrastructure, Construction & Governance studios (Update 8/10 -> `v0.9.6`):
//! - Building MEP Systems Studio (`Layer 2 -> Layer 3`)
//! - 3D Clash & BCF 2.1 Coordination Guardrail (`Layer 2 -> Layer 3`)
//! - Subsurface Urban Utilities & Underground X-Ray (`Layer 2 -> Layer 3`)
//! - City-to-BIM Hub & Smart Road Intersections (`Layer 2 -> Layer 3`)
//! - 4D/5D/6D Construction Sequence, S-Curve & Carbon LCA (`Layer 2 -> Layer 3`)
//! - Field QA/QC & 1D Rebar BBS Cutting-Stock Optimizer (`Layer 2 -> Layer 3`)
//! - IFCX Governance, District Risk Field & Permit Compliance (`Layer 2 -> Layer 3`)

use super::ribbon_decks::truncate_ribbon_text;
use super::studio_ribbon_decks::{handle_studio_header_nav, DeckHeaderAction};
use super::*;
use egui::{Color32, CornerRadius, DragValue, Margin, Pos2, RichText, TextEdit, Ui, Vec2};

use crate::core::construction_lca_studio::{ConcreteMixGrade, SteelSmeltingRoute};
use crate::core::ifcx_collab::{
    apply_conflict_resolution, format_conflict_value_preview, resolve_all_conflicts,
    CollabDiscipline, ConflictResolution, DistrictRiskMetric,
};
use crate::core::mep_engine::{FireHazardClass, HvacSystemPreset};
use crate::core::trade_study::{PermitClauseStatus, TradeStudyObjective};
use crate::icons::AppIcon;
use crate::theme::MacTheme;
use crate::views::UniversalCanvasState;

impl SpatialWorkspaceState {
    // -------------------------------------------------------------------------
    // 1. Building MEP Systems Ribbon Deck (Layer 2 -> Layer 3)
    // -------------------------------------------------------------------------

    /// Renders Building MEP Systems Studio (`HVAC`, `Plumbing`, `Electrical`, `Fire Sprinkler`)
    /// as a fixed-height (`106.0px`) multi-layer horizontal-slide Dynamic Island Ribbon Deck.
    pub(super) fn render_mep_ribbon_deck(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        actions: &mut SpatialHudActions,
        cap_w: f32,
    ) {
        let deck_w = cap_w.max(165.0);
        let layer = self.mep_ribbon_layer.clone();
        let hdr = Self::render_ribbon_deck_row_a_header(
            ui,
            theme,
            deck_w,
            layer.header_icon(),
            &layer.breadcrumb_title(),
            "Return to previous MEP Studio layer or main Toolbox (Esc)",
            "Close Building MEP Systems Studio (Esc)",
            false,
        );
        let mut should_collapse = false;
        if matches!(
            handle_studio_header_nav(
                ui,
                &mut self.mep_drawer_open,
                &mut self.mep_ribbon_layer,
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

        let rep_opt = universal_canvas.last_mep_report.clone();
        let mut next_layer: Option<MepRibbonLayer> = None;

        Self::render_ribbon_tray_frame(
            ui,
            theme,
            deck_w,
            106.0,
            ("layer2_mep_ribbon", &layer),
            |ui| match &layer {
                MepRibbonLayer::Root => {
                    self.mep_drawer_tab = 0;
                    Self::ribbon_group(ui, theme, "Actions", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Recycle,
                            "Run MEP",
                            false,
                            theme.accent_green,
                            "Size HVAC ducts, Plumbing DN risers, 3-Phase Electrical & NFPA 13 Fire Sprinkler",
                        )
                        .clicked()
                        {
                            universal_canvas.mep_overlay_visible = true;
                            actions.run_mep_systems = true;
                        }
                        let ov_on = universal_canvas.mep_overlay_visible;
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Cube3D,
                            if ov_on { "3D MEP ON" } else { "3D MEP" },
                            ov_on,
                            theme.accent_green,
                            "Toggle 3D Pure WebGPU MEP ducts, pipes, cable trays & risers",
                        )
                        .clicked()
                        {
                            actions.toggle_mep_3d = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Book,
                            "S-116",
                            false,
                            theme.accent_green,
                            "Export Archival A3 Pure-Vector Sheet S-116 Building MEP Annex (.svg)",
                        )
                        .clicked()
                        {
                            actions.export_mep_s116 = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Document,
                            ".ifcx",
                            false,
                            theme.accent_blue,
                            "Export eigengraph::mep::systems IFCX (.ifcx)",
                        )
                        .clicked()
                        {
                            actions.export_mep_ifcx = true;
                        }
                    });

                    Self::ribbon_group(ui, theme, "HVAC Preset", |ui| {
                        for preset in HvacSystemPreset::ALL {
                            let active = universal_canvas.mep_config.hvac_preset == preset;
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Wrench,
                                preset.short_label(),
                                active,
                                theme.accent_blue,
                                preset.label(),
                            )
                            .clicked()
                            {
                                universal_canvas.mep_config.hvac_preset = preset;
                                universal_canvas.mep_overlay_visible = true;
                                actions.run_mep_systems = true;
                            }
                        }
                    });

                    Self::ribbon_group(ui, theme, "Sub-Views", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::SlidersPanel,
                            "Params",
                            false,
                            theme.accent_orange,
                            "Tune fire hazard class, density, plenum drop & 3D discipline visibility",
                        )
                        .clicked()
                        {
                            next_layer = Some(MepRibbonLayer::DesignParams);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Flame,
                            "Fire/Risers",
                            false,
                            theme.accent_red,
                            "Inspect NFPA 13 fire sprinkler hydraulics & 3D conduit riser ledger",
                        )
                        .clicked()
                        {
                            next_layer = Some(MepRibbonLayer::FireAndRisers);
                        }
                    });

                    Self::ribbon_group(ui, theme, "MEP Summary", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 1.5;
                                    if let Some(ref rep) = rep_opt {
                                        let col = if rep.all_codes_compliant {
                                            theme.accent_green
                                        } else {
                                            theme.accent_orange
                                        };
                                        ui.label(
                                            RichText::new(format!(
                                                "GFA {:.0}m² · {} occ · ${:.0}k [{}]",
                                                rep.total_gfa_m2,
                                                rep.occupants,
                                                rep.estimated_mep_cost_usd / 1000.0,
                                                if rep.all_codes_compliant { "PASS" } else { "REVIEW" },
                                            ))
                                            .size(8.5)
                                            .strong()
                                            .color(col),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "HVAC {:.1}TR ({:.0}x{:.0}mm) · COP {:.1}",
                                                rep.cooling_tr,
                                                rep.duct_width_mm,
                                                rep.duct_height_mm,
                                                rep.config.hvac_preset.cop(),
                                            ))
                                            .size(8.0)
                                            .monospace()
                                            .color(theme.accent_blue),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "DN{:.0} {:.1}L/s · {:.1}kVA ΔV{:.2}%",
                                                rep.plumbing_pipe_dn_mm,
                                                rep.plumbing_peak_flow_ls,
                                                rep.elec_demand_kva,
                                                rep.elec_voltage_drop_pct,
                                            ))
                                            .size(8.0)
                                            .monospace()
                                            .color(theme.text_muted),
                                        );
                                    } else {
                                        ui.label(
                                            RichText::new("No MEP run yet")
                                                .size(8.8)
                                                .strong()
                                                .color(theme.text_primary),
                                        );
                                        ui.label(
                                            RichText::new("Click Run MEP or pick HVAC Preset")
                                                .size(8.0)
                                                .color(theme.text_muted),
                                        );
                                    }
                                });
                            });
                    });
                }

                MepRibbonLayer::DesignParams => {
                    self.mep_drawer_tab = 0;
                    let cfg = &mut universal_canvas.mep_config;
                    let mut changed = false;

                    Self::ribbon_group(ui, theme, "Fire Hazard", |ui| {
                        for hz in FireHazardClass::ALL {
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Flame,
                                hz.short_label(),
                                cfg.fire_hazard == hz,
                                theme.accent_red,
                                hz.label(),
                            )
                            .clicked()
                            {
                                cfg.fire_hazard = hz;
                                changed = true;
                            }
                        }
                    });

                    Self::ribbon_group(ui, theme, "Plenum & Density", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new("Occ:").size(8.1).color(theme.text_muted));
                                        changed |= ui
                                            .add(
                                                DragValue::new(
                                                    &mut cfg.occupant_density_m2_per_person,
                                                )
                                                .range(4.0..=35.0)
                                                .speed(0.5)
                                                .suffix("m²/p"),
                                            )
                                            .changed();
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new("Plenum:").size(8.1).color(theme.text_muted));
                                        changed |= ui
                                            .add(
                                                DragValue::new(&mut cfg.plenum_drop_below_slab_m)
                                                    .range(0.25..=1.10)
                                                    .speed(0.05)
                                                    .suffix("m"),
                                            )
                                            .changed();
                                    });
                                });
                            });
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Sun,
                            "OTTV Link",
                            cfg.couple_solar_ottv,
                            theme.accent_orange,
                            "Couple Solar OTTV envelope thermal load into HVAC chiller sizing",
                        )
                        .clicked()
                        {
                            cfg.couple_solar_ottv = !cfg.couple_solar_ottv;
                            changed = true;
                        }
                    });

                    Self::ribbon_group(ui, theme, "3D Filters", |ui| {
                        for (lbl, flag) in [
                            ("HVAC", &mut cfg.show_hvac),
                            ("Plumb", &mut cfg.show_plumbing),
                            ("Elec", &mut cfg.show_electrical),
                            ("Fire", &mut cfg.show_fire),
                        ] {
                            let active = *flag;
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Layers,
                                lbl,
                                active,
                                theme.accent_blue,
                                &format!("Toggle 3D visibility of {lbl} conduits"),
                            )
                            .clicked()
                            {
                                *flag = !active;
                            }
                        }
                    });

                    if changed {
                        universal_canvas.mep_overlay_visible = true;
                        actions.run_mep_systems = true;
                    }
                }

                MepRibbonLayer::FireAndRisers => {
                    self.mep_drawer_tab = 1;
                    Self::ribbon_group(ui, theme, "NFPA 13 Fire", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 1.5;
                                    if let Some(ref rep) = rep_opt {
                                        ui.label(
                                            RichText::new(format!(
                                                "{} · {} Heads",
                                                rep.fire.hazard_class.short_label(),
                                                rep.fire.total_sprinkler_heads,
                                            ))
                                            .size(8.6)
                                            .strong()
                                            .color(theme.accent_red),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "Main DN{:.0} · Pump {:.0}L/m",
                                                rep.fire.sprinkler_main_dn_mm,
                                                rep.fire.fire_pump_flow_lpm,
                                            ))
                                            .size(8.0)
                                            .monospace()
                                            .color(theme.text_primary),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "Head {:.0}kPa · Tank {:.0}m³",
                                                rep.fire.fire_pump_head_kpa, rep.fire.water_tank_m3,
                                            ))
                                            .size(8.0)
                                            .monospace()
                                            .color(theme.text_muted),
                                        );
                                    } else {
                                        ui.label(
                                            RichText::new("Run MEP to compute fire hydraulics.")
                                                .size(8.4)
                                                .color(theme.text_muted),
                                        );
                                    }
                                });
                            });
                    });

                    Self::ribbon_group(ui, theme, "3D Conduits", |ui| {
                        if let Some(ref rep) = rep_opt {
                            for seg in rep.segments_3d.iter().take(12) {
                                theme
                                    .glass_subpill_frame(7, Margin::symmetric(7, 4))
                                    .show(ui, |ui| {
                                        ui.vertical(|ui| {
                                            ui.spacing_mut().item_spacing.y = 1.5;
                                            ui.label(
                                                RichText::new(truncate_ribbon_text(&seg.tag, 16))
                                                    .size(8.2)
                                                    .strong()
                                                    .color(theme.accent_blue),
                                            );
                                            ui.label(
                                                RichText::new(if seg.is_riser {
                                                    "Vertical Riser"
                                                } else {
                                                    "Floor Branch"
                                                })
                                                .size(7.9)
                                                .color(theme.text_primary),
                                            );
                                            ui.label(
                                                RichText::new(truncate_ribbon_text(
                                                    &seg.flow_label,
                                                    20,
                                                ))
                                                .size(7.8)
                                                .monospace()
                                                .color(theme.text_muted),
                                            );
                                        });
                                    });
                            }
                        }
                    });
                }
            },
        );

        if let Some(n) = next_layer {
            self.mep_ribbon_layer = n;
        }
    }

    // -------------------------------------------------------------------------
    // 2. 3D Clash & BCF 2.1 Coordination Guardrail Ribbon Deck
    // -------------------------------------------------------------------------

    /// Renders 3D Clash & BCF Coordination Guardrail as a fixed-height (`106.0px`)
    /// multi-layer horizontal-slide Dynamic Island Ribbon Deck.
    pub(super) fn render_clash_ribbon_deck(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        actions: &mut SpatialHudActions,
        cap_w: f32,
    ) {
        let deck_w = cap_w.max(165.0);
        let layer = self.clash_ribbon_layer.clone();
        let hdr = Self::render_ribbon_deck_row_a_header(
            ui,
            theme,
            deck_w,
            layer.header_icon(),
            &layer.breadcrumb_title(),
            "Return to previous Clash Guardrail layer or main Toolbox (Esc)",
            "Close 3D Clash & BCF Guardrail (Esc)",
            false,
        );
        let mut should_collapse = false;
        if matches!(
            handle_studio_header_nav(
                ui,
                &mut self.clash_drawer_open,
                &mut self.clash_ribbon_layer,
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

        let rep_opt = universal_canvas.last_clash_report.clone();
        let mut next_layer: Option<ClashRibbonLayer> = None;

        Self::render_ribbon_tray_frame(
            ui,
            theme,
            deck_w,
            106.0,
            ("layer2_clash_ribbon", &layer),
            |ui| match &layer {
                ClashRibbonLayer::Root => {
                    self.clash_drawer_tab = 0;
                    Self::ribbon_group(ui, theme, "Actions", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::AlertTriangle,
                            "Scan",
                            false,
                            theme.accent_orange,
                            "Scan 3D Structure (Beams/Cols/Walls) x MEP x Openings",
                        )
                        .clicked()
                        {
                            universal_canvas.clash_overlay_visible = true;
                            actions.run_clash_guardrail = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Wrench,
                            "Auto-Fix",
                            false,
                            theme.accent_green,
                            "Lower ceiling plenum drop to clear structural beam soffits and re-verify",
                        )
                        .clicked()
                        {
                            actions.auto_resolve_clashes = true;
                        }
                        let ov_on = universal_canvas.clash_overlay_visible;
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Target,
                            if ov_on { "3D Pins ON" } else { "3D Pins" },
                            ov_on,
                            theme.accent_red,
                            "Toggle 3D Pure WebGPU Clash Beacons & Interference Volumes",
                        )
                        .clicked()
                        {
                            actions.toggle_clash_3d = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Book,
                            "S-117",
                            false,
                            theme.accent_orange,
                            "Export Archival A3 Pure-Vector Sheet S-117 Clash & BCF 2.1 Annex (.svg)",
                        )
                        .clicked()
                        {
                            actions.export_clash_s117 = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Document,
                            ".ifcx",
                            false,
                            theme.accent_blue,
                            "Export eigengraph::coordination::clash_bcf IFCX (.ifcx)",
                        )
                        .clicked()
                        {
                            actions.export_clash_ifcx = true;
                        }
                    });

                    Self::ribbon_group(ui, theme, "Sub-Views", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::SlidersPanel,
                            "Rules",
                            false,
                            theme.accent_blue,
                            "Configure clearance tolerance & cross-discipline clash checks",
                        )
                        .clicked()
                        {
                            next_layer = Some(ClashRibbonLayer::RulesAndTolerance);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Clipboard,
                            "BCF Ledger",
                            false,
                            theme.accent_orange,
                            "Inspect BCF 2.1 coordination issue cards & resolution actions",
                        )
                        .clicked()
                        {
                            next_layer = Some(ClashRibbonLayer::BcfIssueLedger);
                        }
                    });

                    Self::ribbon_group(ui, theme, "Clash Scorecard", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 1.5;
                                    if let Some(ref rep) = rep_opt {
                                        let col = if rep.coordination_pass {
                                            theme.accent_green
                                        } else {
                                            theme.accent_red
                                        };
                                        ui.label(
                                            RichText::new(format!(
                                                "Hard {} · Warn {} · Slv {} [{}]",
                                                rep.hard_clashes,
                                                rep.clearance_warnings,
                                                rep.sleeve_advisories,
                                                if rep.coordination_pass { "CLEAR" } else { "ACTION" },
                                            ))
                                            .size(8.5)
                                            .strong()
                                            .color(col),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "Pairs {} · Max Pen {:.0}mm",
                                                rep.total_checked_pairs, rep.max_penetration_mm,
                                            ))
                                            .size(8.0)
                                            .monospace()
                                            .color(theme.accent_blue),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "Rec. Plenum Drop {:.2} m",
                                                rep.recommended_plenum_drop_m,
                                            ))
                                            .size(8.0)
                                            .monospace()
                                            .color(theme.text_muted),
                                        );
                                    } else {
                                        ui.label(
                                            RichText::new("No clash scan yet")
                                                .size(8.8)
                                                .strong()
                                                .color(theme.text_primary),
                                        );
                                        ui.label(
                                            RichText::new("Click Scan to run 3D clash audit")
                                                .size(8.0)
                                                .color(theme.text_muted),
                                        );
                                    }
                                });
                            });
                    });
                }

                ClashRibbonLayer::RulesAndTolerance => {
                    self.clash_drawer_tab = 0;
                    let cfg = &mut universal_canvas.clash_config;
                    let mut changed = false;

                    Self::ribbon_group(ui, theme, "Clearance", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 5))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new("Tol:").size(8.2).color(theme.text_muted));
                                    changed |= ui
                                        .add(
                                            DragValue::new(&mut cfg.clearance_tolerance_mm)
                                                .range(10.0..=250.0)
                                                .speed(5.0)
                                                .suffix(" mm"),
                                        )
                                        .changed();
                                });
                            });
                    });

                    Self::ribbon_group(ui, theme, "Rule Toggles", |ui| {
                        for (lbl, flag, tip) in [
                            ("Str×MEP", &mut cfg.check_structure_vs_mep, "Check Structure × MEP × Openings"),
                            ("MEP×MEP", &mut cfg.check_mep_vs_mep, "Check Cross-Discipline MEP × MEP"),
                            ("Sleeves", &mut cfg.include_sleeve_advisories, "Include Slab Riser Sleeve Advisories"),
                            ("Hard Only", &mut cfg.show_hard_only, "Highlight Hard Clashes Only"),
                        ] {
                            let active = *flag;
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::CheckCircle,
                                lbl,
                                active,
                                theme.accent_blue,
                                tip,
                            )
                            .clicked()
                            {
                                *flag = !active;
                                changed = true;
                            }
                        }
                    });

                    if changed {
                        universal_canvas.clash_overlay_visible = true;
                        actions.run_clash_guardrail = true;
                    }
                }

                ClashRibbonLayer::BcfIssueLedger => {
                    self.clash_drawer_tab = 1;
                    Self::ribbon_group(ui, theme, "BCF 2.1 Issues", |ui| {
                        if let Some(ref rep) = rep_opt {
                            if rep.clashes.is_empty() {
                                theme
                                    .glass_subpill_frame(7, Margin::symmetric(8, 5))
                                    .show(ui, |ui| {
                                        ui.label(
                                            RichText::new("Zero interferences at current tolerance.")
                                                .size(8.6)
                                                .strong()
                                                .color(theme.accent_green),
                                        );
                                    });
                            } else {
                                for c in rep.clashes.iter().take(16) {
                                    theme
                                        .glass_subpill_frame(7, Margin::symmetric(7, 4))
                                        .show(ui, |ui| {
                                            ui.vertical(|ui| {
                                                ui.spacing_mut().item_spacing.y = 1.5;
                                                ui.label(
                                                    RichText::new(format!(
                                                        "[{}] {}",
                                                        c.severity.short_label(),
                                                        truncate_ribbon_text(&c.bcf_guid, 12)
                                                    ))
                                                    .size(8.2)
                                                    .strong()
                                                    .color(theme.accent_orange),
                                                );
                                                ui.label(
                                                    RichText::new(format!(
                                                        "{} vs {} ({:.0}mm)",
                                                        truncate_ribbon_text(&c.element_a_tag, 9),
                                                        truncate_ribbon_text(&c.element_b_tag, 9),
                                                        c.penetration_mm
                                                    ))
                                                    .size(7.9)
                                                    .monospace()
                                                    .color(theme.text_primary),
                                                );
                                                ui.label(
                                                    RichText::new(truncate_ribbon_text(
                                                        &c.recommended_action,
                                                        22,
                                                    ))
                                                    .size(7.8)
                                                    .color(theme.text_muted),
                                                );
                                            });
                                        });
                                }
                            }
                        } else {
                            theme
                                .glass_subpill_frame(7, Margin::symmetric(8, 4))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new("Run Scan to inspect BCF 2.1 ledger.")
                                            .size(8.4)
                                            .color(theme.text_muted),
                                    );
                                });
                        }
                    });
                }
            },
        );

        if let Some(n) = next_layer {
            self.clash_ribbon_layer = n;
        }
    }

    // -------------------------------------------------------------------------
    // 3. Subsurface Urban Utilities & Underground X-Ray Ribbon Deck
    // -------------------------------------------------------------------------

    /// Renders Subsurface Urban Utilities Network & Underground X-Ray as a fixed-height (`106.0px`)
    /// multi-layer horizontal-slide Dynamic Island Ribbon Deck.
    pub(super) fn render_utilities_ribbon_deck(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        actions: &mut SpatialHudActions,
        cap_w: f32,
    ) {
        let deck_w = cap_w.max(165.0);
        let layer = self.utilities_ribbon_layer.clone();
        let hdr = Self::render_ribbon_deck_row_a_header(
            ui,
            theme,
            deck_w,
            layer.header_icon(),
            &layer.breadcrumb_title(),
            "Return to previous Urban Utilities layer or main Toolbox (Esc)",
            "Close Urban Utilities & X-Ray Studio (Esc)",
            false,
        );
        let mut should_collapse = false;
        if matches!(
            handle_studio_header_nav(
                ui,
                &mut self.utilities_drawer_open,
                &mut self.utilities_ribbon_layer,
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

        let rep_opt = universal_canvas.last_urban_utilities_report.clone();
        let mut next_layer: Option<UtilitiesRibbonLayer> = None;

        Self::render_ribbon_tray_frame(
            ui,
            theme,
            deck_w,
            106.0,
            ("layer2_utilities_ribbon", &layer),
            |ui| match &layer {
                UtilitiesRibbonLayer::Root => {
                    self.utilities_drawer_tab = 0;
                    Self::ribbon_group(ui, theme, "Actions", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Layers,
                            "Evaluate",
                            false,
                            theme.accent_blue,
                            "Route Water, Sewer/Storm & 20kV Power along IfcRoad splines",
                        )
                        .clicked()
                        {
                            universal_canvas.urban_utilities_overlay_visible = true;
                            actions.run_urban_utilities = true;
                        }
                        let xray_on = universal_canvas.urban_utilities_config.xray_underground;
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Pulse,
                            if xray_on { "X-Ray ON" } else { "X-Ray" },
                            xray_on,
                            theme.accent_green,
                            "Render buried utilities through terrain & roadways via WebGPU X-Ray",
                        )
                        .clicked()
                        {
                            actions.toggle_urban_utilities_xray = true;
                        }
                        let ov_on = universal_canvas.urban_utilities_overlay_visible;
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Cube3D,
                            if ov_on { "3D Pipes ON" } else { "3D Pipes" },
                            ov_on,
                            theme.accent_blue,
                            "Toggle 3D Pure WebGPU Subsurface Utility Mains & Plants",
                        )
                        .clicked()
                        {
                            actions.toggle_urban_utilities_3d = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Book,
                            "S-118",
                            false,
                            theme.accent_green,
                            "Export Archival A3 Sheet S-118 Urban Utilities & Intersections (.svg)",
                        )
                        .clicked()
                        {
                            actions.export_city_infra_s118 = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Document,
                            ".ifcx",
                            false,
                            theme.accent_orange,
                            "Export eigengraph::gis::urban_utilities IFCX (.ifcx)",
                        )
                        .clicked()
                        {
                            actions.export_urban_utilities_ifcx = true;
                        }
                    });

                    Self::ribbon_group(ui, theme, "Sub-Views", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::SlidersPanel,
                            "Capacities",
                            false,
                            theme.accent_green,
                            "Toggle Water/Sewer/20kV corridors & edit plant capacities",
                        )
                        .clicked()
                        {
                            next_layer = Some(UtilitiesRibbonLayer::CapacitiesAndLayers);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Building,
                            "Trunks/Plants",
                            false,
                            theme.accent_orange,
                            "Inspect trunk lengths, CAPEX & plant node locations",
                        )
                        .clicked()
                        {
                            next_layer = Some(UtilitiesRibbonLayer::PipesAndPlants);
                        }
                    });

                    Self::ribbon_group(ui, theme, "Demand vs Supply", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 1.5;
                                    if let Some(ref rep) = rep_opt {
                                        let b = &rep.balance;
                                        let col = if rep.all_utilities_adequate {
                                            theme.accent_green
                                        } else {
                                            theme.accent_red
                                        };
                                        ui.label(
                                            RichText::new(format!(
                                                "Corr {} · Parcels {} [{}]",
                                                rep.road_corridor_count,
                                                rep.connected_parcels,
                                                if rep.all_utilities_adequate {
                                                    "BALANCED"
                                                } else {
                                                    "OVERLOAD"
                                                },
                                            ))
                                            .size(8.5)
                                            .strong()
                                            .color(col),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "W DN{} {:.0}% · S DN{} {:.0}%",
                                                b.water_trunk_dn_mm,
                                                b.water_utilization_pct,
                                                b.sewer_trunk_dn_mm,
                                                b.sewer_utilization_pct,
                                            ))
                                            .size(8.0)
                                            .monospace()
                                            .color(theme.accent_blue),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "20kV {:.2}/{:.1}MVA ({:.0}%) ΔV{:.2}%",
                                                b.power_demand_mva,
                                                b.substation_capacity_mva,
                                                b.power_utilization_pct,
                                                b.voltage_drop_pct,
                                            ))
                                            .size(8.0)
                                            .monospace()
                                            .color(theme.text_muted),
                                        );
                                    } else {
                                        ui.label(
                                            RichText::new("No utilities routing yet")
                                                .size(8.8)
                                                .strong()
                                                .color(theme.text_primary),
                                        );
                                        ui.label(
                                            RichText::new("Click Evaluate to route trunks")
                                                .size(8.0)
                                                .color(theme.text_muted),
                                        );
                                    }
                                });
                            });
                    });
                }

                UtilitiesRibbonLayer::CapacitiesAndLayers => {
                    self.utilities_drawer_tab = 0;
                    let cfg = &mut universal_canvas.urban_utilities_config;
                    let mut changed = false;

                    Self::ribbon_group(ui, theme, "Corridors", |ui| {
                        for (lbl, flag) in [
                            ("Water", &mut cfg.show_water),
                            ("Sewer", &mut cfg.show_sewer),
                            ("20kV", &mut cfg.show_power),
                        ] {
                            let active = *flag;
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Layers,
                                lbl,
                                active,
                                theme.accent_blue,
                                &format!("Show {lbl} subsurface corridor mains"),
                            )
                            .clicked()
                            {
                                *flag = !active;
                                changed = true;
                            }
                        }
                    });

                    Self::ribbon_group(ui, theme, "Plant Capacities", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new("Rain:").size(8.1).color(theme.text_muted));
                                        changed |= ui
                                            .add(
                                                DragValue::new(&mut cfg.design_rainfall_mm_hr)
                                                    .range(20.0..=240.0)
                                                    .speed(2.0)
                                                    .suffix("mm/h"),
                                            )
                                            .changed();
                                        ui.label(RichText::new("WTP:").size(8.1).color(theme.text_muted));
                                        changed |= ui
                                            .add(
                                                DragValue::new(&mut cfg.water_supply_capacity_lps)
                                                    .range(10.0..=1500.0)
                                                    .speed(2.0)
                                                    .suffix("L/s"),
                                            )
                                            .changed();
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new("SWD:").size(8.1).color(theme.text_muted));
                                        changed |= ui
                                            .add(
                                                DragValue::new(&mut cfg.sewer_plant_capacity_lps)
                                                    .range(20.0..=4000.0)
                                                    .speed(5.0)
                                                    .suffix("L/s"),
                                            )
                                            .changed();
                                        ui.label(RichText::new("Sub:").size(8.1).color(theme.text_muted));
                                        changed |= ui
                                            .add(
                                                DragValue::new(&mut cfg.substation_capacity_mva)
                                                    .range(1.0..=250.0)
                                                    .speed(0.5)
                                                    .suffix("MVA"),
                                            )
                                            .changed();
                                    });
                                });
                            });
                    });

                    if changed {
                        universal_canvas.urban_utilities_overlay_visible = true;
                        actions.run_urban_utilities = true;
                    }
                }

                UtilitiesRibbonLayer::PipesAndPlants => {
                    self.utilities_drawer_tab = 1;
                    Self::ribbon_group(ui, theme, "Trunk Totals", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 1.5;
                                    if let Some(ref rep) = rep_opt {
                                        ui.label(
                                            RichText::new(format!(
                                                "CAPEX ${:.0}k",
                                                rep.estimated_infra_capex_usd * 0.001
                                            ))
                                            .size(8.6)
                                            .strong()
                                            .color(theme.accent_green),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "W {:.0}m · S {:.0}m",
                                                rep.total_water_length_m, rep.total_sewer_length_m
                                            ))
                                            .size(8.0)
                                            .monospace()
                                            .color(theme.text_primary),
                                        );
                                        ui.label(
                                            RichText::new(format!("20kV {:.0}m", rep.total_power_length_m))
                                                .size(8.0)
                                                .monospace()
                                                .color(theme.text_muted),
                                        );
                                    } else {
                                        ui.label(
                                            RichText::new("Run Evaluate for trunk totals.")
                                                .size(8.4)
                                                .color(theme.text_muted),
                                        );
                                    }
                                });
                            });
                    });

                    Self::ribbon_group(ui, theme, "Plants", |ui| {
                        if let Some(ref rep) = rep_opt {
                            for p in &rep.plants_3d {
                                theme
                                    .glass_subpill_frame(7, Margin::symmetric(7, 4))
                                    .show(ui, |ui| {
                                        ui.vertical(|ui| {
                                            ui.spacing_mut().item_spacing.y = 1.5;
                                            ui.label(
                                                RichText::new(format!(
                                                    "{} ({})",
                                                    p.tag,
                                                    p.discipline.short_label()
                                                ))
                                                .size(8.2)
                                                .strong()
                                                .color(theme.accent_blue),
                                            );
                                            ui.label(
                                                RichText::new(truncate_ribbon_text(
                                                    &p.capacity_label,
                                                    18,
                                                ))
                                                .size(7.9)
                                                .monospace()
                                                .color(theme.text_primary),
                                            );
                                            ui.label(
                                                RichText::new(format!(
                                                    "({:.0}m, {:.0}m)",
                                                    p.center_enu_m[0], p.center_enu_m[1]
                                                ))
                                                .size(7.8)
                                                .monospace()
                                                .color(theme.text_muted),
                                            );
                                        });
                                    });
                            }
                        }
                    });
                }
            },
        );

        if let Some(n) = next_layer {
            self.utilities_ribbon_layer = n;
        }
    }

    // -------------------------------------------------------------------------
    // 4. City-to-BIM Hub & Smart Road Intersections Ribbon Deck
    // -------------------------------------------------------------------------

    /// Renders City-to-BIM Promotion, Smart Intersections & Real-World Earth Streamer
    /// as a fixed-height (`106.0px`) multi-layer horizontal-slide Dynamic Island Ribbon Deck.
    pub(super) fn render_city_hub_ribbon_deck(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        actions: &mut SpatialHudActions,
        cap_w: f32,
    ) {
        let deck_w = cap_w.max(165.0);
        let layer = self.city_hub_ribbon_layer.clone();
        let hdr = Self::render_ribbon_deck_row_a_header(
            ui,
            theme,
            deck_w,
            layer.header_icon(),
            &layer.breadcrumb_title(),
            "Return to previous City Hub layer or main Toolbox (Esc)",
            "Close City-to-BIM & Intersections Studio (Esc)",
            false,
        );
        let mut should_collapse = false;
        if matches!(
            handle_studio_header_nav(
                ui,
                &mut self.city_hub_drawer_open,
                &mut self.city_hub_ribbon_layer,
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

        let promo_opt = universal_canvas.last_promotion_summary.clone();
        let inter_opt = universal_canvas.last_intersection_report.clone();
        let bundle_meta = universal_canvas.last_real_world_bundle_meta.clone();
        let hazard_opt = universal_canvas.last_real_world_hazard.clone();
        let hits_snap = self.geo_search_hits.clone();
        let mut next_layer: Option<CityHubRibbonLayer> = None;
        let mut pending_site_load: Option<(f64, f64, String)> = None;

        Self::render_ribbon_tray_frame(
            ui,
            theme,
            deck_w,
            106.0,
            ("layer2_city_hub_ribbon", &layer),
            |ui| match &layer {
                CityHubRibbonLayer::Root => {
                    self.city_hub_drawer_tab = 0;
                    Self::ribbon_group(ui, theme, "Actions", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Building,
                            "Promote Max",
                            false,
                            theme.accent_green,
                            "Promote highest-GFA city parcel to editable 6-DOF OpenBIM",
                        )
                        .clicked()
                        {
                            actions.promote_city_zone_to_bim = Some(None);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::NodesGraph,
                            "Junctions",
                            false,
                            theme.accent_blue,
                            "Detect T-Junctions, Crosses, Roundabouts & evaluate HCM LOS",
                        )
                        .clicked()
                        {
                            actions.run_road_intersections = true;
                        }
                        let r_on = universal_canvas.intersection_config.prefer_roundabouts;
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::CircleShape,
                            if r_on { "Roundabout" } else { "Signalized" },
                            r_on,
                            theme.accent_blue,
                            "Toggle between Modern Roundabouts and Signalized Crosses",
                        )
                        .clicked()
                        {
                            actions.toggle_roundabout_mode = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Book,
                            "S-118",
                            false,
                            theme.accent_green,
                            "Export Archival A3 Sheet S-118 Urban Utilities & Intersections (.svg)",
                        )
                        .clicked()
                        {
                            actions.export_city_infra_s118 = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Document,
                            ".ifcx",
                            false,
                            theme.accent_orange,
                            "Export eigengraph::gis::city_intersections IFCX (.ifcx)",
                        )
                        .clicked()
                        {
                            actions.export_intersections_ifcx = true;
                        }
                    });

                    Self::ribbon_group(ui, theme, "Sub-Views", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Sparkles,
                            "Parcels",
                            false,
                            theme.accent_green,
                            "Browse promotable city parcels or spawn demo coastal city",
                        )
                        .clicked()
                        {
                            next_layer = Some(CityHubRibbonLayer::PromoteParcels);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::NodesGraph,
                            "Junctions",
                            false,
                            theme.accent_blue,
                            "Tune intersection geometry & inspect HCM Level of Service",
                        )
                        .clicked()
                        {
                            next_layer = Some(CityHubRibbonLayer::Intersections);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Globe,
                            "Real Earth",
                            false,
                            theme.accent_orange,
                            "Search global address/coordinates & stream live DEM + OSM",
                        )
                        .clicked()
                        {
                            next_layer = Some(CityHubRibbonLayer::RealWorldEarth);
                        }
                    });

                    Self::ribbon_group(ui, theme, "Promoted BIM", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 1.5;
                                    if let Some(ref ps) = promo_opt {
                                        ui.label(
                                            RichText::new(truncate_ribbon_text(&ps.summary_line, 28))
                                                .size(8.4)
                                                .strong()
                                                .color(theme.accent_green),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "Lvl {} · Col {} · Bm {} · Wl {}",
                                                ps.levels, ps.columns, ps.beams, ps.walls
                                            ))
                                            .size(8.0)
                                            .monospace()
                                            .color(theme.text_primary),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "Opn {} · Slb {} · Ftg {}",
                                                ps.openings, ps.slabs, ps.footings
                                            ))
                                            .size(8.0)
                                            .monospace()
                                            .color(theme.text_muted),
                                        );
                                    } else {
                                        ui.label(
                                            RichText::new("No parcel promoted yet")
                                                .size(8.8)
                                                .strong()
                                                .color(theme.text_primary),
                                        );
                                        ui.label(
                                            RichText::new("Promote Max or open Parcels")
                                                .size(8.0)
                                                .color(theme.text_muted),
                                        );
                                    }
                                });
                            });
                    });
                }

                CityHubRibbonLayer::PromoteParcels => {
                    self.city_hub_drawer_tab = 0;
                    let zones_snap: Vec<_> = universal_canvas
                        .city_scene
                        .zones
                        .iter()
                        .filter_map(|z| z.synthesize_procedural_building().map(|b| (z.id, b)))
                        .take(8)
                        .collect();

                    Self::ribbon_group(ui, theme, "District Parcels", |ui| {
                        if zones_snap.is_empty() {
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Sparkles,
                                "Demo City",
                                false,
                                theme.accent_orange,
                                "Generate coastal highway, junctions & zoned parcels",
                            )
                            .clicked()
                            {
                                universal_canvas.synthesize_demo_coastal_highway();
                                universal_canvas.auto_populate_road_parcels();
                                actions.run_road_intersections = true;
                            }
                        } else {
                            for (zid, b) in &zones_snap {
                                let is_promoted =
                                    universal_canvas.city_scene.promoted_zone_id == Some(*zid);
                                theme
                                    .glass_subpill_frame(7, Margin::symmetric(7, 4))
                                    .show(ui, |ui| {
                                        ui.vertical(|ui| {
                                            ui.spacing_mut().item_spacing.y = 1.5;
                                            ui.label(
                                                RichText::new(truncate_ribbon_text(&b.name, 16))
                                                    .size(8.2)
                                                    .strong()
                                                    .color(theme.text_primary),
                                            );
                                            ui.label(
                                                RichText::new(format!("{}F · {:.0}m²", b.floors, b.gfa_m2))
                                                    .size(7.9)
                                                    .monospace()
                                                    .color(theme.text_muted),
                                            );
                                            if Self::glass_pill_button(
                                                ui,
                                                theme,
                                                None,
                                                if is_promoted { "Active" } else { "Promote" },
                                                is_promoted,
                                                theme.accent_green,
                                                "Promote this parcel building to 6-DOF OpenBIM",
                                            )
                                            .clicked()
                                            {
                                                actions.promote_city_zone_to_bim = Some(Some(*zid));
                                            }
                                        });
                                    });
                            }
                        }
                    });
                }

                CityHubRibbonLayer::Intersections => {
                    self.city_hub_drawer_tab = 1;
                    let cfg = &mut universal_canvas.intersection_config;
                    let mut changed = false;

                    Self::ribbon_group(ui, theme, "Controls", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::CircleShape,
                            "Roundabout",
                            cfg.prefer_roundabouts,
                            theme.accent_blue,
                            "Modern Landscaped Roundabouts",
                        )
                        .clicked()
                        {
                            cfg.prefer_roundabouts = !cfg.prefer_roundabouts;
                            changed = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Layers,
                            "Crosswalks",
                            cfg.auto_crosswalks,
                            theme.accent_green,
                            "Painted Zebra Crosswalks",
                        )
                        .clicked()
                        {
                            cfg.auto_crosswalks = !cfg.auto_crosswalks;
                            changed = true;
                        }
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new("Snap:").size(8.1).color(theme.text_muted));
                                        changed |= ui
                                            .add(
                                                DragValue::new(&mut cfg.snap_radius_m)
                                                    .range(4.0..=24.0)
                                                    .speed(0.5)
                                                    .suffix("m"),
                                            )
                                            .changed();
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new("PHF:").size(8.1).color(theme.text_muted));
                                        changed |= ui
                                            .add(
                                                DragValue::new(&mut cfg.peak_hour_factor)
                                                    .range(0.65..=1.0)
                                                    .speed(0.02)
                                                    .max_decimals(2),
                                            )
                                            .changed();
                                    });
                                });
                            });
                    });

                    if changed {
                        universal_canvas.city_scene.prefer_roundabouts = cfg.prefer_roundabouts;
                        actions.run_road_intersections = true;
                    }

                    Self::ribbon_group(ui, theme, "HCM LOS", |ui| {
                        if let Some(ref rep) = inter_opt {
                            theme
                                .glass_subpill_frame(7, Margin::symmetric(8, 4))
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 1.5;
                                        ui.label(
                                            RichText::new(if rep.all_los_acceptable {
                                                "LOS ACCEPTABLE"
                                            } else {
                                                "LOS CONGESTED"
                                            })
                                            .size(8.4)
                                            .strong()
                                            .color(if rep.all_los_acceptable {
                                                theme.accent_green
                                            } else {
                                                theme.accent_red
                                            }),
                                        );
                                        ui.label(
                                            RichText::new(truncate_ribbon_text(
                                                &rep.summary_verdict,
                                                26,
                                            ))
                                            .size(7.9)
                                            .monospace()
                                            .color(theme.text_secondary),
                                        );
                                    });
                                });
                            for inter in rep.intersections.iter().take(8) {
                                theme
                                    .glass_subpill_frame(7, Margin::symmetric(7, 4))
                                    .show(ui, |ui| {
                                        ui.vertical(|ui| {
                                            ui.spacing_mut().item_spacing.y = 1.5;
                                            ui.label(
                                                RichText::new(format!(
                                                    "{} [{}]",
                                                    truncate_ribbon_text(&inter.name, 10),
                                                    inter.kind.short_label()
                                                ))
                                                .size(8.2)
                                                .strong()
                                                .color(theme.text_primary),
                                            );
                                            ui.label(
                                                RichText::new(format!(
                                                    "{}br · {:.0} vph",
                                                    inter.branch_count, inter.peak_vph
                                                ))
                                                .size(7.9)
                                                .monospace()
                                                .color(theme.text_secondary),
                                            );
                                            ui.label(
                                                RichText::new(format!(
                                                    "{:.1}s ({})",
                                                    inter.avg_delay_sec,
                                                    inter.los.short_label()
                                                ))
                                                .size(7.9)
                                                .monospace()
                                                .color(theme.accent_blue),
                                            );
                                        });
                                    });
                            }
                        } else {
                            theme
                                .glass_subpill_frame(7, Margin::symmetric(8, 4))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new("Run Junctions to compute HCM LOS.")
                                            .size(8.4)
                                            .color(theme.text_muted),
                                    );
                                });
                        }
                    });
                }

                CityHubRibbonLayer::RealWorldEarth => {
                    self.city_hub_drawer_tab = 2;
                    Self::ribbon_group(ui, theme, "Search & Stream", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(7, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    ui.horizontal(|ui| {
                                        let resp = ui.add(
                                            TextEdit::singleline(&mut self.geo_search_query)
                                                .hint_text("City or lat,lon")
                                                .desired_width(130.0),
                                        );
                                        let enter = resp.lost_focus()
                                            && ui.input(|i| i.key_pressed(egui::Key::Enter));
                                        if Self::glass_pill_button(
                                            ui,
                                            theme,
                                            Some(AppIcon::Search),
                                            "Go",
                                            false,
                                            theme.accent_blue,
                                            "Search global address via Nominatim + offline catalog",
                                        )
                                        .clicked()
                                            || enter
                                        {
                                            let q = self.geo_search_query.trim().to_string();
                                            if !q.is_empty() {
                                                if let Some((la, lo)) =
                                                    crate::core::gis::parse_raw_lat_lon(&q)
                                                {
                                                    pending_site_load = Some((
                                                        la,
                                                        lo,
                                                        format!("{la:.4}, {lo:.4}"),
                                                    ));
                                                } else {
                                                    self.geo_stream_busy = true;
                                                    self.geo_stream_status =
                                                        format!("Searching '{q}'...");
                                                    let _ =
                                                        crate::core::web_bridge::geo_stream_geocode(
                                                            &q,
                                                        );
                                                }
                                            }
                                        }
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new("R:").size(8.0).color(theme.text_muted),
                                        );
                                        for r_m in [150.0_f64, 220.0, 350.0, 500.0] {
                                            if Self::glass_pill_button(
                                                ui,
                                                theme,
                                                None,
                                                format!("{r_m:.0}m"),
                                                (self.geo_stream_radius_m - r_m).abs() < 1.0,
                                                theme.accent_blue,
                                                "Site stream radius",
                                            )
                                            .clicked()
                                            {
                                                self.geo_stream_radius_m = r_m;
                                            }
                                        }
                                    });
                                });
                            });
                        let (la, lo) = universal_canvas.ground_origin_lat_lon;
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Globe,
                            if self.geo_stream_busy {
                                "Streaming..."
                            } else {
                                "Load Earth"
                            },
                            self.geo_stream_busy,
                            theme.accent_green,
                            "Fetch real Open-Meteo elevation TIN & OpenStreetMap buildings/roads",
                        )
                        .clicked()
                        {
                            pending_site_load =
                                Some((la, lo, format!("Site ({la:.4}, {lo:.4})")));
                        }
                    });

                    Self::ribbon_group(ui, theme, "Earth Actions", |ui| {
                        let c_on = universal_canvas.show_terrain_contours;
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Mountain,
                            if c_on { "Contours ON" } else { "Contours" },
                            c_on,
                            theme.accent_green,
                            "Toggle 3D TIN iso-elevation contours",
                        )
                        .clicked()
                        {
                            universal_canvas.show_terrain_contours = !c_on;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Wrench,
                            "Auto-Grade",
                            false,
                            theme.accent_orange,
                            "Grade flat foundation pad onto DEM TIN & compute Cut/Fill m3",
                        )
                        .clicked()
                        {
                            actions.auto_grade_pad = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Sparkles,
                            "OSM->LOD400",
                            false,
                            theme.accent_orange,
                            "Replace largest OSM footprint with Architectural LOD 400 BIM & grade pad",
                        )
                        .clicked()
                        {
                            actions.replace_osm_footprint_lod400 = Some(None);
                        }
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 1.5;
                                    ui.label(
                                        RichText::new(truncate_ribbon_text(
                                            &self.geo_stream_status,
                                            26,
                                        ))
                                        .size(8.2)
                                        .strong()
                                        .color(if self.geo_stream_busy {
                                            theme.accent_orange
                                        } else {
                                            theme.accent_blue
                                        }),
                                    );
                                    if let Some((_, _, ref lbl, b_cnt, r_cnt, min_z, max_z)) =
                                        bundle_meta
                                    {
                                        ui.label(
                                            RichText::new(format!(
                                                "{} · {:.0}..{:.0}m · {}b/{}r",
                                                truncate_ribbon_text(lbl, 12),
                                                min_z,
                                                max_z,
                                                b_cnt,
                                                r_cnt
                                            ))
                                            .size(7.9)
                                            .monospace()
                                            .color(theme.text_primary),
                                        );
                                    }
                                    if let Some(ref hz) = hazard_opt {
                                        ui.label(
                                            RichText::new(truncate_ribbon_text(
                                                &hz.advisory_summary,
                                                26,
                                            ))
                                            .size(7.8)
                                            .color(theme.accent_orange),
                                        );
                                    }
                                });
                            });
                    });

                    if !hits_snap.is_empty() {
                        Self::ribbon_group(ui, theme, "Geocode Hits", |ui| {
                            for hit in hits_snap.iter().take(4) {
                                theme
                                    .glass_subpill_frame(7, Margin::symmetric(7, 4))
                                    .show(ui, |ui| {
                                        ui.vertical(|ui| {
                                            ui.spacing_mut().item_spacing.y = 1.5;
                                            ui.label(
                                                RichText::new(truncate_ribbon_text(
                                                    &hit.display_name,
                                                    18,
                                                ))
                                                .size(8.1)
                                                .color(theme.text_primary),
                                            );
                                            if Self::glass_pill_button(
                                                ui,
                                                theme,
                                                Some(AppIcon::MapPin),
                                                "Fly & Load",
                                                false,
                                                theme.accent_green,
                                                "Fly Earth camera and stream DEM + OSM",
                                            )
                                            .clicked()
                                            {
                                                pending_site_load = Some((
                                                    hit.lat,
                                                    hit.lon,
                                                    hit.display_name.clone(),
                                                ));
                                            }
                                        });
                                    });
                            }
                        });
                    }
                }
            },
        );

        if let Some((la, lo, lbl)) = pending_site_load {
            self.trigger_real_world_site_load(la, lo, &lbl);
        }
        if let Some(n) = next_layer {
            self.city_hub_ribbon_layer = n;
        }
    }

    // -------------------------------------------------------------------------
    // 5. 4D/5D/6D Construction Sequence, S-Curve & Carbon LCA Ribbon Deck
    // -------------------------------------------------------------------------

    /// Renders 4D/5D/6D Construction Sequence, AHSP Cost S-Curve & EN 15978 Carbon LCA Studio
    /// as a fixed-height (`106.0px`) multi-layer horizontal-slide Dynamic Island Ribbon Deck.
    pub(super) fn render_construction_lca_ribbon_deck(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        actions: &mut SpatialHudActions,
        cap_w: f32,
    ) {
        let deck_w = cap_w.max(165.0);
        let layer = self.construction_lca_ribbon_layer.clone();
        let hdr = Self::render_ribbon_deck_row_a_header(
            ui,
            theme,
            deck_w,
            layer.header_icon(),
            &layer.breadcrumb_title(),
            "Return to previous 4D/5D/6D Studio layer or main Toolbox (Esc)",
            "Close 4D/5D/6D Sequence & Carbon LCA Studio (Esc)",
            false,
        );
        let mut should_collapse = false;
        if matches!(
            handle_studio_header_nav(
                ui,
                &mut self.construction_lca_drawer_open,
                &mut self.construction_lca_ribbon_layer,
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

        let rep_opt = universal_canvas.last_construction_lca_report.clone();
        let mut next_layer: Option<ConstructionLcaRibbonLayer> = None;

        Self::render_ribbon_tray_frame(
            ui,
            theme,
            deck_w,
            106.0,
            ("layer2_construction_lca_ribbon", &layer),
            |ui| match &layer {
                ConstructionLcaRibbonLayer::Root => {
                    self.construction_lca_drawer_tab = 0;
                    Self::ribbon_group(ui, theme, "Actions", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Bolt,
                            "Run 4D/5D",
                            false,
                            theme.accent_green,
                            "Evaluate CPM schedule, AHSP cost S-curve & EN 15978 carbon LCA",
                        )
                        .clicked()
                        {
                            actions.run_construction_lca_studio = true;
                        }
                        let ov_on = universal_canvas.construction_lca_overlay_visible;
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Layers,
                            if ov_on { "3D 4D ON" } else { "3D 4D-Seq" },
                            ov_on,
                            theme.accent_blue,
                            "Toggle 3D Pure WebGPU story sequence prisms & slewing crane",
                        )
                        .clicked()
                        {
                            actions.toggle_construction_3d = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Printer,
                            "S-114",
                            false,
                            theme.accent_blue,
                            "Export A3 Pure-Vector Sheet S-114 4D/5D/6D & Carbon LCA Annex SVG",
                        )
                        .clicked()
                        {
                            actions.export_construction_svg = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Document,
                            ".ifcx",
                            false,
                            theme.accent_orange,
                            "Export eigengraph::analysis::construction_4d5d6d IFCX",
                        )
                        .clicked()
                        {
                            actions.export_construction_ifcx = true;
                        }
                    });

                    Self::ribbon_group(ui, theme, "Steel / Mix", |ui| {
                        for (sr, lbl) in [
                            (SteelSmeltingRoute::BfBofStandard, "BF-BOF"),
                            (SteelSmeltingRoute::EafRecycled, "EAF"),
                            (SteelSmeltingRoute::GreenHydrogenDri, "DRI-H2"),
                        ] {
                            let active = universal_canvas.construction_lca_config.steel_route == sr;
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Recycle,
                                lbl,
                                active,
                                theme.accent_green,
                                "Select structural steel smelting LCA route",
                            )
                            .clicked()
                            {
                                universal_canvas.construction_lca_config.steel_route = sr;
                                actions.run_construction_lca_studio = true;
                            }
                        }
                        for (cm, lbl) in [
                            (ConcreteMixGrade::OpcStandard, "OPC"),
                            (ConcreteMixGrade::Ggbs30LowCarbon, "GGBS 30%"),
                            (ConcreteMixGrade::GeopolymerGreen, "Geopoly"),
                        ] {
                            let active =
                                universal_canvas.construction_lca_config.concrete_mix == cm;
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Building,
                                lbl,
                                active,
                                theme.accent_orange,
                                "Select ready-mix concrete binder LCA blend",
                            )
                            .clicked()
                            {
                                universal_canvas.construction_lca_config.concrete_mix = cm;
                                actions.run_construction_lca_studio = true;
                            }
                        }
                    });

                    Self::ribbon_group(ui, theme, "Sub-Views", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::SlidersPanel,
                            "4D/5D Seq",
                            false,
                            theme.accent_blue,
                            "Scrub construction day, adjust crane crews & inspect 5D S-curve",
                        )
                        .clicked()
                        {
                            next_layer = Some(ConstructionLcaRibbonLayer::SequenceAndCrews);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::ChartBar,
                            "6D Carbon",
                            false,
                            theme.accent_green,
                            "Inspect EN 15978 A1-A5 carbon stages & QTO breakdown",
                        )
                        .clicked()
                        {
                            next_layer = Some(ConstructionLcaRibbonLayer::CarbonLcaAndQto);
                        }
                    });

                    Self::ribbon_group(ui, theme, "4D/5D/6D Summary", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 1.5;
                                    if let Some(ref studio) = rep_opt {
                                        ui.label(
                                            RichText::new(format!(
                                                "Day {}/{} ({:.1}%)",
                                                studio.config.active_day,
                                                studio.total_duration_days,
                                                studio.physical_progress_pct,
                                            ))
                                            .size(8.6)
                                            .strong()
                                            .color(theme.accent_blue),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "EV IDR {:.0}M · {}",
                                                studio.spent_to_date_idr / 1e6,
                                                truncate_ribbon_text(&studio.total_budget_label, 14),
                                            ))
                                            .size(8.0)
                                            .monospace()
                                            .color(theme.accent_green),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "{:.1}tCO2e (-{:.1}%) · {}",
                                                studio.total_embodied_carbon_ton,
                                                studio.carbon_reduction_pct,
                                                truncate_ribbon_text(
                                                    &studio.greenship_leed_tier,
                                                    10
                                                ),
                                            ))
                                            .size(8.0)
                                            .monospace()
                                            .color(theme.text_muted),
                                        );
                                    } else {
                                        ui.label(
                                            RichText::new("No 4D/5D/6D run yet")
                                                .size(8.8)
                                                .strong()
                                                .color(theme.text_primary),
                                        );
                                        ui.label(
                                            RichText::new("Click Run 4D/5D or pick Material")
                                                .size(8.0)
                                                .color(theme.text_muted),
                                        );
                                    }
                                });
                            });
                    });
                }

                ConstructionLcaRibbonLayer::SequenceAndCrews => {
                    self.construction_lca_drawer_tab = 0;
                    let max_day = rep_opt
                        .as_ref()
                        .map(|r| r.total_duration_days.max(120))
                        .unwrap_or(120);
                    let cfg = &mut universal_canvas.construction_lca_config;
                    let mut changed = false;

                    Self::ribbon_group(ui, theme, "Timeline & Logistics", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new("Day:").size(8.1).color(theme.text_muted));
                                        changed |= ui
                                            .add(
                                                DragValue::new(&mut cfg.active_day)
                                                    .range(0..=max_day)
                                                    .speed(1.0),
                                            )
                                            .changed();
                                        ui.label(RichText::new("Crews:").size(8.1).color(theme.text_muted));
                                        changed |= ui
                                            .add(
                                                DragValue::new(&mut cfg.crane_crews)
                                                    .range(1..=6)
                                                    .speed(1.0),
                                            )
                                            .changed();
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new("Haul:").size(8.1).color(theme.text_muted));
                                        changed |= ui
                                            .add(
                                                DragValue::new(&mut cfg.transport_distance_km)
                                                    .range(5.0..=1500.0)
                                                    .speed(5.0)
                                                    .suffix("km"),
                                            )
                                            .changed();
                                    });
                                });
                            });
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Clock,
                            "Rain Delay",
                            cfg.include_rain_delay,
                            theme.accent_orange,
                            "Include weather/rain delay contingency on exposed concrete pours",
                        )
                        .clicked()
                        {
                            cfg.include_rain_delay = !cfg.include_rain_delay;
                            changed = true;
                        }
                    });

                    if changed {
                        actions.run_construction_lca_studio = true;
                    }

                    Self::ribbon_group(ui, theme, "5D S-Curve & QTO", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 1.5;
                                    if let Some(ref studio) = rep_opt {
                                        ui.label(
                                            RichText::new(format!(
                                                "Budget {} ({} wks)",
                                                studio.total_budget_label,
                                                studio.scurve.len()
                                            ))
                                            .size(8.4)
                                            .strong()
                                            .color(theme.accent_green),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "EV IDR {:.0}M · Crit {} tasks",
                                                studio.spent_to_date_idr / 1e6,
                                                studio.critical_path_count
                                            ))
                                            .size(8.0)
                                            .monospace()
                                            .color(theme.text_primary),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "{:.1}t Stl · {:.0}m³ Conc · Jib {:.1}m",
                                                studio.steel_tonnage,
                                                studio.concrete_m3,
                                                studio.crane_3d.jib_length_m
                                            ))
                                            .size(8.0)
                                            .monospace()
                                            .color(theme.text_muted),
                                        );
                                    } else {
                                        ui.label(
                                            RichText::new("Run 4D/5D to compute S-Curve & QTO.")
                                                .size(8.4)
                                                .color(theme.text_muted),
                                        );
                                    }
                                });
                            });
                    });
                }

                ConstructionLcaRibbonLayer::CarbonLcaAndQto => {
                    self.construction_lca_drawer_tab = 1;
                    Self::ribbon_group(ui, theme, "EN 15978 A1-A5", |ui| {
                        if let Some(ref studio) = rep_opt {
                            let (plot_rect, _) =
                                ui.allocate_exact_size(Vec2::new(124.0, 44.0), egui::Sense::hover());
                            let painter = ui.painter_at(plot_rect);
                            painter.rect_filled(plot_rect, CornerRadius::same(5), theme.bg_card);
                            let vals = [
                                (studio.a1_a3_carbon_ton, theme.accent_blue, "A1-3"),
                                (studio.a4_carbon_ton, theme.accent_orange, "A4"),
                                (studio.a5_carbon_ton, theme.accent_green, "A5"),
                                (studio.baseline_carbon_ton, theme.text_muted, "Base"),
                            ];
                            let max_v = vals
                                .iter()
                                .map(|(v, _, _)| *v)
                                .fold(1.0_f64, f64::max);
                            let col_w = (plot_rect.width() - 12.0) / 4.0;
                            let bar_h_max = (plot_rect.height() - 14.0).max(10.0);
                            for (i, (v, col, lbl)) in vals.iter().enumerate() {
                                let frac = (*v / max_v).clamp(0.06, 1.0) as f32;
                                let bx = plot_rect.left() + 6.0 + (i as f32) * col_w;
                                let bw = (col_w - 5.0).max(6.0);
                                let bh = bar_h_max * frac;
                                let by = plot_rect.bottom() - 10.0 - bh;
                                painter.rect_filled(
                                    Rect::from_min_size(Pos2::new(bx, by), Vec2::new(bw, bh)),
                                    CornerRadius::same(2),
                                    *col,
                                );
                                painter.text(
                                    Pos2::new(bx + bw * 0.5, plot_rect.bottom() - 4.5),
                                    egui::Align2::CENTER_CENTER,
                                    *lbl,
                                    egui::FontId::monospace(7.0),
                                    theme.text_secondary,
                                );
                            }
                            theme
                                .glass_subpill_frame(7, Margin::symmetric(8, 4))
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 1.5;
                                        ui.label(
                                            RichText::new(format!(
                                                "A1-3 {:.1}t · A4 {:.1}t · A5 {:.1}t",
                                                studio.a1_a3_carbon_ton,
                                                studio.a4_carbon_ton,
                                                studio.a5_carbon_ton,
                                            ))
                                            .size(8.2)
                                            .strong()
                                            .color(theme.accent_orange),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "{:.1} kg/m² · -{:.1}% vs Base",
                                                studio.carbon_intensity_kg_m2,
                                                studio.carbon_reduction_pct
                                            ))
                                            .size(8.0)
                                            .monospace()
                                            .color(theme.accent_green),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "Tier: {}",
                                                studio.greenship_leed_tier
                                            ))
                                            .size(8.0)
                                            .monospace()
                                            .color(theme.text_muted),
                                        );
                                    });
                                });
                        } else {
                            theme
                                .glass_subpill_frame(7, Margin::symmetric(8, 4))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new("Run 4D/5D to compute EN 15978 Carbon LCA.")
                                            .size(8.4)
                                            .color(theme.text_muted),
                                    );
                                });
                        }
                    });
                }
            },
        );

        if let Some(n) = next_layer {
            self.construction_lca_ribbon_layer = n;
        }
    }

    // -------------------------------------------------------------------------
    // 6. Field QA/QC & Rebar BBS Cutting-Stock Ribbon Deck
    // -------------------------------------------------------------------------

    /// Renders Field QA/QC Spatial Waypoints & 1D Rebar BBS Cutting-Stock Optimizer
    /// as a fixed-height (`106.0px`) multi-layer horizontal-slide Dynamic Island Ribbon Deck.
    pub(super) fn render_field_qaqc_ribbon_deck(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        actions: &mut SpatialHudActions,
        cap_w: f32,
    ) {
        let deck_w = cap_w.max(165.0);
        let layer = self.field_qaqc_ribbon_layer.clone();
        let hdr = Self::render_ribbon_deck_row_a_header(
            ui,
            theme,
            deck_w,
            layer.header_icon(),
            &layer.breadcrumb_title(),
            "Return to previous Field QA/QC layer or main Toolbox (Esc)",
            "Close Field QA/QC & Rebar BBS Studio (Esc)",
            false,
        );
        let mut should_collapse = false;
        if matches!(
            handle_studio_header_nav(
                ui,
                &mut self.field_qaqc_drawer_open,
                &mut self.field_qaqc_ribbon_layer,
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

        let rep_opt = universal_canvas.last_field_fab_report.clone();
        let sc = universal_canvas.field_qaqc_ledger.evaluate_scorecard();
        let mut next_layer: Option<FieldQaqcRibbonLayer> = None;

        Self::render_ribbon_tray_frame(
            ui,
            theme,
            deck_w,
            106.0,
            ("layer2_field_qaqc_ribbon", &layer),
            |ui| match &layer {
                FieldQaqcRibbonLayer::Root => {
                    self.field_qaqc_drawer_tab = 0;
                    Self::ribbon_group(ui, theme, "Stock & Optimize", |ui| {
                        for stock_m in [12.0_f64, 6.0_f64] {
                            let active =
                                (universal_canvas.field_fab_config.stock_length_m - stock_m).abs()
                                    < 0.2;
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::SlidersPanel,
                                &format!("{stock_m:.0}m Bar"),
                                active,
                                theme.accent_blue,
                                "Select commercial master rebar stock bar length",
                            )
                            .clicked()
                            {
                                universal_canvas.field_fab_config.stock_length_m = stock_m;
                                actions.run_field_fabrication = Some(stock_m);
                            }
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Bolt,
                            "Optimize",
                            false,
                            theme.accent_green,
                            "Compute SNI 2847 Bar Bending Schedule & 1D BFD cut-list",
                        )
                        .clicked()
                        {
                            actions.run_field_fabrication =
                                Some(universal_canvas.field_fab_config.stock_length_m);
                        }
                        let ov_on = universal_canvas.field_qaqc_overlay_visible;
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Target,
                            if ov_on { "3D QA ON" } else { "3D QA/QC" },
                            ov_on,
                            theme.accent_green,
                            "Toggle 3D Pure WebGPU Pour-Strip & NCR Waypoint Pin overlay",
                        )
                        .clicked()
                        {
                            actions.toggle_field_qaqc_3d = true;
                        }
                    });

                    Self::ribbon_group(ui, theme, "Exports", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Printer,
                            "S-103",
                            false,
                            theme.accent_green,
                            "Export A3 Pure-Vector Rebar BBS & Field QA/QC Annex (Sheet S-103)",
                        )
                        .clicked()
                        {
                            actions.export_shop_drawing_svg = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Document,
                            "BBS .csv",
                            false,
                            theme.accent_blue,
                            "Export Bar Bending Schedule CSV",
                        )
                        .clicked()
                        {
                            actions.export_bbs_csv = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Document,
                            "Cut .csv",
                            false,
                            theme.accent_blue,
                            "Export 1D CAM Cutting Pattern CSV",
                        )
                        .clicked()
                        {
                            actions.export_cutlist_csv = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Document,
                            ".ifcx",
                            false,
                            theme.accent_orange,
                            "Export eigengraph::construction::field_qaqc_bbs IFCX overlay",
                        )
                        .clicked()
                        {
                            actions.export_field_qaqc_ifcx = true;
                        }
                    });

                    Self::ribbon_group(ui, theme, "Sub-Views", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::ChartBar,
                            "Cut Bars",
                            false,
                            theme.accent_blue,
                            "Inspect 1D cutting-stock patterns & BBS bar marks",
                        )
                        .clicked()
                        {
                            next_layer = Some(FieldQaqcRibbonLayer::CutPatternsAndBbs);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Target,
                            "Waypoints",
                            false,
                            theme.accent_green,
                            "Inspect ENU field QA/QC waypoints, ITP hold points & log NCR",
                        )
                        .clicked()
                        {
                            next_layer = Some(FieldQaqcRibbonLayer::WaypointsAndItp);
                        }
                    });

                    Self::ribbon_group(ui, theme, "BBS & QA/QC", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 1.5;
                                    if let Some(ref rep) = rep_opt {
                                        ui.label(
                                            RichText::new(format!(
                                                "Yield {:.1}% · Scrap {:.1}% · {}×{:.0}m",
                                                rep.cso_report.material_yield_pct,
                                                rep.cso_report.scrap_waste_pct,
                                                rep.cso_report.master_bars_used,
                                                rep.cso_report.stock_length_m,
                                            ))
                                            .size(8.4)
                                            .strong()
                                            .color(theme.accent_green),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "Mass {:.0}kg · Save ~${:.0}",
                                                rep.total_rebar_weight_kg,
                                                rep.estimated_savings_usd,
                                            ))
                                            .size(8.0)
                                            .monospace()
                                            .color(theme.accent_blue),
                                        );
                                    } else {
                                        ui.label(
                                            RichText::new("No BBS optimization yet")
                                                .size(8.6)
                                                .strong()
                                                .color(theme.text_primary),
                                        );
                                    }
                                    ui.label(
                                        RichText::new(format!(
                                            "f'c {:.0}% · ITP {}/{} · NCR {}",
                                            sc.fc_pass_rate_pct,
                                            sc.itp_cleared_count,
                                            sc.itp_total_count,
                                            sc.open_ncr_count,
                                        ))
                                        .size(8.0)
                                        .monospace()
                                        .color(if sc.open_ncr_count == 0 {
                                            theme.text_muted
                                        } else {
                                            theme.accent_orange
                                        }),
                                    );
                                });
                            });
                    });
                }

                FieldQaqcRibbonLayer::CutPatternsAndBbs => {
                    self.field_qaqc_drawer_tab = 0;
                    Self::ribbon_group(ui, theme, "1D Cut Patterns", |ui| {
                        if let Some(ref rep) = rep_opt {
                            let (rect, _) = ui.allocate_exact_size(
                                Vec2::new(144.0, 46.0),
                                egui::Sense::hover(),
                            );
                            let p = ui.painter_at(rect);
                            p.rect_filled(rect, CornerRadius::same(5), theme.bg_card);
                            let stock_m = rep.cso_report.stock_length_m.max(1.0);
                            let bar_x0 = rect.left() + 26.0;
                            let bar_w = (rect.width() - 32.0).max(30.0);
                            for (idx, bar) in rep.cso_report.bars.iter().take(3).enumerate() {
                                let y = rect.top() + 4.0 + (idx as f32) * 14.0;
                                p.text(
                                    Pos2::new(rect.left() + 3.0, y + 5.5),
                                    egui::Align2::LEFT_CENTER,
                                    format!("#{}", bar.bar_index),
                                    egui::FontId::monospace(7.5),
                                    theme.text_secondary,
                                );
                                let track = Rect::from_min_size(
                                    Pos2::new(bar_x0, y),
                                    Vec2::new(bar_w, 10.0),
                                );
                                p.rect_filled(
                                    track,
                                    CornerRadius::same(2),
                                    theme.bg_card.gamma_multiply(0.75),
                                );
                                for (ci, cut) in bar.cuts.iter().enumerate() {
                                    let sx = bar_x0 + ((cut.start_m / stock_m) as f32) * bar_w;
                                    let cw = (((cut.length_m / stock_m) as f32) * bar_w).max(2.0);
                                    let col = if ci % 2 == 0 {
                                        theme.accent_blue
                                    } else {
                                        theme.accent_green
                                    };
                                    p.rect_filled(
                                        Rect::from_min_size(
                                            Pos2::new(sx, y + 1.0),
                                            Vec2::new(cw, 8.0),
                                        ),
                                        CornerRadius::same(1),
                                        col,
                                    );
                                }
                                if bar.remainder_m > 0.02 {
                                    let rx =
                                        bar_x0 + ((bar.used_length_m / stock_m) as f32) * bar_w;
                                    let rw =
                                        (((bar.remainder_m / stock_m) as f32) * bar_w).max(2.0);
                                    let rcol = if bar.is_reusable_offcut {
                                        Color32::from_rgb(34, 211, 238)
                                    } else {
                                        theme.accent_orange
                                    };
                                    p.rect_filled(
                                        Rect::from_min_size(
                                            Pos2::new(rx, y + 1.0),
                                            Vec2::new(rw, 8.0),
                                        ),
                                        CornerRadius::same(1),
                                        rcol,
                                    );
                                }
                            }
                        } else {
                            theme
                                .glass_subpill_frame(7, Margin::symmetric(8, 4))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new("Run Optimize to render 1D stock cuts.")
                                            .size(8.4)
                                            .color(theme.text_muted),
                                    );
                                });
                        }
                    });

                    Self::ribbon_group(ui, theme, "BBS Marks", |ui| {
                        if let Some(ref rep) = rep_opt {
                            for item in rep.bbs_items.iter().take(10) {
                                theme
                                    .glass_subpill_frame(7, Margin::symmetric(7, 4))
                                    .show(ui, |ui| {
                                        ui.vertical(|ui| {
                                            ui.spacing_mut().item_spacing.y = 1.5;
                                            ui.label(
                                                RichText::new(format!(
                                                    "{} · D{:.0}",
                                                    item.mark, item.bar_size_mm
                                                ))
                                                .size(8.2)
                                                .strong()
                                                .color(theme.accent_blue),
                                            );
                                            ui.label(
                                                RichText::new(format!(
                                                    "x{} @ {:.0}mm",
                                                    item.count, item.cut_length_mm
                                                ))
                                                .size(7.9)
                                                .monospace()
                                                .color(theme.text_primary),
                                            );
                                            ui.label(
                                                RichText::new(format!("{:.1} kg", item.total_weight_kg))
                                                    .size(7.8)
                                                    .monospace()
                                                    .color(theme.text_muted),
                                            );
                                        });
                                    });
                            }
                        }
                    });
                }

                FieldQaqcRibbonLayer::WaypointsAndItp => {
                    self.field_qaqc_drawer_tab = 1;
                    Self::ribbon_group(ui, theme, "ITP & NCR", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::CheckCircle,
                            "Clear Hold",
                            false,
                            theme.accent_blue,
                            "Sign off next pending ITP hold point or close open NCR",
                        )
                        .clicked()
                        {
                            actions.clear_waypoint_hold = Some(String::new());
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Plus,
                            "Log NCR",
                            false,
                            theme.accent_orange,
                            "Log a field NCR inspection waypoint onto active structural bay",
                        )
                        .clicked()
                        {
                            actions.log_field_ncr_quick = true;
                        }
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(7, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 1.5;
                                    ui.label(
                                        RichText::new(format!("f'c {:.0}% Pass", sc.fc_pass_rate_pct))
                                            .size(8.3)
                                            .strong()
                                            .color(if sc.open_ncr_count == 0 {
                                                theme.accent_green
                                            } else {
                                                theme.accent_orange
                                            }),
                                    );
                                    ui.label(
                                        RichText::new(format!(
                                            "ITP {}/{}",
                                            sc.itp_cleared_count, sc.itp_total_count
                                        ))
                                        .size(7.9)
                                        .monospace()
                                        .color(theme.text_primary),
                                    );
                                    ui.label(
                                        RichText::new(format!(
                                            "NCR {} · MEP {:.0}%",
                                            sc.open_ncr_count, sc.mep_tc_pass_pct
                                        ))
                                        .size(7.9)
                                        .monospace()
                                        .color(theme.text_muted),
                                    );
                                });
                            });
                    });

                    Self::ribbon_group(ui, theme, "ENU Waypoints", |ui| {
                        if let Some(ref rep) = rep_opt {
                            for (idx, wp) in rep.waypoints.iter().take(10).enumerate() {
                                let [r, g, b] = wp.status.badge_color_rgb();
                                theme
                                    .glass_subpill_frame(7, Margin::symmetric(7, 4))
                                    .show(ui, |ui| {
                                        ui.vertical(|ui| {
                                            ui.spacing_mut().item_spacing.y = 1.5;
                                            ui.horizontal(|ui| {
                                                ui.label(
                                                    RichText::new(format!(
                                                        "[{}] {}",
                                                        wp.status.short_label(),
                                                        wp.code
                                                    ))
                                                    .size(8.1)
                                                    .strong()
                                                    .color(Color32::from_rgb(r, g, b)),
                                                );
                                                let active_wp = universal_canvas.active_waypoint_idx
                                                    == idx
                                                    && universal_canvas.field_qaqc_overlay_visible;
                                                if Self::glass_pill_button(
                                                    ui,
                                                    theme,
                                                    None,
                                                    "Fly",
                                                    active_wp,
                                                    theme.accent_blue,
                                                    "Fly 3D Earth camera to waypoint",
                                                )
                                                .clicked()
                                                {
                                                    actions.fly_to_waypoint_idx = Some(idx);
                                                }
                                            });
                                            ui.label(
                                                RichText::new(format!(
                                                    "{} ({:.1},{:.1},{:.1})",
                                                    truncate_ribbon_text(&wp.element_ref, 8),
                                                    wp.local_x_m,
                                                    wp.local_y_m,
                                                    wp.local_z_m,
                                                ))
                                                .size(7.8)
                                                .monospace()
                                                .color(theme.text_secondary),
                                            );
                                        });
                                    });
                            }
                        }
                    });
                }
            },
        );

        if let Some(n) = next_layer {
            self.field_qaqc_ribbon_layer = n;
        }
    }

    // -------------------------------------------------------------------------
    // 7. IFCX Governance, District Risk Field & Permit Compliance Ribbon Deck
    // -------------------------------------------------------------------------

    /// Renders IFCX Governance, SHA-256 Checkpoints, District Risk Field & Permit Compliance
    /// as a fixed-height (`106.0px`) multi-layer horizontal-slide Dynamic Island Ribbon Deck.
    pub(super) fn render_collab_ribbon_deck(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        actions: &mut SpatialHudActions,
        cap_w: f32,
    ) {
        let deck_w = cap_w.max(165.0);
        let layer = self.collab_ribbon_layer.clone();
        let hdr = Self::render_ribbon_deck_row_a_header(
            ui,
            theme,
            deck_w,
            layer.header_icon(),
            &layer.breadcrumb_title(),
            "Return to previous IFCX Governance layer or main Toolbox (Esc)",
            "Close IFCX Governance, Risk & Permit Studio (Esc)",
            false,
        );
        let mut should_collapse = false;
        if matches!(
            handle_studio_header_nav(
                ui,
                &mut self.collab_drawer_open,
                &mut self.collab_ribbon_layer,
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

        let risk_opt = universal_canvas.last_risk_field_report.clone();
        let ts_opt = universal_canvas.last_trade_study_report.clone();
        let permit_opt = universal_canvas.last_permit_report.clone();
        let mut next_layer: Option<CollabRibbonLayer> = None;
        let mut fly_target: Option<(String, f64, f64)> = None;

        Self::render_ribbon_tray_frame(
            ui,
            theme,
            deck_w,
            106.0,
            ("layer2_collab_ribbon", &layer),
            |ui| match &layer {
                CollabRibbonLayer::Root => {
                    self.collab_drawer_tab = 0;
                    let (chain_ok, bad_links) = universal_canvas.collab_state.verify_chain();

                    Self::ribbon_group(ui, theme, "Checkpoint", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(7, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    ui.horizontal(|ui| {
                                        ui.add(
                                            TextEdit::singleline(
                                                &mut universal_canvas
                                                    .collab_state
                                                    .checkpoint_label_draft,
                                            )
                                            .desired_width(110.0)
                                            .hint_text("CP Label..."),
                                        );
                                        let disc =
                                            universal_canvas.collab_state.config.active_discipline;
                                        let [dr, dg, db] = disc.badge_color_rgb();
                                        if Self::glass_pill_button(
                                            ui,
                                            theme,
                                            None,
                                            disc.short_label(),
                                            true,
                                            Color32::from_rgb(dr, dg, db),
                                            "Cycle discipline owner",
                                        )
                                        .clicked()
                                        {
                                            universal_canvas
                                                .collab_state
                                                .config
                                                .active_discipline = disc.next();
                                        }
                                    });
                                    ui.label(
                                        RichText::new(
                                            if universal_canvas.collab_state.checkpoints.is_empty()
                                            {
                                                "Chain Ready (0 CP)".to_string()
                                            } else if chain_ok {
                                                format!(
                                                    "SHA-256 OK ({} CP)",
                                                    universal_canvas.collab_state.checkpoints.len()
                                                )
                                            } else {
                                                format!("TAMPER ALERT ({bad_links})")
                                            },
                                        )
                                        .size(8.0)
                                        .strong()
                                        .color(if chain_ok {
                                            theme.accent_green
                                        } else {
                                            theme.accent_red
                                        }),
                                    );
                                });
                            });
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Plus,
                            "+ CP",
                            false,
                            theme.accent_blue,
                            "Freeze current layered .ifcx graph + KPIs into SHA-256 chain",
                        )
                        .clicked()
                        {
                            actions.create_checkpoint_label = Some(
                                universal_canvas
                                    .collab_state
                                    .checkpoint_label_draft
                                    .clone(),
                            );
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Shield,
                            "Approve",
                            false,
                            theme.accent_green,
                            "Mark selected checkpoint APPROVED & re-seal SHA-256 chain",
                        )
                        .clicked()
                        {
                            actions.approve_checkpoint = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Document,
                            "Export",
                            false,
                            theme.accent_blue,
                            "Export signed multi-checkpoint .ifcx-bundle.json handover package",
                        )
                        .clicked()
                        {
                            actions.export_collab_bundle_ifcx = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Layers,
                            "Import",
                            false,
                            theme.accent_orange,
                            "Load & verify signed .ifcx-bundle.json handover file",
                        )
                        .clicked()
                        {
                            actions.open_collab_bundle_picker = true;
                        }
                    });

                    Self::ribbon_group(ui, theme, "Sub-Views", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Layers,
                            "Peer/Relay",
                            false,
                            theme.accent_orange,
                            "WebSocket Delta Sync Relay & 3-way IFCX conflict merge",
                        )
                        .clicked()
                        {
                            next_layer = Some(CollabRibbonLayer::PeerRelayAndMerge);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Flame,
                            "Risk Map",
                            false,
                            theme.accent_red,
                            "3D WebGPU IDW District Risk Field & hotspot parcels",
                        )
                        .clicked()
                        {
                            if universal_canvas.last_risk_field_report.is_none() {
                                actions.refresh_district_risk_field = true;
                            }
                            next_layer = Some(CollabRibbonLayer::DistrictRiskField);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::CheckCircle,
                            "Trade/Permit",
                            false,
                            theme.accent_green,
                            "Parametric 6-Scenario Trade-Study & 10-clause Permit Compliance",
                        )
                        .clicked()
                        {
                            if universal_canvas.last_trade_study_report.is_none() {
                                actions.run_trade_study =
                                    Some(universal_canvas.trade_study_config.objective);
                            }
                            if universal_canvas.last_permit_report.is_none() {
                                actions.run_permit_compliance = true;
                            }
                            next_layer = Some(CollabRibbonLayer::TradeStudyAndPermit);
                        }
                        let open_bcf_cnt = universal_canvas
                            .review_pins_bcf
                            .iter()
                            .filter(|p| p.status != crate::core::IfcxReviewPinStatus::Resolved)
                            .count();
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Target,
                            &format!("BCF ({open_bcf_cnt})"),
                            false,
                            theme.accent_blue,
                            "BCF 2.1 Review Pins bound to IFCX UUIDs & XML export",
                        )
                        .clicked()
                        {
                            next_layer = Some(CollabRibbonLayer::ReviewPinsBcf);
                        }
                    });

                    Self::ribbon_group(ui, theme, "Checkpoints", |ui| {
                        if universal_canvas.collab_state.checkpoints.is_empty() {
                            theme
                                .glass_subpill_frame(7, Margin::symmetric(8, 4))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new("No checkpoints yet — click + CP.")
                                            .size(8.2)
                                            .color(theme.text_muted),
                                    );
                                });
                        } else {
                            let active_i = universal_canvas.collab_state.active_checkpoint_idx;
                            let mut pick_idx: Option<usize> = None;
                            for (idx, cp) in
                                universal_canvas.collab_state.checkpoints.iter().enumerate()
                            {
                                let [sr, sg, sb] = cp.approval_status.badge_color_rgb();
                                let sel = active_i == Some(idx);
                                if Self::ribbon_tool_tile(
                                    ui,
                                    theme,
                                    AppIcon::CheckCircle,
                                    &format!("{} [{}]", cp.checkpoint_id, cp.approval_status.short_label()),
                                    sel,
                                    Color32::from_rgb(sr, sg, sb),
                                    &format!(
                                        "{} | {} | SHA {} | EigenGate {:.2}",
                                        cp.label,
                                        cp.author,
                                        cp.short_sha256(),
                                        cp.kpi.min_eigengate
                                    ),
                                )
                                .clicked()
                                {
                                    pick_idx = Some(idx);
                                }
                            }
                            if let Some(idx) = pick_idx {
                                universal_canvas.collab_state.active_checkpoint_idx = Some(idx);
                            }
                        }
                    });
                }

                CollabRibbonLayer::PeerRelayAndMerge => {
                    self.collab_drawer_tab = 0;
                    Self::ribbon_group(ui, theme, "Sync Relay", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(7, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    ui.add(
                                        TextEdit::singleline(
                                            &mut universal_canvas.collab_state.relay_url_draft,
                                        )
                                        .desired_width(130.0)
                                        .hint_text("wss://relay..."),
                                    );
                                    ui.label(
                                        RichText::new(format!(
                                            "{} ({})",
                                            truncate_ribbon_text(
                                                &universal_canvas.collab_state.relay_status,
                                                16
                                            ),
                                            universal_canvas.collab_state.relay_synced_count
                                        ))
                                        .size(7.9)
                                        .color(theme.text_muted),
                                    );
                                });
                            });
                        let r_conn = universal_canvas.collab_state.relay_connected;
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Pulse,
                            if r_conn { "Disconn" } else { "Connect" },
                            r_conn,
                            if r_conn {
                                theme.accent_green
                            } else {
                                theme.accent_blue
                            },
                            "Connect/disconnect WebSocket IFCX Delta Sync Relay",
                        )
                        .clicked()
                        {
                            if r_conn {
                                actions.disconnect_collab_relay = true;
                            } else {
                                actions.connect_collab_relay = Some(
                                    universal_canvas.collab_state.relay_url_draft.clone(),
                                );
                            }
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Recycle,
                            "Sync Peer",
                            false,
                            theme.accent_green,
                            "Fetch or simulate peer delta over Sync Relay & run 3-way merge",
                        )
                        .clicked()
                        {
                            actions.sync_peer_relay_delta = true;
                        }
                    });

                    Self::ribbon_group(ui, theme, "3-Way Merge", |ui| {
                        let pdisc = universal_canvas.collab_state.peer_discipline;
                        let [pr, pg, pb] = pdisc.badge_color_rgb();
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Building,
                            &format!("Peer {}", pdisc.short_label()),
                            false,
                            Color32::from_rgb(pr, pg, pb),
                            "Cycle incoming peer branch discipline",
                        )
                        .clicked()
                        {
                            universal_canvas.collab_state.peer_discipline = pdisc.next();
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Layers,
                            "3-Way Merge",
                            true,
                            theme.accent_orange,
                            "Run Base + Local + Peer 3-way merge with conflict resolver",
                        )
                        .clicked()
                        {
                            actions.run_ifcx_three_way_merge = true;
                        }

                        if let Some(ref mut merge) = universal_canvas.collab_state.last_merge {
                            let mut batch_res: Option<ConflictResolution> = None;
                            theme
                                .glass_subpill_frame(7, Margin::symmetric(7, 4))
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 2.0;
                                        ui.label(
                                            RichText::new(truncate_ribbon_text(&merge.summary, 30))
                                                .size(8.0)
                                                .monospace()
                                                .color(theme.accent_green),
                                        );
                                        ui.horizontal(|ui| {
                                            ui.spacing_mut().item_spacing.x = 3.0;
                                            if !merge.conflicts.is_empty() {
                                                for (lbl, res) in [
                                                    ("All Local", ConflictResolution::KeepLocal),
                                                    ("All Peer", ConflictResolution::KeepIncoming),
                                                    ("All Layer", ConflictResolution::KeepBothLayered),
                                                ] {
                                                    if Self::glass_pill_button(
                                                        ui,
                                                        theme,
                                                        None,
                                                        lbl,
                                                        false,
                                                        theme.accent_orange,
                                                        "Batch-resolve all merge conflicts",
                                                    )
                                                    .clicked()
                                                    {
                                                        batch_res = Some(res);
                                                    }
                                                }
                                            }
                                            if Self::glass_pill_button(
                                                ui,
                                                theme,
                                                Some(AppIcon::Shield),
                                                "Commit CP",
                                                true,
                                                theme.accent_green,
                                                "Seal resolved 3-way merge into SHA-256 checkpoint chain",
                                            )
                                            .clicked()
                                            {
                                                actions.commit_ifcx_merge_checkpoint = Some(format!(
                                                    "Merged {} + {}",
                                                    merge.local_label, merge.incoming_label
                                                ));
                                            }
                                        });
                                    });
                                });
                            if let Some(res) = batch_res {
                                resolve_all_conflicts(merge, res);
                            }
                            let mut pending_res: Option<(usize, ConflictResolution)> = None;
                            for (ci, c) in merge.conflicts.iter().enumerate() {
                                let short_path = c.path.rsplit('/').next().unwrap_or(&c.path);
                                let b_prev = format_conflict_value_preview(c.base_val.as_ref(), 32);
                                let l_prev = format_conflict_value_preview(c.local_val.as_ref(), 16);
                                let p_prev = format_conflict_value_preview(c.incoming_val.as_ref(), 16);
                                let hover_diff = format!(
                                    "Base: {b_prev}\nLocal: {}\nIncoming: {}",
                                    format_conflict_value_preview(c.local_val.as_ref(), 48),
                                    format_conflict_value_preview(c.incoming_val.as_ref(), 48),
                                );
                                theme
                                    .glass_subpill_frame(7, Margin::symmetric(7, 4))
                                    .show(ui, |ui| {
                                        ui.vertical(|ui| {
                                            ui.spacing_mut().item_spacing.y = 1.5;
                                            ui.label(
                                                RichText::new(format!(
                                                    "{} [{}]",
                                                    truncate_ribbon_text(short_path, 12),
                                                    c.attribute_key
                                                ))
                                                .size(7.9)
                                                .monospace()
                                                .color(theme.text_primary),
                                            )
                                            .on_hover_text(&hover_diff);
                                            ui.label(
                                                RichText::new(format!("L:{l_prev} | P:{p_prev}"))
                                                    .size(7.2)
                                                    .monospace()
                                                    .color(theme.text_muted),
                                            )
                                            .on_hover_text(&hover_diff);
                                            ui.horizontal(|ui| {
                                                for res in [
                                                    ConflictResolution::KeepLocal,
                                                    ConflictResolution::KeepIncoming,
                                                    ConflictResolution::KeepBothLayered,
                                                ] {
                                                    if Self::glass_pill_button(
                                                        ui,
                                                        theme,
                                                        None,
                                                        res.short_label(),
                                                        c.resolution == res,
                                                        theme.accent_blue,
                                                        res.label(),
                                                    )
                                                    .clicked()
                                                    {
                                                        pending_res = Some((ci, res));
                                                    }
                                                }
                                            });
                                        });
                                    });
                            }
                            if let Some((ci, res)) = pending_res {
                                apply_conflict_resolution(merge, ci, res);
                            }
                        }
                    });
                }

                CollabRibbonLayer::ReviewPinsBcf => {
                    self.collab_drawer_tab = 3;
                    Self::ribbon_group(ui, theme, "BCF 2.1 Pins", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(7, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    ui.horizontal(|ui| {
                                        ui.add(
                                            TextEdit::singleline(&mut self.bcf_pin_title_draft)
                                                .desired_width(115.0)
                                                .hint_text("Issue title..."),
                                        );
                                        if Self::glass_pill_button(
                                            ui,
                                            theme,
                                            Some(AppIcon::Plus),
                                            "+ Pin",
                                            true,
                                            theme.accent_blue,
                                            "Create BCF 2.1 review pin bound to selected BIM element's IFCX UUID",
                                        )
                                        .clicked()
                                        {
                                            let title = if self.bcf_pin_title_draft.trim().is_empty() {
                                                "Coordination Issue".to_string()
                                            } else {
                                                self.bcf_pin_title_draft.trim().to_string()
                                            };
                                            let linked = universal_canvas
                                                .highlighted_bim_element
                                                .map(|(k, id)| format!("{k:?} #{id}"));
                                            let pin = universal_canvas.add_review_pin(
                                                title,
                                                "Logged via IFCX Review Hub",
                                                [0.0, 0.0, 4.0],
                                                crate::core::IfcxReviewPinSeverity::Warning,
                                                linked,
                                            );
                                            self.bcf_pin_title_draft.clear();
                                            self.push_trace(
                                                format!("Added BCF Pin #{} '{}'", pin.id, pin.title),
                                                true,
                                            );
                                        }
                                    });
                                    let filter_lbl = match self.bcf_discipline_filter {
                                        Some(d) => format!("Filter: {}", d.short_label()),
                                        None => "Filter: All".to_string(),
                                    };
                                    if Self::glass_pill_button(
                                        ui,
                                        theme,
                                        None,
                                        filter_lbl,
                                        self.bcf_discipline_filter.is_some(),
                                        theme.accent_orange,
                                        "Cycle BCF discipline filter",
                                    )
                                    .clicked()
                                    {
                                        self.bcf_discipline_filter = match self.bcf_discipline_filter
                                        {
                                            None => Some(CollabDiscipline::Structural),
                                            Some(CollabDiscipline::Structural) => {
                                                Some(CollabDiscipline::Geotechnical)
                                            }
                                            Some(CollabDiscipline::Geotechnical) => {
                                                Some(CollabDiscipline::Architecture)
                                            }
                                            Some(CollabDiscipline::Architecture) => {
                                                Some(CollabDiscipline::EmergencyOps)
                                            }
                                            Some(CollabDiscipline::EmergencyOps) => {
                                                Some(CollabDiscipline::PeerReview)
                                            }
                                            Some(CollabDiscipline::PeerReview) => None,
                                        };
                                    }
                                });
                            });
                        let overlay_on = universal_canvas.show_review_pins_overlay;
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Target,
                            if overlay_on { "3D ON" } else { "3D Pins" },
                            overlay_on,
                            theme.accent_blue,
                            "Toggle 3D BCF review pin markers over viewport",
                        )
                        .clicked()
                        {
                            universal_canvas.show_review_pins_overlay = !overlay_on;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Document,
                            "BCF XML",
                            false,
                            theme.accent_green,
                            "Export BCF 2.1 XML markup bound to IFCX element UUIDs",
                        )
                        .clicked()
                        {
                            actions.export_bcf_21_xml = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Layers,
                            "IFCX Pins",
                            false,
                            theme.accent_orange,
                            "Export native IFCX review_pins_bcf overlay (.ifcx)",
                        )
                        .clicked()
                        {
                            actions.export_review_pins_ifcx = true;
                        }
                    });

                    Self::ribbon_group(ui, theme, "Active Issues", |ui| {
                        let disc_filter = self.bcf_discipline_filter.map(|d| d.short_label());
                        let mut toggle_id: Option<u64> = None;
                        let mut shown = 0usize;
                        for pin in &universal_canvas.review_pins_bcf {
                            if let Some(fl) = disc_filter {
                                if !pin.discipline.eq_ignore_ascii_case(fl) {
                                    continue;
                                }
                            }
                            if shown >= 8 {
                                break;
                            }
                            shown += 1;
                            let resolved =
                                pin.status == crate::core::IfcxReviewPinStatus::Resolved;
                            let sc = if resolved {
                                theme.accent_green
                            } else if pin.severity == crate::core::IfcxReviewPinSeverity::Critical {
                                theme.accent_red
                            } else {
                                theme.accent_orange
                            };
                            theme
                                .glass_subpill_frame(7, Margin::symmetric(7, 4))
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 1.5;
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new(format!(
                                                    "#{} [{}]",
                                                    pin.id,
                                                    if resolved { "DONE" } else { "OPEN" }
                                                ))
                                                .size(7.8)
                                                .strong()
                                                .color(sc),
                                            );
                                            if Self::glass_pill_button(
                                                ui,
                                                theme,
                                                None,
                                                if resolved { "Reopen" } else { "Resolve" },
                                                resolved,
                                                sc,
                                                "Toggle BCF issue status",
                                            )
                                            .clicked()
                                            {
                                                toggle_id = Some(pin.id);
                                            }
                                        });
                                        ui.label(
                                            RichText::new(truncate_ribbon_text(&pin.title, 18))
                                                .size(8.0)
                                                .color(theme.text_primary),
                                        );
                                        let meta = if let Some(u) = pin.short_ifcx_uuid() {
                                            format!("{} · {u}", pin.discipline)
                                        } else {
                                            pin.discipline.clone()
                                        };
                                        ui.label(
                                            RichText::new(meta)
                                                .size(7.2)
                                                .monospace()
                                                .color(theme.text_muted),
                                        );
                                    });
                                });
                        }
                        if shown == 0 {
                            theme
                                .glass_subpill_frame(7, Margin::symmetric(8, 4))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new(
                                            "No matching BCF pins — type a title and click + Pin.",
                                        )
                                        .size(8.2)
                                        .color(theme.text_muted),
                                    );
                                });
                        }
                        if let Some(id) = toggle_id {
                            let _ = universal_canvas.toggle_review_pin_status(id);
                        }
                    });
                }

                CollabRibbonLayer::DistrictRiskField => {
                    self.collab_drawer_tab = 1;
                    Self::ribbon_group(ui, theme, "Heatmap", |ui| {
                        let vis = universal_canvas.collab_state.config.risk_heatmap_visible;
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Flame,
                            if vis { "Risk 3D ON" } else { "Risk 3D" },
                            vis,
                            theme.accent_red,
                            "Toggle 3D Pure WebGPU iso-contour Risk Field draped on Earth terrain",
                        )
                        .clicked()
                        {
                            universal_canvas.collab_state.config.risk_heatmap_visible = !vis;
                            if universal_canvas.collab_state.config.risk_heatmap_visible {
                                actions.refresh_district_risk_field = true;
                            }
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Bolt,
                            "Recompute",
                            false,
                            theme.accent_blue,
                            "Re-evaluate IDW Spatial Risk Field",
                        )
                        .clicked()
                        {
                            universal_canvas.collab_state.config.risk_heatmap_visible = true;
                            actions.refresh_district_risk_field = true;
                        }
                        for &m in DistrictRiskMetric::all() {
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::ChartBar,
                                m.short_label(),
                                universal_canvas.collab_state.config.risk_metric == m,
                                theme.accent_orange,
                                m.label(),
                            )
                            .clicked()
                            {
                                universal_canvas.collab_state.config.risk_metric = m;
                                universal_canvas.collab_state.config.risk_heatmap_visible = true;
                                actions.refresh_district_risk_field = true;
                            }
                        }
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(7, 4))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new("Op:").size(8.0).color(theme.text_muted));
                                    ui.add(
                                        DragValue::new(
                                            &mut universal_canvas.collab_state.config.risk_opacity,
                                        )
                                        .range(0.25..=0.90)
                                        .speed(0.02)
                                        .max_decimals(2),
                                    );
                                });
                            });
                    });

                    Self::ribbon_group(ui, theme, "Distribution & Hotspots", |ui| {
                        if let Some(ref rep) = risk_opt {
                            let (rect, _) = ui.allocate_exact_size(
                                Vec2::new(124.0, 44.0),
                                egui::Sense::hover(),
                            );
                            let painter = ui.painter_at(rect);
                            painter.rect_filled(rect, CornerRadius::same(5), theme.bg_card);
                            let total = (rep.low_count
                                + rep.moderate_count
                                + rep.high_count
                                + rep.critical_count)
                                .max(1) as f32;
                            let tiers = [
                                (rep.low_count, Color32::from_rgb(16, 185, 129)),
                                (rep.moderate_count, Color32::from_rgb(6, 182, 212)),
                                (rep.high_count, Color32::from_rgb(245, 158, 11)),
                                (rep.critical_count, Color32::from_rgb(239, 68, 68)),
                            ];
                            let mut x0 = rect.left() + 4.0;
                            let full_w = (rect.width() - 8.0).max(20.0);
                            for (cnt, col) in tiers {
                                let w = full_w * (cnt as f32 / total);
                                if w >= 1.0 {
                                    painter.rect_filled(
                                        Rect::from_min_size(
                                            Pos2::new(x0, rect.top() + 6.0),
                                            Vec2::new(w, 14.0),
                                        ),
                                        CornerRadius::same(2),
                                        col,
                                    );
                                    x0 += w;
                                }
                            }
                            painter.text(
                                Pos2::new(rect.left() + 4.0, rect.top() + 26.0),
                                egui::Align2::LEFT_TOP,
                                format!(
                                    "L:{} M:{} H:{} C:{}",
                                    rep.low_count,
                                    rep.moderate_count,
                                    rep.high_count,
                                    rep.critical_count
                                ),
                                egui::FontId::monospace(7.6),
                                theme.text_secondary,
                            );

                            let unit = rep.metric.unit_label();
                            for h in rep.hotspots.iter().take(5) {
                                let col = if h.risk_score >= 0.70 {
                                    theme.accent_red
                                } else if h.risk_score >= 0.45 {
                                    theme.accent_orange
                                } else {
                                    theme.accent_green
                                };
                                theme
                                    .glass_subpill_frame(7, Margin::symmetric(7, 4))
                                    .show(ui, |ui| {
                                        ui.vertical(|ui| {
                                            ui.spacing_mut().item_spacing.y = 1.5;
                                            ui.horizontal(|ui| {
                                                ui.label(
                                                    RichText::new(format!(
                                                        "{:.0}% {}",
                                                        h.risk_score * 100.0,
                                                        truncate_ribbon_text(&h.name, 10)
                                                    ))
                                                    .size(8.1)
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
                                                    "Fly Earth camera to hotspot parcel",
                                                )
                                                .clicked()
                                                {
                                                    fly_target =
                                                        Some((h.name.clone(), h.lat, h.lon));
                                                }
                                            });
                                            ui.label(
                                                RichText::new(format!(
                                                    "{} · EG {:.2} · {:.1} {unit}",
                                                    h.atc20_tag, h.min_eigengate, h.metric_value
                                                ))
                                                .size(7.8)
                                                .monospace()
                                                .color(theme.text_muted),
                                            );
                                        });
                                    });
                            }
                        } else {
                            theme
                                .glass_subpill_frame(7, Margin::symmetric(8, 4))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new("Click Recompute to populate risk map.")
                                            .size(8.4)
                                            .color(theme.text_muted),
                                    );
                                });
                        }
                    });
                }

                CollabRibbonLayer::TradeStudyAndPermit => {
                    self.collab_drawer_tab = 2;
                    Self::ribbon_group(ui, theme, "Trade-Study", |ui| {
                        for &obj in TradeStudyObjective::all() {
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Target,
                                obj.short_label(),
                                universal_canvas.trade_study_config.objective == obj,
                                theme.accent_blue,
                                obj.label(),
                            )
                            .clicked()
                            {
                                universal_canvas.trade_study_config.objective = obj;
                                actions.run_trade_study = Some(obj);
                            }
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Bolt,
                            "Run Study",
                            false,
                            theme.accent_blue,
                            "Evaluate 6 structural alternatives across EigenGate, DCR%, Cost & CO2",
                        )
                        .clicked()
                        {
                            actions.run_trade_study =
                                Some(universal_canvas.trade_study_config.objective);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Document,
                            ".ifcx",
                            false,
                            theme.accent_green,
                            "Export eigengraph::analysis::trade_study_matrix .ifcx overlay",
                        )
                        .clicked()
                        {
                            actions.export_trade_study_ifcx = true;
                        }
                        if let Some(ref ts) = ts_opt {
                            for s in ts.scenarios.iter().take(6) {
                                let lbl_col = if s.is_recommended {
                                    theme.accent_green
                                } else {
                                    theme.text_primary
                                };
                                theme
                                    .glass_subpill_frame(7, Margin::symmetric(7, 4))
                                    .show(ui, |ui| {
                                        ui.vertical(|ui| {
                                            ui.spacing_mut().item_spacing.y = 1.5;
                                            ui.horizontal(|ui| {
                                                ui.label(
                                                    RichText::new(s.archetype.short_label())
                                                        .size(8.1)
                                                        .strong()
                                                        .color(lbl_col),
                                                );
                                                if Self::glass_pill_button(
                                                    ui,
                                                    theme,
                                                    None,
                                                    if s.is_recommended {
                                                        "Adopt*"
                                                    } else {
                                                        "Adopt"
                                                    },
                                                    s.is_recommended,
                                                    theme.accent_green,
                                                    &s.archetype.description(),
                                                )
                                                .clicked()
                                                {
                                                    actions.adopt_trade_study_scenario =
                                                        Some(s.archetype);
                                                }
                                            });
                                            ui.label(
                                                RichText::new(format!(
                                                    "EG {:.2} · {:.0}% · ${:.0}k",
                                                    s.min_eigengate,
                                                    s.max_dcr_pct,
                                                    s.estimated_cost_usd * 0.001
                                                ))
                                                .size(7.8)
                                                .monospace()
                                                .color(theme.text_muted),
                                            );
                                        });
                                    });
                            }
                        }
                    });

                    Self::ribbon_group(ui, theme, "Permit Audit", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::CheckCircle,
                            "Audit",
                            false,
                            theme.accent_blue,
                            "Evaluate 10 regulatory clauses (SNI/ASCE/UFC/IFCX Seal)",
                        )
                        .clicked()
                        {
                            actions.run_permit_compliance = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Printer,
                            "S-102",
                            false,
                            theme.accent_green,
                            "Export A3 Pure-Vector Permit Annex SVG (Sheet S-102)",
                        )
                        .clicked()
                        {
                            actions.export_permit_annex_svg = true;
                        }
                        if let Some(ref permit) = permit_opt {
                            theme
                                .glass_subpill_frame(7, Margin::symmetric(7, 4))
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 1.5;
                                        ui.label(
                                            RichText::new(if permit.overall_ready {
                                                "PERMIT READY"
                                            } else {
                                                "PERMIT REVIEW"
                                            })
                                            .size(8.3)
                                            .strong()
                                            .color(if permit.overall_ready {
                                                theme.accent_green
                                            } else {
                                                theme.accent_orange
                                            }),
                                        );
                                        ui.label(
                                            RichText::new(truncate_ribbon_text(&permit.summary, 24))
                                                .size(7.8)
                                                .monospace()
                                                .color(theme.text_muted),
                                        );
                                    });
                                });
                            for cl in &permit.clauses {
                                let [cr, cg, cb] = cl.status.badge_color_rgb();
                                theme
                                    .glass_subpill_frame(7, Margin::symmetric(7, 4))
                                    .show(ui, |ui| {
                                        ui.vertical(|ui| {
                                            ui.spacing_mut().item_spacing.y = 1.5;
                                            ui.label(
                                                RichText::new(format!(
                                                    "[{}] {}",
                                                    cl.status.short_label(),
                                                    truncate_ribbon_text(&cl.code_ref, 14)
                                                ))
                                                .size(8.0)
                                                .strong()
                                                .color(Color32::from_rgb(cr, cg, cb)),
                                            );
                                            ui.label(
                                                RichText::new(format!(
                                                    "{} / Lim {}",
                                                    truncate_ribbon_text(&cl.demand_value, 10),
                                                    truncate_ribbon_text(&cl.limit_value, 10)
                                                ))
                                                .size(7.8)
                                                .monospace()
                                                .color(if cl.status == PermitClauseStatus::Fail {
                                                    theme.accent_red
                                                } else {
                                                    theme.text_muted
                                                }),
                                            );
                                        });
                                    });
                            }
                        }
                    });
                }
            },
        );

        if let Some((name, lat, lon)) = fly_target {
            self.active_canvas_mode = SpatialCanvasMode::EarthGlobe;
            universal_canvas.globe_mode = true;
            universal_canvas.earth_world.start_fly_to(
                &universal_canvas.world_map,
                lat,
                lon,
                16.4,
                &name,
            );
            self.push_trace(format!("Flew Earth -> Hotspot '{name}'"), true);
        }
        if let Some(n) = next_layer {
            self.collab_ribbon_layer = n;
        }
    }
}
