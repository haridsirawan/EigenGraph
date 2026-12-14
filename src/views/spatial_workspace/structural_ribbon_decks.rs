//! Pixel-identical fixed-height (`106.0px`) multi-layer horizontal-slide Ribbon Decks
//! for the remaining 6 structural engineering studios (Update 5/10 -> `v0.9.6`):
//! - Steel Connection & Panel-Zone (`Layer 2 -> Layer 3`)
//! - PT & Prestressed Tendon (`Layer 2 -> Layer 3`)
//! - Composite Deck & AISC DG11 Vibration (`Layer 2 -> Layer 3`)
//! - Structural Reliability FORM/SORM & FEMA P-58 Fragility (`Layer 2 -> Layer 3`)
//! - Seismic Base Isolation & Damper (`Layer 2 -> Layer 3`)
//! - Wind Aeroelasticity & ISO 10137 Comfort (`Layer 2 -> Layer 3`)

use super::ribbon_decks::truncate_ribbon_text;
use super::studio_ribbon_decks::{handle_studio_header_nav, DeckHeaderAction};
use super::*;
use egui::{Color32, DragValue, Margin, Pos2, Rect, RichText, Stroke, Ui, Vec2};

use crate::core::composite::DeckOrientation;
use crate::core::connection::{BoltGrade, ConnectionType};
use crate::core::isolation::IsolatorType;
use crate::core::prestressed_concrete::{PrestressingMethod, TendonProfileKind};
use crate::core::reliability_studio::{LimitStateKind, ReliabilityMethod};
use crate::core::wind::{EnclosureClassification, ExposureCategory};
use crate::icons::AppIcon;
use crate::theme::MacTheme;
use crate::views::UniversalCanvasState;

impl SpatialWorkspaceState {
    // -------------------------------------------------------------------------
    // 1. Steel Connection & Panel-Zone Ribbon Deck (Layer 2 -> Layer 3)
    // -------------------------------------------------------------------------

