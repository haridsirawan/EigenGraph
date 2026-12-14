//! Pixel-identical fixed-height (`106.0px`) multi-layer horizontal-slide Ribbon Decks
//! for the 6 Architecture, Massing & Environmental studios (Update 7/10 -> `v0.9.6`):
//! - Site Zoning & 3D Buildable Envelope (`Layer 2 -> Layer 3`)
//! - Spatial Program, Adjacency & 3D Stack/Pack (`Layer 2 -> Layer 3`)
//! - Multi-Option Massing Explorer & 1-Click Mass-to-BIM (`Layer 2 -> Layer 3`)
//! - AI Building Design Agent (6-Stage Concept-to-BIM) (`Layer 2 -> Layer 3`)
//! - Solar Irradiation, Cast Shadow & SNI 6389 OTTV (`Layer 2 -> Layer 3`)
//! - Interior Daylight Autonomy, Glare & Room Finishes (`Layer 2 -> Layer 3`)

use super::ribbon_decks::truncate_ribbon_text;
use super::studio_ribbon_decks::{handle_studio_header_nav, DeckHeaderAction};
use super::*;
use egui::{Color32, CornerRadius, DragValue, Margin, Pos2, RichText, Stroke, TextEdit, Ui, Vec2};

use crate::core::daylight_interior::{InteriorFinishPalette, InteriorSpaceTypology};
use crate::core::massing_agent::{MassingArchetype, MassingStructuralSystem};
use crate::core::program_agent::{BuildingTypologyPreset, DepartmentKind, ProgramSpaceEntry};
use crate::core::solar_envelope::{GlazingPerformancePreset, SolarShadingStrategy};
use crate::core::zoning_agent::ZoningDistrictPreset;
use crate::icons::AppIcon;
use crate::theme::MacTheme;
use crate::views::UniversalCanvasState;

impl SpatialWorkspaceState {
    // -------------------------------------------------------------------------
    // 1. Site Zoning & 3D Buildable Envelope Ribbon Deck (Layer 2 -> Layer 3)
    // -------------------------------------------------------------------------

    /// Renders Site Zoning & 3D Buildable Envelope Studio as a fixed-height (`106.0px`)
    /// multi-layer horizontal-slide Dynamic Island Ribbon Deck.
    pub(super) fn render_zoning_ribbon_deck(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        actions: &mut SpatialHudActions,
        cap_w: f32,
    ) {
        let deck_w = cap_w.max(165.0);
        let layer = self.zoning_ribbon_layer.clone();
        let hdr = Self::render_ribbon_deck_row_a_header(
            ui,
            theme,
            deck_w,
            layer.header_icon(),
            &layer.breadcrumb_title(),
            "Return to previous Site Zoning layer or main Toolbox (Esc)",
            "Close Site Zoning & Buildable Envelope (Esc)",
            false,
        );
        let mut should_collapse = false;
        if matches!(
            handle_studio_header_nav(
                ui,
                &mut self.zoning_drawer_open,
                &mut self.zoning_ribbon_layer,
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

        let rep_opt = universal_canvas.last_zoning_report.clone();
        let mut next_layer: Option<ZoningRibbonLayer> = None;

        Self::render_ribbon_tray_frame(
            ui,
            theme,
            deck_w,
            106.0,
            ("layer2_zoning_ribbon", &layer),
            |ui| match &layer {
                ZoningRibbonLayer::Root => {
                    self.zoning_drawer_tab = 0;
                    Self::ribbon_group(ui, theme, "Actions", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Bolt,
                            "Evaluate",
                            false,
                            theme.accent_green,
                            "Evaluate KDB/KLB/GSB limits, buildable envelope & Sun Path",
                        )
                        .clicked()
                        {
                            actions.run_zoning_agent = true;
                        }
                        let ov_on = universal_canvas.zoning_overlay_visible;
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Cube3D,
                            if ov_on { "3D Env ON" } else { "3D Env" },
                            ov_on,
                            theme.accent_blue,
                            "Toggle 3D Pure WebGPU buildable envelope prisms, setback cage & Sun Path",
                        )
                        .clicked()
                        {
                            actions.toggle_zoning_3d = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Document,
                            ".ifcx",
                            false,
                            theme.accent_orange,
                            "Export eigengraph::design::zoning_envelope IFCX (.ifcx)",
                        )
                        .clicked()
                        {
                            actions.export_zoning_ifcx = true;
                        }
                    });

                    Self::ribbon_group(ui, theme, "District Presets", |ui| {
                        for preset in ZoningDistrictPreset::ALL {
                            let active = universal_canvas.zoning_config.preset == preset;
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Compass,
                                preset.short_label(),
                                active,
                                theme.accent_green,
                                preset.label(),
                            )
                            .clicked()
                            {
                                universal_canvas.zoning_config.apply_preset(preset);
                                actions.run_zoning_agent = true;
                            }
                        }
                    });

                    Self::ribbon_group(ui, theme, "Sub-Views", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::SlidersPanel,
                            "Lot & KDB",
                            false,
                            theme.accent_blue,
                            "Edit lot dimensions, KDB/KLB/KDH limits, setbacks & podium height",
                        )
                        .clicked()
                        {
                            next_layer = Some(ZoningRibbonLayer::LotAndSetbacks);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Sun,
                            "Solar & Audit",
                            false,
                            theme.accent_orange,
                            "Inspect solar month/hour sun path & 5-clause zoning compliance audit",
                        )
                        .clicked()
                        {
                            next_layer = Some(ZoningRibbonLayer::SolarPathAndAudit);
                        }
                    });