    /// Renders Steel Seismic Connection & Panel-Zone Studio as a fixed-height (`106.0px`)
    /// multi-layer horizontal-slide Dynamic Island Ribbon Deck.
    pub(super) fn render_connection_ribbon_deck(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        actions: &mut SpatialHudActions,
        cap_w: f32,
    ) {
        let deck_w = cap_w.max(165.0);
        let layer = self.connection_ribbon_layer.clone();
        let hdr = Self::render_ribbon_deck_row_a_header(
            ui,
            theme,
            deck_w,
            layer.header_icon(),
            &layer.breadcrumb_title(),
            "Return to previous Steel Connection layer or main Toolbox (Esc)",
            "Close Steel Connection & Panel-Zone Studio (Esc)",
            false,
        );
        let mut should_collapse = false;
        if matches!(
            handle_studio_header_nav(
                ui,
                &mut self.connection_drawer_open,
                &mut self.connection_ribbon_layer,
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

        let mut next_layer: Option<ConnectionRibbonLayer> = None;

        Self::render_ribbon_tray_frame(
            ui,
            theme,
            deck_w,
            106.0,
            ("layer2_connection_ribbon", &layer),
            |ui| match &layer {
                ConnectionRibbonLayer::Root => {
                    Self::ribbon_group(ui, theme, "3D & Export", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Layers,
                            if universal_canvas.connection_overlay_visible {
                                "Joints 3D: ON"
                            } else {
                                "Joints 3D"
                            },
                            universal_canvas.connection_overlay_visible,
                            theme.accent_blue,
                            "Toggle 3D Pure WebGPU steel end-plates, bolts & panel zones",
                        )
                        .clicked()
                        {
                            actions.toggle_connection_3d = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Document,
                            ".ifcx",
                            false,
                            theme.accent_blue,
                            "Export eigengraph::analysis::steel_connection IFCX",
                        )
                        .clicked()
                        {
                            actions.export_connection_ifcx = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Printer,
                            "S-109",
                            false,
                            theme.accent_green,
                            "Export A3 Sheet S-109 Steel Connection Annex SVG",
                        )
                        .clicked()
                        {
                            actions.export_connection_svg = true;
                        }
                    });

                    Self::ribbon_group(ui, theme, "Type & Bolts", |ui| {
                        for (ct, lbl) in [
                            (ConnectionType::ExtendedEndPlate4E, "4E Plate"),
                            (ConnectionType::ShearTabSinglePlate, "Shear Tab"),
                        ] {
                            let active =
                                universal_canvas.connection_studio_config.connection_type == ct;
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Wrench,
                                lbl,
                                active,
                                theme.accent_blue,
                                "Select connection archetype",
                            )
                            .clicked()
                            {
                                universal_canvas.connection_studio_config.connection_type = ct;
                                actions.run_connection_studio = true;
                            }
                        }
                        for (bg, lbl) in [
                            (BoltGrade::A325X, "A325-X"),
                            (BoltGrade::A490X, "A490-X"),
                            (BoltGrade::Grade10_9, "10.9"),
                        ] {
                            let active = universal_canvas.connection_studio_config.bolt_grade == bg;
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Target,
                                lbl,
                                active,
                                theme.accent_orange,
                                "High-strength structural bolt grade",
                            )
                            .clicked()
                            {
                                universal_canvas.connection_studio_config.bolt_grade = bg;
                                actions.run_connection_studio = true;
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
                            "Open Layer 3: Bolt diameter, plate thickness & beam depth",
                        )
                        .clicked()
                        {
                            next_layer = Some(ConnectionRibbonLayer::SizingParams);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Layers,
                            "Bolt Grid",
                            false,
                            theme.accent_blue,
                            "Open Layer 3: Bolt pattern schematic & 3D joint schedule",
                        )
                        .clicked()
                        {
                            self.connection_drawer_tab = 0;
                            next_layer = Some(ConnectionRibbonLayer::BoltPattern);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Shield,
                            "Limit & PZ",
                            false,
                            theme.accent_green,
                            "Open Layer 3: AISC 358/360 limit states & panel zone",
                        )
                        .clicked()
                        {
                            self.connection_drawer_tab = 1;
                            next_layer = Some(ConnectionRibbonLayer::LimitStatesAndPanelZone);
                        }
                    });

                    Self::ribbon_group(ui, theme, "Summary", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    if let Some(ref studio) =
                                        universal_canvas.last_connection_report
                                    {
                                        let r = &studio.report;
                                        ui.label(
                                            RichText::new(format!(
                                                "{}x M{:.0} {} · tp={:.0}mm · DCR {:.2}",
                                                r.bolt_count_n,
                                                r.bolt_diameter_mm,
                                                r.bolt_grade.label(),
                                                r.plate_thickness_mm,
                                                r.governing_dcr,
                                            ))
                                            .size(8.9)
                                            .strong()
                                            .color(if r.is_compliant {
                                                theme.accent_green
                                            } else {
                                                theme.accent_red
                                            }),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "Weld a={:.0}mm · {} Joints ({} Bolts)",
                                                r.weld_size_mm,
                                                studio.joints_3d.len(),
                                                studio.total_bolts_building,
                                            ))
                                            .size(8.3)
                                            .monospace()
                                            .color(theme.text_secondary),
                                        );
                                    } else {
                                        ui.label(
                                            RichText::new("Evaluating Steel Connection Studio...")
                                                .size(9.0)
                                                .color(theme.text_muted),
                                        );
                                    }
                                });
                            });
                    });
                }
                ConnectionRibbonLayer::SizingParams => {
                    let cfg = &mut universal_canvas.connection_studio_config;
                    let mut changed = false;
                    Self::ribbon_group(ui, theme, "Joint Sizing (mm)", |ui| {
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 4.0;
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new("Bolt M:").size(9.0).color(theme.text_muted),
                                );
                                changed |= ui
                                    .add(
                                        DragValue::new(&mut cfg.bolt_diameter_mm)
                                            .range(16.0..=36.0)
                                            .speed(1.0),
                                    )
                                    .changed();
                                ui.label(
                                    RichText::new("Plate tp:").size(9.0).color(theme.text_muted),
                                );
                                changed |= ui
                                    .add(
                                        DragValue::new(&mut cfg.plate_thickness_mm)
                                            .range(10.0..=50.0)
                                            .speed(1.0),
                                    )
                                    .changed();
                            });
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new("Beam d:").size(9.0).color(theme.text_muted),
                                );
                                changed |= ui
                                    .add(
                                        DragValue::new(&mut cfg.beam_depth_mm)
                                            .range(250.0..=800.0)
                                            .speed(10.0),
                                    )
                                    .changed();
                            });
                        });
                    });
                    if changed {
                        actions.run_connection_studio = true;
                    }
                    Self::ribbon_group(ui, theme, "Evaluate", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Bolt,
                            "Run Audit",
                            false,
                            theme.accent_green,
                            "Recompute AISC 358/360 connection capacity",
                        )
                        .clicked()
                        {
                            actions.run_connection_studio = true;
                        }
                    });
                }
                ConnectionRibbonLayer::BoltPattern => {
                    if let Some(ref studio) = universal_canvas.last_connection_report {
                        let r = &studio.report;
                        Self::ribbon_group(ui, theme, "Bolt Grid", |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                let (rect, _) = ui.allocate_exact_size(
                                    Vec2::new(62.0, 48.0),
                                    egui::Sense::hover(),
                                );
                                let p = ui.painter_at(rect);
                                p.rect_filled(rect, 5.0, theme.chart_surface_fill());
                                let pl = Rect::from_min_size(
                                    Pos2::new(rect.center().x - 20.0, rect.top() + 5.0),
                                    Vec2::new(40.0, 38.0),
                                );
                                p.rect_stroke(
                                    pl,
                                    2.5,
                                    Stroke::new(1.3, theme.accent_blue),
                                    egui::StrokeKind::Inside,
                                );
                                let rows = r.bolt_rows.clamp(2, 6);
                                let cols = r.bolt_cols.clamp(1, 2);
                                for ri in 0..rows {
                                    let by = pl.top()
                                        + 6.0
                                        + (ri as f32)
                                            * (26.0 / (rows.saturating_sub(1).max(1) as f32));
                                    for ci in 0..cols {
                                        let bx = if cols == 1 {
                                            pl.center().x
                                        } else {
                                            pl.left() + 12.0 + (ci as f32) * 16.0
                                        };
                                        p.circle_filled(
                                            Pos2::new(bx, by),
                                            2.4,
                                            theme.accent_orange,
                                        );
                                    }
                                }
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    ui.label(
                                        RichText::new(format!(
                                            "{}x M{:.0} {} | tp={:.0}mm",
                                            r.bolt_count_n,
                                            r.bolt_diameter_mm,
                                            r.bolt_grade.label(),
                                            r.plate_thickness_mm,
                                        ))
                                        .size(8.6)
                                        .monospace()
                                        .color(if r.is_compliant {
                                            theme.accent_blue
                                        } else {
                                            theme.accent_red
                                        }),
                                    );
                                    ui.label(
                                        RichText::new(format!(
                                            "Weld a={:.0}mm | Gov DCR={:.2}",
                                            r.weld_size_mm, r.governing_dcr,
                                        ))
                                        .size(8.4)
                                        .monospace()
                                        .color(theme.text_primary),
                                    );
                                    ui.label(
                                        RichText::new(format!(
                                            "Mu={:.0} kNm | Vu={:.0} kN",
                                            r.applied_moment_mu_knm, r.applied_shear_vu_kn,
                                        ))
                                        .size(8.2)
                                        .monospace()
                                        .color(theme.text_secondary),
                                    );
                                });
                            });
                        });
                        Self::ribbon_group(ui, theme, "Joint Schedule", |ui| {
                            for j in studio.joints_3d.iter().take(3) {
                                theme
                                    .glass_subpill_frame(7, Margin::symmetric(7, 4))
                                    .show(ui, |ui| {
                                        ui.vertical(|ui| {
                                            ui.spacing_mut().item_spacing.y = 1.5;
                                            ui.label(
                                                RichText::new(format!(
                                                    "{} · DCR {:.2}",
                                                    truncate_ribbon_text(&j.joint_id, 10),
                                                    j.governing_dcr,
                                                ))
                                                .size(8.7)
                                                .strong()
                                                .color(if j.is_compliant {
                                                    theme.accent_green
                                                } else {
                                                    theme.accent_red
                                                }),
                                            );
                                            ui.label(
                                                RichText::new(format!(
                                                    "({:.1},{:.1},{:.1})m",
                                                    j.pos_enu_m[0], j.pos_enu_m[1], j.pos_enu_m[2],
                                                ))
                                                .size(8.1)
                                                .monospace()
                                                .color(theme.text_secondary),
                                            );
                                            ui.label(
                                                RichText::new(if j.doubler_required {
                                                    "DOUBLER REQ"
                                                } else {
                                                    "PANEL OK"
                                                })
                                                .size(8.1)
                                                .monospace()
                                                .color(theme.text_primary),
                                            );
                                        });
                                    });
                            }
                        });
                    } else {
                        Self::ribbon_group(ui, theme, "Status", |ui| {
                            ui.label(
                                RichText::new("Evaluating Steel Connection Studio...")
                                    .size(9.0)
                                    .color(theme.text_muted),
                            );
                        });
                    }
                }
                ConnectionRibbonLayer::LimitStatesAndPanelZone => {
                    if let Some(ref studio) = universal_canvas.last_connection_report {
                        let r = &studio.report;
                        Self::ribbon_group(ui, theme, "AISC 358/360", |ui| {
                            for ls in r.limit_states.iter().take(5) {
                                theme
                                    .glass_subpill_frame(7, Margin::symmetric(7, 4))
                                    .show(ui, |ui| {
                                        ui.vertical(|ui| {
                                            ui.spacing_mut().item_spacing.y = 1.5;
                                            ui.label(
                                                RichText::new(if ls.is_safe {
                                                    "PASS"
                                                } else {
                                                    "FAIL"
                                                })
                                                .size(8.7)
                                                .strong()
                                                .color(if ls.is_safe {
                                                    theme.accent_green
                                                } else {
                                                    theme.accent_red
                                                }),
                                            );
                                            ui.label(
                                                RichText::new(truncate_ribbon_text(
                                                    &ls.limit_state_name,
                                                    18,
                                                ))
                                                .size(8.2)
                                                .color(theme.text_primary),
                                            );
                                            ui.label(
                                                RichText::new(format!(
                                                    "DCR {:.2}",
                                                    ls.demand_capacity_ratio
                                                ))
                                                .size(8.2)
                                                .monospace()
                                                .color(theme.text_secondary),
                                            );
                                        });
                                    });
                            }
                        });
                        Self::ribbon_group(ui, theme, "Panel Zone", |ui| {
                            theme
                                .glass_subpill_frame(7, Margin::symmetric(8, 4))
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 2.0;
                                        if let Some(ref pz) = r.panel_zone {
                                            ui.label(
                                                RichText::new(format!(
                                                    "Vpz={:.0}/{:.0} kN (DCR={:.2}) · Doubler: {}",
                                                    pz.applied_shear_vpz_kn,
                                                    pz.design_shear_capacity_phi_vn_kn,
                                                    pz.panel_zone_dcr,
                                                    if pz.doubler_plate_required {
                                                        format!(
                                                            "{:.1}mm",
                                                            pz.recommended_doubler_thickness_mm
                                                        )
                                                    } else {
                                                        "NO".to_string()
                                                    },
                                                ))
                                                .size(8.5)
                                                .monospace()
                                                .color(if pz.is_panel_zone_safe {
                                                    theme.accent_green
                                                } else {
                                                    theme.accent_orange
                                                }),
                                            );
                                            ui.label(
                                                RichText::new(format!(
                                                    "Cont: {} · Yield {:.0}kN · Crip {:.0}kN",
                                                    if pz.continuity_plates_required {
                                                        "YES"
                                                    } else {
                                                        "NO"
                                                    },
                                                    pz.web_local_yielding_phi_rn_kn,
                                                    pz.web_crippling_phi_rn_kn,
                                                ))
                                                .size(8.3)
                                                .monospace()
                                                .color(theme.text_secondary),
                                            );
                                        } else {
                                            ui.label(
                                                RichText::new(
                                                    "Pinned Shear Tab — zero panel zone shear.",
                                                )
                                                .size(8.7)
                                                .color(theme.text_muted),
                                            );
                                        }
                                    });
                                });
                        });
                    } else {
                        Self::ribbon_group(ui, theme, "Status", |ui| {
                            ui.label(
                                RichText::new("Evaluating Steel Connection Studio...")
                                    .size(9.0)
                                    .color(theme.text_muted),
                            );
                        });
                    }
                }
            },
        );

        if let Some(nl) = next_layer {
            self.connection_ribbon_layer = nl;
        }
    }

    // -------------------------------------------------------------------------
    // 2. PT & Prestressed Tendon Ribbon Deck (Layer 2 -> Layer 3)
    // -------------------------------------------------------------------------

    /// Renders Post-Tensioned Tendon Drape & Losses Studio as a fixed-height (`106.0px`)
    /// multi-layer horizontal-slide Dynamic Island Ribbon Deck.
    pub(super) fn render_prestress_ribbon_deck(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        actions: &mut SpatialHudActions,
        cap_w: f32,
    ) {
        let deck_w = cap_w.max(165.0);
        let layer = self.prestress_ribbon_layer.clone();
        let hdr = Self::render_ribbon_deck_row_a_header(
            ui,
            theme,
            deck_w,
            layer.header_icon(),
            &layer.breadcrumb_title(),
            "Return to previous PT Tendon layer or main Toolbox (Esc)",
            "Close PT & Prestressed Tendon Studio (Esc)",
            false,
        );
        let mut should_collapse = false;
        if matches!(
            handle_studio_header_nav(
                ui,
                &mut self.prestress_drawer_open,
                &mut self.prestress_ribbon_layer,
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

        let mut next_layer: Option<PrestressRibbonLayer> = None;

        Self::render_ribbon_tray_frame(
            ui,
            theme,
            deck_w,
            106.0,
            ("layer2_prestress_ribbon", &layer),
            |ui| match &layer {
                PrestressRibbonLayer::Root => {
                    Self::ribbon_group(ui, theme, "3D & Export", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Layers,
                            if universal_canvas.prestress_overlay_visible {
                                "Tendons 3D: ON"
                            } else {
                                "Tendons 3D"
                            },
                            universal_canvas.prestress_overlay_visible,
                            theme.accent_blue,
                            "Toggle 3D Pure WebGPU draped tendon ducts & anchorage zones",
                        )
                        .clicked()
                        {
                            actions.toggle_prestress_3d = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Document,
                            ".ifcx",
                            false,
                            theme.accent_blue,
                            "Export eigengraph::analysis::prestress_tendon IFCX",
                        )
                        .clicked()
                        {
                            actions.export_prestress_ifcx = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Printer,
                            "S-110",
                            false,
                            theme.accent_green,
                            "Export A3 Sheet S-110 PT Tendon Drape Annex SVG",
                        )
                        .clicked()
                        {
                            actions.export_prestress_svg = true;
                        }
                    });

                    Self::ribbon_group(ui, theme, "Drape & Method", |ui| {
                        for (prof, lbl) in [
                            (TendonProfileKind::Parabolic, "Parabolic"),
                            (TendonProfileKind::HarpedTwoPoint, "Harped"),
                            (TendonProfileKind::StraightEccentric, "Straight"),
                        ] {
                            let active =
                                universal_canvas.prestress_studio_config.profile_kind == prof;
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::ArcCurve,
                                lbl,
                                active,
                                theme.accent_blue,
                                "Tendon longitudinal drape profile",
                            )
                            .clicked()
                            {
                                universal_canvas.prestress_studio_config.profile_kind = prof;
                                actions.run_prestress_studio = true;
                            }
                        }
                        for (meth, lbl) in [
                            (PrestressingMethod::PostTensioned, "Post-Tens"),
                            (PrestressingMethod::PreTensioned, "Pre-Tens"),
                        ] {
                            let active = universal_canvas.prestress_studio_config.method == meth;
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Bolt,
                                lbl,
                                active,
                                theme.accent_orange,
                                "Prestressing sequence",
                            )
                            .clicked()
                            {
                                universal_canvas.prestress_studio_config.method = meth;
                                actions.run_prestress_studio = true;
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
                            "Open Layer 3: Strand count, e_mid & f'c parameters",
                        )
                        .clicked()
                        {
                            next_layer = Some(PrestressRibbonLayer::TendonParams);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::ChartLine,
                            "Profile",
                            false,
                            theme.accent_orange,
                            "Open Layer 3: Draped tendon elevation & immediate/long-term losses",
                        )
                        .clicked()
                        {
                            self.prestress_drawer_tab = 0;
                            next_layer = Some(PrestressRibbonLayer::ProfileAndLosses);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Pulse,
                            "Stresses",
                            false,
                            theme.accent_green,
                            "Open Layer 3: Transfer/service fiber stresses, flexure, shear & camber",
                        )
                        .clicked()
                        {
                            self.prestress_drawer_tab = 1;
                            next_layer = Some(PrestressRibbonLayer::StressAndCamber);
                        }
                    });

                    Self::ribbon_group(ui, theme, "Summary", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    if let Some(ref studio) = universal_canvas.last_prestress_report
                                    {
                                        let r = &studio.report;
                                        let ls = &r.losses;
                                        ui.label(
                                            RichText::new(format!(
                                                "Pj={:.0} -> Pe={:.0} kN (-{:.1}%)",
                                                ls.p_jack_kn,
                                                ls.p_effective_kn,
                                                ls.loss_percentage,
                                            ))
                                            .size(8.9)
                                            .strong()
                                            .color(if r.is_code_compliant {
                                                theme.accent_green
                                            } else {
                                                theme.accent_red
                                            }),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "Flex {:.2} · Shear {:.2} · Camb {:+.1}mm",
                                                r.flexure_dcr, r.shear_dcr, r.long_term_camber_mm,
                                            ))
                                            .size(8.3)
                                            .monospace()
                                            .color(theme.text_secondary),
                                        );
                                    } else {
                                        ui.label(
                                            RichText::new("Evaluating Prestressed / PT Studio...")
                                                .size(9.0)
                                                .color(theme.text_muted),
                                        );
                                    }
                                });
                            });
                    });
                }
                PrestressRibbonLayer::TendonParams => {
                    let cfg = &mut universal_canvas.prestress_studio_config;
                    let mut changed = false;
                    Self::ribbon_group(ui, theme, "Tendon & Concrete", |ui| {
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 4.0;
                            ui.horizontal(|ui| {
                                let mut strands = cfg.num_strands as f64;
                                ui.label(
                                    RichText::new("Strands:").size(9.0).color(theme.text_muted),
                                );
                                if ui
                                    .add(DragValue::new(&mut strands).range(4.0..=48.0).speed(1.0))
                                    .changed()
                                {
                                    cfg.num_strands = strands.round() as usize;
                                    changed = true;
                                }
                                ui.label(
                                    RichText::new("e_mid (mm):")
                                        .size(9.0)
                                        .color(theme.text_muted),
                                );
                                changed |= ui
                                    .add(
                                        DragValue::new(&mut cfg.eccentricity_mid_mm)
                                            .range(100.0..=650.0)
                                            .speed(10.0),
                                    )
                                    .changed();
                            });
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new("f'c (MPa):")
                                        .size(9.0)
                                        .color(theme.text_muted),
                                );
                                changed |= ui
                                    .add(
                                        DragValue::new(&mut cfg.fc_prime_mpa)
                                            .range(30.0..=75.0)
                                            .speed(1.0),
                                    )
                                    .changed();
                            });
                        });
                    });
                    if changed {
                        actions.run_prestress_studio = true;
                    }
                    Self::ribbon_group(ui, theme, "Evaluate", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Bolt,
                            "Run PT",
                            false,
                            theme.accent_green,
                            "Recompute PT drape, losses & fiber stresses",
                        )
                        .clicked()
                        {
                            actions.run_prestress_studio = true;
                        }
                    });
                }
                PrestressRibbonLayer::ProfileAndLosses => {
                    if let Some(ref studio) = universal_canvas.last_prestress_report {
                        let r = &studio.report;
                        let ls = &r.losses;
                        Self::ribbon_group(ui, theme, "Draped Profile", |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                let (rect, _) = ui.allocate_exact_size(
                                    Vec2::new(124.0, 48.0),
                                    egui::Sense::hover(),
                                );
                                let p = ui.painter_at(rect);
                                p.rect_filled(rect, 5.0, theme.chart_surface_fill());
                                let span_l = r.span_length_m.max(1.0);
                                let max_e = (r.y_bot_mm.max(r.y_top_mm)).max(200.0);
                                let pts: Vec<_> = r
                                    .tendon_profile_points
                                    .iter()
                                    .map(|pt| {
                                        Pos2::new(
                                            rect.left()
                                                + 6.0
                                                + ((pt.x_m / span_l).clamp(0.0, 1.0) as f32)
                                                    * (rect.width() - 12.0),
                                            rect.center().y
                                                + ((pt.e_mm / max_e).clamp(-0.45, 0.45) as f32)
                                                    * (rect.height() - 12.0),
                                        )
                                    })
                                    .collect();
                                if pts.len() >= 2 {
                                    p.add(egui::Shape::line(
                                        pts,
                                        Stroke::new(2.2, theme.accent_orange),
                                    ));
                                }
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    ui.label(
                                        RichText::new(format!(
                                            "L={:.1}m · {}×{:.1}mm",
                                            r.span_length_m, r.num_strands, r.strand_dia_mm,
                                        ))
                                        .size(8.6)
                                        .strong()
                                        .color(theme.accent_blue),
                                    );
                                    ui.label(
                                        RichText::new(format!(
                                            "Aps={:.0}mm2 · e={:.0}mm",
                                            r.total_aps_mm2, studio.config.eccentricity_mid_mm,
                                        ))
                                        .size(8.3)
                                        .monospace()
                                        .color(theme.text_primary),
                                    );
                                });
                            });
                        });
                        Self::ribbon_group(ui, theme, "Prestress Losses", |ui| {
                            theme
                                .glass_subpill_frame(7, Margin::symmetric(8, 4))
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 1.5;
                                        ui.label(
                                            RichText::new(format!(
                                                "Pj={:.0} -> Pi={:.0} -> Pe={:.0} kN (-{:.1}%)",
                                                ls.p_jack_kn,
                                                ls.p_transfer_kn,
                                                ls.p_effective_kn,
                                                ls.loss_percentage
                                            ))
                                            .size(8.6)
                                            .monospace()
                                            .color(theme.accent_blue),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "Imm: Fric {:.0}+Slip {:.0}+ES {:.0}={:.0} MPa",
                                                ls.friction_loss_mpa,
                                                ls.anchorage_slip_mpa,
                                                ls.elastic_shortening_mpa,
                                                ls.total_immediate_loss_mpa,
                                            ))
                                            .size(8.2)
                                            .monospace()
                                            .color(theme.text_secondary),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "Time: Creep {:.0}+Shr {:.0}+Rel {:.0}={:.0} MPa",
                                                ls.concrete_creep_mpa,
                                                ls.concrete_shrinkage_mpa,
                                                ls.steel_relaxation_mpa,
                                                ls.total_long_term_loss_mpa,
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
                                RichText::new("Evaluating Prestressed / PT Studio...")
                                    .size(9.0)
                                    .color(theme.text_muted),
                            );
                        });
                    }
                }
                PrestressRibbonLayer::StressAndCamber => {
                    if let Some(ref studio) = universal_canvas.last_prestress_report {
                        let r = &studio.report;
                        Self::ribbon_group(ui, theme, "Fiber Stresses", |ui| {
                            theme
                                .glass_subpill_frame(7, Margin::symmetric(8, 4))
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 1.5;
                                        ui.label(
                                            RichText::new(format!(
                                                "ACI Class: {}",
                                                r.aci_class.label()
                                            ))
                                            .size(8.6)
                                            .strong()
                                            .color(theme.accent_blue),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "Transfer: {:+.2}/{:+.2} MPa (DCR {:.2}/{:.2})",
                                                r.transfer_stress.sigma_top_mpa,
                                                r.transfer_stress.sigma_bot_mpa,
                                                r.transfer_stress.top_dcr,
                                                r.transfer_stress.bot_dcr,
                                            ))
                                            .size(8.2)
                                            .monospace()
                                            .color(if r.transfer_stress.is_acceptable {
                                                theme.accent_green
                                            } else {
                                                theme.accent_red
                                            }),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "Service: {:+.2}/{:+.2} MPa (DCR {:.2}/{:.2})",
                                                r.service_stress.sigma_top_mpa,
                                                r.service_stress.sigma_bot_mpa,
                                                r.service_stress.top_dcr,
                                                r.service_stress.bot_dcr,
                                            ))
                                            .size(8.2)
                                            .monospace()
                                            .color(if r.service_stress.is_acceptable {
                                                theme.accent_green
                                            } else {
                                                theme.accent_red
                                            }),
                                        );
                                    });
                                });
                        });
                        Self::ribbon_group(ui, theme, "Strength & Camber", |ui| {
                            theme
                                .glass_subpill_frame(7, Margin::symmetric(8, 4))
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 2.0;
                                        ui.label(
                                            RichText::new(format!(
                                                "Mu={:.0}/{:.0} kNm ({:.2}) · Vu={:.0}/{:.0} kN ({:.2})",
                                                r.m_ultimate_knm,
                                                r.phi_mn_knm,
                                                r.flexure_dcr,
                                                r.v_ultimate_kn,
                                                r.phi_vn_kn,
                                                r.shear_dcr
                                            ))
                                            .size(8.4)
                                            .monospace()
                                            .color(if r.is_code_compliant {
                                                theme.accent_green
                                            } else {
                                                theme.accent_red
                                            }),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "Camber: Trans {:+.1}mm · LT {:+.1}mm · 1.2Mcr={:.0}kNm",
                                                r.net_camber_transfer_mm,
                                                r.long_term_camber_mm,
                                                r.min_flexure_req_knm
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
                                RichText::new("Evaluating Prestressed / PT Studio...")
                                    .size(9.0)
                                    .color(theme.text_muted),
                            );
                        });
                    }
                }
            },
        );

        if let Some(nl) = next_layer {
            self.prestress_ribbon_layer = nl;
        }
    }

    // -------------------------------------------------------------------------
    // 3. Composite Deck & AISC DG11 Vibration Ribbon Deck (Layer 2 -> Layer 3)
    // -------------------------------------------------------------------------

    /// Renders Composite Deck, Shear Studs & AISC DG11 Vibration Studio as a fixed-height
    /// (`106.0px`) multi-layer horizontal-slide Dynamic Island Ribbon Deck.
    pub(super) fn render_composite_ribbon_deck(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        actions: &mut SpatialHudActions,
        cap_w: f32,
    ) {
        let deck_w = cap_w.max(165.0);
        let layer = self.composite_ribbon_layer.clone();
        let hdr = Self::render_ribbon_deck_row_a_header(
            ui,
            theme,
            deck_w,
            layer.header_icon(),
            &layer.breadcrumb_title(),
            "Return to previous Composite Deck layer or main Toolbox (Esc)",
            "Close Composite Deck & DG11 Studio (Esc)",
            false,
        );
        let mut should_collapse = false;
        if matches!(
            handle_studio_header_nav(
                ui,
                &mut self.composite_drawer_open,
                &mut self.composite_ribbon_layer,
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

        let mut next_layer: Option<CompositeRibbonLayer> = None;

        Self::render_ribbon_tray_frame(
            ui,
            theme,
            deck_w,
            106.0,
            ("layer2_composite_ribbon", &layer),
            |ui| match &layer {
                CompositeRibbonLayer::Root => {
                    Self::ribbon_group(ui, theme, "3D & Export", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Layers,
                            if universal_canvas.composite_overlay_visible {
                                "Deck 3D: ON"
                            } else {
                                "Deck 3D"
                            },
                            universal_canvas.composite_overlay_visible,
                            theme.accent_blue,
                            "Toggle 3D Pure WebGPU composite floor strips & shear stud pins",
                        )
                        .clicked()
                        {
                            actions.toggle_composite_3d = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Document,
                            ".ifcx",
                            false,
                            theme.accent_blue,
                            "Export eigengraph::analysis::composite_deck IFCX",
                        )
                        .clicked()
                        {
                            actions.export_composite_ifcx = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Printer,
                            "S-111",
                            false,
                            theme.accent_green,
                            "Export A3 Sheet S-111 Composite Deck Annex SVG",
                        )
                        .clicked()
                        {
                            actions.export_composite_svg = true;
                        }
                    });

                    Self::ribbon_group(ui, theme, "Deck & Shoring", |ui| {
                        for (or, lbl) in [
                            (DeckOrientation::Perpendicular, "Perp Ribs"),
                            (DeckOrientation::Parallel, "Parallel"),
                        ] {
                            let active =
                                universal_canvas.composite_studio_config.deck_orientation == or;
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Grid,
                                lbl,
                                active,
                                theme.accent_blue,
                                "Metal deck rib orientation",
                            )
                            .clicked()
                            {
                                universal_canvas.composite_studio_config.deck_orientation = or;
                                actions.run_composite_studio = true;
                            }
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Shield,
                            if universal_canvas.composite_studio_config.unshored {
                                "Unshored"
                            } else {
                                "Shored"
                            },
                            universal_canvas.composite_studio_config.unshored,
                            theme.accent_orange,
                            "Toggle unshored vs shored wet concrete construction check",
                        )
                        .clicked()
                        {
                            universal_canvas.composite_studio_config.unshored =
                                !universal_canvas.composite_studio_config.unshored;
                            actions.run_composite_studio = true;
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
                            "Open Layer 3: Studs/Bay, slab thickness & floor damping",
                        )
                        .clicked()
                        {
                            next_layer = Some(CompositeRibbonLayer::DeckParams);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Layers,
                            "Section",
                            false,
                            theme.accent_blue,
                            "Open Layer 3: Composite cross-section, PNA & stud take-off",
                        )
                        .clicked()
                        {
                            self.composite_drawer_tab = 0;
                            next_layer = Some(CompositeRibbonLayer::SectionAndStuds);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Pulse,
                            "DG11 & Defl",
                            false,
                            theme.accent_green,
                            "Open Layer 3: AISC DG11 walking vibration & deflections",
                        )
                        .clicked()
                        {
                            self.composite_drawer_tab = 1;
                            next_layer = Some(CompositeRibbonLayer::VibrationAndDeflection);
                        }
                    });

                    Self::ribbon_group(ui, theme, "Summary", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    if let Some(ref studio) = universal_canvas.last_composite_report
                                    {
                                        let r = &studio.report;
                                        let v = &studio.vibration;
                                        ui.label(
                                            RichText::new(format!(
                                                "{} · Action {:.0}% · Flex DCR {:.2}",
                                                r.steel_beam_name,
                                                r.degree_of_composite_action_pct,
                                                r.flexure_dcr,
                                            ))
                                            .size(8.8)
                                            .strong()
                                            .color(if r.is_overall_compliant {
                                                theme.accent_green
                                            } else {
                                                theme.accent_red
                                            }),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "fn={:.2}Hz · Accel={:.3}%g ({})",
                                                v.fundamental_freq_fn_hz,
                                                v.peak_accel_pct_g,
                                                if v.is_vibration_ok { "DG11 OK" } else { "REVIEW" },
                                            ))
                                            .size(8.3)
                                            .monospace()
                                            .color(theme.text_secondary),
                                        );
                                    } else {
                                        ui.label(
                                            RichText::new("Evaluating Composite Deck Studio...")
                                                .size(9.0)
                                                .color(theme.text_muted),
                                        );
                                    }
                                });
                            });
                    });
                }
                CompositeRibbonLayer::DeckParams => {
                    let cfg = &mut universal_canvas.composite_studio_config;
                    let mut changed = false;
                    Self::ribbon_group(ui, theme, "Deck & Stud Parameters", |ui| {
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 4.0;
                            ui.horizontal(|ui| {
                                let mut studs = cfg.studs_provided as f64;
                                ui.label(
                                    RichText::new("Studs/Bay:").size(9.0).color(theme.text_muted),
                                );
                                if ui
                                    .add(DragValue::new(&mut studs).range(12.0..=120.0).speed(1.0))
                                    .changed()
                                {
                                    cfg.studs_provided = studs.round() as usize;
                                    changed = true;
                                }
                                ui.label(
                                    RichText::new("Slab h (mm):")
                                        .size(9.0)
                                        .color(theme.text_muted),
                                );
                                changed |= ui
                                    .add(
                                        DragValue::new(&mut cfg.total_slab_h_mm)
                                            .range(110.0..=240.0)
                                            .speed(5.0),
                                    )
                                    .changed();
                            });
                            ui.horizontal(|ui| {
                                let mut beta = cfg.floor_damping_beta * 100.0;
                                ui.label(
                                    RichText::new("Damping (%):")
                                        .size(9.0)
                                        .color(theme.text_muted),
                                );
                                if ui
                                    .add(DragValue::new(&mut beta).range(1.5..=6.0).speed(0.1))
                                    .changed()
                                {
                                    cfg.floor_damping_beta = beta * 0.01;
                                    changed = true;
                                }
                            });
                        });
                    });
                    if changed {
                        actions.run_composite_studio = true;
                    }
                    Self::ribbon_group(ui, theme, "Evaluate", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Bolt,
                            "Run Deck",
                            false,
                            theme.accent_green,
                            "Recompute composite flexure, studs & DG11 vibration",
                        )
                        .clicked()
                        {
                            actions.run_composite_studio = true;
                        }
                    });
                }
                CompositeRibbonLayer::SectionAndStuds => {
                    if let Some(ref studio) = universal_canvas.last_composite_report {
                        let r = &studio.report;
                        Self::ribbon_group(ui, theme, "Composite Section", |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                let (rect, _) = ui.allocate_exact_size(
                                    Vec2::new(66.0, 48.0),
                                    egui::Sense::hover(),
                                );
                                let p = ui.painter_at(rect);
                                p.rect_filled(rect, 5.0, theme.chart_surface_fill());
                                p.rect_filled(
                                    Rect::from_min_size(
                                        Pos2::new(rect.left() + 8.0, rect.top() + 7.0),
                                        Vec2::new((rect.width() - 16.0).max(24.0), 13.0),
                                    ),
                                    2.0,
                                    Color32::from_rgb(148, 163, 184),
                                );
                                p.rect_filled(
                                    Rect::from_min_size(
                                        Pos2::new(rect.center().x - 12.0, rect.top() + 20.0),
                                        Vec2::new(24.0, 22.0),
                                    ),
                                    2.0,
                                    theme.accent_blue,
                                );
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    ui.label(
                                        RichText::new(format!(
                                            "{} · Action={:.0}% · Qn={:.1}kN",
                                            r.steel_beam_name,
                                            r.degree_of_composite_action_pct,
                                            r.stud_single_shear_capacity_qn_kn,
                                        ))
                                        .size(8.6)
                                        .monospace()
                                        .color(if r.is_composite_action_adequate {
                                            theme.accent_blue
                                        } else {
                                            theme.accent_red
                                        }),
                                    );
                                    ui.label(
                                        RichText::new(format!("PNA: {}", r.pna_location.label()))
                                            .size(8.3)
                                            .color(theme.text_primary),
                                    );
                                });
                            });
                        });
                        Self::ribbon_group(ui, theme, "Flexure & Studs", |ui| {
                            theme
                                .glass_subpill_frame(7, Margin::symmetric(8, 4))
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 2.0;
                                        ui.label(
                                            RichText::new(format!(
                                                "Mu={:.0}/{:.0} kNm (DCR={:.2}) · Const={:.2}",
                                                r.applied_factored_moment_mu_knm,
                                                r.design_flexural_strength_phi_mn_knm,
                                                r.flexure_dcr,
                                                r.construction_stage_dcr,
                                            ))
                                            .size(8.5)
                                            .monospace()
                                            .color(if r.is_overall_compliant {
                                                theme.accent_green
                                            } else {
                                                theme.accent_red
                                            }),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "{} Studs/Bay ({} Total) · Rg={:.2} Rp={:.2}",
                                                r.total_studs_provided,
                                                studio.total_studs_building,
                                                r.rg_factor,
                                                r.rp_factor,
                                            ))
                                            .size(8.3)
                                            .monospace()
                                            .color(theme.text_secondary),
                                        );
                                    });
                                });
                        });
                    } else {
                        Self::ribbon_group(ui, theme, "Status", |ui| {
                            ui.label(
                                RichText::new("Evaluating Composite Deck Studio...")
                                    .size(9.0)
                                    .color(theme.text_muted),
                            );
                        });
                    }
                }
                CompositeRibbonLayer::VibrationAndDeflection => {
                    if let Some(ref studio) = universal_canvas.last_composite_report {
                        let r = &studio.report;
                        let v = &studio.vibration;
                        Self::ribbon_group(ui, theme, "AISC DG11 Vibration", |ui| {
                            theme
                                .glass_subpill_frame(7, Margin::symmetric(8, 4))
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 2.0;
                                        ui.label(
                                            RichText::new(format!(
                                                "fn={:.2}Hz · Accel={:.3}%g (Lim {:.2}%g)",
                                                v.fundamental_freq_fn_hz,
                                                v.peak_accel_pct_g,
                                                v.tolerance_limit_pct_g,
                                            ))
                                            .size(8.5)
                                            .monospace()
                                            .color(if v.is_vibration_ok {
                                                theme.accent_green
                                            } else {
                                                theme.accent_red
                                            }),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "β={:.1}% · {}",
                                                v.damping_ratio * 100.0,
                                                if v.is_vibration_ok {
                                                    "DG11 COMFORT COMPLIANT"
                                                } else {
                                                    "STIFFEN BAY / ADD DAMPING"
                                                }
                                            ))
                                            .size(8.3)
                                            .monospace()
                                            .color(theme.text_secondary),
                                        );
                                    });
                                });
                        });
                        Self::ribbon_group(ui, theme, "Deflections & Ieff", |ui| {
                            theme
                                .glass_subpill_frame(7, Margin::symmetric(8, 4))
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 2.0;
                                        ui.label(
                                            RichText::new(format!(
                                                "LL: {:.2}/{:.2} mm (L/360) [{}]",
                                                r.live_load_deflection_delta_ll_mm,
                                                r.live_load_deflection_limit_mm,
                                                if r.is_deflection_ll_ok {
                                                    "PASS"
                                                } else {
                                                    "FAIL"
                                                },
                                            ))
                                            .size(8.4)
                                            .monospace()
                                            .color(if r.is_deflection_ll_ok {
                                                theme.accent_green
                                            } else {
                                                theme.accent_red
                                            }),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "Creep: {:.2}/{:.2} mm (L/240) · Ieff={:.0}cm4",
                                                r.total_creep_deflection_delta_total_mm,
                                                r.total_deflection_limit_mm,
                                                r.lower_bound_effective_inertia_ieff_cm4,
                                            ))
                                            .size(8.3)
                                            .monospace()
                                            .color(if r.is_deflection_total_ok {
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
                                RichText::new("Evaluating Composite Deck Studio...")
                                    .size(9.0)
                                    .color(theme.text_muted),
                            );
                        });
                    }
                }
            },
        );

        if let Some(nl) = next_layer {
            self.composite_ribbon_layer = nl;
        }
    }

    // -------------------------------------------------------------------------
    // 4. Structural Reliability FORM/SORM Ribbon Deck (Layer 2 -> Layer 3)
    // -------------------------------------------------------------------------

    /// Renders Structural Reliability `FORM/SORM` & FEMA P-58 Fragility Studio as a
    /// fixed-height (`106.0px`) multi-layer horizontal-slide Dynamic Island Ribbon Deck.
    pub(super) fn render_reliability_ribbon_deck(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        actions: &mut SpatialHudActions,
        cap_w: f32,
    ) {
        let deck_w = cap_w.max(165.0);
        let layer = self.reliability_ribbon_layer.clone();
        let hdr = Self::render_ribbon_deck_row_a_header(
            ui,
            theme,
            deck_w,
            layer.header_icon(),
            &layer.breadcrumb_title(),
            "Return to previous Reliability layer or main Toolbox (Esc)",
            "Close Structural Reliability FORM/SORM Studio (Esc)",
            false,
        );
        let mut should_collapse = false;
        if matches!(
            handle_studio_header_nav(
                ui,
                &mut self.reliability_drawer_open,
                &mut self.reliability_ribbon_layer,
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

        let mut next_layer: Option<ReliabilityRibbonLayer> = None;

        Self::render_ribbon_tray_frame(
            ui,
            theme,
            deck_w,
            106.0,
            ("layer2_reliability_ribbon", &layer),
            |ui| match &layer {
                ReliabilityRibbonLayer::Root => {
                    Self::ribbon_group(ui, theme, "Run & Export", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Bolt,
                            "Run FORM",
                            true,
                            theme.accent_green,
                            "Evaluate Rackwitz-Fiessler FORM, Breitung SORM & sensitivities",
                        )
                        .clicked()
                        {
                            actions.run_reliability_studio = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Layers,
                            if universal_canvas.reliability_overlay_visible {
                                "3D Risk: ON"
                            } else {
                                "3D Risk"
                            },
                            universal_canvas.reliability_overlay_visible,
                            theme.accent_blue,
                            "Toggle 3D Pure WebGPU beta contour members & risk beacons",
                        )
                        .clicked()
                        {
                            actions.toggle_reliability_3d = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Document,
                            ".ifcx",
                            false,
                            theme.accent_orange,
                            "Export non-destructive eigengraph::analysis::reliability_form IFCX",
                        )
                        .clicked()
                        {
                            actions.export_reliability_ifcx = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Printer,
                            "S-112",
                            false,
                            theme.accent_blue,
                            "Export A3 Pure-Vector Sheet S-112 Reliability Annex SVG",
                        )
                        .clicked()
                        {
                            actions.export_reliability_svg = true;
                        }
                    });

                    Self::ribbon_group(ui, theme, "Solver & State", |ui| {
                        for (m, lbl) in [
                            (ReliabilityMethod::FormHasoferLind, "FORM"),
                            (ReliabilityMethod::SormBreitung, "SORM"),
                            (ReliabilityMethod::FosmLogNormal, "FOSM"),
                        ] {
                            let active = universal_canvas.reliability_studio_config.method == m;
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Target,
                                lbl,
                                active,
                                theme.accent_orange,
                                "Select probabilistic reliability solver",
                            )
                            .clicked()
                            {
                                universal_canvas.reliability_studio_config.method = m;
                                actions.run_reliability_studio = true;
                            }
                        }
                        for (ls, lbl) in [
                            (LimitStateKind::FlexurePlastic, "Flexure"),
                            (LimitStateKind::AxialColumn, "Column"),
                            (LimitStateKind::InterstoryDrift, "Drift"),
                            (LimitStateKind::ShearBrittle, "Shear"),
                        ] {
                            let active =
                                universal_canvas.reliability_studio_config.limit_state == ls;
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Shield,
                                lbl,
                                active,
                                theme.accent_blue,
                                "Select limit-state formulation",
                            )
                            .clicked()
                            {
                                universal_canvas.reliability_studio_config.limit_state = ls;
                                actions.run_reliability_studio = true;
                            }
                        }
                    });

                    Self::ribbon_group(ui, theme, "Studio Views", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::SlidersPanel,
                            "Variables",
                            false,
                            theme.accent_blue,
                            "Open Layer 3: Target beta, Mean DCR & random variable COVs",
                        )
                        .clicked()
                        {
                            next_layer = Some(ReliabilityRibbonLayer::RandomVariables);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::ChartBar,
                            "FORM/SORM",
                            false,
                            theme.accent_green,
                            "Open Layer 3: Reliability comparison & sensitivity factors",
                        )
                        .clicked()
                        {
                            self.reliability_drawer_tab = 0;
                            next_layer = Some(ReliabilityRibbonLayer::SensitivityAudit);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::AlertTriangle,
                            "Fragility",
                            false,
                            theme.accent_orange,
                            "Open Layer 3: FEMA P-58 fragility & 3D member beta hotspots",
                        )
                        .clicked()
                        {
                            self.reliability_drawer_tab = 1;
                            next_layer = Some(ReliabilityRibbonLayer::FragilityAndHotspots);
                        }
                    });

                    Self::ribbon_group(ui, theme, "Summary", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    if let Some(ref studio) =
                                        universal_canvas.last_reliability_report
                                    {
                                        let col = if studio.is_overall_compliant {
                                            theme.accent_green
                                        } else {
                                            theme.accent_red
                                        };
                                        ui.label(
                                            RichText::new(format!(
                                                "β={:.2} (Pf {:.2e}) · {}",
                                                studio.active_beta,
                                                studio.active_pf,
                                                if studio.is_overall_compliant {
                                                    "PASS"
                                                } else {
                                                    "REVIEW"
                                                },
                                            ))
                                            .size(8.8)
                                            .strong()
                                            .color(col),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "Min β={:.2} · Below Target {}/{}",
                                                studio.min_member_beta,
                                                studio.below_target_count,
                                                studio.members_3d.len(),
                                            ))
                                            .size(8.3)
                                            .monospace()
                                            .color(theme.text_secondary),
                                        );
                                    } else {
                                        ui.label(
                                            RichText::new("Click 'Run FORM' to evaluate β indices")
                                                .size(8.9)
                                                .color(theme.text_muted),
                                        );
                                    }
                                });
                            });
                    });
                }
                ReliabilityRibbonLayer::RandomVariables => {
                    let cfg = &mut universal_canvas.reliability_studio_config;
                    let mut changed = false;
                    Self::ribbon_group(ui, theme, "Targets", |ui| {
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 4.0;
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new("Target β:")
                                        .size(9.0)
                                        .color(theme.text_muted),
                                );
                                changed |= ui
                                    .add(
                                        DragValue::new(&mut cfg.target_beta)
                                            .range(2.0..=5.5)
                                            .speed(0.05),
                                    )
                                    .changed();
                                ui.label(
                                    RichText::new("Mean DCR:")
                                        .size(9.0)
                                        .color(theme.text_muted),
                                );
                                changed |= ui
                                    .add(
                                        DragValue::new(&mut cfg.demand_to_capacity_ratio)
                                            .range(0.25..=1.25)
                                            .speed(0.02),
                                    )
                                    .changed();
                            });
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new("Seismic %:")
                                        .size(9.0)
                                        .color(theme.text_muted),
                                );
                                changed |= ui
                                    .add(
                                        DragValue::new(&mut cfg.seismic_fraction)
                                            .range(0.0..=0.80)
                                            .speed(0.02),
                                    )
                                    .changed();
                            });
                        });
                    });
                    Self::ribbon_group(ui, theme, "Random COVs", |ui| {
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 4.0;
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("V_R:").size(9.0).color(theme.text_muted));
                                changed |= ui
                                    .add(
                                        DragValue::new(&mut cfg.resistance_cov)
                                            .range(0.05..=0.30)
                                            .speed(0.01),
                                    )
                                    .changed();
                                ui.label(RichText::new("V_L:").size(9.0).color(theme.text_muted));
                                changed |= ui
                                    .add(
                                        DragValue::new(&mut cfg.live_load_cov)
                                            .range(0.10..=0.45)
                                            .speed(0.01),
                                    )
                                    .changed();
                            });
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("V_E:").size(9.0).color(theme.text_muted));
                                changed |= ui
                                    .add(
                                        DragValue::new(&mut cfg.seismic_load_cov)
                                            .range(0.15..=0.65)
                                            .speed(0.02),
                                    )
                                    .changed();
                            });
                        });
                    });
                    if changed {
                        actions.run_reliability_studio = true;
                    }
                    Self::ribbon_group(ui, theme, "Evaluate", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Bolt,
                            "Run FORM",
                            false,
                            theme.accent_green,
                            "Run FORM/SORM reliability audit",
                        )
                        .clicked()
                        {
                            actions.run_reliability_studio = true;
                        }
                    });
                }
                ReliabilityRibbonLayer::SensitivityAudit => {
                    if let Some(ref studio) = universal_canvas.last_reliability_report {
                        Self::ribbon_group(ui, theme, "Reliability Index", |ui| {
                            theme
                                .glass_subpill_frame(7, Margin::symmetric(8, 4))
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 2.0;
                                        ui.label(
                                            RichText::new(format!(
                                                "β={:.2} (Pf={:.2e}) · κ={:+.4} ({} iter)",
                                                studio.active_beta,
                                                studio.active_pf,
                                                studio.curvature_kappa,
                                                studio.iterations,
                                            ))
                                            .size(8.5)
                                            .monospace()
                                            .color(if studio.is_overall_compliant {
                                                theme.accent_green
                                            } else {
                                                theme.accent_red
                                            }),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "FOSM={:.2} (Pf {:.2e}) · FORM={:.2} · SORM={:.2}",
                                                studio.fosm_beta,
                                                studio.fosm_pf,
                                                studio.form_beta,
                                                studio.sorm_beta,
                                            ))
                                            .size(8.3)
                                            .monospace()
                                            .color(theme.text_primary),
                                        );
                                    });
                                });
                        });
                        Self::ribbon_group(ui, theme, "Sensitivities (α²)", |ui| {
                            for s in &studio.sensitivities {
                                theme
                                    .glass_subpill_frame(7, Margin::symmetric(7, 4))
                                    .show(ui, |ui| {
                                        ui.vertical(|ui| {
                                            ui.spacing_mut().item_spacing.y = 1.5;
                                            ui.label(
                                                RichText::new(truncate_ribbon_text(
                                                    &s.variable_name,
                                                    14,
                                                ))
                                                .size(8.6)
                                                .strong()
                                                .color(theme.accent_blue),
                                            );
                                            ui.label(
                                                RichText::new(format!(
                                                    "α={:+.3} · {:.1}%",
                                                    s.alpha, s.importance_pct
                                                ))
                                                .size(8.1)
                                                .monospace()
                                                .color(theme.text_primary),
                                            );
                                            ui.label(
                                                RichText::new(format!(
                                                    "u*={:+.2}",
                                                    s.design_point_u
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
                                RichText::new("Click 'Run FORM' in Root to compute sensitivities.")
                                    .size(9.0)
                                    .color(theme.text_muted),
                            );
                        });
                    }
                }
                ReliabilityRibbonLayer::FragilityAndHotspots => {
                    if let Some(ref studio) = universal_canvas.last_reliability_report {
                        Self::ribbon_group(ui, theme, "FEMA P-58 Fragility", |ui| {
                            theme
                                .glass_subpill_frame(7, Margin::symmetric(8, 4))
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 2.0;
                                        if let Some(pt) = studio
                                            .fragility_curve
                                            .get(studio.fragility_curve.len() / 2)
                                        {
                                            ui.label(
                                                RichText::new(format!("Median @ {:.2}g", pt.pga_g))
                                                    .size(8.7)
                                                    .strong()
                                                    .color(theme.accent_orange),
                                            );
                                            ui.label(
                                                RichText::new(format!(
                                                    "Sl={:.0}% Mod={:.0}% Ext={:.0}% Col={:.0}%",
                                                    pt.prob_slight * 100.0,
                                                    pt.prob_moderate * 100.0,
                                                    pt.prob_extensive * 100.0,
                                                    pt.prob_complete_collapse * 100.0,
                                                ))
                                                .size(8.3)
                                                .monospace()
                                                .color(theme.text_primary),
                                            );
                                        } else {
                                            ui.label(
                                                RichText::new("No fragility points available.")
                                                    .size(8.6)
                                                    .color(theme.text_muted),
                                            );
                                        }
                                    });
                                });
                        });
                        Self::ribbon_group(ui, theme, "3D Member Risk", |ui| {
                            theme
                                .glass_subpill_frame(7, Margin::symmetric(8, 4))
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 2.0;
                                        ui.label(
                                            RichText::new(format!(
                                                "Min β={:.2} · Below={}/{} [{}]",
                                                studio.min_member_beta,
                                                studio.below_target_count,
                                                studio.members_3d.len(),
                                                if studio.is_overall_compliant {
                                                    "PASS"
                                                } else {
                                                    "REVIEW"
                                                }
                                            ))
                                            .size(8.6)
                                            .monospace()
                                            .color(if studio.is_overall_compliant {
                                                theme.accent_green
                                            } else {
                                                theme.accent_red
                                            }),
                                        );
                                        if let Some(hs) = studio.hotspots_3d.first() {
                                            ui.label(
                                                RichText::new(format!(
                                                    "Top: {} ({})",
                                                    truncate_ribbon_text(&hs.label, 18),
                                                    if hs.is_critical { "CRIT" } else { "OK" }
                                                ))
                                                .size(8.2)
                                                .monospace()
                                                .color(if hs.is_critical {
                                                    theme.accent_red
                                                } else {
                                                    theme.accent_green
                                                }),
                                            );
                                        }
                                    });
                                });
                            for hs in studio.hotspots_3d.iter().take(3) {
                                theme
                                    .glass_subpill_frame(7, Margin::symmetric(7, 4))
                                    .show(ui, |ui| {
                                        ui.vertical(|ui| {
                                            ui.spacing_mut().item_spacing.y = 1.5;
                                            ui.label(
                                                RichText::new(if hs.is_critical {
                                                    "CRITICAL"
                                                } else {
                                                    "OK"
                                                })
                                                .size(8.4)
                                                .strong()
                                                .color(if hs.is_critical {
                                                    theme.accent_red
                                                } else {
                                                    theme.accent_green
                                                }),
                                            );
                                            ui.label(
                                                RichText::new(truncate_ribbon_text(&hs.label, 16))
                                                    .size(8.1)
                                                    .monospace()
                                                    .color(theme.text_primary),
                                            );
                                        });
                                    });
                            }
                        });
                    } else {
                        Self::ribbon_group(ui, theme, "Status", |ui| {
                            ui.label(
                                RichText::new(
                                    "Click 'Run FORM' in Root to compute FEMA P-58 fragility.",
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
            self.reliability_ribbon_layer = nl;
        }
    }

    // -------------------------------------------------------------------------
    // 5. Seismic Base Isolation & Damper Ribbon Deck (Layer 2 -> Layer 3)
    // -------------------------------------------------------------------------

    /// Renders Seismic Base Isolation & Damper Studio as a fixed-height (`106.0px`)
    /// multi-layer horizontal-slide Dynamic Island Ribbon Deck.
    pub(super) fn render_isolation_ribbon_deck(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        actions: &mut SpatialHudActions,
        cap_w: f32,
    ) {
        let deck_w = cap_w.max(165.0);
        let layer = self.isolation_ribbon_layer.clone();
        let hdr = Self::render_ribbon_deck_row_a_header(
            ui,
            theme,
            deck_w,
            layer.header_icon(),
            &layer.breadcrumb_title(),
            "Return to previous Base Isolation layer or main Toolbox (Esc)",
            "Close Seismic Base Isolation & Damper Studio (Esc)",
            false,
        );
        let mut should_collapse = false;
        if matches!(
            handle_studio_header_nav(
                ui,
                &mut self.isolation_drawer_open,
                &mut self.isolation_ribbon_layer,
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

        let mut next_layer: Option<IsolationRibbonLayer> = None;

        Self::render_ribbon_tray_frame(
            ui,
            theme,
            deck_w,
            106.0,
            ("layer2_isolation_ribbon", &layer),
            |ui| match &layer {
                IsolationRibbonLayer::Root => {
                    Self::ribbon_group(ui, theme, "3D & Export", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Target,
                            if universal_canvas.isolation_overlay_visible {
                                "Iso 3D: ON"
                            } else {
                                "Iso 3D"
                            },
                            universal_canvas.isolation_overlay_visible,
                            theme.accent_blue,
                            "Toggle 3D Pure WebGPU isolator pads, moat ring & FVD dampers",
                        )
                        .clicked()
                        {
                            actions.toggle_isolation_3d = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Document,
                            ".ifcx",
                            false,
                            theme.accent_blue,
                            "Export eigengraph::analysis::seismic_isolation IFCX",
                        )
                        .clicked()
                        {
                            actions.export_isolation_ifcx = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Printer,
                            "S-106",
                            false,
                            theme.accent_green,
                            "Export A3 Sheet S-106 Base Isolation Annex SVG",
                        )
                        .clicked()
                        {
                            actions.export_isolation_svg = true;
                        }
                    });

                    Self::ribbon_group(ui, theme, "System & Dia", |ui| {
                        for (iso, lbl) in [
                            (IsolatorType::LeadRubberBearing, "LRB"),
                            (IsolatorType::HighDampingRubberBearing, "HDRB"),
                            (IsolatorType::FrictionPendulum, "FPS"),
                            (IsolatorType::FluidViscousDamper, "FVD"),
                        ] {
                            let active =
                                universal_canvas.isolation_studio_config.isolator_type == iso;
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Shield,
                                lbl,
                                active,
                                theme.accent_blue,
                                "Select isolator / damper system",
                            )
                            .clicked()
                            {
                                universal_canvas.isolation_studio_config.isolator_type = iso;
                                actions.run_isolation_studio = true;
                            }
                        }
                        for (d_mm, lbl) in [(700.0_f64, "D 700"), (850.0, "D 850"), (1050.0, "D 1050")]
                        {
                            let active = (universal_canvas
                                .isolation_studio_config
                                .lrb_outer_diameter_mm
                                - d_mm)
                                .abs()
                                < 40.0;
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::CircleShape,
                                lbl,
                                active,
                                theme.accent_orange,
                                "Bearing outer diameter (mm)",
                            )
                            .clicked()
                            {
                                universal_canvas
                                    .isolation_studio_config
                                    .lrb_outer_diameter_mm = d_mm;
                                actions.run_isolation_studio = true;
                            }
                        }
                    });

                    Self::ribbon_group(ui, theme, "Studio Views", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Layers,
                            "Sizing & Moat",
                            false,
                            theme.accent_blue,
                            "Open Layer 3: Fixed vs isolated performance & bearing schedule",
                        )
                        .clicked()
                        {
                            self.isolation_drawer_tab = 0;
                            next_layer = Some(IsolationRibbonLayer::SizingAndMoat);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::ChartLine,
                            "Hysteresis",
                            false,
                            theme.accent_green,
                            "Open Layer 3: Bilinear hysteresis loop & ASCE 7-22 / SNI 1726 checks",
                        )
                        .clicked()
                        {
                            self.isolation_drawer_tab = 1;
                            next_layer = Some(IsolationRibbonLayer::HysteresisAndAudit);
                        }
                    });

                    Self::ribbon_group(ui, theme, "Summary", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    if let Some(ref studio) = universal_canvas.last_isolation_report
                                    {
                                        let r = &studio.report;
                                        ui.label(
                                            RichText::new(format!(
                                                "T {:.2}s->{:.2}s · Shear -{:.0}%",
                                                studio.input_used.fixed_base_period_s,
                                                r.effective_period_tm_s,
                                                studio.shear_reduction_pct,
                                            ))
                                            .size(8.8)
                                            .strong()
                                            .color(if r.is_design_acceptable {
                                                theme.accent_green
                                            } else {
                                                theme.accent_red
                                            }),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "DM={:.0}mm · Moat={:.0}mm · SF={:.2}",
                                                r.max_displacement_dm_mm,
                                                r.required_moat_gap_mm,
                                                r.buckling_safety_factor,
                                            ))
                                            .size(8.3)
                                            .monospace()
                                            .color(theme.text_secondary),
                                        );
                                    } else {
                                        ui.label(
                                            RichText::new("Evaluating Base Isolation Studio...")
                                                .size(9.0)
                                                .color(theme.text_muted),
                                        );
                                    }
                                });
                            });
                    });
                }
                IsolationRibbonLayer::SizingAndMoat => {
                    if let Some(ref studio) = universal_canvas.last_isolation_report {
                        let r = &studio.report;
                        Self::ribbon_group(ui, theme, "Performance", |ui| {
                            theme
                                .glass_subpill_frame(7, Margin::symmetric(8, 4))
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 2.0;
                                        ui.label(
                                            RichText::new(format!(
                                                "T_fix {:.2}s->T_M {:.2}s (x{:.2}) | V -{:.0}% ({:.0}->{:.0}kN)",
                                                studio.input_used.fixed_base_period_s,
                                                r.effective_period_tm_s,
                                                studio.period_shift_ratio,
                                                studio.shear_reduction_pct,
                                                studio.fixed_base_shear_kn,
                                                r.superstructure_design_base_shear_vs_kn,
                                            ))
                                            .size(8.5)
                                            .monospace()
                                            .color(theme.accent_blue),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "DM={:.0} · DTM={:.0} · Moat={:.0}mm · β={:.1}% · SF={:.2}",
                                                r.max_displacement_dm_mm,
                                                r.total_max_displacement_dtm_mm,
                                                r.required_moat_gap_mm,
                                                r.combined_total_damping * 100.0,
                                                r.buckling_safety_factor,
                                            ))
                                            .size(8.3)
                                            .monospace()
                                            .color(if r.is_design_acceptable {
                                                theme.accent_green
                                            } else {
                                                theme.accent_red
                                            }),
                                        );
                                    });
                                });
                        });
                        Self::ribbon_group(ui, theme, "Bearings & Moat", |ui| {
                            theme
                                .glass_subpill_frame(7, Margin::symmetric(7, 4))
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 1.5;
                                        ui.label(
                                            RichText::new(format!(
                                                "{} Pads ({:.0} kN/pad)",
                                                studio.pads_3d.len(),
                                                studio.input_used.axial_load_per_bearing_kn,
                                            ))
                                            .size(8.5)
                                            .strong()
                                            .color(theme.text_primary),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "{} FVD · Moat {:.2} m",
                                                studio.dampers_3d.len(),
                                                studio.moat_3d.moat_gap_m,
                                            ))
                                            .size(8.2)
                                            .monospace()
                                            .color(theme.text_secondary),
                                        );
                                    });
                                });
                            for pad in studio.pads_3d.iter().take(3) {
                                theme
                                    .glass_subpill_frame(7, Margin::symmetric(7, 4))
                                    .show(ui, |ui| {
                                        ui.vertical(|ui| {
                                            ui.spacing_mut().item_spacing.y = 1.5;
                                            ui.label(
                                                RichText::new(format!(
                                                    "B{} {} · {}",
                                                    pad.id,
                                                    truncate_ribbon_text(&pad.label, 8),
                                                    if pad.is_safe { "SAFE" } else { "CHECK" },
                                                ))
                                                .size(8.5)
                                                .strong()
                                                .color(if pad.is_safe {
                                                    theme.accent_green
                                                } else {
                                                    theme.accent_red
                                                }),
                                            );
                                            ui.label(
                                                RichText::new(format!(
                                                    "D={:.2}m · SF={:.2}",
                                                    pad.diameter_m, pad.buckling_sf,
                                                ))
                                                .size(8.1)
                                                .monospace()
                                                .color(theme.text_primary),
                                            );
                                        });
                                    });
                            }
                        });
                    } else {
                        Self::ribbon_group(ui, theme, "Status", |ui| {
                            ui.label(
                                RichText::new("Evaluating Base Isolation Studio...")
                                    .size(9.0)
                                    .color(theme.text_muted),
                            );
                        });
                    }
                }
                IsolationRibbonLayer::HysteresisAndAudit => {
                    if let Some(ref studio) = universal_canvas.last_isolation_report {
                        let r = &studio.report;
                        Self::ribbon_group(ui, theme, "Bilinear Hysteresis", |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                let (rect, _) = ui.allocate_exact_size(
                                    Vec2::new(104.0, 48.0),
                                    egui::Sense::hover(),
                                );
                                let p = ui.painter_at(rect);
                                p.rect_filled(rect, 5.0, theme.chart_surface_fill());
                                let max_d = r
                                    .hysteresis_loop
                                    .iter()
                                    .map(|pt| pt.displacement_mm.abs())
                                    .fold(r.total_max_displacement_dtm_mm, f64::max)
                                    .max(40.0)
                                    * 1.1;
                                let max_f = r
                                    .hysteresis_loop
                                    .iter()
                                    .map(|pt| pt.lateral_force_kn.abs())
                                    .fold(100.0_f64, f64::max)
                                    * 1.15;
                                let pts: Vec<_> = r
                                    .hysteresis_loop
                                    .iter()
                                    .map(|pt| {
                                        Pos2::new(
                                            rect.left()
                                                + 5.0
                                                + (((pt.displacement_mm / max_d) * 0.5 + 0.5)
                                                    .clamp(0.0, 1.0)
                                                    as f32)
                                                    * (rect.width() - 10.0),
                                            rect.bottom()
                                                - 5.0
                                                - (((pt.lateral_force_kn / max_f) * 0.5 + 0.5)
                                                    .clamp(0.0, 1.0)
                                                    as f32)
                                                    * (rect.height() - 10.0),
                                        )
                                    })
                                    .collect();
                                if pts.len() >= 2 {
                                    p.add(egui::Shape::line(pts, Stroke::new(1.8, theme.accent_blue)));
                                }
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    ui.label(
                                        RichText::new(format!(
                                            "ED={:.1} kJ/cyc",
                                            r.energy_dissipated_per_cycle_kj
                                        ))
                                        .size(8.6)
                                        .strong()
                                        .color(theme.accent_blue),
                                    );
                                    ui.label(
                                        RichText::new(format!(
                                            "Gov D/C={:.2}",
                                            r.governing_demand_capacity_ratio
                                        ))
                                        .size(8.4)
                                        .monospace()
                                        .color(if r.is_design_acceptable {
                                            theme.accent_green
                                        } else {
                                            theme.accent_red
                                        }),
                                    );
                                });
                            });
                        });
                        Self::ribbon_group(ui, theme, "ASCE 7-22 / SNI 1726", |ui| {
                            for chk in r.regulatory_checks.iter().take(4) {
                                theme
                                    .glass_subpill_frame(7, Margin::symmetric(7, 4))
                                    .show(ui, |ui| {
                                        ui.vertical(|ui| {
                                            ui.spacing_mut().item_spacing.y = 1.5;
                                            ui.label(
                                                RichText::new(format!(
                                                    "[{}] {}",
                                                    if chk.is_passed { "PASS" } else { "FAIL" },
                                                    truncate_ribbon_text(&chk.code_clause, 14),
                                                ))
                                                .size(8.5)
                                                .strong()
                                                .color(if chk.is_passed {
                                                    theme.accent_green
                                                } else {
                                                    theme.accent_red
                                                }),
                                            );
                                            ui.label(
                                                RichText::new(format!(
                                                    "{:.2}/{:.2} {}",
                                                    chk.demand_val, chk.capacity_val, chk.unit,
                                                ))
                                                .size(8.1)
                                                .monospace()
                                                .color(theme.text_primary),
                                            );
                                        });
                                    });
                            }
                        });
                    } else {
                        Self::ribbon_group(ui, theme, "Status", |ui| {
                            ui.label(
                                RichText::new("Evaluating Base Isolation Studio...")
                                    .size(9.0)
                                    .color(theme.text_muted),
                            );
                        });
                    }
                }
            },
        );

        if let Some(nl) = next_layer {
            self.isolation_ribbon_layer = nl;
        }
    }

    // -------------------------------------------------------------------------
    // 6. Wind Aeroelasticity & ISO 10137 Comfort Ribbon Deck (Layer 2 -> Layer 3)
    // -------------------------------------------------------------------------

    /// Renders Wind Aeroelasticity & ISO 10137 Comfort Studio as a fixed-height (`106.0px`)
    /// multi-layer horizontal-slide Dynamic Island Ribbon Deck.
    pub(super) fn render_wind_ribbon_deck(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        actions: &mut SpatialHudActions,
        cap_w: f32,
    ) {
        let deck_w = cap_w.max(165.0);
        let layer = self.wind_ribbon_layer.clone();
        let hdr = Self::render_ribbon_deck_row_a_header(
            ui,
            theme,
            deck_w,
            layer.header_icon(),
            &layer.breadcrumb_title(),
            "Return to previous Wind Studio layer or main Toolbox (Esc)",
            "Close Wind Aeroelasticity & Comfort Studio (Esc)",
            false,
        );
        let mut should_collapse = false;
        if matches!(
            handle_studio_header_nav(
                ui,
                &mut self.wind_drawer_open,
                &mut self.wind_ribbon_layer,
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

        let mut next_layer: Option<WindRibbonLayer> = None;

        Self::render_ribbon_tray_frame(
            ui,
            theme,
            deck_w,
            106.0,
            ("layer2_wind_ribbon", &layer),
            |ui| match &layer {
                WindRibbonLayer::Root => {
                    Self::ribbon_group(ui, theme, "3D & Export", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Layers,
                            if universal_canvas.wind_overlay_visible {
                                "Wind 3D: ON"
                            } else {
                                "Wind 3D"
                            },
                            universal_canvas.wind_overlay_visible,
                            theme.accent_blue,
                            "Toggle 3D Pure WebGPU facade cladding pressure & wind flow vectors",
                        )
                        .clicked()
                        {
                            actions.toggle_wind_3d = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Document,
                            ".ifcx",
                            false,
                            theme.accent_blue,
                            "Export eigengraph::analysis::wind_aeroelasticity IFCX",
                        )
                        .clicked()
                        {
                            actions.export_wind_ifcx = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Printer,
                            "S-107",
                            false,
                            theme.accent_green,
                            "Export A3 Sheet S-107 Wind & ISO 10137 Annex SVG",
                        )
                        .clicked()
                        {
                            actions.export_wind_svg = true;
                        }
                    });

                    Self::ribbon_group(ui, theme, "Exposure & Code", |ui| {
                        for (exp, lbl) in [
                            (ExposureCategory::ExposureB, "Exp B"),
                            (ExposureCategory::ExposureC, "Exp C"),
                            (ExposureCategory::ExposureD, "Exp D"),
                        ] {
                            let active = universal_canvas.wind_studio_config.exposure == exp;
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Wind,
                                lbl,
                                active,
                                theme.accent_blue,
                                "ASCE 7-22 Terrain Exposure Category",
                            )
                            .clicked()
                            {
                                universal_canvas.wind_studio_config.exposure = exp;
                                actions.run_wind_studio = true;
                            }
                        }
                        for (enc, lbl) in [
                            (EnclosureClassification::Enclosed, "Enclosed"),
                            (EnclosureClassification::PartiallyEnclosed, "Partial"),
                        ] {
                            let active = universal_canvas.wind_studio_config.enclosure == enc;
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Building,
                                lbl,
                                active,
                                theme.accent_orange,
                                "Building enclosure classification",
                            )
                            .clicked()
                            {
                                universal_canvas.wind_studio_config.enclosure = enc;
                                actions.run_wind_studio = true;
                            }
                        }
                        let occ_lbl = if universal_canvas.wind_studio_config.occupancy_residential {
                            "Res 15mg"
                        } else {
                            "Off 20mg"
                        };
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Pulse,
                            occ_lbl,
                            universal_canvas.wind_studio_config.occupancy_residential,
                            theme.accent_blue,
                            "Toggle ISO 10137 occupant comfort limit (15 mg Residential vs 20 mg Office)",
                        )
                        .clicked()
                        {
                            universal_canvas.wind_studio_config.occupancy_residential =
                                !universal_canvas.wind_studio_config.occupancy_residential;
                            actions.run_wind_studio = true;
                        }
                    });

                    Self::ribbon_group(ui, theme, "Studio Views", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::SlidersPanel,
                            "Inputs",
                            false,
                            theme.accent_blue,
                            "Open Layer 3: Basic wind speed V & azimuth angle",
                        )
                        .clicked()
                        {
                            next_layer = Some(WindRibbonLayer::WindParams);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::ChartBar,
                            "Profile",
                            false,
                            theme.accent_blue,
                            "Open Layer 3: MWFRS velocity pressure profile & cladding",
                        )
                        .clicked()
                        {
                            self.wind_drawer_tab = 0;
                            next_layer = Some(WindRibbonLayer::ProfileAndCladding);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Pulse,
                            "ISO 10137",
                            false,
                            theme.accent_green,
                            "Open Layer 3: ISO 10137 comfort acceleration & wind vs seismic",
                        )
                        .clicked()
                        {
                            self.wind_drawer_tab = 1;
                            next_layer = Some(WindRibbonLayer::ComfortAndEnvelope);
                        }
                    });

                    Self::ribbon_group(ui, theme, "Summary", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    if let Some(ref studio) = universal_canvas.last_wind_report {
                                        let r = &studio.report;
                                        let c = &r.comfort_audit;
                                        ui.label(
                                            RichText::new(format!(
                                                "V={:.0}m/s · qh={:.0}Pa · Vw={:.0}kN",
                                                r.basic_wind_speed_v_ms,
                                                r.qh_mean_roof_velocity_pressure_pa,
                                                r.total_base_shear_wind_kn,
                                            ))
                                            .size(8.8)
                                            .strong()
                                            .color(theme.accent_blue),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "a_res={:.2}/{:.0}mg [{}]",
                                                c.resultant_acceleration_mg,
                                                studio.comfort_limit_mg,
                                                if studio.comfort_acceptable {
                                                    "COMPLIANT"
                                                } else {
                                                    "REVIEW"
                                                },
                                            ))
                                            .size(8.3)
                                            .monospace()
                                            .color(if studio.comfort_acceptable {
                                                theme.accent_green
                                            } else {
                                                theme.accent_red
                                            }),
                                        );
                                    } else {
                                        ui.label(
                                            RichText::new("Evaluating Wind Aeroelasticity...")
                                                .size(9.0)
                                                .color(theme.text_muted),
                                        );
                                    }
                                });
                            });
                    });
                }
                WindRibbonLayer::WindParams => {
                    let cfg = &mut universal_canvas.wind_studio_config;
                    let mut changed = false;
                    Self::ribbon_group(ui, theme, "Wind Parameters", |ui| {
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 4.0;
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new("Speed V (m/s):")
                                        .size(9.0)
                                        .color(theme.text_muted),
                                );
                                changed |= ui
                                    .add(
                                        DragValue::new(&mut cfg.basic_wind_speed_ms)
                                            .range(20.0..=90.0)
                                            .speed(1.0),
                                    )
                                    .changed();
                            });
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new("Azimuth (deg):")
                                        .size(9.0)
                                        .color(theme.text_muted),
                                );
                                changed |= ui
                                    .add(
                                        DragValue::new(&mut cfg.wind_azimuth_deg)
                                            .range(0.0..=360.0)
                                            .speed(5.0),
                                    )
                                    .changed();
                            });
                        });
                    });
                    if changed {
                        actions.run_wind_studio = true;
                    }
                    Self::ribbon_group(ui, theme, "Evaluate", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Bolt,
                            "Run Wind",
                            false,
                            theme.accent_green,
                            "Recompute ASCE 7-22 wind pressures & ISO 10137 comfort",
                        )
                        .clicked()
                        {
                            actions.run_wind_studio = true;
                        }
                    });
                }
                WindRibbonLayer::ProfileAndCladding => {
                    if let Some(ref studio) = universal_canvas.last_wind_report {
                        let r = &studio.report;
                        let c = &r.comfort_audit;
                        Self::ribbon_group(ui, theme, "MWFRS Profile", |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                let (rect, _) = ui.allocate_exact_size(
                                    Vec2::new(112.0, 48.0),
                                    egui::Sense::hover(),
                                );
                                let p = ui.painter_at(rect);
                                p.rect_filled(rect, 5.0, theme.chart_surface_fill());
                                let max_p = r
                                    .story_levels
                                    .iter()
                                    .map(|l| {
                                        l.net_mwfrs_pressure_pa.max(l.qz_velocity_pressure_pa)
                                    })
                                    .fold(200.0_f64, f64::max)
                                    * 1.1;
                                let n = r.story_levels.len().max(1).min(10);
                                let row_h = ((rect.height() - 8.0) / n as f32).clamp(3.0, 12.0);
                                for (idx, lvl) in r.story_levels.iter().take(10).enumerate() {
                                    let y = rect.bottom() - 4.0 - (idx as f32 + 1.0) * row_h;
                                    let bar_w = ((lvl.net_mwfrs_pressure_pa / max_p)
                                        .clamp(0.0, 1.0)
                                        as f32)
                                        * (rect.width() - 12.0);
                                    p.rect_filled(
                                        Rect::from_min_size(
                                            Pos2::new(rect.left() + 6.0, y + 0.5),
                                            Vec2::new(bar_w.max(2.0), (row_h - 1.5).max(1.5)),
                                        ),
                                        1.5,
                                        theme.accent_blue,
                                    );
                                }
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    ui.label(
                                        RichText::new(format!(
                                            "V={:.1}m/s ({:.0}°) · qh={:.0}Pa",
                                            r.basic_wind_speed_v_ms,
                                            studio.config.wind_azimuth_deg,
                                            r.qh_mean_roof_velocity_pressure_pa,
                                        ))
                                        .size(8.5)
                                        .monospace()
                                        .color(theme.accent_blue),
                                    );
                                    ui.label(
                                        RichText::new(format!(
                                            "Gf={:.3} · Vw={:.1} kN",
                                            c.gust_effect_factor_g, r.total_base_shear_wind_kn,
                                        ))
                                        .size(8.3)
                                        .monospace()
                                        .color(theme.text_primary),
                                    );
                                });
                            });
                        });
                        Self::ribbon_group(ui, theme, "Top Cladding", |ui| {
                            let top_story =
                                r.story_levels.last().map(|l| l.story_num).unwrap_or(1);
                            for pan in studio
                                .panels_3d
                                .iter()
                                .filter(|p| p.story_num == top_story)
                                .take(4)
                            {
                                theme
                                    .glass_subpill_frame(7, Margin::symmetric(7, 4))
                                    .show(ui, |ui| {
                                        ui.vertical(|ui| {
                                            ui.spacing_mut().item_spacing.y = 1.5;
                                            ui.label(
                                                RichText::new(truncate_ribbon_text(
                                                    &pan.face_label,
                                                    10,
                                                ))
                                                .size(8.5)
                                                .strong()
                                                .color(if pan.is_windward {
                                                    theme.accent_blue
                                                } else {
                                                    theme.accent_orange
                                                }),
                                            );
                                            ui.label(
                                                RichText::new(format!("{:+.0} Pa", pan.pressure_pa))
                                                    .size(8.2)
                                                    .monospace()
                                                    .color(theme.text_primary),
                                            );
                                            ui.label(
                                                RichText::new(format!(
                                                    "{:.1}×{:.1}m",
                                                    pan.width_m, pan.height_m
                                                ))
                                                .size(8.0)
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
                                RichText::new("Evaluating Wind Aeroelasticity Studio...")
                                    .size(9.0)
                                    .color(theme.text_muted),
                            );
                        });
                    }
                }
                WindRibbonLayer::ComfortAndEnvelope => {
                    if let Some(ref studio) = universal_canvas.last_wind_report {
                        let r = &studio.report;
                        let c = &r.comfort_audit;
                        Self::ribbon_group(ui, theme, "ISO 10137 Comfort", |ui| {
                            theme
                                .glass_subpill_frame(7, Margin::symmetric(8, 4))
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 2.0;
                                        ui.label(
                                            RichText::new(format!(
                                                "f1={:.3}Hz (T1={:.2}s) · Along={:.2} · Cross={:.2}mg",
                                                c.fundamental_frequency_hz,
                                                c.fundamental_period_t1_s,
                                                c.peak_acceleration_along_wind_mg,
                                                c.peak_acceleration_cross_wind_mg,
                                            ))
                                            .size(8.4)
                                            .monospace()
                                            .color(theme.accent_blue),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "a_res={:.2} mg vs {:.1} mg [{}]",
                                                c.resultant_acceleration_mg,
                                                studio.comfort_limit_mg,
                                                if studio.comfort_acceptable {
                                                    "COMPLIANT"
                                                } else {
                                                    "REVIEW"
                                                },
                                            ))
                                            .size(8.5)
                                            .strong()
                                            .color(if studio.comfort_acceptable {
                                                theme.accent_green
                                            } else {
                                                theme.accent_red
                                            }),
                                        );
                                    });
                                });
                        });
                        Self::ribbon_group(ui, theme, "Wind vs Seismic", |ui| {
                            theme
                                .glass_subpill_frame(7, Margin::symmetric(8, 4))
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 2.0;
                                        ui.label(
                                            RichText::new(if r.wind_governs_lateral_system {
                                                "WIND GOVERNS"
                                            } else {
                                                "SEISMIC GOVERNS"
                                            })
                                            .size(8.8)
                                            .strong()
                                            .color(if r.wind_governs_lateral_system {
                                                theme.accent_orange
                                            } else {
                                                theme.accent_green
                                            }),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "Vw={:.0}kN vs Vs={:.0}kN",
                                                r.total_base_shear_wind_kn,
                                                r.seismic_base_shear_ref_kn,
                                            ))
                                            .size(8.3)
                                            .monospace()
                                            .color(theme.text_primary),
                                        );
                                    });
                                });
                            for lvl in r.story_levels.iter().take(4) {
                                theme
                                    .glass_subpill_frame(7, Margin::symmetric(7, 4))
                                    .show(ui, |ui| {
                                        ui.vertical(|ui| {
                                            ui.spacing_mut().item_spacing.y = 1.5;
                                            ui.label(
                                                RichText::new(format!(
                                                    "L{} z={:.1}m",
                                                    lvl.story_num, lvl.height_z_m
                                                ))
                                                .size(8.4)
                                                .strong()
                                                .color(theme.accent_blue),
                                            );
                                            ui.label(
                                                RichText::new(format!(
                                                    "qz={:.0}Pa · Vx={:.0}kN",
                                                    lvl.qz_velocity_pressure_pa,
                                                    lvl.cumulative_shear_vx_kn
                                                ))
                                                .size(8.0)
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
                                RichText::new("Evaluating Wind Aeroelasticity Studio...")
                                    .size(9.0)
                                    .color(theme.text_muted),
                            );
                        });
                    }
                }
            },
        );

        if let Some(nl) = next_layer {
            self.wind_ribbon_layer = nl;
        }
    }
}