                    Self::ribbon_group(ui, theme, "Envelope Summary", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 1.5;
                                    if let Some(ref rep) = rep_opt {
                                        let status_col = if rep.overall_compliant {
                                            theme.accent_green
                                        } else {
                                            theme.accent_red
                                        };
                                        ui.label(
                                            RichText::new(format!(
                                                "{} · Pad {:.1}×{:.1}m ({:.0}m²)",
                                                if rep.overall_compliant {
                                                    "PASS"
                                                } else {
                                                    "VIOLATION"
                                                },
                                                rep.buildable_pad_width_m,
                                                rep.buildable_pad_depth_m,
                                                rep.buildable_pad_area_m2,
                                            ))
                                            .size(8.6)
                                            .strong()
                                            .color(status_col),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "GFA {:.0}/{:.0}m² · Rem {:.0}m²",
                                                rep.existing_bim_gfa_m2,
                                                rep.max_gfa_klb_m2,
                                                rep.remaining_gfa_capacity_m2,
                                            ))
                                            .size(8.1)
                                            .monospace()
                                            .color(theme.accent_blue),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "KDB {:.1}/{:.0}% · Flr {}/{} · KDH {:.0}m²",
                                                rep.actual_kdb_pct,
                                                rep.config.kdb_bcr_pct,
                                                rep.existing_bim_stories,
                                                rep.max_allowable_stories,
                                                rep.required_green_kdh_m2,
                                            ))
                                            .size(8.0)
                                            .monospace()
                                            .color(theme.text_muted),
                                        );
                                    } else {
                                        ui.label(
                                            RichText::new("No zoning evaluation yet")
                                                .size(8.8)
                                                .strong()
                                                .color(theme.text_primary),
                                        );
                                        ui.label(
                                            RichText::new("Click Evaluate or pick a preset")
                                                .size(8.1)
                                                .color(theme.text_muted),
                                        );
                                    }
                                });
                            });
                    });
                }

                ZoningRibbonLayer::LotAndSetbacks => {
                    self.zoning_drawer_tab = 0;
                    let cfg = &mut universal_canvas.zoning_config;
                    let mut changed = false;

                    Self::ribbon_group(ui, theme, "Lot & Tower", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new("W:").size(8.1).color(theme.text_muted));
                                        changed |= ui
                                            .add(
                                                DragValue::new(&mut cfg.lot_width_m)
                                                    .range(10.0..=400.0)
                                                    .speed(1.0)
                                                    .suffix("m"),
                                            )
                                            .changed();
                                        ui.label(RichText::new("D:").size(8.1).color(theme.text_muted));
                                        changed |= ui
                                            .add(
                                                DragValue::new(&mut cfg.lot_depth_m)
                                                    .range(10.0..=400.0)
                                                    .speed(1.0)
                                                    .suffix("m"),
                                            )
                                            .changed();
                                        ui.label(RichText::new("H:").size(8.1).color(theme.text_muted));
                                        changed |= ui
                                            .add(
                                                DragValue::new(&mut cfg.max_height_m)
                                                    .range(4.0..=350.0)
                                                    .speed(1.0)
                                                    .suffix("m"),
                                            )
                                            .changed();
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new("Podium:").size(8.1).color(theme.text_muted));
                                        changed |= ui
                                            .add(
                                                DragValue::new(&mut cfg.podium_stories)
                                                    .range(0..=12)
                                                    .speed(1.0)
                                                    .suffix("st"),
                                            )
                                            .changed();
                                        ui.label(RichText::new("Stepback:").size(8.1).color(theme.text_muted));
                                        changed |= ui
                                            .add(
                                                DragValue::new(&mut cfg.tower_stepback_m)
                                                    .range(0.0..=16.0)
                                                    .speed(0.5)
                                                    .suffix("m"),
                                            )
                                            .changed();
                                    });
                                });
                            });
                    });

                    Self::ribbon_group(ui, theme, "KDB / KLB / KDH", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new("KDB:").size(8.1).color(theme.text_muted));
                                        changed |= ui
                                            .add(
                                                DragValue::new(&mut cfg.kdb_bcr_pct)
                                                    .range(10.0..=90.0)
                                                    .speed(1.0)
                                                    .suffix("%"),
                                            )
                                            .changed();
                                        ui.label(RichText::new("KLB:").size(8.1).color(theme.text_muted));
                                        changed |= ui
                                            .add(
                                                DragValue::new(&mut cfg.klb_far)
                                                    .range(0.4..=24.0)
                                                    .speed(0.1),
                                            )
                                            .changed();
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new("KDH:").size(8.1).color(theme.text_muted));
                                        changed |= ui
                                            .add(
                                                DragValue::new(&mut cfg.kdh_green_pct)
                                                    .range(5.0..=70.0)
                                                    .speed(1.0)
                                                    .suffix("%"),
                                            )
                                            .changed();
                                        if let Some(ref rep) = rep_opt {
                                            ui.label(
                                                RichText::new(format!(
                                                    "Foot {:.0}m²",
                                                    rep.effective_footprint_limit_m2
                                                ))
                                                .size(8.0)
                                                .monospace()
                                                .color(theme.accent_blue),
                                            );
                                        }
                                    });
                                });
                            });
                    });

                    Self::ribbon_group(ui, theme, "Setbacks (GSB)", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new("Front:").size(8.1).color(theme.text_muted));
                                        changed |= ui
                                            .add(
                                                DragValue::new(&mut cfg.setback_front_m)
                                                    .range(0.0..=30.0)
                                                    .speed(0.5)
                                                    .suffix("m"),
                                            )
                                            .changed();
                                        ui.label(RichText::new("Side:").size(8.1).color(theme.text_muted));
                                        changed |= ui
                                            .add(
                                                DragValue::new(&mut cfg.setback_side_m)
                                                    .range(0.0..=25.0)
                                                    .speed(0.5)
                                                    .suffix("m"),
                                            )
                                            .changed();
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new("Rear:").size(8.1).color(theme.text_muted));
                                        changed |= ui
                                            .add(
                                                DragValue::new(&mut cfg.setback_rear_m)
                                                    .range(0.0..=25.0)
                                                    .speed(0.5)
                                                    .suffix("m"),
                                            )
                                            .changed();
                                        if let Some(ref rep) = rep_opt {
                                            ui.label(
                                                RichText::new(format!("Lot {:.0}m²", rep.lot_area_m2))
                                                    .size(8.0)
                                                    .monospace()
                                                    .color(theme.text_secondary),
                                            );
                                        }
                                    });
                                });
                            });
                    });

                    if changed {
                        actions.run_zoning_agent = true;
                    }
                }

                ZoningRibbonLayer::SolarPathAndAudit => {
                    self.zoning_drawer_tab = 1;
                    let cfg = &mut universal_canvas.zoning_config;
                    let mut changed = false;

                    Self::ribbon_group(ui, theme, "Solar Time & 3D Path", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 1.5;
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new("Mo:").size(8.1).color(theme.text_muted));
                                        changed |= ui
                                            .add(DragValue::new(&mut cfg.solar_month).range(1..=12).speed(1.0))
                                            .changed();
                                        ui.label(RichText::new("Hr:").size(8.1).color(theme.text_muted));
                                        changed |= ui
                                            .add(
                                                DragValue::new(&mut cfg.solar_hour_local)
                                                    .range(6.0..=18.0)
                                                    .speed(0.25)
                                                    .suffix("h"),
                                            )
                                            .changed();
                                    });
                                    if let Some(ref rep) = rep_opt {
                                        ui.label(
                                            RichText::new(format!(
                                                "Alt {:.1}° · Az {:.1}° · Sh {:.2}x",
                                                rep.active_sun_altitude_deg,
                                                rep.active_sun_azimuth_deg,
                                                rep.shadow_length_factor,
                                            ))
                                            .size(8.1)
                                            .monospace()
                                            .color(theme.accent_orange),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "{} · Exp {:.0}%",
                                                truncate_ribbon_text(&rep.site_label, 14),
                                                rep.solar_exposure_score_pct,
                                            ))
                                            .size(8.0)
                                            .color(theme.accent_blue),
                                        );
                                    } else {
                                        ui.label(
                                            RichText::new("Run Evaluate for solar angles")
                                                .size(8.0)
                                                .color(theme.text_muted),
                                        );
                                    }
                                });
                            });
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Sun,
                            if cfg.show_sun_path {
                                "Path ON"
                            } else {
                                "Sun Path"
                            },
                            cfg.show_sun_path,
                            theme.accent_orange,
                            "Show 3D Solar Path arc in WebGPU viewport",
                        )
                        .clicked()
                        {
                            cfg.show_sun_path = !cfg.show_sun_path;
                            changed = true;
                        }
                    });

                    if changed {
                        actions.run_zoning_agent = true;
                    }

                    Self::ribbon_group(ui, theme, "5-Clause Audit", |ui| {
                        if let Some(ref rep) = rep_opt {
                            for item in &rep.compliance_checks {
                                let col = if item.compliant {
                                    theme.accent_green
                                } else {
                                    theme.accent_red
                                };
                                let tag = if item.compliant { "PASS" } else { "FAIL" };
                                theme
                                    .glass_subpill_frame(7, Margin::symmetric(7, 4))
                                    .show(ui, |ui| {
                                        ui.vertical(|ui| {
                                            ui.spacing_mut().item_spacing.y = 1.5;
                                            ui.label(
                                                RichText::new(format!(
                                                    "[{tag}] {}",
                                                    truncate_ribbon_text(&item.code, 16)
                                                ))
                                                .size(8.2)
                                                .strong()
                                                .color(col),
                                            );
                                            ui.label(
                                                RichText::new(format!(
                                                    "{:.1}/{:.1}{}",
                                                    item.actual_val, item.limit_val, item.unit
                                                ))
                                                .size(8.0)
                                                .monospace()
                                                .color(theme.text_primary),
                                            );
                                            ui.label(
                                                RichText::new(truncate_ribbon_text(&item.detail, 22))
                                                    .size(7.8)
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
                                        RichText::new("Evaluate zoning to populate audit clauses.")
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
            self.zoning_ribbon_layer = n;
        }
    }

    // -------------------------------------------------------------------------
    // 2. Spatial Program, Adjacency & 3D Stack/Pack Ribbon Deck (Layer 2 -> Layer 3)
    // -------------------------------------------------------------------------

    /// Renders Spatial Program, Adjacency & 3D Stack/Pack Studio as a fixed-height (`106.0px`)
    /// multi-layer horizontal-slide Dynamic Island Ribbon Deck.
    pub(super) fn render_program_ribbon_deck(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        actions: &mut SpatialHudActions,
        cap_w: f32,
    ) {
        let deck_w = cap_w.max(165.0);
        let layer = self.program_ribbon_layer.clone();
        let hdr = Self::render_ribbon_deck_row_a_header(
            ui,
            theme,
            deck_w,
            layer.header_icon(),
            &layer.breadcrumb_title(),
            "Return to previous Spatial Program layer or main Toolbox (Esc)",
            "Close Spatial Program & Stack/Pack Studio (Esc)",
            false,
        );
        let mut should_collapse = false;
        if matches!(
            handle_studio_header_nav(
                ui,
                &mut self.program_drawer_open,
                &mut self.program_ribbon_layer,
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

        let rep_opt = universal_canvas.last_program_report.clone();
        let mut next_layer: Option<ProgramRibbonLayer> = None;

        Self::render_ribbon_tray_frame(
            ui,
            theme,
            deck_w,
            106.0,
            ("layer2_program_ribbon", &layer),
            |ui| match &layer {
                ProgramRibbonLayer::Root => {
                    self.program_drawer_tab = 0;
                    Self::ribbon_group(ui, theme, "Actions", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Bolt,
                            "Stack/Pack",
                            false,
                            theme.accent_green,
                            "Run vertical stacking, 2D floor-plate packing & adjacency check",
                        )
                        .clicked()
                        {
                            actions.run_spatial_program = true;
                        }
                        let ov_on = universal_canvas.program_overlay_visible;
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Cube3D,
                            if ov_on { "3D Stack ON" } else { "3D Stack" },
                            ov_on,
                            theme.accent_blue,
                            "Toggle 3D Pure WebGPU stacked & packed department blocks",
                        )
                        .clicked()
                        {
                            actions.toggle_program_3d = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Document,
                            ".ifcx",
                            false,
                            theme.accent_orange,
                            "Export eigengraph::design::spatial_program IFCX (.ifcx)",
                        )
                        .clicked()
                        {
                            actions.export_program_ifcx = true;
                        }
                    });

                    Self::ribbon_group(ui, theme, "Typology", |ui| {
                        for typ in BuildingTypologyPreset::ALL {
                            let active = universal_canvas.program_config.typology == typ;
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::BoxPackage,
                                typ.short_label(),
                                active,
                                theme.accent_green,
                                typ.label(),
                            )
                            .clicked()
                            {
                                universal_canvas.program_config.apply_typology(typ);
                                actions.run_spatial_program = true;
                            }
                        }
                    });

                    Self::ribbon_group(ui, theme, "Sub-Views", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Layers,
                            "Spaces",
                            false,
                            theme.accent_blue,
                            "Add, remove, or tune space units, m²/unit & department types",
                        )
                        .clicked()
                        {
                            next_layer = Some(ProgramRibbonLayer::SpaceSchedule);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::SlidersPanel,
                            "Stacking",
                            false,
                            theme.accent_green,
                            "Tune circulation/core ratios & filter stacked stories",
                        )
                        .clicked()
                        {
                            next_layer = Some(ProgramRibbonLayer::StackingAndFilter);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Grid,
                            "Floor & Adj",
                            false,
                            theme.accent_orange,
                            "Inspect 2D packed floor-plate preview & adjacency matrix",
                        )
                        .clicked()
                        {
                            next_layer = Some(ProgramRibbonLayer::FloorPlateAndAdjacency);
                        }
                    });

                    Self::ribbon_group(ui, theme, "Program Summary", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 1.5;
                                    if let Some(ref rep) = rep_opt {
                                        let col = if rep.fits_zoning_envelope {
                                            theme.accent_green
                                        } else {
                                            theme.accent_red
                                        };
                                        ui.label(
                                            RichText::new(format!(
                                                "{} · {} Units · {} Flr",
                                                if rep.fits_zoning_envelope {
                                                    "FITS KLB"
                                                } else {
                                                    "OVER KLB"
                                                },
                                                rep.total_units,
                                                rep.stacked_stories,
                                            ))
                                            .size(8.6)
                                            .strong()
                                            .color(col),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "NFA {:.0} · GFA {:.0}/{:.0}m²",
                                                rep.total_nfa_m2,
                                                rep.total_gfa_m2,
                                                rep.zoning_max_gfa_m2,
                                            ))
                                            .size(8.1)
                                            .monospace()
                                            .color(theme.accent_blue),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "KLB Util {:.0}% · Eff {:.1}% · Adj {:.0}%",
                                                rep.gfa_utilization_pct,
                                                rep.overall_efficiency_pct,
                                                rep.adjacency_score_pct,
                                            ))
                                            .size(8.0)
                                            .monospace()
                                            .color(theme.text_muted),
                                        );
                                    } else {
                                        ui.label(
                                            RichText::new("No program run yet")
                                                .size(8.8)
                                                .strong()
                                                .color(theme.text_primary),
                                        );
                                        ui.label(
                                            RichText::new("Click Stack/Pack or pick Typology")
                                                .size(8.1)
                                                .color(theme.text_muted),
                                        );
                                    }
                                });
                            });
                    });
                }

                ProgramRibbonLayer::SpaceSchedule => {
                    self.program_drawer_tab = 0;
                    Self::ribbon_group(ui, theme, "Manage", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Plus,
                            "Add Space",
                            false,
                            theme.accent_green,
                            "Append a new programmable space entry",
                        )
                        .clicked()
                        {
                            let next_id = universal_canvas
                                .program_config
                                .spaces
                                .iter()
                                .map(|s| s.id)
                                .max()
                                .unwrap_or(0)
                                + 1;
                            universal_canvas.program_config.spaces.push(ProgramSpaceEntry {
                                id: next_id,
                                name: format!("Custom Zone {next_id}"),
                                department: DepartmentKind::Office,
                                unit_count: 4,
                                area_per_unit_m2: 90.0,
                                preferred_floor_band: 1,
                                adjacency_group: 2,
                            });
                            actions.run_spatial_program = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Recycle,
                            "Re-Pack",
                            false,
                            theme.accent_blue,
                            "Re-run stacking & packing after schedule changes",
                        )
                        .clicked()
                        {
                            actions.run_spatial_program = true;
                        }
                    });

                    Self::ribbon_group(ui, theme, "Spaces", |ui| {
                        let cfg = &mut universal_canvas.program_config;
                        let total_spaces = cfg.spaces.len();
                        let mut remove_idx: Option<usize> = None;
                        let mut changed = false;

                        for (idx, sp) in cfg.spaces.iter_mut().enumerate() {
                            let c = sp.department.color_rgba();
                            let dept_col = Color32::from_rgb(
                                (c[0] * 255.0) as u8,
                                (c[1] * 255.0) as u8,
                                (c[2] * 255.0) as u8,
                            );
                            theme
                                .glass_subpill_frame(7, Margin::symmetric(7, 4))
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 1.5;
                                        ui.horizontal(|ui| {
                                            if Self::glass_pill_button(
                                                ui,
                                                theme,
                                                None,
                                                sp.department.short_label(),
                                                true,
                                                dept_col,
                                                "Click to cycle department",
                                            )
                                            .clicked()
                                            {
                                                sp.department = sp.department.next();
                                                changed = true;
                                            }
                                            ui.label(
                                                RichText::new(truncate_ribbon_text(&sp.name, 14))
                                                    .size(8.2)
                                                    .strong()
                                                    .color(theme.text_primary),
                                            );
                                            if total_spaces > 1 && ui.small_button("x").clicked() {
                                                remove_idx = Some(idx);
                                            }
                                        });
                                        ui.horizontal(|ui| {
                                            changed |= ui
                                                .add(
                                                    DragValue::new(&mut sp.unit_count)
                                                        .range(1..=200)
                                                        .speed(1.0)
                                                        .suffix("u"),
                                                )
                                                .changed();
                                            changed |= ui
                                                .add(
                                                    DragValue::new(&mut sp.area_per_unit_m2)
                                                        .range(6.0..=2000.0)
                                                        .speed(2.0)
                                                        .suffix("m²"),
                                                )
                                                .changed();
                                            ui.label(
                                                RichText::new(format!("={:.0}", sp.total_area_m2()))
                                                    .size(8.0)
                                                    .monospace()
                                                    .color(theme.text_muted),
                                            );
                                        });
                                    });
                                });
                        }
                        if let Some(idx) = remove_idx {
                            cfg.spaces.remove(idx);
                            changed = true;
                        }
                        if changed {
                            actions.run_spatial_program = true;
                        }
                    });
                }

                ProgramRibbonLayer::StackingAndFilter => {
                    self.program_drawer_tab = 0;
                    Self::ribbon_group(ui, theme, "Ratios", |ui| {
                        let cfg = &mut universal_canvas.program_config;
                        let mut changed = false;
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new("Circ%:").size(8.1).color(theme.text_muted));
                                        changed |= ui
                                            .add(
                                                DragValue::new(&mut cfg.circulation_factor_pct)
                                                    .range(5.0..=40.0)
                                                    .speed(0.5)
                                                    .suffix("%"),
                                            )
                                            .changed();
                                        ui.label(RichText::new("Core%:").size(8.1).color(theme.text_muted));
                                        changed |= ui
                                            .add(
                                                DragValue::new(&mut cfg.core_ratio_pct)
                                                    .range(6.0..=30.0)
                                                    .speed(0.5)
                                                    .suffix("%"),
                                            )
                                            .changed();
                                    });
                                    if let Some(ref rep) = rep_opt {
                                        ui.label(
                                            RichText::new(format!(
                                                "Eff {:.1}% · Util {:.0}%",
                                                rep.overall_efficiency_pct, rep.gfa_utilization_pct
                                            ))
                                            .size(8.1)
                                            .monospace()
                                            .color(theme.accent_blue),
                                        );
                                    }
                                });
                            });
                        if changed {
                            actions.run_spatial_program = true;
                        }
                    });

                    Self::ribbon_group(ui, theme, "Story Filter", |ui| {
                        let all_active = universal_canvas
                            .program_config
                            .selected_story_filter
                            .is_none();
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Building,
                            "All Flr",
                            all_active,
                            theme.accent_blue,
                            "Show all stacked stories at full opacity",
                        )
                        .clicked()
                        {
                            universal_canvas.program_config.selected_story_filter = None;
                        }
                        if let Some(ref rep) = rep_opt {
                            for st in rep.story_summaries.iter().take(12) {
                                let act = universal_canvas.program_config.selected_story_filter
                                    == Some(st.story_index);
                                let lbl = format!(
                                    "L{} {}",
                                    st.story_index + 1,
                                    truncate_ribbon_text(&st.primary_department, 6)
                                );
                                if Self::ribbon_tool_tile(
                                    ui,
                                    theme,
                                    AppIcon::Layers,
                                    &lbl,
                                    act,
                                    theme.accent_green,
                                    &format!(
                                        "Floor L{}: Net {:.0} m² / Gross {:.0} m² ({:.0}% eff)",
                                        st.story_index + 1,
                                        st.net_program_area_m2,
                                        st.gross_plate_area_m2,
                                        st.efficiency_pct
                                    ),
                                )
                                .clicked()
                                {
                                    universal_canvas.program_config.selected_story_filter =
                                        Some(st.story_index);
                                }
                            }
                        }
                    });
                }

                ProgramRibbonLayer::FloorPlateAndAdjacency => {
                    self.program_drawer_tab = 1;
                    Self::ribbon_group(ui, theme, "2D Floor-Plate", |ui| {
                        if let Some(ref rep) = rep_opt {
                            let focus_story = universal_canvas
                                .program_config
                                .selected_story_filter
                                .unwrap_or(0)
                                .min(rep.stacked_stories.saturating_sub(1));
                            let (resp, painter) =
                                ui.allocate_painter(Vec2::new(112.0, 46.0), egui::Sense::hover());
                            let r = resp.rect;
                            painter.rect_filled(
                                r,
                                CornerRadius::same(5),
                                theme.bg_card.gamma_multiply(0.65),
                            );
                            let blocks: Vec<_> = rep
                                .packed_blocks_3d
                                .iter()
                                .filter(|b| b.story_index == focus_story)
                                .collect();
                            if !blocks.is_empty() {
                                let min_x =
                                    blocks.iter().map(|b| b.min_enu_m[0]).fold(f64::INFINITY, f64::min);
                                let max_x = blocks
                                    .iter()
                                    .map(|b| b.max_enu_m[0])
                                    .fold(f64::NEG_INFINITY, f64::max);
                                let min_y =
                                    blocks.iter().map(|b| b.min_enu_m[1]).fold(f64::INFINITY, f64::min);
                                let max_y = blocks
                                    .iter()
                                    .map(|b| b.max_enu_m[1])
                                    .fold(f64::NEG_INFINITY, f64::max);
                                let span_x = (max_x - min_x).max(1.0);
                                let span_y = (max_y - min_y).max(1.0);
                                let pad = 4.0_f32;
                                let avail_w = (r.width() - 2.0 * pad).max(12.0);
                                let avail_h = (r.height() - 2.0 * pad).max(12.0);
                                let sc = (avail_w as f64 / span_x).min(avail_h as f64 / span_y);
                                let ox = r.center().x - ((span_x * sc) as f32) * 0.5;
                                let oy = r.center().y + ((span_y * sc) as f32) * 0.5;
                                for b in blocks {
                                    let x0 = ox + ((b.min_enu_m[0] - min_x) * sc) as f32;
                                    let x1 = ox + ((b.max_enu_m[0] - min_x) * sc) as f32;
                                    let y0 = oy - ((b.max_enu_m[1] - min_y) * sc) as f32;
                                    let y1 = oy - ((b.min_enu_m[1] - min_y) * sc) as f32;
                                    let br = Rect::from_min_max(Pos2::new(x0, y0), Pos2::new(x1, y1));
                                    let c = b.color_rgba;
                                    let col = Color32::from_rgb(
                                        (c[0] * 255.0) as u8,
                                        (c[1] * 255.0) as u8,
                                        (c[2] * 255.0) as u8,
                                    );
                                    painter.rect_filled(
                                        br,
                                        CornerRadius::same(2),
                                        col.gamma_multiply(0.36),
                                    );
                                    painter.rect_stroke(
                                        br,
                                        CornerRadius::same(2),
                                        Stroke::new(1.0, col),
                                        egui::StrokeKind::Middle,
                                    );
                                }
                            }
                            theme
                                .glass_subpill_frame(7, Margin::symmetric(7, 4))
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 1.5;
                                        ui.label(
                                            RichText::new(format!("Story L{}", focus_story + 1))
                                                .size(8.4)
                                                .strong()
                                                .color(theme.text_primary),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "Adj {:.0}%",
                                                rep.adjacency_score_pct
                                            ))
                                            .size(8.2)
                                            .monospace()
                                            .color(if rep.adjacency_score_pct >= 80.0 {
                                                theme.accent_green
                                            } else {
                                                theme.accent_orange
                                            }),
                                        );
                                    });
                                });
                        }
                    });

                    Self::ribbon_group(ui, theme, "Adjacency Matrix", |ui| {
                        if let Some(ref rep) = rep_opt {
                            for ap in &rep.adjacency_pairs {
                                let col = if ap.satisfied {
                                    theme.accent_green
                                } else {
                                    theme.accent_orange
                                };
                                let tag = if ap.satisfied { "PASS" } else { "WARN" };
                                theme
                                    .glass_subpill_frame(7, Margin::symmetric(7, 4))
                                    .show(ui, |ui| {
                                        ui.vertical(|ui| {
                                            ui.spacing_mut().item_spacing.y = 1.5;
                                            ui.label(
                                                RichText::new(format!(
                                                    "[{tag}] {}<->{}",
                                                    truncate_ribbon_text(&ap.from_dept, 7),
                                                    truncate_ribbon_text(&ap.to_dept, 7),
                                                ))
                                                .size(8.1)
                                                .strong()
                                                .color(col),
                                            );
                                            ui.label(
                                                RichText::new(format!("ΔL = {}", ap.story_delta))
                                                    .size(8.0)
                                                    .monospace()
                                                    .color(theme.text_primary),
                                            );
                                            ui.label(
                                                RichText::new(truncate_ribbon_text(&ap.rationale, 20))
                                                    .size(7.8)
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
                                        RichText::new("Run Stack/Pack to generate 2D plan.")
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
            self.program_ribbon_layer = n;
        }
    }

    // -------------------------------------------------------------------------
    // 3. Multi-Option Massing Explorer & Mass-to-BIM Ribbon Deck (Layer 2 -> Layer 3)
    // -------------------------------------------------------------------------

    /// Renders Multi-Option Massing Explorer & 1-Click Mass-to-BIM as a fixed-height (`106.0px`)
    /// multi-layer horizontal-slide Dynamic Island Ribbon Deck.
    pub(super) fn render_massing_ribbon_deck(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        actions: &mut SpatialHudActions,
        cap_w: f32,
    ) {
        let deck_w = cap_w.max(165.0);
        let layer = self.massing_ribbon_layer.clone();
        let hdr = Self::render_ribbon_deck_row_a_header(
            ui,
            theme,
            deck_w,
            layer.header_icon(),
            &layer.breadcrumb_title(),
            "Return to previous Massing Explorer layer or main Toolbox (Esc)",
            "Close Multi-Option Massing Explorer (Esc)",
            false,
        );
        let mut should_collapse = false;
        if matches!(
            handle_studio_header_nav(
                ui,
                &mut self.massing_drawer_open,
                &mut self.massing_ribbon_layer,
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

        let rep_opt = universal_canvas.last_massing_report.clone();
        let mut next_layer: Option<MassingRibbonLayer> = None;

        Self::render_ribbon_tray_frame(
            ui,
            theme,
            deck_w,
            106.0,
            ("layer2_massing_ribbon", &layer),
            |ui| match &layer {
                MassingRibbonLayer::Root => {
                    self.massing_drawer_tab = 0;
                    Self::ribbon_group(ui, theme, "Actions", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Recycle,
                            "Evaluate",
                            false,
                            theme.accent_blue,
                            "Evaluate all 4 massing archetypes against zoning, program & hazards",
                        )
                        .clicked()
                        {
                            actions.run_massing_study = true;
                        }
                        let ov_on = universal_canvas.massing_overlay_visible;
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Cube3D,
                            if ov_on { "3D Mass ON" } else { "3D Mass" },
                            ov_on,
                            theme.accent_blue,
                            "Toggle 3D Pure WebGPU Multi-Option Massing Explorer overlay",
                        )
                        .clicked()
                        {
                            actions.toggle_massing_3d = true;
                        }
                        let sel_idx = rep_opt.as_ref().map(|r| r.selected_index).unwrap_or(0);
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::CheckCircle,
                            "Mass->BIM",
                            true,
                            theme.accent_green,
                            "1-Click Convert Selected Mass -> Full Engineered BIM + EigenGate Audit",
                        )
                        .clicked()
                        {
                            actions.adopt_massing_to_bim = Some(sel_idx);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Printer,
                            "S-115",
                            false,
                            theme.accent_green,
                            "Export Archival A3 Sheet S-115 Feasibility Brief (.svg)",
                        )
                        .clicked()
                        {
                            actions.export_feasibility_s115 = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Document,
                            ".ifcx",
                            false,
                            theme.accent_orange,
                            "Export eigengraph::design::massing_study IFCX (.ifcx)",
                        )
                        .clicked()
                        {
                            actions.export_massing_ifcx = true;
                        }
                    });

                    Self::ribbon_group(ui, theme, "Archetype", |ui| {
                        for arch in MassingArchetype::ALL {
                            let active = universal_canvas.massing_config.selected_archetype == arch;
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Building,
                                arch.short_label(),
                                active,
                                theme.accent_blue,
                                arch.label(),
                            )
                            .clicked()
                            {
                                universal_canvas.massing_config.selected_archetype = arch;
                                universal_canvas.massing_overlay_visible = true;
                                actions.run_massing_study = true;
                            }
                        }
                    });

                    Self::ribbon_group(ui, theme, "Sub-Views", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Layers,
                            "Options",
                            false,
                            theme.accent_green,
                            "Compare all 4 massing options & 1-click adopt to BIM",
                        )
                        .clicked()
                        {
                            next_layer = Some(MassingRibbonLayer::OptionsMatrix);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Grid,
                            "Framing",
                            false,
                            theme.accent_blue,
                            "Tune structural framing system, bays, core wall & facade WWR",
                        )
                        .clicked()
                        {
                            next_layer = Some(MassingRibbonLayer::FramingGrid);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::ChartLine,
                            "Trade-Off",
                            false,
                            theme.accent_orange,
                            "Inspect Composite Score, Cost & Carbon trade-off vector chart",
                        )
                        .clicked()
                        {
                            next_layer = Some(MassingRibbonLayer::TradeOffChart);
                        }
                    });

                    Self::ribbon_group(ui, theme, "Active Option", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 1.5;
                                    if let Some(ref rep) = rep_opt {
                                        if let Some(opt) = rep.active_option() {
                                            ui.label(
                                                RichText::new(format!(
                                                    "{} · {}F ({:.0}m) · ARI {:.2}",
                                                    opt.archetype.short_label(),
                                                    opt.stories,
                                                    opt.total_height_m,
                                                    opt.estimated_eigengate_ari,
                                                ))
                                                .size(8.5)
                                                .strong()
                                                .color(theme.accent_blue),
                                            );
                                            ui.label(
                                                RichText::new(format!(
                                                    "GFA {:.0}m² · ${:.1}M · {:.0}tCO2",
                                                    opt.gfa_m2,
                                                    opt.estimated_cost_usd / 1_000_000.0,
                                                    opt.embodied_carbon_tco2e,
                                                ))
                                                .size(8.1)
                                                .monospace()
                                                .color(theme.accent_green),
                                            );
                                            ui.label(
                                                RichText::new(truncate_ribbon_text(
                                                    &rep.summary_verdict,
                                                    28,
                                                ))
                                                .size(7.9)
                                                .color(theme.text_muted),
                                            );
                                        }
                                    } else {
                                        ui.label(
                                            RichText::new("No massing study yet")
                                                .size(8.8)
                                                .strong()
                                                .color(theme.text_primary),
                                        );
                                        ui.label(
                                            RichText::new("Click Evaluate or pick Archetype")
                                                .size(8.1)
                                                .color(theme.text_muted),
                                        );
                                    }
                                });
                            });
                    });
                }

                MassingRibbonLayer::OptionsMatrix => {
                    self.massing_drawer_tab = 0;
                    Self::ribbon_group(ui, theme, "Massing Options", |ui| {
                        if let Some(ref rep) = rep_opt {
                            for (idx, opt) in rep.options.iter().enumerate() {
                                let is_sel = idx == rep.selected_index;
                                let is_rec = idx == rep.recommended_index;
                                let badge = if is_rec { " [REC]" } else { "" };
                                let col = if is_sel {
                                    theme.accent_blue
                                } else if opt.zoning_compliant {
                                    theme.accent_green
                                } else {
                                    theme.accent_red
                                };
                                theme
                                    .glass_subpill_frame(7, Margin::symmetric(7, 4))
                                    .show(ui, |ui| {
                                        ui.vertical(|ui| {
                                            ui.spacing_mut().item_spacing.y = 1.5;
                                            ui.horizontal(|ui| {
                                                if Self::glass_pill_button(
                                                    ui,
                                                    theme,
                                                    None,
                                                    format!(
                                                        "{}{badge}",
                                                        opt.archetype.short_label()
                                                    ),
                                                    is_sel,
                                                    col,
                                                    &opt.rationale,
                                                )
                                                .clicked()
                                                {
                                                    universal_canvas
                                                        .massing_config
                                                        .selected_archetype = opt.archetype;
                                                    universal_canvas.massing_overlay_visible = true;
                                                    if let Some(ref mut r_mut) =
                                                        universal_canvas.last_massing_report
                                                    {
                                                        r_mut.selected_index = idx;
                                                    }
                                                    actions.run_massing_study = true;
                                                }
                                                if Self::glass_pill_button(
                                                    ui,
                                                    theme,
                                                    None,
                                                    "Adopt",
                                                    false,
                                                    theme.accent_green,
                                                    "Convert this massing option to full BIM",
                                                )
                                                .clicked()
                                                {
                                                    actions.adopt_massing_to_bim = Some(idx);
                                                }
                                            });
                                            ui.label(
                                                RichText::new(format!(
                                                    "{}F · {:.0}m² · ARI {:.2} · DCR {:.0}%",
                                                    opt.stories,
                                                    opt.gfa_m2,
                                                    opt.estimated_eigengate_ari,
                                                    opt.estimated_max_dcr_pct,
                                                ))
                                                .size(8.0)
                                                .monospace()
                                                .color(theme.text_primary),
                                            );
                                            ui.label(
                                                RichText::new(format!(
                                                    "${:.1}M / Rp{:.1}B · {:.0}tCO2 · {:.0}pts",
                                                    opt.estimated_cost_usd / 1_000_000.0,
                                                    opt.estimated_cost_idr_billion,
                                                    opt.embodied_carbon_tco2e,
                                                    opt.composite_score,
                                                ))
                                                .size(7.9)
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
                                        RichText::new("Evaluate massing study to view options.")
                                            .size(8.4)
                                            .color(theme.text_muted),
                                    );
                                });
                        }
                    });
                }

                MassingRibbonLayer::FramingGrid => {
                    self.massing_drawer_tab = 1;
                    let cfg = &mut universal_canvas.massing_config;
                    let mut changed = false;

                    Self::ribbon_group(ui, theme, "Structural System", |ui| {
                        for sys in MassingStructuralSystem::ALL {
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Grid,
                                sys.short_label(),
                                cfg.structural_system == sys,
                                theme.accent_blue,
                                sys.label(),
                            )
                            .clicked()
                            {
                                cfg.structural_system = sys;
                                changed = true;
                            }
                        }
                    });

                    Self::ribbon_group(ui, theme, "Bay, Core & WWR", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new("BayX:").size(8.1).color(theme.text_muted));
                                        changed |= ui
                                            .add(
                                                DragValue::new(&mut cfg.bay_x_m)
                                                    .range(4.8..=10.8)
                                                    .speed(0.2)
                                                    .suffix("m"),
                                            )
                                            .changed();
                                        ui.label(RichText::new("BayY:").size(8.1).color(theme.text_muted));
                                        changed |= ui
                                            .add(
                                                DragValue::new(&mut cfg.bay_y_m)
                                                    .range(4.8..=10.8)
                                                    .speed(0.2)
                                                    .suffix("m"),
                                            )
                                            .changed();
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new("Core:").size(8.1).color(theme.text_muted));
                                        changed |= ui
                                            .add(
                                                DragValue::new(&mut cfg.core_wall_thick_mm)
                                                    .range(200.0..=500.0)
                                                    .speed(10.0)
                                                    .suffix("mm"),
                                            )
                                            .changed();
                                        ui.label(RichText::new("WWR:").size(8.1).color(theme.text_muted));
                                        changed |= ui
                                            .add(
                                                DragValue::new(&mut cfg.facade_wwr_pct)
                                                    .range(15.0..=75.0)
                                                    .speed(1.0)
                                                    .suffix("%"),
                                            )
                                            .changed();
                                    });
                                });
                            });
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Building,
                            "Footings",
                            cfg.include_basement_footings,
                            theme.accent_green,
                            "Include pad footings during 1-click Mass-to-BIM conversion",
                        )
                        .clicked()
                        {
                            cfg.include_basement_footings = !cfg.include_basement_footings;
                            changed = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Cube3D,
                            "Grid 3D",
                            cfg.show_structural_grid_preview,
                            theme.accent_orange,
                            "Show 3D structural bay grid preview on massing envelope",
                        )
                        .clicked()
                        {
                            cfg.show_structural_grid_preview = !cfg.show_structural_grid_preview;
                            changed = true;
                        }
                    });

                    if changed {
                        actions.run_massing_study = true;
                    }
                }

                MassingRibbonLayer::TradeOffChart => {
                    self.massing_drawer_tab = 1;
                    Self::ribbon_group(ui, theme, "Composite Trade-Off", |ui| {
                        if let Some(ref rep) = rep_opt {
                            let (plot_rect, _) =
                                ui.allocate_exact_size(Vec2::new(136.0, 46.0), egui::Sense::hover());
                            let painter = ui.painter_at(plot_rect);
                            painter.rect_filled(plot_rect, CornerRadius::same(5), theme.bg_card);
                            let count = rep.options.len().max(1);
                            let col_w = (plot_rect.width() - 12.0) / (count as f32);
                            let bar_area_h = (plot_rect.height() - 14.0).max(12.0);
                            for (idx, opt) in rep.options.iter().enumerate() {
                                let frac = (opt.composite_score / 100.0).clamp(0.1, 1.0) as f32;
                                let bx = plot_rect.left() + 6.0 + (idx as f32) * col_w;
                                let bw = (col_w - 6.0).max(8.0);
                                let bh = bar_area_h * frac;
                                let by = plot_rect.bottom() - 10.0 - bh;
                                let c = opt.archetype.accent_rgba();
                                let col = Color32::from_rgb(
                                    (c[0] * 255.0) as u8,
                                    (c[1] * 255.0) as u8,
                                    (c[2] * 255.0) as u8,
                                );
                                let br = Rect::from_min_size(Pos2::new(bx, by), Vec2::new(bw, bh));
                                painter.rect_filled(br, CornerRadius::same(2), col);
                                if idx == rep.selected_index {
                                    painter.rect_stroke(
                                        br,
                                        CornerRadius::same(2),
                                        Stroke::new(1.5, Color32::WHITE),
                                        egui::StrokeKind::Outside,
                                    );
                                }
                                painter.text(
                                    Pos2::new(bx + bw * 0.5, plot_rect.bottom() - 4.5),
                                    egui::Align2::CENTER_CENTER,
                                    format!("{:.0}", opt.composite_score),
                                    egui::FontId::monospace(7.5),
                                    col,
                                );
                            }
                            if let Some(opt) = rep.active_option() {
                                theme
                                    .glass_subpill_frame(7, Margin::symmetric(8, 4))
                                    .show(ui, |ui| {
                                        ui.vertical(|ui| {
                                            ui.spacing_mut().item_spacing.y = 1.5;
                                            ui.label(
                                                RichText::new(format!(
                                                    "Selected: {} ({:.0}pts)",
                                                    opt.archetype.short_label(),
                                                    opt.composite_score
                                                ))
                                                .size(8.4)
                                                .strong()
                                                .color(theme.text_primary),
                                            );
                                            ui.label(
                                                RichText::new(format!(
                                                    "Cost ${:.1}M · CO2 {:.0}t · ARI {:.2}",
                                                    opt.estimated_cost_usd / 1_000_000.0,
                                                    opt.embodied_carbon_tco2e,
                                                    opt.estimated_eigengate_ari,
                                                ))
                                                .size(8.0)
                                                .monospace()
                                                .color(theme.accent_green),
                                            );
                                        });
                                    });
                            }
                        } else {
                            theme
                                .glass_subpill_frame(7, Margin::symmetric(8, 4))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new("Evaluate massing study to render trade-off chart.")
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
            self.massing_ribbon_layer = n;
        }
    }

    // -------------------------------------------------------------------------
    // 4. AI Building Design Agent (6-Stage Concept-to-BIM) Ribbon Deck
    // -------------------------------------------------------------------------

    /// Renders Chained 6-Stage AI Building Design Agent as a fixed-height (`106.0px`)
    /// multi-layer horizontal-slide Dynamic Island Ribbon Deck.
    pub(super) fn render_design_agent_ribbon_deck(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        actions: &mut SpatialHudActions,
        cap_w: f32,
    ) {
        let deck_w = cap_w.max(165.0);
        let layer = self.design_agent_ribbon_layer.clone();
        let hdr = Self::render_ribbon_deck_row_a_header(
            ui,
            theme,
            deck_w,
            layer.header_icon(),
            &layer.breadcrumb_title(),
            "Return to previous AI Design Agent layer or main Toolbox (Esc)",
            "Close AI Building Design Agent (Esc)",
            false,
        );
        let mut should_collapse = false;
        if matches!(
            handle_studio_header_nav(
                ui,
                &mut self.design_agent_drawer_open,
                &mut self.design_agent_ribbon_layer,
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

        let rep_opt = universal_canvas.last_design_pipeline_report.clone();
        let mut next_layer: Option<DesignAgentRibbonLayer> = None;
        let mut jump_studio: Option<u8> = None;

        Self::render_ribbon_tray_frame(
            ui,
            theme,
            deck_w,
            106.0,
            ("layer2_design_agent_ribbon", &layer),
            |ui| match &layer {
                DesignAgentRibbonLayer::Root => {
                    Self::ribbon_group(ui, theme, "Run Pipeline", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Bolt,
                            "Run 6-Stg",
                            true,
                            theme.accent_green,
                            "Execute Brief -> Zoning -> Program -> Massing -> Mass-to-BIM -> Live EigenGate Audit",
                        )
                        .clicked()
                        {
                            actions.run_design_pipeline =
                                Some(self.design_agent_brief_draft.clone());
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Printer,
                            "S-115",
                            false,
                            theme.accent_blue,
                            "Export Archival A3 Sheet S-115 Feasibility Brief (.svg)",
                        )
                        .clicked()
                        {
                            actions.export_feasibility_s115 = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Document,
                            ".ifcx",
                            false,
                            theme.accent_orange,
                            "Export eigengraph::design::concept_pipeline IFCX (.ifcx)",
                        )
                        .clicked()
                        {
                            actions.export_design_ifcx = true;
                        }
                    });

                    Self::ribbon_group(ui, theme, "RFP Presets", |ui| {
                        for (lbl, brief_txt) in [
                            (
                                "CBD 14F",
                                "Design 14-story CBD mixed-use podium tower on 60x45m lot, KDB 65%, KLB 7.5, bay 7.8m composite steel",
                            ),
                            (
                                "Office 10F",
                                "Design 10-story corporate office courtyard on 54x42m lot, KDB 60%, KLB 5.0, bay 7.2m",
                            ),
                            (
                                "Hosp 8F",
                                "Design 8-story clinical hospital linear slab on 64x48m lot, KDB 50%, bay 8.4m",
                            ),
                            (
                                "Campus 6F",
                                "Design 6-story university campus stepped terrace on 56x40m lot, KDB 45%, bay 7.2m",
                            ),
                        ] {
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Sparkles,
                                lbl,
                                false,
                                theme.accent_blue,
                                brief_txt,
                            )
                            .clicked()
                            {
                                self.design_agent_brief_draft = brief_txt.to_string();
                                actions.run_design_pipeline =
                                    Some(self.design_agent_brief_draft.clone());
                            }
                        }
                    });

                    Self::ribbon_group(ui, theme, "Sub-Views", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Document,
                            "Edit Brief",
                            false,
                            theme.accent_green,
                            "Edit custom natural-language architectural brief / RFP prompt",
                        )
                        .clicked()
                        {
                            next_layer = Some(DesignAgentRibbonLayer::BriefEditor);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::CheckCircle,
                            "6-Stg Trace",
                            false,
                            theme.accent_blue,
                            "Inspect all 6 chained stage execution traces and pass verdicts",
                        )
                        .clicked()
                        {
                            next_layer = Some(DesignAgentRibbonLayer::PipelineTrace);
                        }
                    });

                    Self::ribbon_group(ui, theme, "Jump Studios", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Compass,
                            "Zoning",
                            false,
                            theme.accent_green,
                            "Inspect Stage 2 Site Zoning & Sun Path",
                        )
                        .clicked()
                        {
                            jump_studio = Some(0);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::BoxPackage,
                            "Program",
                            false,
                            theme.accent_green,
                            "Inspect Stage 3 Spatial Program & 2D Floor-Plate",
                        )
                        .clicked()
                        {
                            jump_studio = Some(1);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Building,
                            "Massing",
                            false,
                            theme.accent_blue,
                            "Inspect Stage 4 Multi-Option Massing Trade-Off",
                        )
                        .clicked()
                        {
                            jump_studio = Some(2);
                        }
                    });

                    Self::ribbon_group(ui, theme, "Verdict", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 1.5;
                                    if let Some(ref rep) = rep_opt {
                                        let pass_cnt =
                                            rep.steps.iter().filter(|s| s.status_ok).count();
                                        let col = if rep.overall_ok {
                                            theme.accent_green
                                        } else {
                                            theme.accent_orange
                                        };
                                        ui.label(
                                            RichText::new(format!(
                                                "{} · {}/{} Stages",
                                                if rep.overall_ok { "PASS" } else { "WARN" },
                                                pass_cnt,
                                                rep.steps.len(),
                                            ))
                                            .size(8.6)
                                            .strong()
                                            .color(col),
                                        );
                                        ui.label(
                                            RichText::new(truncate_ribbon_text(
                                                &rep.summary_verdict,
                                                30,
                                            ))
                                            .size(8.0)
                                            .monospace()
                                            .color(theme.text_secondary),
                                        );
                                    } else {
                                        ui.label(
                                            RichText::new("Pipeline idle")
                                                .size(8.8)
                                                .strong()
                                                .color(theme.text_primary),
                                        );
                                        ui.label(
                                            RichText::new("Run 6-Stg or pick RFP preset")
                                                .size(8.1)
                                                .color(theme.text_muted),
                                        );
                                    }
                                });
                            });
                    });
                }

                DesignAgentRibbonLayer::BriefEditor => {
                    Self::ribbon_group(ui, theme, "Design Brief / RFP", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 5))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    let resp = ui.add(
                                        TextEdit::singleline(&mut self.design_agent_brief_draft)
                                            .desired_width(250.0)
                                            .hint_text("Enter structural & architectural brief..."),
                                    );
                                    if resp.lost_focus()
                                        && ui.input(|i| i.key_pressed(egui::Key::Enter))
                                    {
                                        actions.run_design_pipeline =
                                            Some(self.design_agent_brief_draft.clone());
                                    }
                                });
                            });
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Bolt,
                            "Run",
                            true,
                            theme.accent_green,
                            "Execute 6-stage pipeline with edited brief",
                        )
                        .clicked()
                        {
                            actions.run_design_pipeline =
                                Some(self.design_agent_brief_draft.clone());
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Close,
                            "Clear",
                            false,
                            theme.accent_red,
                            "Clear draft brief text",
                        )
                        .clicked()
                        {
                            self.design_agent_brief_draft.clear();
                        }
                    });
                }

                DesignAgentRibbonLayer::PipelineTrace => {
                    Self::ribbon_group(ui, theme, "6-Stage Execution", |ui| {
                        if let Some(ref rep) = rep_opt {
                            for st in &rep.steps {
                                let col = if st.status_ok {
                                    theme.accent_green
                                } else {
                                    theme.accent_orange
                                };
                                let tag = if st.status_ok { "PASS" } else { "WARN" };
                                theme
                                    .glass_subpill_frame(7, Margin::symmetric(7, 4))
                                    .show(ui, |ui| {
                                        ui.vertical(|ui| {
                                            ui.spacing_mut().item_spacing.y = 1.5;
                                            ui.label(
                                                RichText::new(format!(
                                                    "[{tag}] {}. {}",
                                                    st.stage_index,
                                                    truncate_ribbon_text(&st.stage_name, 16)
                                                ))
                                                .size(8.2)
                                                .strong()
                                                .color(col),
                                            );
                                            ui.label(
                                                RichText::new(truncate_ribbon_text(
                                                    &st.metric_summary,
                                                    26,
                                                ))
                                                .size(7.9)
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
                                        RichText::new("Run 6-Stage Pipeline to inspect stage trace.")
                                            .size(8.4)
                                            .color(theme.text_muted),
                                    );
                                });
                        }
                    });
                }
            },
        );

        if let Some(j) = jump_studio {
            match j {
                0 => self.open_zoning_drawer(0),
                1 => self.open_program_drawer(0),
                _ => self.open_massing_drawer(0),
            }
            return;
        }
        if let Some(n) = next_layer {
            self.design_agent_ribbon_layer = n;
        }
    }

    // -------------------------------------------------------------------------
    // 5. Solar Irradiation, Cast Shadow & SNI 6389 OTTV Ribbon Deck
    // -------------------------------------------------------------------------

    /// Renders 3D Solar Irradiation, Cast Shadow & SNI 6389 OTTV Studio as a fixed-height (`106.0px`)
    /// multi-layer horizontal-slide Dynamic Island Ribbon Deck.
    pub(super) fn render_solar_ribbon_deck(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        actions: &mut SpatialHudActions,
        cap_w: f32,
    ) {
        let deck_w = cap_w.max(165.0);
        let layer = self.solar_ribbon_layer.clone();
        let hdr = Self::render_ribbon_deck_row_a_header(
            ui,
            theme,
            deck_w,
            layer.header_icon(),
            &layer.breadcrumb_title(),
            "Return to previous Solar OTTV layer or main Toolbox (Esc)",
            "Close Solar & OTTV Facade Envelope Studio (Esc)",
            false,
        );
        let mut should_collapse = false;
        if matches!(
            handle_studio_header_nav(
                ui,
                &mut self.solar_drawer_open,
                &mut self.solar_ribbon_layer,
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

        let rep_opt = universal_canvas.last_solar_envelope_report.clone();
        let mut next_layer: Option<SolarRibbonLayer> = None;

        Self::render_ribbon_tray_frame(
            ui,
            theme,
            deck_w,
            106.0,
            ("layer2_solar_ribbon", &layer),
            |ui| match &layer {
                SolarRibbonLayer::Root => {
                    self.solar_drawer_tab = 0;
                    Self::ribbon_group(ui, theme, "Actions", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Recycle,
                            "Evaluate",
                            false,
                            theme.accent_orange,
                            "Recompute 3D solar irradiance, cast ground shadows & SNI 6389 OTTV",
                        )
                        .clicked()
                        {
                            universal_canvas.solar_overlay_visible = true;
                            actions.run_solar_envelope = true;
                        }
                        let ov_on = universal_canvas.solar_overlay_visible;
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Cube3D,
                            if ov_on { "3D Solar ON" } else { "3D Solar" },
                            ov_on,
                            theme.accent_orange,
                            "Toggle 3D Pure WebGPU thermal irradiance & cast shadow overlay",
                        )
                        .clicked()
                        {
                            actions.toggle_solar_3d = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Document,
                            ".ifcx",
                            false,
                            theme.accent_green,
                            "Export eigengraph::design::solar_ottv IFCX (.ifcx)",
                        )
                        .clicked()
                        {
                            actions.export_solar_ifcx = true;
                        }
                    });

                    Self::ribbon_group(ui, theme, "Glazing", |ui| {
                        for preset in GlazingPerformancePreset::ALL {
                            let active =
                                universal_canvas.solar_envelope_config.glazing_preset == preset;
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Sun,
                                preset.short_label(),
                                active,
                                theme.accent_blue,
                                preset.label(),
                            )
                            .clicked()
                            {
                                universal_canvas.solar_envelope_config.apply_glazing(preset);
                                universal_canvas.solar_overlay_visible = true;
                                actions.run_solar_envelope = true;
                            }
                        }
                    });

                    Self::ribbon_group(ui, theme, "Sub-Views", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::SlidersPanel,
                            "Shading",
                            false,
                            theme.accent_green,
                            "Tune shading strategy, WWR, SHGC, shading depth & sun hour",
                        )
                        .clicked()
                        {
                            next_layer = Some(SolarRibbonLayer::ShadingAndTuners);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::ChartBar,
                            "OTTV Chart",
                            false,
                            theme.accent_orange,
                            "Inspect N/E/S/W/Roof facade orientation OTTV chart",
                        )
                        .clicked()
                        {
                            next_layer = Some(SolarRibbonLayer::OrientationChart);
                        }
                    });

                    Self::ribbon_group(ui, theme, "SNI 6389 Scorecard", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 1.5;
                                    if let Some(ref rep) = rep_opt {
                                        let col = if rep.sni_6389_compliant {
                                            theme.accent_green
                                        } else {
                                            theme.accent_red
                                        };
                                        ui.label(
                                            RichText::new(format!(
                                                "OTTV {:.1}/{:.0} W/m² [{}]",
                                                rep.overall_ottv_w_m2,
                                                rep.config.ottv_limit_w_m2,
                                                if rep.sni_6389_compliant {
                                                    "PASS"
                                                } else {
                                                    "EXCEED"
                                                },
                                            ))
                                            .size(8.6)
                                            .strong()
                                            .color(col),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "RTTV {:.1} · Cool {:.0} kWh/m²",
                                                rep.rttv_roof_w_m2, rep.annual_cooling_kwh_m2,
                                            ))
                                            .size(8.1)
                                            .monospace()
                                            .color(theme.accent_blue),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "Peak {:.0}kW · Worst {}",
                                                rep.peak_solar_load_kw, rep.worst_orientation,
                                            ))
                                            .size(8.0)
                                            .monospace()
                                            .color(theme.text_muted),
                                        );
                                    } else {
                                        ui.label(
                                            RichText::new("No solar OTTV run yet")
                                                .size(8.8)
                                                .strong()
                                                .color(theme.text_primary),
                                        );
                                        ui.label(
                                            RichText::new("Click Evaluate or pick Glazing")
                                                .size(8.1)
                                                .color(theme.text_muted),
                                        );
                                    }
                                });
                            });
                    });
                }

                SolarRibbonLayer::ShadingAndTuners => {
                    self.solar_drawer_tab = 0;
                    let cfg = &mut universal_canvas.solar_envelope_config;
                    let mut changed = false;

                    Self::ribbon_group(ui, theme, "Shading Strategy", |ui| {
                        for strat in SolarShadingStrategy::ALL {
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Sun,
                                strat.short_label(),
                                cfg.shading_strategy == strat,
                                theme.accent_green,
                                strat.label(),
                            )
                            .clicked()
                            {
                                cfg.shading_strategy = strat;
                                changed = true;
                            }
                        }
                    });

                    Self::ribbon_group(ui, theme, "Envelope & Sun Time", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new("WWR:").size(8.1).color(theme.text_muted));
                                        changed |= ui
                                            .add(
                                                DragValue::new(&mut cfg.wwr_pct)
                                                    .range(10.0..=85.0)
                                                    .speed(1.0)
                                                    .suffix("%"),
                                            )
                                            .changed();
                                        ui.label(RichText::new("SHGC:").size(8.1).color(theme.text_muted));
                                        changed |= ui
                                            .add(
                                                DragValue::new(&mut cfg.shgc)
                                                    .range(0.18..=0.88)
                                                    .speed(0.01),
                                            )
                                            .changed();
                                        ui.label(RichText::new("Depth:").size(8.1).color(theme.text_muted));
                                        changed |= ui
                                            .add(
                                                DragValue::new(&mut cfg.shading_depth_m)
                                                    .range(0.0..=2.5)
                                                    .speed(0.05)
                                                    .suffix("m"),
                                            )
                                            .changed();
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new("Lim:").size(8.1).color(theme.text_muted));
                                        changed |= ui
                                            .add(
                                                DragValue::new(&mut cfg.ottv_limit_w_m2)
                                                    .range(20.0..=60.0)
                                                    .speed(1.0)
                                                    .suffix("W"),
                                            )
                                            .changed();
                                        ui.label(RichText::new("Mo:").size(8.1).color(theme.text_muted));
                                        changed |= ui
                                            .add(
                                                DragValue::new(&mut cfg.inspection_month)
                                                    .range(1..=12)
                                                    .speed(1.0),
                                            )
                                            .changed();
                                        ui.label(RichText::new("Hr:").size(8.1).color(theme.text_muted));
                                        changed |= ui
                                            .add(
                                                DragValue::new(&mut cfg.inspection_hour_local)
                                                    .range(6.0..=18.0)
                                                    .speed(0.25)
                                                    .suffix("h"),
                                            )
                                            .changed();
                                    });
                                });
                            });
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Cube3D,
                            if cfg.show_shadow_polygon {
                                "Shadows ON"
                            } else {
                                "Shadows"
                            },
                            cfg.show_shadow_polygon,
                            theme.accent_orange,
                            "Toggle 3D cast ground shadow polygons",
                        )
                        .clicked()
                        {
                            cfg.show_shadow_polygon = !cfg.show_shadow_polygon;
                            changed = true;
                        }
                    });

                    if changed {
                        universal_canvas.solar_overlay_visible = true;
                        actions.run_solar_envelope = true;
                    }
                }

                SolarRibbonLayer::OrientationChart => {
                    self.solar_drawer_tab = 1;
                    Self::ribbon_group(ui, theme, "OTTV Chart", |ui| {
                        if let Some(ref rep) = rep_opt {
                            let (plot_rect, _) =
                                ui.allocate_exact_size(Vec2::new(136.0, 46.0), egui::Sense::hover());
                            let painter = ui.painter_at(plot_rect);
                            painter.rect_filled(plot_rect, CornerRadius::same(5), theme.bg_card);
                            let count = rep.orientations.len().max(1);
                            let col_w = (plot_rect.width() - 12.0) / (count as f32);
                            let bar_area_h = (plot_rect.height() - 14.0).max(12.0);
                            let max_val = rep.config.ottv_limit_w_m2.max(55.0);
                            let lim_frac = (rep.config.ottv_limit_w_m2 / max_val).clamp(0.1, 1.0) as f32;
                            let lim_y = plot_rect.bottom() - 10.0 - bar_area_h * lim_frac;
                            painter.line_segment(
                                [
                                    Pos2::new(plot_rect.left() + 4.0, lim_y),
                                    Pos2::new(plot_rect.right() - 4.0, lim_y),
                                ],
                                Stroke::new(1.0, theme.accent_orange),
                            );
                            for (idx, ori) in rep.orientations.iter().enumerate() {
                                let frac = (ori.ottv_w_m2 / max_val).clamp(0.05, 1.0) as f32;
                                let bx = plot_rect.left() + 6.0 + (idx as f32) * col_w;
                                let bw = (col_w - 5.0).max(6.0);
                                let bh = bar_area_h * frac;
                                let by = plot_rect.bottom() - 10.0 - bh;
                                let bar_col = if ori.compliant {
                                    theme.accent_green
                                } else {
                                    theme.accent_red
                                };
                                painter.rect_filled(
                                    Rect::from_min_size(Pos2::new(bx, by), Vec2::new(bw, bh)),
                                    CornerRadius::same(2),
                                    bar_col,
                                );
                                painter.text(
                                    Pos2::new(bx + bw * 0.5, plot_rect.bottom() - 4.5),
                                    egui::Align2::CENTER_CENTER,
                                    truncate_ribbon_text(&ori.orientation, 3),
                                    egui::FontId::monospace(7.2),
                                    theme.text_secondary,
                                );
                            }
                        }
                    });

                    Self::ribbon_group(ui, theme, "Orientations", |ui| {
                        if let Some(ref rep) = rep_opt {
                            let sh_len = rep
                                .shadow_quads_3d
                                .first()
                                .map(|q| q.shadow_length_m)
                                .unwrap_or(0.0);
                            theme
                                .glass_subpill_frame(7, Margin::symmetric(7, 4))
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 1.5;
                                        ui.label(
                                            RichText::new("Sun & Shadow")
                                                .size(8.2)
                                                .strong()
                                                .color(theme.accent_orange),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "Alt {:.1}° · Az {:.1}°",
                                                rep.sun_altitude_deg, rep.sun_azimuth_deg
                                            ))
                                            .size(7.9)
                                            .monospace()
                                            .color(theme.text_primary),
                                        );
                                        ui.label(
                                            RichText::new(format!("Cast: {:.1} m", sh_len))
                                                .size(7.9)
                                                .monospace()
                                                .color(theme.text_muted),
                                        );
                                    });
                                });
                            for ori in &rep.orientations {
                                let bar_col = if ori.compliant {
                                    theme.accent_green
                                } else {
                                    theme.accent_red
                                };
                                theme
                                    .glass_subpill_frame(7, Margin::symmetric(7, 4))
                                    .show(ui, |ui| {
                                        ui.vertical(|ui| {
                                            ui.spacing_mut().item_spacing.y = 1.5;
                                            ui.label(
                                                RichText::new(&ori.orientation)
                                                    .size(8.2)
                                                    .strong()
                                                    .color(bar_col),
                                            );
                                            ui.label(
                                                RichText::new(format!("{:.1} W/m²", ori.ottv_w_m2))
                                                    .size(8.0)
                                                    .monospace()
                                                    .color(theme.text_primary),
                                            );
                                        });
                                    });
                            }
                        } else {
                            theme
                                .glass_subpill_frame(7, Margin::symmetric(8, 4))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new("Evaluate Solar OTTV to inspect orientations.")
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
            self.solar_ribbon_layer = n;
        }
    }

    // -------------------------------------------------------------------------
    // 6. Interior Daylight Autonomy, Glare & Room Finishes Ribbon Deck
    // -------------------------------------------------------------------------

    /// Renders Interior Daylight Autonomy (`sDA/ASE/DGP`), LEED v4.1 & Finishes Studio
    /// as a fixed-height (`106.0px`) multi-layer horizontal-slide Dynamic Island Ribbon Deck.
    pub(super) fn render_daylight_ribbon_deck(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        actions: &mut SpatialHudActions,
        cap_w: f32,
    ) {
        let deck_w = cap_w.max(165.0);
        let layer = self.daylight_ribbon_layer.clone();
        let hdr = Self::render_ribbon_deck_row_a_header(
            ui,
            theme,
            deck_w,
            layer.header_icon(),
            &layer.breadcrumb_title(),
            "Return to previous Daylight Studio layer or main Toolbox (Esc)",
            "Close Interior Daylight & Finishes Studio (Esc)",
            false,
        );
        let mut should_collapse = false;
        if matches!(
            handle_studio_header_nav(
                ui,
                &mut self.daylight_drawer_open,
                &mut self.daylight_ribbon_layer,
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

        let rep_opt = universal_canvas.last_daylight_report.clone();
        let mut next_layer: Option<DaylightRibbonLayer> = None;

        Self::render_ribbon_tray_frame(
            ui,
            theme,
            deck_w,
            106.0,
            ("layer2_daylight_ribbon", &layer),
            |ui| match &layer {
                DaylightRibbonLayer::Root => {
                    self.daylight_drawer_tab = 0;
                    Self::ribbon_group(ui, theme, "Actions", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Recycle,
                            "Evaluate",
                            false,
                            theme.accent_green,
                            "Compute floor-plate sDA 300/50%, ASE, DGP, LEED v4.1 & Room Finishes",
                        )
                        .clicked()
                        {
                            universal_canvas.daylight_overlay_visible = true;
                            actions.run_daylight_interior = true;
                        }
                        let ov_on = universal_canvas.daylight_overlay_visible;
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Cube3D,
                            if ov_on { "3D Lux ON" } else { "3D Lux" },
                            ov_on,
                            theme.accent_green,
                            "Toggle 3D Pure WebGPU Interior Work-Plane Lux Heatmap",
                        )
                        .clicked()
                        {
                            actions.toggle_daylight_3d = true;
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Document,
                            ".ifcx",
                            false,
                            theme.accent_blue,
                            "Export eigengraph::design::daylight_interior IFCX (.ifcx)",
                        )
                        .clicked()
                        {
                            actions.export_daylight_ifcx = true;
                        }
                    });

                    Self::ribbon_group(ui, theme, "Finish Palette", |ui| {
                        for pal in InteriorFinishPalette::ALL {
                            let active = universal_canvas.daylight_config.finish_palette == pal;
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Palette,
                                pal.short_label(),
                                active,
                                theme.accent_blue,
                                pal.label(),
                            )
                            .clicked()
                            {
                                universal_canvas.daylight_config.finish_palette = pal;
                                universal_canvas.daylight_overlay_visible = true;
                                actions.run_daylight_interior = true;
                            }
                        }
                    });

                    Self::ribbon_group(ui, theme, "Sub-Views", |ui| {
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::SlidersPanel,
                            "Optics",
                            false,
                            theme.accent_green,
                            "Tune space typology, VLT, shading transmittance, WWR & work-plane",
                        )
                        .clicked()
                        {
                            next_layer = Some(DaylightRibbonLayer::OpticalAndPlane);
                        }
                        if Self::ribbon_tool_tile(
                            ui,
                            theme,
                            AppIcon::Grid,
                            "Lux & BOQ",
                            false,
                            theme.accent_orange,
                            "Inspect 2D work-plane lux heatmap & room finish/FF&E BOQ",
                        )
                        .clicked()
                        {
                            next_layer = Some(DaylightRibbonLayer::LuxGridAndRooms);
                        }
                    });

                    Self::ribbon_group(ui, theme, "EN 17037 / LEED", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 1.5;
                                    if let Some(ref rep) = rep_opt {
                                        let col = if rep.en_17037_compliant {
                                            theme.accent_green
                                        } else {
                                            theme.accent_orange
                                        };
                                        ui.label(
                                            RichText::new(format!(
                                                "sDA {:.0}% · ASE {:.0}% [{}]",
                                                rep.sda_300_50_pct,
                                                rep.ase_1000_250_pct,
                                                if rep.en_17037_compliant {
                                                    "PASS"
                                                } else {
                                                    "REVIEW"
                                                },
                                            ))
                                            .size(8.6)
                                            .strong()
                                            .color(col),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "LEED +{}pt · Mean {:.0}lx · DGP {:.2}",
                                                rep.leed_v41_credits,
                                                rep.mean_lux,
                                                rep.peak_dgp_glare,
                                            ))
                                            .size(8.1)
                                            .monospace()
                                            .color(theme.accent_blue),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "Dim Save {:.0}% · Fin+FFE ${:.0}k",
                                                rep.lighting_energy_savings_pct,
                                                (rep.total_finish_usd + rep.total_ffe_usd) / 1000.0,
                                            ))
                                            .size(8.0)
                                            .monospace()
                                            .color(theme.text_muted),
                                        );
                                    } else {
                                        ui.label(
                                            RichText::new("No daylight run yet")
                                                .size(8.8)
                                                .strong()
                                                .color(theme.text_primary),
                                        );
                                        ui.label(
                                            RichText::new("Click Evaluate or pick Finish Palette")
                                                .size(8.1)
                                                .color(theme.text_muted),
                                        );
                                    }
                                });
                            });
                    });
                }

                DaylightRibbonLayer::OpticalAndPlane => {
                    self.daylight_drawer_tab = 0;
                    let cfg = &mut universal_canvas.daylight_config;
                    let mut changed = false;

                    Self::ribbon_group(ui, theme, "Space Typology", |ui| {
                        for typ in InteriorSpaceTypology::ALL {
                            if Self::ribbon_tool_tile(
                                ui,
                                theme,
                                AppIcon::Building,
                                typ.short_label(),
                                cfg.space_typology == typ,
                                theme.accent_green,
                                typ.label(),
                            )
                            .clicked()
                            {
                                cfg.space_typology = typ;
                                changed = true;
                            }
                        }
                    });

                    Self::ribbon_group(ui, theme, "Optics & Grid", |ui| {
                        theme
                            .glass_subpill_frame(7, Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new("VLT:").size(8.1).color(theme.text_muted));
                                        changed |= ui
                                            .add(
                                                DragValue::new(&mut cfg.visible_transmittance_vlt)
                                                    .range(0.20..=0.88)
                                                    .speed(0.01),
                                            )
                                            .changed();
                                        ui.label(RichText::new("ShadeT:").size(8.1).color(theme.text_muted));
                                        changed |= ui
                                            .add(
                                                DragValue::new(&mut cfg.shading_transmittance)
                                                    .range(0.30..=1.0)
                                                    .speed(0.01),
                                            )
                                            .changed();
                                        ui.label(RichText::new("WWR:").size(8.1).color(theme.text_muted));
                                        changed |= ui
                                            .add(
                                                DragValue::new(&mut cfg.wwr_pct)
                                                    .range(10.0..=85.0)
                                                    .speed(1.0)
                                                    .suffix("%"),
                                            )
                                            .changed();
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new("Story:").size(8.1).color(theme.text_muted));
                                        changed |= ui
                                            .add(
                                                DragValue::new(&mut cfg.active_story_index)
                                                    .range(0..=30)
                                                    .speed(1.0),
                                            )
                                            .changed();
                                        ui.label(RichText::new("Plane:").size(8.1).color(theme.text_muted));
                                        changed |= ui
                                            .add(
                                                DragValue::new(&mut cfg.work_plane_height_m)
                                                    .range(0.60..=1.10)
                                                    .speed(0.05)
                                                    .suffix("m"),
                                            )
                                            .changed();
                                        ui.label(RichText::new("Grid:").size(8.1).color(theme.text_muted));
                                        changed |= ui
                                            .add(
                                                DragValue::new(&mut cfg.grid_nx)
                                                    .range(4..=24)
                                                    .speed(1.0),
                                            )
                                            .changed();
                                        changed |= ui
                                            .add(
                                                DragValue::new(&mut cfg.grid_ny)
                                                    .range(4..=24)
                                                    .speed(1.0),
                                            )
                                            .changed();
                                    });
                                });
                            });
                    });

                    if changed {
                        universal_canvas.daylight_overlay_visible = true;
                        actions.run_daylight_interior = true;
                    }
                }

                DaylightRibbonLayer::LuxGridAndRooms => {
                    self.daylight_drawer_tab = 1;
                    Self::ribbon_group(ui, theme, "Lux Heatmap", |ui| {
                        if let Some(ref rep) = rep_opt {
                            let (plot_rect, _) =
                                ui.allocate_exact_size(Vec2::new(112.0, 46.0), egui::Sense::hover());
                            let painter = ui.painter_at(plot_rect);
                            painter.rect_filled(plot_rect, CornerRadius::same(5), theme.bg_card);
                            let nx = rep.config.grid_nx.max(1) as f32;
                            let ny = rep.config.grid_ny.max(1) as f32;
                            let pad_r = plot_rect.shrink(4.0);
                            let cw = pad_r.width() / nx;
                            let ch = pad_r.height() / ny;
                            for cell in &rep.cells_3d {
                                let rx = pad_r.left() + (cell.ix as f32) * cw;
                                let ry = pad_r.bottom() - ((cell.iy as f32) + 1.0) * ch;
                                let c = cell.color_rgba;
                                let col = Color32::from_rgba_unmultiplied(
                                    (c[0].clamp(0.0, 1.0) * 255.0) as u8,
                                    (c[1].clamp(0.0, 1.0) * 255.0) as u8,
                                    (c[2].clamp(0.0, 1.0) * 255.0) as u8,
                                    215,
                                );
                                painter.rect_filled(
                                    Rect::from_min_size(
                                        Pos2::new(rx + 0.5, ry + 0.5),
                                        Vec2::new((cw - 1.0).max(2.0), (ch - 1.0).max(2.0)),
                                    ),
                                    CornerRadius::same(1),
                                    col,
                                );
                            }
                            theme
                                .glass_subpill_frame(7, Margin::symmetric(7, 4))
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 1.5;
                                        ui.label(
                                            RichText::new(format!(
                                                "UDI {:.0}% · DF {:.1}%",
                                                rep.udi_300_3000_pct, rep.mean_daylight_factor_pct
                                            ))
                                            .size(8.2)
                                            .strong()
                                            .color(theme.accent_green),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "Fin ${:.0}k · FFE ${:.0}k",
                                                rep.total_finish_usd / 1000.0,
                                                rep.total_ffe_usd / 1000.0,
                                            ))
                                            .size(8.0)
                                            .monospace()
                                            .color(theme.accent_blue),
                                        );
                                    });
                                });
                        }
                    });

                    Self::ribbon_group(ui, theme, "Room Finish BOQ", |ui| {
                        if let Some(ref rep) = rep_opt {
                            for rm in &rep.rooms {
                                let ok = rm.achieved_lux >= rm.target_lux * 0.85;
                                theme
                                    .glass_subpill_frame(7, Margin::symmetric(7, 4))
                                    .show(ui, |ui| {
                                        ui.vertical(|ui| {
                                            ui.spacing_mut().item_spacing.y = 1.5;
                                            ui.label(
                                                RichText::new(truncate_ribbon_text(&rm.zone_name, 14))
                                                    .size(8.2)
                                                    .strong()
                                                    .color(if ok {
                                                        theme.accent_green
                                                    } else {
                                                        theme.accent_orange
                                                    }),
                                            );
                                            ui.label(
                                                RichText::new(format!(
                                                    "{:.0}m² · {:.0}/{:.0} lx",
                                                    rm.floor_area_m2, rm.achieved_lux, rm.target_lux
                                                ))
                                                .size(7.9)
                                                .monospace()
                                                .color(theme.text_primary),
                                            );
                                            ui.label(
                                                RichText::new(format!(
                                                    "BOQ ${:.0}k",
                                                    (rm.finish_cost_usd + rm.ffe_cost_usd) / 1000.0
                                                ))
                                                .size(7.9)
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
                                        RichText::new("Evaluate Daylight to render lux grid & BOQ.")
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
            self.daylight_ribbon_layer = n;
        }
    }
}
