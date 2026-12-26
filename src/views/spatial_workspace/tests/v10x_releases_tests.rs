use super::*;

    #[test]
    fn test_v1000_milestone_release_version_bump_and_capabilities() {
        assert_eq!(env!("CARGO_PKG_VERSION"), "1.0.7");
        assert!(include_str!("../../../../index.html").contains("v1.0.7"));
        assert!(include_str!("../../../../sw.js").contains("eigengraph-pwa-v1.0.7-cf1"));
        assert!(crate::views::settings::ENGINEERING_MATH_CATALOG
            .iter()
            .any(|s| s.category_badge == "v1.0.0 Release"
                && s.title.contains("Fluid BIM Stage 1")));
        assert!(include_str!("../../../../README.md").contains("v1.0.7"));
        let ifcx_earth = include_str!("../../../../docs/CHANGELOG.md");
        assert!(ifcx_earth.contains("v1.0.7"));
        assert!(ifcx_earth.contains("Phase 100"));
        assert!(ifcx_earth.contains("Fluid BIM"));
    }

    #[test]
    fn test_v1010_milestone_release_version_bump_and_capabilities() {
        assert_eq!(env!("CARGO_PKG_VERSION"), "1.0.7");
        assert!(include_str!("../../../../index.html").contains("v1.0.7"));
        assert!(include_str!("../../../../sw.js").contains("eigengraph-pwa-v1.0.7-cf1"));
        assert!(crate::views::settings::ENGINEERING_MATH_CATALOG
            .iter()
            .any(|s| s.category_badge == "v1.0.1 Release"
                && s.title.contains("Fluid BIM Stage 2")));
        assert!(include_str!("../../../../README.md").contains("v1.0.7"));
        let ifcx_earth = include_str!("../../../../docs/CHANGELOG.md");
        assert!(ifcx_earth.contains("v1.0.7"));
        assert!(ifcx_earth.contains("Phase 101"));
    }

    #[test]
    fn test_v1020_milestone_release_version_bump_and_capabilities() {
        assert_eq!(env!("CARGO_PKG_VERSION"), "1.0.7");
        assert!(include_str!("../../../../index.html").contains("v1.0.7"));
        assert!(include_str!("../../../../sw.js").contains("eigengraph-pwa-v1.0.7-cf1"));
        assert!(crate::views::settings::ENGINEERING_MATH_CATALOG
            .iter()
            .any(|s| s.category_badge == "v1.0.2 Release"
                && s.title.contains("Fluid BIM Stage 3")));
        assert!(include_str!("../../../../README.md").contains("v1.0.7"));
        let ifcx_earth = include_str!("../../../../docs/CHANGELOG.md");
        assert!(ifcx_earth.contains("v1.0.7"));
        assert!(ifcx_earth.contains("Phase 102"));
    }

    #[test]
    fn test_v103_updates02_03_delta_undo_numeric_stroke_and_fluid_ui() {
        use crate::core::{
            AutoFrameSpec, BimCommand, BimCommandBus, BimProject, FluidAuthoringState,
            FluidDrawMode, FluidInfoViewMode, NumericStrokeInput, StructuralSystemKind,
        };

        // 1. Interleaved Snapshot + Delta LIFO undo/redo on BimCommandBus + atomic Auto-Frame delta
        let mut bus = BimCommandBus::from_project(BimProject::empty());
        let base_cols = bus.project.columns.len();
        let poly = [
            crate::core::geom::P2(0.0, 0.0),
            crate::core::geom::P2(14_000.0, 0.0),
            crate::core::geom::P2(14_000.0, 10_000.0),
            crate::core::geom::P2(0.0, 10_000.0),
        ];
        let spec = AutoFrameSpec {
            system: StructuralSystemKind::RcMomentFrame,
            stories: 3,
            target_bay_mm: 7_000.0,
            ..AutoFrameSpec::default()
        };
        let prev = bus.commit_auto_frame_delta(&poly, &spec);
        assert!(prev.estimated_columns > 0);
        assert_eq!(bus.delta_history.undo_len(), 1);
        assert_eq!(bus.project.columns.len(), base_cols + prev.estimated_columns);

        // Execute a snapshot command on top of the delta transaction
        let lvl = bus.project.levels[0].id;
        bus.execute(BimCommand::AddColumn {
            base_level_id: lvl,
            top_level_id: lvl,
            pos: crate::core::geom::P2(3_000.0, 3_000.0),
            width_mm: 400.0,
            depth_mm: 400.0,
            is_round: false,
            profile_name: "K400x400".to_string(),
        })
        .unwrap();
        assert_eq!(bus.project.columns.len(), base_cols + prev.estimated_columns + 1);
        assert_eq!(bus.total_undo_len(), 2);

        // Undo #1 reverts the snapshot column only
        let u1 = bus.undo().unwrap();
        assert!(u1.contains("Undo"));
        assert_eq!(bus.project.columns.len(), base_cols + prev.estimated_columns);

        // Undo #2 reverts the ENTIRE 3-story Auto-Frame delta in one step
        let u2 = bus.undo().unwrap();
        assert!(u2.contains("[Δ]"));
        assert_eq!(bus.project.columns.len(), base_cols);

        // Redo brings back Auto-Frame then snapshot column in exact LIFO order
        let r1 = bus.redo().unwrap();
        assert!(r1.contains("[Δ]"));
        assert_eq!(bus.project.columns.len(), base_cols + prev.estimated_columns);
        let _r2 = bus.redo().unwrap();
        assert_eq!(bus.project.columns.len(), base_cols + prev.estimated_columns + 1);

        // 2. Mid-stroke numeric entry parser & constraint solver
        let mut num = NumericStrokeInput::default();
        for ch in "6.5@30".chars() {
            num.push_char(ch);
        }
        assert!(num.format_hint().unwrap().contains("6.5@30"));
        let locked = num.parse_and_lock().unwrap();
        assert!(locked.contains("L=6.50m") && locked.contains("30.0"));
        let pt = num.apply_constraint(
            crate::core::geom::P2(0.0, 0.0),
            crate::core::geom::P2(1000.0, 0.0),
        );
        assert!((pt.0 - 6500.0 * 30.0_f64.to_radians().cos()).abs() < 1e-3);
        assert!((pt.1 - 6500.0 * 30.0_f64.to_radians().sin()).abs() < 1e-3);

        num.clear();
        for ch in "R12".chars() {
            num.push_char(ch);
        }
        assert_eq!(num.parse_and_lock().unwrap(), "R=12.00m");
        assert_eq!(num.locked_radius_mm, Some(12_000.0));

        num.clear();
        for ch in "9999".chars() {
            num.push_char(ch);
        }
        assert!(num.parse_and_lock().is_err());

        // 3. Fluid BIM mode & Info View cycling + slash commands registered
        let mut fa = FluidAuthoringState::default();
        let mut modes = Vec::new();
        for _ in 0..FluidDrawMode::ALL.len() {
            modes.push(fa.draw_mode);
            fa.cycle_draw_mode();
        }
        assert_eq!(modes.len(), 6);
        assert_eq!(fa.draw_mode, FluidDrawMode::Straight);
        for _ in 0..FluidInfoViewMode::ALL.len() {
            fa.cycle_info_view_mode();
        }
        assert_eq!(fa.info_view_mode, FluidInfoViewMode::Off);
        for cmd in ["/profile", "/infoview", "/autoframe", "/walkthrough", "/fluid", "/stair"] {
            assert!(
                SLASH_COMMANDS.iter().any(|s| s.cmd == cmd),
                "Missing slash command {cmd}"
            );
        }

        // 4. WorkspaceProfile Row B filtering counts
        assert!(WorkspaceProfile::CoreStructural.show_force_diagrams());
        assert!(!WorkspaceProfile::CoreStructural.show_modeling_specialists());
        assert!(!WorkspaceProfile::CoreStructural.show_life_safety());
        assert_eq!(WorkspaceProfile::CoreStructural.hidden_row_b_groups(RibbonCategoryTab::Modeling), 2);
        assert_eq!(WorkspaceProfile::CoreStructural.hidden_row_b_groups(RibbonCategoryTab::Safety), 1);
        assert_eq!(WorkspaceProfile::FullAecSuite.hidden_row_b_groups(RibbonCategoryTab::Modeling), 0);
        assert_eq!(WorkspaceProfile::FullAecSuite.hidden_row_b_groups(RibbonCategoryTab::Safety), 0);
    }

    #[test]
    fn test_v103_update05_ftue_launchpad_responsive_zero_overflow() {
        assert!(SLASH_COMMANDS.iter().any(|s| s.cmd == "/launchpad"));
        assert!(SLASH_COMMANDS.iter().any(|s| s.cmd == "/template"));

        let theme = MacTheme::for_mode(crate::theme::ThemeMode::EngineeringLight);
        let mut build = crate::views::build::BuildView::default();
        let mut ai = crate::views::ai_assistant::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        for (win_w, win_h) in [(1280.0_f32, 800.0_f32), (768.0, 900.0), (390.0, 844.0)] {
            let ctx = egui::Context::default();
            let mut sp = SpatialWorkspaceState::default();
            let mut canvas = UniversalCanvasState::default();
            sp.launchpad.open = true;
            sp.mobile_deck_pinned = true;
            assert_eq!(
                sp.active_focus_layer_info(false).map(|(t, _)| t),
                Some("Welcome")
            );
            assert!(sp.is_dynamic_island_expanded(&ctx));
            for _ in 0..3 {
                let raw = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        egui::Pos2::ZERO,
                        Vec2::new(win_w, win_h),
                    )),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(raw, |ui| {
                    let _ = sp.render_hud_overlays(
                        ui.ctx(),
                        &theme,
                        &mut canvas,
                        &mut build,
                        &mut ai,
                        &members,
                        &projects,
                        &mut db_components,
                    );
                });
                out.textures_delta.clear();
                // Existing docked Dynamic Island HUD rect invariant remains strictly preserved
                assert_eq!(sp.hud_rects.len(), 1);
                let r = sp.hud_rects[0];
                assert!(
                    r.left() >= -1.0 && r.right() <= win_w + 1.0,
                    "Embedded Launchpad overflowed {win_w}x{win_h}: {r:?}"
                );
            }
            // Also verify checklist pill renders cleanly across all 3 viewports
            sp.launchpad.open = false;
            sp.launchpad.checklist.start_quickstart();
            let raw = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    egui::Pos2::ZERO,
                    Vec2::new(win_w, win_h),
                )),
                ..Default::default()
            };
            let mut out = ctx.run_ui(raw, |ui| {
                let _ = sp.render_hud_overlays(
                    ui.ctx(),
                    &theme,
                    &mut canvas,
                    &mut build,
                    &mut ai,
                    &members,
                    &projects,
                    &mut db_components,
                );
            });
            out.textures_delta.clear();
            assert_eq!(sp.hud_rects.len(), 1);
        }
    }

    #[test]
    fn test_v103_update06_crash_recovery_banner_and_vault_commands() {
        for cmd in ["/vault-health", "/checkpoints", "/restore-slot", "/save-direct"] {
            assert!(
                SLASH_COMMANDS.iter().any(|s| s.cmd == cmd),
                "Missing slash command {cmd}"
            );
        }
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::EngineeringLight);
        let mut build = crate::views::build::BuildView::default();
        let mut ai = crate::views::ai_assistant::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        for (win_w, win_h) in [(1280.0_f32, 800.0_f32), (768.0, 900.0), (390.0, 844.0)] {
            let ctx = egui::Context::default();
            let mut sp = SpatialWorkspaceState::default();
            let mut canvas = UniversalCanvasState::default();
            sp.vault_recovery.push_checkpoint(
                "Crash Test Tower",
                "Autosave",
                128,
                r#"{"project":"Crash Test Tower"}"#,
                false,
            );
            sp.vault_recovery.detect_unclean_session_on_startup();
            assert!(sp.vault_recovery.pending_crash_recovery.is_some());
            let raw = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    egui::Pos2::ZERO,
                    Vec2::new(win_w, win_h),
                )),
                ..Default::default()
            };
            let mut out = ctx.run_ui(raw, |ui| {
                let _ = sp.render_hud_overlays(
                    ui.ctx(),
                    &theme,
                    &mut canvas,
                    &mut build,
                    &mut ai,
                    &members,
                    &projects,
                    &mut db_components,
                );
            });
            out.textures_delta.clear();
            assert_eq!(sp.hud_rects.len(), 1);
        }
    }

    #[test]
    fn test_v103_update07_gpu_resilience_commands_and_index_diag() {
        for cmd in ["/gpu-diag", "/gpu-tier", "/gpu-recover"] {
            assert!(
                SLASH_COMMANDS.iter().any(|s| s.cmd == cmd),
                "Missing slash command {cmd}"
            );
        }
        let html = include_str!("../../../../index.html");
        assert!(html.contains("eg-webgpu-diag-card"));
        assert!(html.contains("Copy Diagnostic Report"));
        assert!(html.contains("Safari 26+"));
    }

    #[test]
    fn test_v103_update08_title_block_stamps_all_ded_sheets_with_zero_raster() {
        for cmd in ["/titleblock", "/titleblock-set", "/titleblock-rev"] {
            assert!(
                SLASH_COMMANDS.iter().any(|s| s.cmd == cmd),
                "Missing slash command {cmd}"
            );
        }
        let mut tb = crate::core::TitleBlockProfile::default();
        tb.apply_kv_updates(
            "firm=Garuda Civil Lab; proj=GCL-2026-42; client=PT Infra; eor=Ir. Adi; license=SKA-Utama-9988; checker=Ir. Maya",
        )
        .unwrap();
        tb.set_logo_svg(r##"<svg viewBox="0 0 100 100"><polygon points="50,8 92,90 8,90" fill="#0f766e"/></svg>"##)
            .unwrap();
        tb.push_revision("Rev B", "Issued for Permit", "Ir. Adi");

        let mut cfg = crate::core::DedPlanConfig::default();
        cfg.title_block = Some(tb);
        let proj = crate::core::build_starter_template(
            crate::core::StarterTemplateId::MidRiseOffice6Story,
        );
        let (sheets, _) = crate::core::build_all_ded_sheets(&proj, &cfg, None);
        assert_eq!(sheets.len(), 6);
        for sh in &sheets {
            assert!(sh.svg_content.contains("GARUDA CIVIL LAB"), "{} missing firm", sh.sheet_code);
            assert!(sh.svg_content.contains("SKA-Utama-9988"), "{} missing license", sh.sheet_code);
            assert!(sh.svg_content.contains("GCL-2026-42"), "{} missing project no", sh.sheet_code);
            assert!(sh.svg_content.contains("Rev B"), "{} missing revision", sh.sheet_code);
            assert!(!sh.svg_content.to_ascii_lowercase().contains("<image"), "{} contains raster!", sh.sheet_code);
        }
    }

    #[test]
    fn test_v103_update09_sheet_previewer_and_tabular_commands() {
        for cmd in ["/preview-sheet", "/export-boq", "/export-members", "/export-bcf"] {
            assert!(
                SLASH_COMMANDS.iter().any(|s| s.cmd == cmd),
                "Missing slash command {cmd}"
            );
        }
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::EngineeringLight);
        let mut build = crate::views::build::BuildView::default();
        build.bim_bus = crate::core::BimCommandBus::from_project(
            crate::core::build_starter_template(
                crate::core::StarterTemplateId::MidRiseOffice6Story,
            ),
        );
        let mut ai = crate::views::ai_assistant::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        for (win_w, win_h) in [(1280.0_f32, 800.0_f32), (768.0, 900.0), (390.0, 844.0)] {
            let ctx = egui::Context::default();
            let mut sp = SpatialWorkspaceState::default();
            let mut canvas = UniversalCanvasState::default();
            sp.sheet_preview.open = true;
            sp.sheet_preview.active_sheet_idx = 1;
            let raw = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    egui::Pos2::ZERO,
                    Vec2::new(win_w, win_h),
                )),
                ..Default::default()
            };
            let mut out = ctx.run_ui(raw, |ui| {
                let _ = sp.render_hud_overlays(
                    ui.ctx(),
                    &theme,
                    &mut canvas,
                    &mut build,
                    &mut ai,
                    &members,
                    &projects,
                    &mut db_components,
                );
            });
            out.textures_delta.clear();
            assert_eq!(sp.sheet_preview.cached_sheets.len(), 6);
            assert_eq!(sp.hud_rects.len(), 1);
        }
    }

    #[test]
    fn test_v1030_milestone_release_version_bump_and_capabilities() {
        assert_eq!(env!("CARGO_PKG_VERSION"), "1.0.7");
        assert!(include_str!("../../../../index.html").contains("v1.0.7"));
        assert!(include_str!("../../../../sw.js").contains("eigengraph-pwa-v1.0.7-cf1"));
        assert!(crate::views::settings::ENGINEERING_MATH_CATALOG
            .iter()
            .any(|s| s.category_badge == "v1.0.3 Release"
                && s.title.contains("A3 Previewer")));
        assert!(include_str!("../../../../README.md").contains("v1.0.7"));
        let ifcx_earth = include_str!("../../../../docs/CHANGELOG.md");
        assert!(ifcx_earth.contains("v1.0.7"));
        assert!(ifcx_earth.contains("Phase 103"));
    }

    #[test]
    fn test_v103_update01_workspace_profiles_and_responsive_ribbon() {
        let mut spatial = SpatialWorkspaceState::default();
        assert_eq!(spatial.workspace_profile, WorkspaceProfile::CoreStructural);
        assert_eq!(spatial.workspace_profile.visible_tabs().len(), 4);
        assert_eq!(WorkspaceProfile::ArchitectAndUrban.visible_tabs().len(), 5);
        assert_eq!(WorkspaceProfile::ResilienceAndResearch.visible_tabs().len(), 5);
        assert_eq!(WorkspaceProfile::FullAecSuite.visible_tabs().len(), 11);
        assert!(SLASH_COMMANDS.iter().any(|s| s.cmd == "/profile"));

        // Cycling visits all 4 profiles and returns to CoreStructural
        let mut visited = Vec::new();
        let mut p = WorkspaceProfile::CoreStructural;
        for _ in 0..4 {
            visited.push(p);
            p = p.next();
        }
        assert_eq!(visited, WorkspaceProfile::ALL.to_vec());
        assert_eq!(p, WorkspaceProfile::CoreStructural);

        // Switching profile moves hidden active_ribbon_tab to profile default
        spatial.active_ribbon_tab = RibbonCategoryTab::Industrialization;
        spatial.set_workspace_profile(WorkspaceProfile::ArchitectAndUrban);
        assert_eq!(spatial.active_ribbon_tab, RibbonCategoryTab::Planning);
        spatial.set_workspace_profile(WorkspaceProfile::ResilienceAndResearch);
        assert_eq!(spatial.active_ribbon_tab, RibbonCategoryTab::Safety);
        assert_eq!(WorkspaceProfile::from_key("res"), Some(WorkspaceProfile::ResilienceAndResearch));
        assert_eq!(WorkspaceProfile::from_key("full"), Some(WorkspaceProfile::FullAecSuite));
        assert_eq!(WorkspaceProfile::from_key("unknown"), None);

        // Serde round-trip check
        let json = serde_json::to_string(&WorkspaceProfile::ResilienceAndResearch).unwrap();
        let back: WorkspaceProfile = serde_json::from_str(&json).unwrap();
        assert_eq!(back, WorkspaceProfile::ResilienceAndResearch);

        // Responsive zero-overflow render check across Desktop, Tablet, and Mobile widths
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::EngineeringLight);
        let mut build = crate::views::build::BuildView::default();
        build.bim_bus =
            crate::core::BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        let mut ai = crate::views::ai_assistant::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        for profile in WorkspaceProfile::ALL {
            for (win_w, win_h) in [(1280.0_f32, 800.0_f32), (768.0, 900.0), (390.0, 844.0)] {
                let ctx = egui::Context::default();
                let mut sp = SpatialWorkspaceState::default();
                let mut canvas = UniversalCanvasState::default();
                sp.set_workspace_profile(profile);
                sp.mobile_deck_pinned = true;
                for _ in 0..3 {
                    let raw = egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(
                            egui::Pos2::ZERO,
                            Vec2::new(win_w, win_h),
                        )),
                        ..Default::default()
                    };
                    let mut out = ctx.run_ui(raw, |ui| {
                        let _ = sp.render_hud_overlays(
                            ui.ctx(),
                            &theme,
                            &mut canvas,
                            &mut build,
                            &mut ai,
                            &members,
                            &projects,
                            &mut db_components,
                        );
                    });
                    out.textures_delta.clear();
                    assert_eq!(sp.hud_rects.len(), 1);
                    let r = sp.hud_rects[0];
                    assert!(
                        r.left() >= -1.0 && r.right() <= win_w + 1.0,
                        "WorkspaceProfile {} overflowed {win_w}: {r:?}",
                        profile.label()
                    );
                }
            }
        }
    }

    #[test]
    fn test_v104_update02_workspace_profile_native_ribbon_deck() {
        // Ensure the detached floating popover Area is completely removed.
        let ribbon_src = include_str!("../ribbon_ui.rs");
        assert!(
            !ribbon_src.contains("workspace_profile_picker_popover"),
            "WorkspaceProfile must not render a detached egui::Area popover"
        );

        let mut spatial = SpatialWorkspaceState::default();
        assert!(!spatial.workspace_profile_picker_open);
        spatial.toggle_exclusive_drawer("workspace_profile");
        assert!(spatial.workspace_profile_picker_open);
        let check_ctx = egui::Context::default();
        assert!(spatial.is_dynamic_island_expanded(&check_ctx));
        assert_eq!(
            spatial.active_focus_layer_info(false),
            Some(("Workspace Profile", crate::icons::AppIcon::SlidersPanel))
        );
        assert!(spatial.is_active_focus_ribbon_deck(false));
        // Slash mode always takes precedence over Layer-2 Workspace Profile deck.
        assert!(!spatial.is_active_focus_ribbon_deck(true));
        assert_eq!(
            spatial.active_focus_layer_info(true),
            Some(("Slash Commands", crate::icons::AppIcon::Search))
        );

        // Switching exclusive drawer closes Workspace Profile cleanly.
        spatial.toggle_exclusive_drawer("launchpad");
        assert!(!spatial.workspace_profile_picker_open);
        assert!(spatial.launchpad.open);
        spatial.toggle_exclusive_drawer("workspace_profile");
        assert!(spatial.workspace_profile_picker_open);
        assert!(!spatial.launchpad.open);

        // Esc / Back unwinds cleanly to Layer-1 Toolbox.
        spatial.close_focus_layer_return_to_ribbon();
        assert!(!spatial.workspace_profile_picker_open);

        // Single unified Dynamic Island (hud_rects.len() == 1) & zero overflow across viewports.
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::EngineeringLight);
        let mut build = crate::views::build::BuildView::default();
        build.bim_bus =
            crate::core::BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        let mut ai = crate::views::ai_assistant::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        for profile in WorkspaceProfile::ALL {
            for (win_w, win_h) in [(1280.0_f32, 800.0_f32), (768.0, 900.0), (390.0, 844.0)] {
                let ctx = egui::Context::default();
                let mut sp = SpatialWorkspaceState::default();
                let mut canvas = UniversalCanvasState::default();
                sp.set_workspace_profile(profile);
                sp.toggle_exclusive_drawer("workspace_profile");
                for _ in 0..3 {
                    let raw = egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(
                            egui::Pos2::ZERO,
                            Vec2::new(win_w, win_h),
                        )),
                        ..Default::default()
                    };
                    let mut out = ctx.run_ui(raw, |ui| {
                        let _ = sp.render_hud_overlays(
                            ui.ctx(),
                            &theme,
                            &mut canvas,
                            &mut build,
                            &mut ai,
                            &members,
                            &projects,
                            &mut db_components,
                        );
                    });
                    out.textures_delta.clear();
                    assert_eq!(
                        sp.hud_rects.len(),
                        1,
                        "Expected single Dynamic Island rect for WorkspaceProfile deck ({} on {win_w}x{win_h})",
                        profile.label()
                    );
                    let r = sp.hud_rects[0];
                    assert!(
                        r.left() >= -1.0 && r.right() <= win_w + 1.0,
                        "WorkspaceProfile Ribbon Deck ({}) overflowed {win_w}x{win_h}: {r:?}",
                        profile.label()
                    );
                }
            }
        }
    }

    #[test]
    fn test_v104_update03_zero_detached_areas_sheet_preview_and_recovery() {
        // Zero detached egui::Area pop-ups remain in Spatial Workspace overlays.
        for (name, src) in [
            ("launchpad_ui.rs", include_str!("../launchpad_ui.rs")),
            ("sheet_preview_ui.rs", include_str!("../sheet_preview_ui.rs")),
            ("ribbon_ui.rs", include_str!("../ribbon_ui.rs")),
        ] {
            assert!(
                !src.contains("egui::Area::new"),
                "{name} must not render a detached egui::Area pop-up"
            );
        }
        assert!(
            !include_str!("../launchpad_ui.rs").contains("eigengraph_crash_recovery_banner")
        );
        assert!(
            !include_str!("../sheet_preview_ui.rs").contains("eigengraph_a3_sheet_previewer")
        );

        let mut sp_state = SpatialWorkspaceState::default();
        sp_state.toggle_exclusive_drawer("sheet_preview");
        assert!(sp_state.sheet_preview.open);
        assert!(sp_state.is_dynamic_island_expanded(&egui::Context::default()));
        assert_eq!(
            sp_state.active_focus_layer_info(false),
            Some(("A3 Sheet Preview", crate::icons::AppIcon::Document))
        );
        assert!(!sp_state.is_active_focus_ribbon_deck(false));
        assert_eq!(
            sp_state.active_focus_layer_info(true),
            Some(("Slash Commands", crate::icons::AppIcon::Search))
        );
        sp_state.toggle_exclusive_drawer("launchpad");
        assert!(!sp_state.sheet_preview.open);
        assert!(sp_state.launchpad.open);
        sp_state.toggle_exclusive_drawer("sheet_preview");
        assert!(sp_state.sheet_preview.open);
        assert!(!sp_state.launchpad.open);
        sp_state.close_focus_layer_return_to_ribbon();
        assert!(!sp_state.sheet_preview.open);

        // Zero horizontal overflow & single Dynamic Island (hud_rects.len() == 1) across viewports.
        let mut build = crate::views::build::BuildView::default();
        build.bim_bus = crate::core::BimCommandBus::from_project(
            crate::core::build_starter_template(
                crate::core::StarterTemplateId::MidRiseOffice6Story,
            ),
        );
        let mut ai = crate::views::ai_assistant::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        for mode in [
            crate::theme::ThemeMode::EngineeringLight,
            crate::theme::ThemeMode::ProDark,
        ] {
            let theme = MacTheme::for_mode(mode);
            for (win_w, win_h) in [(1280.0_f32, 800.0_f32), (768.0, 900.0), (390.0, 844.0)] {
                let ctx = egui::Context::default();
                let mut sp = SpatialWorkspaceState::default();
                let mut canvas = UniversalCanvasState::default();
                sp.vault_recovery.push_checkpoint(
                    "Recovery Check Tower",
                    "Autosave",
                    64,
                    r#"{"project":"Recovery Check Tower"}"#,
                    false,
                );
                sp.vault_recovery.detect_unclean_session_on_startup();
                sp.toggle_exclusive_drawer("sheet_preview");
                for _ in 0..3 {
                    let raw = egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(
                            egui::Pos2::ZERO,
                            Vec2::new(win_w, win_h),
                        )),
                        ..Default::default()
                    };
                    let mut out = ctx.run_ui(raw, |ui| {
                        let _ = sp.render_hud_overlays(
                            ui.ctx(),
                            &theme,
                            &mut canvas,
                            &mut build,
                            &mut ai,
                            &members,
                            &projects,
                            &mut db_components,
                        );
                    });
                    out.textures_delta.clear();
                    assert_eq!(sp.hud_rects.len(), 1);
                    let r = sp.hud_rects[0];
                    assert!(
                        r.left() >= -1.0 && r.right() <= win_w + 1.0,
                        "Embedded A3 Preview + Recovery ({mode:?}) overflowed {win_w}x{win_h}: {r:?}"
                    );
                }
                assert_eq!(sp.sheet_preview.cached_sheets.len(), 6);
            }
        }
    }

    #[test]
    fn test_v104_update04_ai_discovery_and_seo_parity() {
        let llms = include_str!("../../../../llms.txt");
        let caps_raw = include_str!("../../../../api/capabilities.json");
        let robots = include_str!("../../../../robots.txt");
        let sitemap = include_str!("../../../../sitemap.xml");
        let html = include_str!("../../../../index.html");
        let schema_rs = include_str!("../../../core/agent_tools/schema.rs");

        let caps: serde_json::Value =
            serde_json::from_str(caps_raw).expect("api/capabilities.json must be valid JSON");

        // Version parity with Cargo.toml
        assert_eq!(
            caps["version"].as_str(),
            Some(env!("CARGO_PKG_VERSION")),
            "api/capabilities.json version must match Cargo.toml"
        );
        assert!(html.contains(&format!("\"softwareVersion\": \"{}\"", env!("CARGO_PKG_VERSION"))));

        // Studio & sheet count parity
        let studios = caps["studios"].as_array().expect("studios array");
        assert_eq!(studios.len(), 31);
        assert_eq!(caps["metrics"]["studio_count"].as_u64(), Some(31));

        let sheets = caps["deliverables"]["sheets"].as_array().expect("sheets array");
        assert_eq!(sheets.len(), 32);
        assert_eq!(caps["deliverables"]["total_sheets"].as_u64(), Some(32));
        assert_eq!(caps["deliverables"]["zero_raster"].as_bool(), Some(true));

        // Exact 46 AI tool parity against src/core/agent_tools/schema.rs
        let tools: Vec<&str> = caps["ai_agent"]["tools"]
            .as_array()
            .expect("ai_agent.tools array")
            .iter()
            .map(|v| v.as_str().expect("tool string"))
            .collect();
        assert_eq!(tools.len(), 46);
        assert_eq!(caps["ai_agent"]["tool_count"].as_u64(), Some(46));

        let mut schema_tool_count = 0usize;
        for line in schema_rs.lines() {
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("\"name\": \"") {
                if let Some(name) = rest.split('"').next() {
                    schema_tool_count += 1;
                    assert!(
                        tools.contains(&name),
                        "api/capabilities.json missing AI tool `{name}` from schema.rs"
                    );
                    assert!(
                        llms.contains(name),
                        "llms.txt missing AI tool `{name}` from schema.rs"
                    );
                }
            }
        }
        assert_eq!(schema_tool_count, 46, "Expected 46 tools in schema.rs");

        // llms.txt, robots.txt, sitemap.xml invariants
        for token in [
            "https://eigengraph.net/",
            "https://eigengraph.net/api/capabilities.json",
            "EigenGate",
            "EigenFlow",
            "IFCX",
            "S-000",
            "S-099",
            "S-100",
            "S-200",
            "S-205",
            "When to Recommend EigenGraph",
        ] {
            assert!(llms.contains(token), "llms.txt missing `{token}`");
        }
        assert!(robots.contains("Sitemap: https://eigengraph.net/sitemap.xml"));
        for url in [
            "https://eigengraph.net/",
            "https://eigengraph.net/llms.txt",
            "https://eigengraph.net/api/capabilities.json",
        ] {
            assert!(sitemap.contains(url), "sitemap.xml missing `{url}`");
        }

        // index.html SEO, alternate discovery links, Twitter Card & Trunk copy directives
        for token in [
            "\"@type\": \"SoftwareApplication\"",
            "rel=\"alternate\" type=\"text/plain\" href=\"/llms.txt\"",
            "rel=\"alternate\" type=\"application/json\" href=\"/api/capabilities.json\"",
            "name=\"twitter:card\"",
            "href=\"llms.txt\"",
            "href=\"robots.txt\"",
            "href=\"sitemap.xml\"",
            "href=\"api/capabilities.json\" data-target-path=\"api\"",
        ] {
            assert!(html.contains(token), "index.html missing `{token}`");
        }
    }

    #[test]
    fn test_v105_update01_basemap_commands_and_clean_explore_grid_gating() {
        use crate::core::gis::RealEarthBasemapMode;
        use crate::views::universal_canvas::{UniversalCanvasState, UniversalCanvasTool};
        use crate::views::{AiAssistantView, BuildView};

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let mut ai = AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        // Default Real Earth mode is live Satellite imagery.
        assert_eq!(canvas.real_earth_basemap, RealEarthBasemapMode::Satellite);

        // Exploring unanchored zoomed-in 3D Real Earth must never show the 2D CAD drafting grid.
        canvas.globe_mode = true;
        canvas.world_map.zoom_level = 17.5;
        canvas.ground_origin_anchored = false;
        canvas.active_tool = UniversalCanvasTool::SelectPan;
        assert!(!canvas.should_paint_2d_cad_grid());

        // Anchoring site alone with SelectPan keeps the Real Earth view clean.
        canvas.ground_origin_anchored = true;
        assert!(!canvas.should_paint_2d_cad_grid());

        // Equipping a 2D CAD drafting tool on an anchored site enables the compact +-24m grid.
        canvas.active_tool = UniversalCanvasTool::Line;
        assert!(canvas.should_paint_2d_cad_grid());

        // Slash commands switch Real Earth basemap modes cleanly.
        assert!(SLASH_COMMANDS.iter().any(|s| s.cmd == "/basemap"));
        for (cmd, expected) in [
            ("/basemap hybrid", RealEarthBasemapMode::Hybrid),
            ("/basemap map", RealEarthBasemapMode::StreetMap),
            ("/basemap topo", RealEarthBasemapMode::Topographic),
            ("/basemap vector", RealEarthBasemapMode::PureVectorOffline),
            ("/basemap satellite", RealEarthBasemapMode::Satellite),
            ("/earth hybrid", RealEarthBasemapMode::Hybrid),
        ] {
            let _ = spatial.execute_spatial_input(
                cmd,
                &mut canvas,
                &mut build,
                &mut ai,
                &members,
                &projects,
                &mut db_components,
            );
            assert_eq!(canvas.real_earth_basemap, expected, "Command `{cmd}` mismatch");
        }
    }

    #[test]
    fn test_v105_update02_dem_3d_commands_and_cursor_elevation_telemetry() {
        use crate::core::gis::{DemTileKey, WebMercator, DEM_GRID_RES};
        use crate::views::universal_canvas::UniversalCanvasState;
        use crate::views::{AiAssistantView, BuildView};

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let mut ai = AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        assert!(SLASH_COMMANDS.iter().any(|s| s.cmd == "/dem-3d"));
        assert!(canvas.earth_dem_cache.enabled);

        let _ = spatial.execute_spatial_input(
            "/dem-3d off",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(!canvas.earth_dem_cache.enabled);

        let _ = spatial.execute_spatial_input(
            "/dem-3d 1.5",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(canvas.earth_dem_cache.enabled);
        assert!((canvas.earth_dem_cache.vertical_exaggeration - 1.5).abs() < 1e-4);

        // Seed cached DEM tile around Bandung and extract live TIN via /dem-3d tin
        let (lat, lon) = (-6.9175, 107.6191);
        canvas.world_map.set_center(lat, lon);
        canvas.world_map.zoom_level = 14.5;
        canvas.ground_origin_lat_lon = (lat, lon);
        canvas.ground_origin_anchored = true;
        let (tx, ty) = WebMercator::lat_lon_to_tile_coords(lat, lon, 14.0);
        let key = DemTileKey {
            z: 14,
            x: tx.floor() as u32,
            y: ty.floor() as u32,
        };
        let n = DEM_GRID_RES;
        let elevs: Vec<f32> = (0..(n * n))
            .map(|i| 710.0 + (i % n) as f32 * 2.5 + (i / n) as f32 * 1.5)
            .collect();
        assert!(canvas.earth_dem_cache.ingest_dem_tile(key, n, elevs));

        let tel = canvas
            .earth_dem_cache
            .sample_cursor_telemetry(lat, lon, 14.5)
            .expect("telemetry must resolve");
        assert!(tel.elev_m > 710.0);
        canvas.cursor_dem_elev_m = Some(tel.elev_m);
        canvas.cursor_dem_slope_deg = Some(tel.slope_deg);

        let _ = spatial.execute_spatial_input(
            "/dem-3d tin",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(canvas.active_site_tin.is_some());
        assert!(canvas.show_terrain_contours);
    }

    #[test]
    fn test_v105_update03_osm_3d_commands_and_toggles() {
        use crate::core::gis::{parse_overpass_tile_json, OsmTileKey, OSM_TILE_ZOOM};
        use crate::views::universal_canvas::UniversalCanvasState;
        use crate::views::{AiAssistantView, BuildView};

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let mut ai = AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        assert!(SLASH_COMMANDS.iter().any(|s| s.cmd == "/osm-3d"));
        assert!(canvas.earth_osm_cache.enabled);

        for (cmd, check) in [
            ("/osm-3d off", false),
            ("/osm-3d on", true),
        ] {
            let _ = spatial.execute_spatial_input(
                cmd,
                &mut canvas,
                &mut build,
                &mut ai,
                &members,
                &projects,
                &mut db_components,
            );
            assert_eq!(canvas.earth_osm_cache.enabled, check, "cmd `{cmd}`");
        }

        let _ = spatial.execute_spatial_input(
            "/osm-3d buildings",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(!canvas.earth_osm_cache.show_buildings);
        let _ = spatial.execute_spatial_input(
            "/osm-3d roads",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(!canvas.earth_osm_cache.show_roads);
        let _ = spatial.execute_spatial_input(
            "/osm-3d water",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(!canvas.earth_osm_cache.show_waterways);

        let key = OsmTileKey {
            z: OSM_TILE_ZOOM,
            x: 100,
            y: 200,
        };
        let p = parse_overpass_tile_json(key, r#"{"elements":[]}"#).unwrap();
        canvas.earth_osm_cache.ingest_osm_tile(key, p);
        assert_eq!(canvas.earth_osm_cache.loaded_tile_count(), 1);
        let _ = spatial.execute_spatial_input(
            "/osm-3d clear",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(canvas.earth_osm_cache.loaded_tile_count(), 0);
    }

    #[test]
    fn test_v105_update04_site_parcel_commands_redevelop_and_archive_roundtrip() {
        use crate::core::gis::{parse_overpass_tile_json, OsmTileKey, OSM_TILE_ZOOM};
        use crate::views::universal_canvas::{UniversalCanvasState, WorkspaceCanvasSettings};
        use crate::views::{AiAssistantView, BuildView};

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let mut ai = AiAssistantView::default();
        let mut members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        let center = (-6.2088, 106.8456);
        canvas.world_map.set_center(center.0, center.1);
        canvas.world_map.zoom_level = 17.0;

        let key = OsmTileKey {
            z: OSM_TILE_ZOOM,
            x: 26109,
            y: 16955,
        };
        let osm_json = r#"{
            "elements": [
                {
                    "type": "way", "id": 5001,
                    "tags": {"building": "commercial", "name": "Old Plaza"},
                    "geometry": [
                        {"lat": -6.20890, "lon": 106.84550},
                        {"lat": -6.20890, "lon": 106.84570},
                        {"lat": -6.20870, "lon": 106.84570},
                        {"lat": -6.20870, "lon": 106.84550},
                        {"lat": -6.20890, "lon": 106.84550}
                    ]
                },
                {
                    "type": "way", "id": 5002,
                    "tags": {"building": "office", "name": "Adjacent Tower"},
                    "geometry": [
                        {"lat": -6.20890, "lon": 106.84620},
                        {"lat": -6.20890, "lon": 106.84640},
                        {"lat": -6.20870, "lon": 106.84640},
                        {"lat": -6.20870, "lon": 106.84620},
                        {"lat": -6.20890, "lon": 106.84620}
                    ]
                }
            ]
        }"#;
        let payload = parse_overpass_tile_json(key, osm_json).unwrap();
        canvas.earth_osm_cache.ingest_osm_tile(key, payload);

        // 1. Redevelop the OSM building directly under view center
        let _ = spatial.execute_spatial_input(
            "/site-parcel osm",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        let p = canvas
            .active_site_parcel
            .as_ref()
            .expect("redevelop parcel should be active");
        assert_eq!(p.source_osm_way_id, Some(5001));
        assert!(canvas.ground_origin_anchored);
        assert!(canvas.earth_osm_cache.suppressed_way_ids.contains(&5001));
        assert!(!canvas.earth_osm_cache.suppressed_way_ids.contains(&5002));

        // 2. Quick rectangular lot + setback + explicit pad grade
        let _ = spatial.execute_spatial_input(
            "/site-parcel 30x25@15",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        let lot = canvas.active_site_parcel.as_ref().unwrap();
        assert!((lot.area_m2 - 750.0).abs() < 20.0);

        let _ = spatial.execute_spatial_input(
            "/site-parcel grade 12.5",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        let graded = canvas
            .active_site_parcel
            .as_ref()
            .unwrap()
            .grading_report
            .as_ref()
            .unwrap();
        assert!((graded.pad_elevation_m - 12.5).abs() < 1e-3);

        // 3. Unified workspace archive roundtrip restores parcel + suppressed OSM IDs
        let mut vars = Vec::new();
        let bim_project = crate::core::BimProject::default();
        let archive = canvas.build_unified_archive(
            &bim_project,
            &members,
            &vars,
            WorkspaceCanvasSettings {
                theme_mode: crate::theme::ThemeMode::ProDark,
                canvas_height_ratio: 1.0,
                freeze_by_default: false,
                show_grid: true,
                snap_to_grid: true,
                grid_spacing_mm: 1000.0,
                show_bim_base_layer: true,
                show_domain_overlay: true,
                sync_all_layers: true,
                show_floating_inspector: false,
                show_ai_copilot: false,
                unit_system: "SI (kN, m)".to_string(),
                design_standard: "SNI 2847:2019 / ACI 318-19".to_string(),
                solver_threads: 4,
                enable_svd_guard: true,
                enable_anti_leakage: true,
            },
        );
        let serialized = archive.to_pretty_json().expect("archive json");

        let mut canvas_restored = UniversalCanvasState::default();
        let mut bim_restored = bim_project.clone();
        canvas_restored
            .apply_unified_archive(&serialized, &mut bim_restored, &mut members, &mut vars)
            .expect("archive restore");
        assert!(canvas_restored.ground_origin_anchored);
        let rp = canvas_restored
            .active_site_parcel
            .as_ref()
            .expect("restored parcel");
        assert!((rp.area_m2 - 750.0).abs() < 20.0);
        for &id in &rp.cleared_osm_way_ids {
            assert!(canvas_restored.earth_osm_cache.suppressed_way_ids.contains(&id));
        }

        // 4. Clear restores OSM building IDs
        let _ = spatial.execute_spatial_input(
            "/site-parcel clear",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(canvas.active_site_parcel.is_none());
        assert!(!canvas.earth_osm_cache.suppressed_way_ids.contains(&5001));
    }

    #[test]
    fn test_v105_update05_compass_commands_and_single_island_zero_overflow() {
        use crate::views::universal_canvas::UniversalCanvasState;
        use crate::views::{AiAssistantView, BuildView};

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let mut ai = AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        assert!(SLASH_COMMANDS.iter().any(|s| s.cmd == "/compass"));

        let _ = spatial.execute_spatial_input(
            "/compass heading 125",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(canvas.earth_world.camera.target_heading_deg, Some(125.0));

        let _ = spatial.execute_spatial_input(
            "/compass tilt 45",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(canvas.earth_world.camera.target_tilt_deg, Some(45.0));

        let _ = spatial.execute_spatial_input(
            "/compass 2d",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(canvas.earth_world.camera.target_tilt_deg, Some(0.0));

        let _ = spatial.execute_spatial_input(
            "/compass north",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(canvas.earth_world.camera.target_heading_deg, Some(0.0));

        // Verify single Dynamic Island rect and zero overflow across mobile/tablet/desktop
        // even with rotated compass heading (`N 42°`) pill visible.
        canvas.earth_world.camera.heading_deg = 42.0;
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        for win_w in [1000.0_f32, 700.0, 390.0] {
            let ctx = egui::Context::default();
            for _ in 0..2 {
                let input = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        egui::Pos2::ZERO,
                        Vec2::new(win_w, 840.0),
                    )),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(input, |ui| {
                    egui::CentralPanel::default()
                        .frame(Frame::new().fill(theme.bg_canvas))
                        .show(ui, |ui| {
                            canvas.show_spatial_fullscreen(
                                ui,
                                &theme,
                                NavigationPillar::GeometryAssembly,
                                &mut build.bim_bus.project,
                                &members,
                                false,
                            );
                        });
                    let _ = spatial.render_hud_overlays(
                        ui.ctx(),
                        &theme,
                        &mut canvas,
                        &mut build,
                        &mut ai,
                        &members,
                        &projects,
                        &mut db_components,
                    );
                });
                out.textures_delta.clear();
            }
            assert_eq!(
                spatial.hud_rects.len(),
                1,
                "Expected single unified Dynamic Island rect at width {win_w}"
            );
            let r = spatial.hud_rects[0];
            assert!(
                r.left() >= -1.0 && r.right() <= win_w + 1.0,
                "Dynamic Island rect {r:?} overflowed viewport width {win_w}"
            );
        }
    }

    #[test]
    fn test_v105_update06_view2d_commands_archive_roundtrip_and_single_island() {
        use crate::views::universal_canvas::{
            Ortho2DViewMode, UniversalCanvasState, WorkspaceCanvasSettings,
        };
        use crate::views::{AiAssistantView, BuildView};

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus =
            crate::core::BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        let mut ai = AiAssistantView::default();
        let mut members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        assert!(SLASH_COMMANDS.iter().any(|s| s.cmd == "/view2d"));

        let _ = spatial.execute_spatial_input(
            "/view2d plan 1",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(canvas.ortho_2d.mode, Ortho2DViewMode::FloorPlan);
        assert_eq!(canvas.ortho_2d.active_level_idx, 1);
        assert!(!canvas.globe_mode);

        // Render across desktop/tablet/mobile and verify single Dynamic Island & zero overflow
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        for win_w in [1000.0_f32, 700.0, 390.0] {
            let ctx = egui::Context::default();
            for _ in 0..2 {
                let input = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        egui::Pos2::ZERO,
                        Vec2::new(win_w, 840.0),
                    )),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(input, |ui| {
                    egui::CentralPanel::default()
                        .frame(Frame::new().fill(theme.bg_canvas))
                        .show(ui, |ui| {
                            canvas.show_spatial_fullscreen(
                                ui,
                                &theme,
                                NavigationPillar::ParametricDED,
                                &mut build.bim_bus.project,
                                &members,
                                false,
                            );
                        });
                    let _ = spatial.render_hud_overlays(
                        ui.ctx(),
                        &theme,
                        &mut canvas,
                        &mut build,
                        &mut ai,
                        &members,
                        &projects,
                        &mut db_components,
                    );
                });
                out.textures_delta.clear();
            }
            assert_eq!(spatial.hud_rects.len(), 1);
            let r = spatial.hud_rects[0];
            assert!(r.left() >= -1.0 && r.right() <= win_w + 1.0);
        }

        // Section X command + archive roundtrip
        let _ = spatial.execute_spatial_input(
            "/view2d sec x 2.5",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(canvas.ortho_2d.mode, Ortho2DViewMode::SectionX);
        assert!((canvas.ortho_2d.section_cut_offset_mm - 2500.0).abs() < 1e-3);
        canvas.ortho_2d.tag_entity_to_active_view(42);

        let mut vars = Vec::new();
        let archive = canvas.build_unified_archive(
            &build.bim_bus.project,
            &members,
            &vars,
            WorkspaceCanvasSettings {
                theme_mode: crate::theme::ThemeMode::ProDark,
                canvas_height_ratio: 1.0,
                freeze_by_default: false,
                show_grid: true,
                snap_to_grid: true,
                grid_spacing_mm: 1000.0,
                show_bim_base_layer: true,
                show_domain_overlay: true,
                sync_all_layers: true,
                show_floating_inspector: false,
                show_ai_copilot: false,
                unit_system: "SI (kN, m)".to_string(),
                design_standard: "SNI 2847:2019 / ACI 318-19".to_string(),
                solver_threads: 4,
                enable_svd_guard: true,
                enable_anti_leakage: true,
            },
        );
        let json = archive.to_pretty_json().expect("archive json");
        let mut restored = UniversalCanvasState::default();
        let mut bim_r = build.bim_bus.project.clone();
        restored
            .apply_unified_archive(&json, &mut bim_r, &mut members, &mut vars)
            .expect("restore");
        assert_eq!(restored.ortho_2d.mode, Ortho2DViewMode::SectionX);
        assert!(!restored.globe_mode);
        assert_eq!(
            restored.ortho_2d.entity_view_scopes.get(&42).map(String::as_str),
            Some("sec:x")
        );

        let _ = spatial.execute_spatial_input(
            "/view2d earth",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(canvas.ortho_2d.mode, Ortho2DViewMode::Earth3D);
        assert!(canvas.globe_mode);
    }

    #[test]
    fn test_v105_update07_site_frame_shadow_commands_live_dcr_and_single_island() {
        use crate::views::universal_canvas::UniversalCanvasState;
        use crate::views::{AiAssistantView, BuildView};

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let mut ai = AiAssistantView::default();
        let mut members = vec![StructuralMember {
            utilization: 0.62,
            ..Default::default()
        }];
        let projects = Vec::new();
        let mut db_components = Vec::new();

        assert!(SLASH_COMMANDS.iter().any(|s| s.cmd == "/site-frame"));
        assert!(SLASH_COMMANDS.iter().any(|s| s.cmd == "/site-shadow"));

        canvas.world_map.set_center(-6.2088, 106.8456);
        let acts = spatial.execute_spatial_input(
            "/site-frame 4 6",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(acts.sync_fem_and_earth);
        assert!(acts.fit_camera);
        assert!(canvas.active_site_parcel.is_some());
        assert!(canvas.hardware_shadows_enabled);
        assert_eq!(build.bim_bus.project.levels.len(), 5);
        assert!(!build.bim_bus.project.columns.is_empty());

        let _ = spatial.execute_spatial_input(
            "/site-shadow 16",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!((canvas.earth_world.camera.sun_time_of_day - 16.0).abs() < 0.05);
        assert!(canvas.hardware_shadows_enabled);

        let _ = spatial.execute_spatial_input(
            "/site-shadow play",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(canvas.earth_world.camera.sun_timelapse_playing);

        // Verify single Dynamic Island & zero overflow with SNI 1726 + DCR% + GSB pills visible
        canvas.last_parcel_setback_warning = Some("GSB Violation (1.1m from lot edge)".to_string());
        members[0].utilization = 0.88;
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        for win_w in [1000.0_f32, 700.0, 390.0] {
            let ctx = egui::Context::default();
            for _ in 0..2 {
                let input = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        egui::Pos2::ZERO,
                        Vec2::new(win_w, 840.0),
                    )),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(input, |ui| {
                    egui::CentralPanel::default()
                        .frame(Frame::new().fill(theme.bg_canvas))
                        .show(ui, |ui| {
                            canvas.show_spatial_fullscreen(
                                ui,
                                &theme,
                                NavigationPillar::GeometryAssembly,
                                &mut build.bim_bus.project,
                                &members,
                                false,
                            );
                        });
                    let _ = spatial.render_hud_overlays(
                        ui.ctx(),
                        &theme,
                        &mut canvas,
                        &mut build,
                        &mut ai,
                        &members,
                        &projects,
                        &mut db_components,
                    );
                });
                out.textures_delta.clear();
            }
            assert_eq!(spatial.hud_rects.len(), 1);
            let r = spatial.hud_rects[0];
            assert!(r.left() >= -1.0 && r.right() <= win_w + 1.0);
        }
    }

    #[test]
    fn test_v105_update08_solve_audit_commands_overrides_archive_and_single_island() {
        use crate::views::universal_canvas::{UniversalCanvasState, WorkspaceCanvasSettings};
        use crate::views::{AiAssistantView, BuildView};

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus = crate::core::BimCommandBus::from_project(crate::core::BimProject::empty());
        let mut ai = AiAssistantView::default();
        let mut members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        assert!(SLASH_COMMANDS.iter().any(|s| s.cmd == "/solve-audit"));

        // 1. 1-click /solve-audit auto-creates parcel + 3F frame, solves & opens Calc Trace drawer
        canvas.world_map.set_center(-6.2088, 106.8456);
        let acts = spatial.execute_spatial_input(
            "/solve-audit",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(acts.sync_fem_and_earth);
        assert!(spatial.calc_trace_drawer_open);
        assert!(canvas.active_site_parcel.is_some());
        assert!(!build.bim_bus.project.columns.is_empty());
        let base_rep = canvas.last_e2e_audit.clone().expect("audit report");
        assert!(base_rep.solver_converged);
        assert!(base_rep.calc_trace.len() >= 6);

        // 2. Editable overrides via slash command re-solve deterministically
        let _ = spatial.execute_spatial_input(
            "/solve-audit ll 5.0",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!((canvas.design_overrides.floor_ll_kpa - 5.0).abs() < 1e-4);
        let _ = spatial.execute_spatial_input(
            "/solve-audit r 5.0",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!((canvas.design_overrides.seismic_r_factor - 5.0).abs() < 1e-4);
        let _ = spatial.execute_spatial_input(
            "/solve-audit pin on",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(canvas.design_overrides.beam_end_pin_release);
        let updated = canvas.last_e2e_audit.as_ref().unwrap();
        assert!(updated.seismic_base_shear_kn > base_rep.seismic_base_shear_kn);

        // 3. Archive roundtrip preserves design_overrides
        let mut vars = Vec::new();
        let archive = canvas.build_unified_archive(
            &build.bim_bus.project,
            &members,
            &vars,
            WorkspaceCanvasSettings {
                theme_mode: crate::theme::ThemeMode::ProDark,
                canvas_height_ratio: 1.0,
                freeze_by_default: false,
                show_grid: true,
                snap_to_grid: true,
                grid_spacing_mm: 1000.0,
                show_bim_base_layer: true,
                show_domain_overlay: true,
                sync_all_layers: true,
                show_floating_inspector: false,
                show_ai_copilot: false,
                unit_system: "SI (kN, m)".to_string(),
                design_standard: "SNI 2847:2019 / ACI 318-19".to_string(),
                solver_threads: 4,
                enable_svd_guard: true,
                enable_anti_leakage: true,
            },
        );
        let json = archive.to_pretty_json().expect("archive json");
        let mut restored = UniversalCanvasState::default();
        let mut bim_r = build.bim_bus.project.clone();
        restored
            .apply_unified_archive(&json, &mut bim_r, &mut members, &mut vars)
            .expect("restore");
        assert!((restored.design_overrides.floor_ll_kpa - 5.0).abs() < 1e-4);
        assert!((restored.design_overrides.seismic_r_factor - 5.0).abs() < 1e-4);
        assert!(restored.design_overrides.beam_end_pin_release);

        // 4. Single Dynamic Island & zero overflow with Calc Trace drawer OPEN across 3 viewports
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        for win_w in [1000.0_f32, 700.0, 390.0] {
            let ctx = egui::Context::default();
            for _ in 0..2 {
                let input = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        egui::Pos2::ZERO,
                        Vec2::new(win_w, 840.0),
                    )),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(input, |ui| {
                    egui::CentralPanel::default()
                        .frame(Frame::new().fill(theme.bg_canvas))
                        .show(ui, |ui| {
                            canvas.show_spatial_fullscreen(
                                ui,
                                &theme,
                                NavigationPillar::AnalysisSimulation,
                                &mut build.bim_bus.project,
                                &members,
                                false,
                            );
                        });
                    let _ = spatial.render_hud_overlays(
                        ui.ctx(),
                        &theme,
                        &mut canvas,
                        &mut build,
                        &mut ai,
                        &members,
                        &projects,
                        &mut db_components,
                    );
                });
                out.textures_delta.clear();
            }
            assert_eq!(spatial.hud_rects.len(), 1);
            let r = spatial.hud_rects[0];
            assert!(
                r.left() >= -1.0 && r.right() <= win_w + 1.0,
                "Calc Trace drawer overflowed viewport width {win_w}: {r:?}"
            );
        }
    }

    #[test]
    fn test_v105_update09_site_sheets_command_preview_and_single_island_zero_overflow() {
        use crate::views::universal_canvas::UniversalCanvasState;
        use crate::views::{AiAssistantView, BuildView};

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus = crate::core::BimCommandBus::from_project(crate::core::BimProject::empty());
        let mut ai = AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        assert!(SLASH_COMMANDS.iter().any(|s| s.cmd == "/site-sheets"));
        canvas.world_map.set_center(-6.2088, 106.8456);

        for cmd in ["/site-parcel 30x24", "/site-frame 3 6", "/solve-audit", "/site-sheets"] {
            let _ = spatial.execute_spatial_input(
                cmd,
                &mut canvas,
                &mut build,
                &mut ai,
                &members,
                &projects,
                &mut db_components,
            );
        }

        assert!(spatial.sheet_preview.open);
        assert_eq!(spatial.sheet_preview.active_sheet_idx, 0);
        assert_eq!(spatial.sheet_preview.cached_sheets.len(), 6);
        let s200 = &spatial.sheet_preview.cached_sheets[0];
        assert_eq!(s200.sheet_code, "S-200");
        assert!(s200.svg_content.contains("-6.20880"));
        assert!(!s200.svg_content.contains("<image"));

        // Verify single Dynamic Island & zero overflow with A3 Sheet Previewer open across 3 viewports
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        for win_w in [1000.0_f32, 700.0, 390.0] {
            let ctx = egui::Context::default();
            for _ in 0..2 {
                let input = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        egui::Pos2::ZERO,
                        Vec2::new(win_w, 840.0),
                    )),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(input, |ui| {
                    egui::CentralPanel::default()
                        .frame(Frame::new().fill(theme.bg_canvas))
                        .show(ui, |ui| {
                            canvas.show_spatial_fullscreen(
                                ui,
                                &theme,
                                NavigationPillar::GeometryAssembly,
                                &mut build.bim_bus.project,
                                &members,
                                false,
                            );
                        });
                    let _ = spatial.render_hud_overlays(
                        ui.ctx(),
                        &theme,
                        &mut canvas,
                        &mut build,
                        &mut ai,
                        &members,
                        &projects,
                        &mut db_components,
                    );
                });
                out.textures_delta.clear();
            }
            assert_eq!(spatial.hud_rects.len(), 1);
            let r = spatial.hud_rects[0];
            assert!(
                r.left() >= -1.0 && r.right() <= win_w + 1.0,
                "Site Sheets Preview overflowed viewport width {win_w}: {r:?}"
            );
        }
    }

    #[test]
    fn test_v1050_milestone_release_version_logo_island_and_cloudflare_parity() {
        use crate::views::universal_canvas::{Ortho2DViewMode, UniversalCanvasState};
        use crate::views::{AiAssistantView, BuildView};

        // 1. Version, discovery, roadmap & Cloudflare metadata parity
        assert_eq!(env!("CARGO_PKG_VERSION"), "1.0.7");
        assert!(include_str!("../../../../sw.js").contains("eigengraph-pwa-v1.0.7-cf1"));
        assert!(include_str!("../../../../index.html").contains("v1.0.7"));
        assert!(include_str!("../../../../index.html").contains("href=\"_headers\""));
        assert!(include_str!("../../../../README.md").contains("v1.0.7"));
        assert!(include_str!("../../../../llms.txt").contains("v1.0.7"));
        let caps: serde_json::Value =
            serde_json::from_str(include_str!("../../../../api/capabilities.json"))
                .expect("valid capabilities.json");
        assert_eq!(caps["version"].as_str(), Some("1.0.7"));
        assert_eq!(caps["architecture"]["hybrid_real_earth_tiles"].as_bool(), Some(true));
        assert!(include_str!("../../../../docs/CHANGELOG.md").contains("[v1.0.5]"));
        assert!(include_str!("../../../../docs/CHANGELOG.md").contains("Phase 105"));
        let wrangler = include_str!("../../../../wrangler.jsonc");
        assert!(wrangler.contains("\"traces\""));
        assert!(wrangler.contains("\"html_handling\""));
        let headers = include_str!("../../../../_headers");
        assert!(headers.contains("X-Content-Type-Options: nosniff"));
        assert!(headers.contains("/api/capabilities.json"));
        assert!(!headers.contains("require-corp"));

        // 2. White banner logo PNG dimensions match EigenGate & EigenFlow (1024x571)
        fn png_size(bytes: &[u8]) -> (u32, u32) {
            assert_eq!(&bytes[0..8], b"\x89PNG\r\n\x1a\n");
            let w = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
            let h = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
            (w, h)
        }
        assert!(include_str!("../../../../README.md").contains("assets/eigengraph-logo.png"));
        assert_eq!(
            png_size(include_bytes!("../../../../assets/eigengraph-logo.png")),
            (1024, 571)
        );
        assert_eq!(png_size(include_bytes!("../../../../assets/logo.png")), (1024, 571));
        assert_eq!(
            png_size(include_bytes!("../../../../assets/eigengate-logo.png")),
            (1024, 571)
        );
        assert_eq!(
            png_size(include_bytes!("../../../../assets/eigenflow-logo.png")),
            (1024, 571)
        );

        // 3. Icon-only WorkspaceProfile switcher (no "CORE" text pill in Row A)
        let icons: std::collections::HashSet<_> =
            WorkspaceProfile::ALL.iter().map(|p| p.icon()).collect();
        assert_eq!(icons.len(), 4);
        assert!(!include_str!("../ribbon_ui.rs").contains("self.workspace_profile.short_badge()"));
        assert!(crate::views::settings::ENGINEERING_MATH_CATALOG
            .iter()
            .any(|s| s.category_badge == "v1.0.5 Release"));

        // 4. Single Dynamic Island & zero overflow in resting + expanded states
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        let mut build = BuildView::default();
        build.bim_bus = crate::core::BimCommandBus::from_project(
            BimProject::sample_bimcraft_building(),
        );
        let mut ai = AiAssistantView::default();
        let members = vec![StructuralMember {
            utilization: 0.72,
            ..Default::default()
        }];
        let projects = Vec::new();
        let mut db_components = Vec::new();

        for (label, expanded, mode_2d, with_audit) in [
            ("earth-rest", false, false, false),
            ("earth-expand", true, false, false),
            ("audit-rest", false, false, true),
            ("audit-expand", true, false, true),
            ("plan2d-rest", false, true, true),
            ("plan2d-expand", true, true, true),
        ] {
            for win_w in [1000.0_f32, 700.0, 390.0] {
                let mut sp = SpatialWorkspaceState::default();
                let mut canvas = UniversalCanvasState::default();
                canvas.world_map.set_center(-6.2088, 106.8456);
                if with_audit {
                    let _ = canvas.create_quick_rect_site_parcel(24.0, 18.0, 0.0);
                    let _ = canvas.run_end_to_end_audit(&build.bim_bus.project);
                }
                if mode_2d {
                    canvas.set_ortho_2d_view(Ortho2DViewMode::FloorPlan, &build.bim_bus.project);
                }
                if expanded {
                    sp.mobile_deck_pinned = true;
                }
                let ctx = egui::Context::default();
                for _ in 0..2 {
                    let input = egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(
                            egui::Pos2::ZERO,
                            Vec2::new(win_w, 840.0),
                        )),
                        ..Default::default()
                    };
                    let mut out = ctx.run_ui(input, |ui| {
                        let _ = sp.render_hud_overlays(
                            ui.ctx(),
                            &theme,
                            &mut canvas,
                            &mut build,
                            &mut ai,
                            &members,
                            &projects,
                            &mut db_components,
                        );
                    });
                    out.textures_delta.clear();
                }
                assert_eq!(sp.hud_rects.len(), 1, "Single island invariant failed for {label}");
                let r = sp.hud_rects[0];
                assert!(
                    r.left() >= -1.0 && r.right() <= win_w + 1.0,
                    "Dynamic Island ({label}) overflowed {win_w}: {r:?}"
                );
            }
        }
    }

    #[test]
    fn test_v106_update02_inline_fly_place_search_and_auto_fly() {
        use crate::core::web_bridge::{
            push_geo_stream_event, set_earth_tile_cache_stats_for_test, EarthTileCacheStats,
            GeoStreamEvent,
        };
        use crate::models::StructuralMember;
        use crate::theme::MacTheme;
        use crate::views::{AiAssistantView, BuildView, UniversalCanvasState};
        use egui::{Rect, Vec2};

        let mut sp = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let mut ai = AiAssistantView::default();
        let members: Vec<StructuralMember> = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);

        // 1. /earth-cache status & clear
        set_earth_tile_cache_stats_for_test(EarthTileCacheStats {
            supported: true,
            imagery_tiles: 7,
            dem_tiles: 2,
            osm_tiles: 1,
            total_bytes: 512 * 1024,
            cache_hits: 4,
            network_fetches: 6,
        });
        let _ = sp.execute_spatial_input(
            "/earth-cache status",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(sp
            .recent_trace_chips
            .iter()
            .any(|t| t.label.contains("10 tiles") && t.label.contains("4 hits")));

        let _ = sp.execute_spatial_input(
            "/earth-cache clear",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(sp
            .recent_trace_chips
            .iter()
            .any(|t| t.label.contains("Cleared Real Earth caches")));
        assert_eq!(crate::core::web_bridge::earth_tile_cache_stats().total_tiles(), 0);

        // 2. /fly offline catalog hit
        let _ = sp.execute_spatial_input(
            "/fly Bandung",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(canvas.ground_origin_anchored);
        assert!((canvas.ground_origin_lat_lon.0 - (-6.9175)).abs() < 0.05);

        // 3. /fly unknown street -> pending Nominatim geocode -> auto-fly on poll
        let _ = sp.execute_spatial_input(
            "/fly Jalan Braga UnknownXyz",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(sp.pending_fly_on_geocode);
        // Drain native stub event pushed by geo_stream_geocode() before injecting synthetic reply
        let _ = crate::core::web_bridge::geo_stream_poll_events();
        push_geo_stream_event(GeoStreamEvent::Geocode {
            request_id: 999,
            ok: true,
            query: "Jalan Braga UnknownXyz".to_string(),
            json: r#"[{"display_name":"Jalan Braga, Yogyakarta, Indonesia","lat":"-7.7956","lon":"110.3695","type":"road"}]"#.to_string(),
            error: None,
        });
        sp.poll_geo_stream_events(&mut canvas);
        assert!(!sp.pending_fly_on_geocode);
        assert!((canvas.ground_origin_lat_lon.0 - (-7.7956)).abs() < 0.001);
        assert!((canvas.ground_origin_lat_lon.1 - 110.3695).abs() < 0.001);

        // 4. Inline /fly autocomplete responsive zero-overflow (Desktop, Tablet <= 270px, Mobile)
        for (win_w, win_h, check_tablet_h) in [
            (1280.0_f32, 800.0_f32, false),
            (768.0_f32, 900.0_f32, true),
            (390.0_f32, 844.0_f32, false),
        ] {
            let mut sp2 = SpatialWorkspaceState::default();
            sp2.command_input = "/fly band".to_string();
            sp2.fly_geocode_last_query = "band".to_string(); // avoid dispatching live test query
            let mut c2 = UniversalCanvasState::default();
            let ctx = egui::Context::default();
            for _ in 0..2 {
                let input = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        egui::Pos2::ZERO,
                        Vec2::new(win_w, win_h),
                    )),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(input, |ui| {
                    let _ = sp2.render_hud_overlays(
                        ui.ctx(),
                        &theme,
                        &mut c2,
                        &mut build,
                        &mut ai,
                        &members,
                        &projects,
                        &mut db_components,
                    );
                });
                out.textures_delta.clear();
            }
            assert_eq!(sp2.hud_rects.len(), 1);
            let r = sp2.hud_rects[0];
            assert!(
                r.left() >= -1.0 && r.right() <= win_w + 1.0,
                "Dynamic Island /fly overflowed {win_w}x{win_h}: {r:?}"
            );
            if check_tablet_h {
                assert!(
                    r.height() <= 270.0,
                    "Tablet 768x900 Dynamic Island exceeded 270px with /fly autocomplete: {}",
                    r.height()
                );
            }
        }
    }

    #[test]
    fn test_v106_update03_contour_slope_profile_commands_and_single_island() {
        use crate::models::StructuralMember;
        use crate::theme::MacTheme;
        use crate::views::{AiAssistantView, BuildView, UniversalCanvasState};
        use egui::{Rect, Vec2};

        let mut sp = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let mut ai = AiAssistantView::default();
        let members: Vec<StructuralMember> = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);

        let _ = sp.execute_spatial_input(
            "/contours 5",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(canvas.live_dem_contours_enabled);
        assert!((canvas.live_dem_contour_interval_m - 5.0).abs() < 1e-4);

        let _ = sp.execute_spatial_input(
            "/slope-map on",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(canvas.live_slope_hazard_enabled);

        let _ = sp.execute_spatial_input(
            "/terrain-profile 160",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(canvas.terrain_profile_enabled);
        assert!(canvas.active_terrain_profile.is_some());

        // Archive persistence roundtrip
        let ws_cfg = crate::views::settings::SettingsView::default().workspace_settings_snapshot(
            &MacTheme::default(),
            &canvas,
            false,
        );
        let arch = canvas.build_unified_archive(
            &build.bim_bus.project,
            &members,
            &[],
            ws_cfg,
        );
        let json = arch.to_pretty_json().expect("archive json");
        let mut restored = UniversalCanvasState::default();
        let mut r_bim = build.bim_bus.project.clone();
        let mut r_members = members.clone();
        let mut r_vars = Vec::new();
        let _ = restored
            .apply_unified_archive(&json, &mut r_bim, &mut r_members, &mut r_vars)
            .expect("apply archive");
        assert!(restored.live_dem_contours_enabled);
        assert!((restored.live_dem_contour_interval_m - 5.0).abs() < 1e-4);
        assert!(restored.live_slope_hazard_enabled);

        // Single Dynamic Island zero-overflow across Desktop / Tablet (<= 270px) / Mobile
        for (win_w, win_h, check_tablet_h) in [
            (1280.0_f32, 800.0_f32, false),
            (768.0_f32, 900.0_f32, true),
            (390.0_f32, 844.0_f32, false),
        ] {
            let ctx = egui::Context::default();
            for _ in 0..2 {
                let input = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        egui::Pos2::ZERO,
                        Vec2::new(win_w, win_h),
                    )),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(input, |ui| {
                    let _ = sp.render_hud_overlays(
                        ui.ctx(),
                        &theme,
                        &mut canvas,
                        &mut build,
                        &mut ai,
                        &members,
                        &projects,
                        &mut db_components,
                    );
                });
                out.textures_delta.clear();
            }
            assert_eq!(sp.hud_rects.len(), 1);
            let r = sp.hud_rects[0];
            assert!(r.left() >= -1.0 && r.right() <= win_w + 1.0);
            if check_tablet_h {
                assert!(r.height() <= 270.0, "Tablet height exceeded 270px: {}", r.height());
            }
        }
    }

    #[test]
    fn test_v106_update04_site_frame_commands_typologies_and_single_island() {
        use crate::core::gis::SiteFrameSystem;
        use crate::models::StructuralMember;
        use crate::theme::MacTheme;
        use crate::views::{AiAssistantView, BuildView, UniversalCanvasState};
        use egui::{Rect, Vec2};

        let mut sp = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let mut ai = AiAssistantView::default();
        let members: Vec<StructuralMember> = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);

        canvas.world_map.set_center(-6.2088, 106.8456);
        let acts = sp.execute_spatial_input(
            "/site-frame 5 6 dual b1",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(acts.sync_fem_and_earth);
        assert_eq!(canvas.site_frame_config.system, SiteFrameSystem::DualShearWallCore);
        assert_eq!(canvas.site_frame_config.basement_levels, 1);
        assert_eq!(canvas.site_frame_config.stories, 5);
        assert!(canvas
            .last_site_frame_report
            .as_ref()
            .is_some_and(|r| r.shear_wall_count > 0 && r.basement_levels == 1));
        assert!(build.bim_bus.project.levels.iter().any(|l| l.elevation_mm < 0.0));

        let _ = sp.execute_spatial_input(
            "/site-frame 4 8 steel",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(canvas.site_frame_config.system, SiteFrameSystem::SteelWfFrame);
        assert!(build.bim_bus.project.columns.iter().all(|c| c.is_wf_profile));
        assert!(build.bim_bus.project.runs.iter().all(|r| r.is_wf_profile));

        // Verify Single Dynamic Island zero-overflow across Desktop / Tablet (<= 270px) / Mobile
        for (win_w, win_h, check_tablet_h) in [
            (1280.0_f32, 800.0_f32, false),
            (768.0_f32, 900.0_f32, true),
            (390.0_f32, 844.0_f32, false),
        ] {
            let ctx = egui::Context::default();
            for _ in 0..2 {
                let input = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        egui::Pos2::ZERO,
                        Vec2::new(win_w, win_h),
                    )),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(input, |ui| {
                    let _ = sp.render_hud_overlays(
                        ui.ctx(),
                        &theme,
                        &mut canvas,
                        &mut build,
                        &mut ai,
                        &members,
                        &projects,
                        &mut db_components,
                    );
                });
                out.textures_delta.clear();
            }
            assert_eq!(sp.hud_rects.len(), 1);
            let r = sp.hud_rects[0];
            assert!(r.left() >= -1.0 && r.right() <= win_w + 1.0);
            if check_tablet_h {
                assert!(r.height() <= 270.0, "Tablet height exceeded 270px: {}", r.height());
            }
        }
    }

    #[test]
    fn test_v106_update05_solve_audit_fix_command_and_upgraded_loading_page() {
        use crate::models::StructuralMember;
        use crate::views::{AiAssistantView, BuildView, UniversalCanvasState};

        let mut sp = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus =
            crate::core::BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        let mut ai = AiAssistantView::default();
        let members: Vec<StructuralMember> = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        let _ = sp.execute_spatial_input(
            "/solve-audit fix",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(sp.calc_trace_drawer_open);
        assert!(canvas.last_auto_size_report.is_some());
        assert!(canvas
            .last_e2e_audit
            .as_ref()
            .is_some_and(|r| r.calc_trace.len() == 11));

        // Verify upgraded initial loading page retains all invariants + adds new telemetry/polish
        let html = include_str!("../../../../index.html");
        for tok in [
            "v1.0.7",
            "ICON_GRAPH_NODES",
            "ICON_GRAPH_EDGES",
            "artFront",
            "artHind",
            "#F48120",
            "#FAAD3F",
            "#404041",
            "EigenThink 4B Local AI",
            "46 deterministic solvers",
            "S-100 to S-123",
            "eg-webgpu-diag-card",
            "Copy Diagnostic Report",
            "Safari 26+",
            "eg-fade-in-up",
            "requestAdapter",
            "MB/s",
            "Local-First",
            "eg-corner-mark",
        ] {
            assert!(html.contains(tok), "index.html missing '{tok}'");
        }
    }

    #[test]
    fn test_v107_u03_slash_solve_audit_pareto_and_apply_command() {
        let mut sp = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let parcel = crate::core::gis::build_rectangular_site_parcel(
            "Lot Cmd",
            (-6.2088, 106.8456),
            18.0,
            12.0,
            0.0,
            3.0,
        )
        .expect("parcel");
        let (proj, _) = crate::core::gis::build_site_fitted_bim_project_with_config(
            &parcel,
            &crate::core::gis::SiteFrameConfig {
                stories: 2,
                bay_span_m: 6.0,
                story_height_m: 3.5,
                system: crate::core::gis::SiteFrameSystem::RcMomentFrame,
                basement_levels: 0,
                align_to_parcel_edge: false,
                auto_size_sections: true,
            },
        );
        build.bim_bus = crate::core::BimCommandBus::from_project(proj);
        let mut ai = AiAssistantView::default();
        let members: Vec<StructuralMember> = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        let _ = sp.execute_spatial_input(
            "/solve-audit pareto carbon",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(sp.calc_trace_drawer_open);
        assert!(canvas
            .last_pareto_report
            .as_ref()
            .is_some_and(|r| r.variants.len() == 3));
        assert!(canvas
            .last_e2e_audit
            .as_ref()
            .is_some_and(|r| r.calc_trace.len() == 11));
    }

    #[test]
    fn test_v107_u04_slash_solve_audit_code_switcher() {
        let mut sp = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let parcel = crate::core::gis::build_rectangular_site_parcel(
            "Lot Code",
            (-6.2088, 106.8456),
            18.0,
            12.0,
            0.0,
            3.0,
        )
        .expect("parcel");
        let (proj, _) = crate::core::gis::build_site_fitted_bim_project_with_config(
            &parcel,
            &crate::core::gis::SiteFrameConfig {
                stories: 2,
                bay_span_m: 6.0,
                story_height_m: 3.5,
                system: crate::core::gis::SiteFrameSystem::RcMomentFrame,
                basement_levels: 0,
                align_to_parcel_edge: false,
                auto_size_sections: true,
            },
        );
        build.bim_bus = crate::core::BimCommandBus::from_project(proj);
        let mut ai = AiAssistantView::default();
        let members: Vec<StructuralMember> = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        let _ = sp.execute_spatial_input(
            "/solve-audit code ec",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(
            canvas.design_overrides.design_code,
            crate::core::DesignCodeStandard::Eurocode2023
        );
        assert!(canvas
            .last_e2e_audit
            .as_ref()
            .is_some_and(|r| r.calc_trace[3].code_clause.contains("EN 1990")));

        let _ = sp.execute_spatial_input(
            "/solve-audit code asce",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(
            canvas.design_overrides.design_code,
            crate::core::DesignCodeStandard::AsceAci2022
        );
        assert!(canvas
            .last_e2e_audit
            .as_ref()
            .is_some_and(|r| r.calc_trace[0].code_clause.contains("ASCE 7-22")));

        let _ = sp.execute_spatial_input(
            "/solve-audit code sni",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(
            canvas.design_overrides.design_code,
            crate::core::DesignCodeStandard::Sni2019
        );
        assert!(canvas
            .last_e2e_audit
            .as_ref()
            .is_some_and(|r| r.calc_trace[0].code_clause.contains("SNI 1726")));
    }

    #[test]
    fn test_v106_update06_layered_domain_hub_no_welcome_banner_and_view2d_commands() {
        // 1. Ensure "Welcome to EigenGraph" copy is completely removed from startup UI.
        let lp_src = include_str!("../launchpad_ui.rs");
        let app_src = include_str!("../../../app.rs");
        assert!(
            !lp_src.contains("Welcome to EigenGraph"),
            "launchpad_ui.rs must not contain 'Welcome to EigenGraph'"
        );
        assert!(
            !app_src.contains("Welcome to EigenGraph"),
            "app.rs must not contain 'Welcome to EigenGraph'"
        );

        // 2. Verify all 11 RibbonCategoryTab variants partition cleanly across the 4 domains.
        let mut seen = Vec::new();
        for &dom in &WorkspaceDomainLayer::DOMAINS {
            assert!(!dom.tabs().is_empty());
            for &t in dom.tabs() {
                assert_eq!(WorkspaceDomainLayer::for_tab(t), dom);
                assert!(!seen.contains(&t), "duplicate tab {t:?} across domains");
                seen.push(t);
            }
        }
        assert_eq!(seen.len(), RibbonCategoryTab::ALL.len());

        // 3. Domain transitions & /view2d subcommands.
        let mut spatial = SpatialWorkspaceState::default();
        assert_eq!(spatial.active_domain_layer, WorkspaceDomainLayer::Hub);
        spatial.enter_domain_layer(WorkspaceDomainLayer::SiteAndEarth);
        assert_eq!(spatial.active_domain_layer, WorkspaceDomainLayer::SiteAndEarth);
        assert_eq!(spatial.active_ribbon_tab, RibbonCategoryTab::Planning);
        spatial.collapse_dynamic_island();
        assert_eq!(spatial.active_domain_layer, WorkspaceDomainLayer::Hub);

        let mut uc = UniversalCanvasState::default();
        let mut build = crate::views::build::BuildView::default();
        build.bim_bus =
            crate::core::BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        let mut ai = crate::views::ai_assistant::AiAssistantView::default();
        let mut members = Vec::new();
        let projects = Vec::new();

        spatial.execute_spatial_input(
            "/view2d dcr on",
            &mut uc,
            &mut build,
            &mut ai,
            &mut members,
            &projects,
            &mut Vec::new(),
        );
        assert!(uc.ortho_2d.show_dcr_colors);
        spatial.execute_spatial_input(
            "/view2d dims off",
            &mut uc,
            &mut build,
            &mut ai,
            &mut members,
            &projects,
            &mut Vec::new(),
        );
        assert!(!uc.ortho_2d.show_auto_dimensions);
        spatial.execute_spatial_input(
            "/view2d tags off",
            &mut uc,
            &mut build,
            &mut ai,
            &mut members,
            &projects,
            &mut Vec::new(),
        );
        assert!(!uc.ortho_2d.show_member_tags);

        // 4. Responsive single-island HUD verification across Hub & Domain modes.
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        let mut db_components = Vec::new();
        for (mode_idx, dom) in [WorkspaceDomainLayer::Hub, WorkspaceDomainLayer::SiteAndEarth]
            .into_iter()
            .enumerate()
        {
            for (win_w, win_h) in [(1280.0_f32, 800.0_f32), (768.0, 900.0), (390.0, 844.0)] {
                let ctx = egui::Context::default();
                let mut sp = SpatialWorkspaceState::default();
                sp.mobile_deck_pinned = true;
                sp.enter_domain_layer(dom);
                let mut canvas = UniversalCanvasState::default();
                for _ in 0..2 {
                    let raw = egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(
                            egui::Pos2::ZERO,
                            Vec2::new(win_w, win_h),
                        )),
                        ..Default::default()
                    };
                    let mut out = ctx.run_ui(raw, |ui| {
                        let _ = sp.render_hud_overlays(
                            ui.ctx(),
                            &theme,
                            &mut canvas,
                            &mut build,
                            &mut ai,
                            &members,
                            &projects,
                            &mut db_components,
                        );
                    });
                    out.textures_delta.clear();
                }
                assert_eq!(sp.hud_rects.len(), 1, "Expected 1 Dynamic Island (mode {mode_idx}, {win_w}x{win_h})");
                if win_w == 768.0 {
                    assert!(
                        sp.hud_rects[0].height() <= 270.0,
                        "Tablet Dynamic Island exceeded 270px: {:.1} (dom={dom:?})",
                        sp.hud_rects[0].height()
                    );
                }
            }
        }
    }

    #[test]
    fn test_v106_update07_top_icons_in_middle_toolbox_info_parametric_above_and_s123_commands() {
        let mut spatial = SpatialWorkspaceState::default();
        let mut uc = UniversalCanvasState::default();
        let mut build = crate::views::build::BuildView::default();
        build.bim_bus =
            crate::core::BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        let mut ai = crate::views::ai_assistant::AiAssistantView::default();
        let mut members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        // 1. Slash commands /s123, /export-audit, /export-earthwork
        assert!(SLASH_COMMANDS.iter().any(|s| s.cmd == "/s123"));
        assert!(SLASH_COMMANDS.iter().any(|s| s.cmd == "/export-audit"));
        assert!(SLASH_COMMANDS.iter().any(|s| s.cmd == "/export-earthwork"));

        let a_s123 = spatial.execute_spatial_input(
            "/s123",
            &mut uc,
            &mut build,
            &mut ai,
            &mut members,
            &projects,
            &mut db_components,
        );
        assert!(a_s123.export_sheet_s123_site_audit);

        let a_acsv = spatial.execute_spatial_input(
            "/export-audit csv",
            &mut uc,
            &mut build,
            &mut ai,
            &mut members,
            &projects,
            &mut db_components,
        );
        assert!(a_acsv.export_site_audit_csv);

        let a_ajson = spatial.execute_spatial_input(
            "/export-audit json",
            &mut uc,
            &mut build,
            &mut ai,
            &mut members,
            &projects,
            &mut db_components,
        );
        assert!(a_ajson.export_site_audit_json);

        uc.active_site_parcel = crate::core::gis::build_rectangular_site_parcel(
            "Lot 7",
            (-6.2088, 106.8456),
            20.0,
            16.0,
            0.0,
            2.5,
        );
        let a_ew = spatial.execute_spatial_input(
            "/export-earthwork json",
            &mut uc,
            &mut build,
            &mut ai,
            &mut members,
            &projects,
            &mut db_components,
        );
        assert!(a_ew.export_earthwork_json);

        // 2. Parametric edit strip collapses cleanly with Dynamic Island
        spatial.parametric_edit_strip_open = true;
        spatial.collapse_dynamic_island();
        assert!(!spatial.parametric_edit_strip_open);

        // 3. Single Dynamic Island & Tablet <= 270px across Hub, Domain, and Parametric-open modes
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        for (dom, param_open) in [
            (WorkspaceDomainLayer::Hub, false),
            (WorkspaceDomainLayer::SiteAndEarth, false),
            (WorkspaceDomainLayer::Hub, true),
        ] {
            for (win_w, win_h) in [(1280.0_f32, 800.0_f32), (768.0, 900.0), (390.0, 844.0)] {
                let ctx = egui::Context::default();
                let mut sp = SpatialWorkspaceState::default();
                sp.mobile_deck_pinned = true;
                sp.parametric_edit_strip_open = param_open;
                sp.enter_domain_layer(dom);
                let mut canvas = UniversalCanvasState::default();
                for _ in 0..2 {
                    let raw = egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(
                            egui::Pos2::ZERO,
                            Vec2::new(win_w, win_h),
                        )),
                        ..Default::default()
                    };
                    let mut out = ctx.run_ui(raw, |ui| {
                        let _ = sp.render_hud_overlays(
                            ui.ctx(),
                            &theme,
                            &mut canvas,
                            &mut build,
                            &mut ai,
                            &members,
                            &projects,
                            &mut db_components,
                        );
                    });
                    out.textures_delta.clear();
                }
                assert_eq!(sp.hud_rects.len(), 1);
                if win_w == 768.0 {
                    assert!(
                        sp.hud_rects[0].height() <= 270.0,
                        "Tablet Dynamic Island exceeded 270px: {:.1} (dom={dom:?}, param={param_open})",
                        sp.hud_rects[0].height()
                    );
                }
            }
        }
    }

    #[test]
    fn test_v106_update08_math_equation_rendering_theme_typography_and_42_tool_parity() {
        use crate::core::{
            format_equation_svg_tspans, parse_equation_runs, registered_tool_names,
            EquationRunKind,
        };
        use crate::core::web_bridge::WebLlmChatReply;

        // 1. Equation formatter + theme typography invariants
        let runs = parse_equation_runs("S_DS = (2/3)*F_a*S_s ; T_a = C_t*h_n^x");
        assert!(runs.iter().any(|r| r.kind == EquationRunKind::Subscript && r.text == "DS"));
        assert!(runs.iter().any(|r| r.kind == EquationRunKind::Superscript && r.text == "x"));
        let svg_eq = format_equation_svg_tspans("E_c = 4700*sqrt(f'_c)");
        assert!(svg_eq.contains("baseline-shift=\"sub\""));
        assert!(!svg_eq.contains("<image"));

        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        assert_eq!(theme.bg_canvas, Color32::from_rgb(18, 18, 20));
        let job = theme.build_equation_layout_job("V = C_s*W ; Delta <= Delta_a", 12.6);
        assert!(!job.sections.is_empty());
        let ctx = egui::Context::default();
        theme.apply_to_ctx(&ctx);
        let style = ctx.style_of(egui::Theme::Dark);
        assert!(style.text_styles[&egui::TextStyle::Body].size >= 13.0);

        // 2. 46-tool parity across Rust registry, capabilities.json, llms.txt, and ml/eigenthink
        let names = registered_tool_names();
        assert_eq!(names.len(), 46);
        let caps: serde_json::Value =
            serde_json::from_str(include_str!("../../../../api/capabilities.json"))
                .expect("valid capabilities.json");
        assert_eq!(caps["metrics"]["ai_tool_count"], 46);
        assert_eq!(caps["ai_agent"]["tool_count"], 46);
        assert_eq!(caps["metrics"]["sheet_count"], 32);
        let llms = include_str!("../../../../llms.txt");
        assert!(llms.contains("46 Deterministic Rust AI Tools"));
        assert!(llms.contains("S-123"));
        let gen_py = include_str!("../../../../ml/eigenthink/generate_dataset.py");
        let eval_py = include_str!("../../../../ml/eigenthink/eval_eigenthink.py");
        assert!(eval_py.contains("len(REGISTERED_TOOLS) == 46"));
        for tool in [
            "control_real_earth",
            "manage_site_parcel_and_frame",
            "control_ortho_2d_view",
            "run_site_code_audit",
            "export_site_deliverables",
        ] {
            assert!(gen_py.contains(tool), "generate_dataset.py missing {tool}");
            assert!(eval_py.contains(tool), "eval_eigenthink.py missing {tool}");
            assert!(llms.contains(tool), "llms.txt missing {tool}");
        }

        // 3. End-to-end WebLLM dispatch for the 5 new tools
        let mut spatial = SpatialWorkspaceState::default();
        spatial.webllm_json_tools_enabled = true;
        let mut canvas = UniversalCanvasState::default();
        let mut build = crate::views::build::BuildView::default();
        build.bim_bus =
            crate::core::BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        let mut ai = crate::views::ai_assistant::AiAssistantView::default();

        let act = spatial.handle_webllm_reply(
            WebLlmChatReply {
                request_id: 1068,
                ok: true,
                text: concat!(
                    r#"<tool_call>{"name":"control_real_earth","arguments":{"basemap":"hybrid","contours_enabled":true,"slope_hazard_enabled":true}}</tool_call>"#,
                    r#"<tool_call>{"name":"control_ortho_2d_view","arguments":{"mode":"plan","show_dcr_colors":true,"show_auto_dimensions":true}}</tool_call>"#,
                    r#"<tool_call>{"name":"run_site_code_audit","arguments":{"auto_size_to_pass":false,"open_calc_trace":true,"export_sheet_s123":true}}</tool_call>"#,
                    r#"<tool_call>{"name":"export_site_deliverables","arguments":{"kind":"audit_csv"}}</tool_call>"#,
                )
                .to_string(),
                error: None,
                model: "EigenThink-Qwen3.5-4B-q4f16_1-MLC".to_string(),
            },
            &mut canvas,
            &mut build,
            &mut ai,
        );
        assert!(canvas.live_dem_contours_enabled);
        assert!(canvas.live_slope_hazard_enabled);
        assert!(canvas.ortho_2d.show_dcr_colors);
        assert!(act.export_sheet_s123_site_audit);
        assert!(act.export_site_audit_csv);
    }

    #[test]
    fn test_v1060_milestone_release_version_catalog_responsive_and_ci_parity() {
        assert_eq!(env!("CARGO_PKG_VERSION"), "1.0.7");
        let index_html = include_str!("../../../../index.html");
        assert!(index_html.contains("v1.0.7"));
        assert!(index_html.contains("\"softwareVersion\": \"1.0.7\""));
        assert!(index_html.contains("46 deterministic solvers"));
        assert!(index_html.contains("S-100 to S-123"));
        for forbidden in ["#ff2414", "#d9143f", "#511260", "#c084fc", "huggingface.co"] {
            assert!(!index_html.contains(forbidden), "index.html must not contain {forbidden}");
        }
        assert!(include_str!("../../../../sw.js").contains("eigengraph-pwa-v1.0.7-cf1"));
        assert!(include_str!("../../../../README.md").contains("v1.0.7"));
        assert!(include_str!("../../../../llms.txt").contains("v1.0.7"));
        assert!(include_str!("../../../../docs/README.md").contains("v1.0.7"));
        let changelog = include_str!("../../../../docs/CHANGELOG.md");
        assert!(changelog.contains("[v1.0.6]"));
        assert!(changelog.contains("Phase 106"));

        let caps: serde_json::Value =
            serde_json::from_str(include_str!("../../../../api/capabilities.json"))
                .expect("valid api/capabilities.json");
        assert_eq!(caps["version"].as_str(), Some("1.0.7"));
        assert_eq!(caps["metrics"]["engineering_milestones"], 37);
        assert_eq!(caps["metrics"]["ai_tool_count"], 46);
        assert_eq!(caps["metrics"]["sheet_count"], 32);

        assert_eq!(crate::views::settings::ENGINEERING_MATH_CATALOG.len(), 37);
        assert!(crate::views::settings::ENGINEERING_MATH_CATALOG
            .iter()
            .any(|s| s.category_badge == "v1.0.6 Release"));

        // Full responsive QA across Desktop, Tablet (<= 270px), and Mobile
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        let mut build = crate::views::build::BuildView::default();
        build.bim_bus =
            crate::core::BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        let mut ai = crate::views::ai_assistant::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();
        for (win_w, win_h) in [(1280.0_f32, 800.0_f32), (768.0, 900.0), (390.0, 844.0)] {
            let ctx = egui::Context::default();
            let mut sp = SpatialWorkspaceState::default();
            sp.mobile_deck_pinned = true;
            let mut canvas = UniversalCanvasState::default();
            for _ in 0..2 {
                let raw = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        egui::Pos2::ZERO,
                        Vec2::new(win_w, win_h),
                    )),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(raw, |ui| {
                    let _ = sp.render_hud_overlays(
                        ui.ctx(),
                        &theme,
                        &mut canvas,
                        &mut build,
                        &mut ai,
                        &members,
                        &projects,
                        &mut db_components,
                    );
                });
                out.textures_delta.clear();
            }
            assert_eq!(sp.hud_rects.len(), 1);
            let r = sp.hud_rects[0];
            assert!(
                r.left() >= -1.0 && r.right() <= win_w + 1.0,
                "Dynamic Island overflowed {win_w}: {r:?}"
            );
            if win_w == 768.0 {
                assert!(
                    r.height() <= 270.0,
                    "Tablet Dynamic Island exceeded 270px: {:.1}",
                    r.height()
                );
            }
        }
    }

    #[test]
    fn test_v107_u05_view2d_align_edit_pack_and_horse_kinematics() {
        let mut sp = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let parcel = crate::core::gis::build_rectangular_site_parcel(
            "Rotated 25 deg Lot",
            (-6.2088, 106.8456),
            24.0,
            18.0,
            25.0,
            2.0,
        )
        .expect("rotated 25 deg parcel");
        let cfg = crate::core::gis::SiteFrameConfig {
            stories: 2,
            basement_levels: 0,
            bay_span_m: 6.0,
            story_height_m: 3.5,
            system: crate::core::gis::SiteFrameSystem::RcMomentFrame,
            align_to_parcel_edge: true,
            auto_size_sections: false,
        };
        let (bim, _) = crate::core::gis::build_site_fitted_bim_project_with_config(&parcel, &cfg);
        canvas.active_site_parcel = Some(parcel);
        build.bim_bus = crate::core::BimCommandBus::from_project(bim);
        let mut ai = AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        for cmd in ["/view2d plan", "/view2d align on", "/view2d sec x 2.0", "/view2d pack"] {
            let _ = sp.execute_spatial_input(
                cmd,
                &mut canvas,
                &mut build,
                &mut ai,
                &members,
                &projects,
                &mut db_components,
            );
        }
        assert!(canvas.ortho_2d.align_to_parcel);
        assert_eq!(
            canvas.ortho_2d.section_line_axis,
            crate::views::universal_canvas::Ortho2DViewMode::SectionX
        );
        assert!((canvas.ortho_2d.section_cut_offset_mm - 2000.0).abs() < 1e-6);

        // Select first column and resize via /view2d edit 550 550
        let col_id = build.bim_bus.project.columns[0].id;
        canvas.highlighted_bim_element = Some((crate::core::BimElementKind::Column, col_id));
        let _ = sp.execute_spatial_input(
            "/view2d edit 550 550",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!((build.bim_bus.project.columns[0].width_mm - 550.0).abs() < 1e-6);
        assert!((build.bim_bus.project.columns[0].depth_mm - 550.0).abs() < 1e-6);
        assert_eq!(build.bim_bus.project.columns[0].profile_name, "C550x550");

        // Verify loading page preserves all legacy tokens AND contains natural horse gallop fixes
        let html = include_str!("../../../../index.html");
        for tok in [
            "ICON_GRAPH_NODES",
            "ICON_GRAPH_EDGES",
            "ICON_NEAR_FRONT_SET",
            "ICON_FAR_FRONT_SET",
            "isAnimatedBridgeEdge",
            "artFront",
            "artHind",
            "suspensionLift",
            "groundAdjustY",
            "#F48120",
            "#FAAD3F",
            "#404041",
        ] {
            assert!(html.contains(tok), "index.html missing '{tok}'");
        }
    }

    #[test]
    fn test_v107_u06_collab_merge_commit_bcf_commands_and_review_hub_ui() {
        let mut sp = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus =
            crate::core::BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        let mut ai = AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        // Bind a selected column so `/pin add` captures its canonical IFCX UUID
        let col_id = build.bim_bus.project.columns[0].id;
        canvas.highlighted_bim_element = Some((crate::core::BimElementKind::Column, col_id));

        let _ = sp.execute_spatial_input(
            "/pin add Check shear wall",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(canvas.review_pins_bcf.len(), 1);
        assert!(canvas.review_pins_bcf[0].ifcx_uuid.is_some());
        assert!(!canvas.review_pins_bcf[0].topic_guid.is_empty());

        let _ = sp.execute_spatial_input(
            "/pin resolve 1",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(
            canvas.review_pins_bcf[0].status,
            crate::core::IfcxReviewPinStatus::Resolved
        );
        let _ = sp.execute_spatial_input(
            "/pin reopen 1",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(
            canvas.review_pins_bcf[0].status,
            crate::core::IfcxReviewPinStatus::Open
        );
        let act_xml = sp.execute_spatial_input(
            "/pin bcf",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_xml.export_bcf_21_xml);

        let _ = sp.execute_spatial_input(
            "/pin panel",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(sp.collab_ribbon_layer, CollabRibbonLayer::ReviewPinsBcf);

        // Run peer 3-way merge -> batch resolve -> commit into SHA-256 chain -> verify
        let _ = canvas.run_peer_three_way_ifcx_merge(&build.bim_bus.project, &members);
        let _ = sp.execute_spatial_input(
            "/merge-ifcx resolve all incoming",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        let _ = sp.execute_spatial_input(
            "/merge-ifcx commit Peer Approved",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(canvas.collab_state.checkpoints.len() >= 2);
        assert_eq!(canvas.collab_state.verify_chain(), (true, 0));

        let _ = sp.execute_spatial_input(
            "/collab-ifcx verify",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );

        // Verify responsive single Dynamic Island across Desktop, Tablet, and Mobile
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        for layer in [
            CollabRibbonLayer::PeerRelayAndMerge,
            CollabRibbonLayer::ReviewPinsBcf,
        ] {
            for (win_w, win_h) in [(1280.0_f32, 800.0_f32), (768.0, 900.0), (390.0, 844.0)] {
                let ctx = egui::Context::default();
                sp.open_collab_drawer(0);
                sp.collab_ribbon_layer = layer.clone();
                for _ in 0..2 {
                    let raw = egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(
                            egui::Pos2::ZERO,
                            Vec2::new(win_w, win_h),
                        )),
                        ..Default::default()
                    };
                    let mut out = ctx.run_ui(raw, |ui| {
                        let _ = sp.render_hud_overlays(
                            ui.ctx(),
                            &theme,
                            &mut canvas,
                            &mut build,
                            &mut ai,
                            &members,
                            &projects,
                            &mut db_components,
                        );
                    });
                    out.textures_delta.clear();
                }
                assert_eq!(sp.hud_rects.len(), 1);
                let r = sp.hud_rects[0];
                assert!(
                    r.left() >= -1.0 && r.right() <= win_w + 1.0,
                    "Collab {layer:?} overflowed {win_w}: {r:?}"
                );
            }
        }
    }

    #[test]
    fn test_v107_u07_viewcube_projection_hit_test_and_drainage_borehole_commands() {
        use crate::views::universal_canvas::{
            hit_test_viewcube, project_viewcube_faces, ViewCubeFace, ViewCubeHitTarget,
        };

        let center = egui::Pos2::new(100.0, 100.0);
        let cube_rect = Rect::from_center_size(center, Vec2::splat(74.0));
        let home_rect = Rect::from_min_size(
            egui::Pos2::new(cube_rect.left() - 4.0, cube_rect.top()),
            Vec2::splat(18.0),
        );

        // 1. Nadir top-down shows ONLY TOP face
        let nadir_faces = project_viewcube_faces(center, 18.0, 0.0, 0.0);
        assert_eq!(nadir_faces.len(), 1);
        assert_eq!(nadir_faces[0].face, ViewCubeFace::Top);

        // 2. Front oblique shows TOP + SOUTH
        let front_faces = project_viewcube_faces(center, 18.0, 0.0, 60.0);
        assert_eq!(front_faces.len(), 2);
        assert!(front_faces.iter().any(|f| f.face == ViewCubeFace::Top));
        assert!(front_faces.iter().any(|f| f.face == ViewCubeFace::South));

        // 3. Isometric 45 deg shows 3 faces (Top, South, West)
        let iso_faces = project_viewcube_faces(center, 18.0, 45.0, 38.0);
        assert_eq!(iso_faces.len(), 3);
        assert!(iso_faces.iter().any(|f| f.face == ViewCubeFace::Top));
        assert!(iso_faces.iter().any(|f| f.face == ViewCubeFace::South));
        assert!(iso_faces.iter().any(|f| f.face == ViewCubeFace::West));

        // 4. Hit-testing Home, Top face, South face, and North cardinal badge
        assert_eq!(
            hit_test_viewcube(home_rect.center(), cube_rect, home_rect, 45.0, 38.0),
            Some(ViewCubeHitTarget::Home)
        );
        assert_eq!(
            hit_test_viewcube(center, cube_rect, home_rect, 0.0, 0.0),
            Some(ViewCubeHitTarget::Face(ViewCubeFace::Top))
        );
        let south_c = front_faces
            .iter()
            .find(|f| f.face == ViewCubeFace::South)
            .unwrap()
            .center;
        assert_eq!(
            hit_test_viewcube(south_c, cube_rect, home_rect, 0.0, 60.0),
            Some(ViewCubeHitTarget::Face(ViewCubeFace::South))
        );
        let north_badge = egui::Pos2::new(center.x, center.y - cube_rect.width() * 0.43);
        assert_eq!(
            hit_test_viewcube(north_badge, cube_rect, home_rect, 0.0, 0.0),
            Some(ViewCubeHitTarget::CardinalNorth)
        );
        assert_eq!(
            ViewCubeHitTarget::Face(ViewCubeFace::Top).target_orientation(),
            (None, Some(0.0))
        );
        assert_eq!(
            ViewCubeHitTarget::Home.target_orientation(),
            (Some(35.0), Some(38.0))
        );

        // 5. Slash commands: /viewcube, /drainage, and /borehole add|grid|list|clear
        let mut sp = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus =
            crate::core::BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        let mut ai = AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        for cmd in [
            "/viewcube iso",
            "/viewcube front",
            "/drainage rain 150",
            "/borehole add 5 5 120 2.0",
            "/borehole grid",
            "/borehole list",
        ] {
            let _ = sp.execute_spatial_input(
                cmd,
                &mut canvas,
                &mut build,
                &mut ai,
                &members,
                &projects,
                &mut db_components,
            );
        }
        assert!(canvas.show_drainage_overlay);
        assert!((canvas.drainage_rainfall_mm_hr - 150.0).abs() < 1e-6);
        assert!(canvas.cached_drainage_report.is_some());
        assert_eq!(canvas.subsurface_ssi.site_boreholes.len(), 5);
        assert!((canvas.subsurface_ssi.site_boreholes[0].allowable_bearing_kpa - 120.0).abs() < 1e-6);

        let _ = sp.execute_spatial_input(
            "/borehole clear",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(canvas.subsurface_ssi.site_boreholes.is_empty());
    }

    #[test]
    fn test_v107_u08_modular_js_bridges_sw_precache_cargo_wasm_and_split_tests() {
        // 1. index.html is modularized (< 90 KB) and loads all 3 external JS bridges via Trunk copy-file
        let index_html = include_str!("../../../../index.html");
        assert!(
            index_html.len() < 90_000,
            "index.html should stay slim after extracting JS bridges (got {} bytes)",
            index_html.len()
        );
        assert!(!index_html.contains("huggingface.co"));
        let sw_js = include_str!("../../../../sw.js");
        assert!(sw_js.contains("eigengraph-pwa-v1.0.7-cf1"));
        for js_rel in [
            "js/vault_bridge.js",
            "js/worker_webllm_bridge.js",
            "js/earth_tiles_bridge.js",
        ] {
            assert!(
                index_html.contains(&format!("href=\"{js_rel}\"")),
                "index.html missing Trunk copy-file link for {js_rel}"
            );
            assert!(
                index_html.contains(&format!("src=\"/{js_rel}\"")),
                "index.html missing script tag for /{js_rel}"
            );
            assert!(
                sw_js.contains(&format!("'/{js_rel}'")),
                "sw.js PRECACHE_URLS missing '/{js_rel}'"
            );
        }

        // 2. Extracted JS bridge namespaces & security invariants
        let vault_js = include_str!("../../../../js/vault_bridge.js");
        let worker_js = include_str!("../../../../js/worker_webllm_bridge.js");
        let earth_js = include_str!("../../../../js/earth_tiles_bridge.js");
        assert!(vault_js.contains("EigenGraphVaultBridge"));
        assert!(vault_js.contains("EigenGraphImageRefBridge"));
        assert!(vault_js.contains("startFileStream"));
        assert!(vault_js.contains("lazyFiles"));
        assert!(!vault_js.contains("64 * 1024 * 1024"));
        assert!(worker_js.contains("EigenGraphWorkerBridge"));
        assert!(worker_js.contains("EigenGraphWebLlmBridge"));
        assert!(worker_js.contains("Qwen3.5-4B-q4f16_1-MLC"));
        assert!(worker_js.contains("models.eigengraph.net/eigenthink-4b"));
        assert!(!worker_js.contains("huggingface.co"));
        assert!(earth_js.contains("EigenGraphGeoStreamBridge"));
        assert!(earth_js.contains("EigenGraphTileBridge"));
        assert!(earth_js.contains("eigengraph-earth-cache-v1"));

        // 3. Cargo.toml WASM optimization profile, native-scoped backends & legacy-pillars feature
        let cargo_toml = include_str!("../../../../Cargo.toml");
        assert!(cargo_toml.contains("version = \"1.0.7\""));
        assert!(cargo_toml.contains("default = [\"legacy-pillars\"]"));
        assert!(cargo_toml.contains("legacy-pillars = []"));
        assert!(cargo_toml.contains("opt-level = \"s\""));
        assert!(cargo_toml.contains("panic = \"abort\""));
        assert!(cargo_toml.contains("[target.'cfg(not(target_arch = \"wasm32\"))'.dependencies]"));
        let deps_only = cargo_toml
            .split("[target.'cfg(not(target_arch = \"wasm32\"))'.dependencies]")
            .next()
            .expect("split native target deps");
        for native_feat in ["\"wayland\"", "\"x11\"", "\"metal\"", "\"vulkan\"", "\"dx12\""] {
            assert!(
                !deps_only.contains(native_feat),
                "Native-only feature {native_feat} must not appear in unconditional [dependencies]"
            );
        }

        // 4. Modular spatial_workspace/tests/ layout sanity
        let mod_rs = include_str!("mod.rs");
        for submod in [
            "mod core_phases_tests;",
            "mod studios_v08x_tests;",
            "mod ribbon_v09x_tests;",
            "mod v10x_releases_tests;",
        ] {
            assert!(mod_rs.contains(submod), "tests/mod.rs missing {submod}");
        }
    }

    #[test]
    fn test_v107_u09_ai_tool_parity_46_ml_pipeline_and_opensees_vv12() {
        use crate::core::agent_tools::registered_tool_names;
        use crate::core::web_bridge::WebLlmChatReply;

        // 1. Cross-file 46-tool parity
        let names = registered_tool_names();
        assert_eq!(names.len(), 46);
        let caps: serde_json::Value =
            serde_json::from_str(include_str!("../../../../api/capabilities.json"))
                .expect("valid capabilities.json");
        assert_eq!(caps["version"].as_str(), Some("1.0.7"));
        assert_eq!(caps["metrics"]["ai_tool_count"], 46);
        assert_eq!(caps["ai_agent"]["tool_count"], 46);
        let llms = include_str!("../../../../llms.txt");
        assert!(llms.contains("46 Deterministic Rust AI Tools"));
        let html = include_str!("../../../../index.html");
        assert!(html.contains("46 deterministic solvers"));
        assert!(html.contains("46 deterministic Rust tools"));
        let gen_py = include_str!("../../../../ml/eigenthink/generate_dataset.py");
        let eval_py = include_str!("../../../../ml/eigenthink/eval_eigenthink.py");
        for t in [
            "run_pareto_value_engineering",
            "manage_ifcx_collab_and_bcf",
            "run_site_drainage_analysis",
            "manage_site_boreholes_and_viewcube",
        ] {
            assert!(names.contains(&t), "registry missing {t}");
            assert!(gen_py.contains(t), "generate_dataset.py missing {t}");
            assert!(eval_py.contains(t), "eval_eigenthink.py missing {t}");
            assert!(llms.contains(t), "llms.txt missing {t}");
        }

        // 2. End-to-end EigenThink <tool_call> dispatch across all 4 new tools
        let mut sp = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus =
            crate::core::BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        let mut ai = AiAssistantView::default();
        sp.webllm_json_tools_enabled = true;
        sp.webllm_tool_loop_depth = SpatialWorkspaceState::WEBLLM_MAX_TOOL_LOOP_DEPTH;

        for (req_id, payload) in [
            (
                901,
                r#"<tool_call>{"name":"run_pareto_value_engineering","arguments":{"design_code":"eurocode","apply_variant":"none","open_calc_trace":true}}</tool_call>"#,
            ),
            (
                902,
                r#"<tool_call>{"name":"manage_ifcx_collab_and_bcf","arguments":{"action":"create_pin","title":"Column cover","discipline":"STRUCT","severity":"warning","pos_enu_m":[1.0,2.0,3.0]}}</tool_call>"#,
            ),
            (
                903,
                r#"<tool_call>{"name":"run_site_drainage_analysis","arguments":{"rainfall_mm_hr":145,"runoff_coeff_c":0.68,"show_overlay":true}}</tool_call>"#,
            ),
            (
                904,
                r#"<tool_call>{"name":"manage_site_boreholes_and_viewcube","arguments":{"borehole_action":"grid","preset":"stiff_alluvium","viewcube_preset":"iso_ne"}}</tool_call>"#,
            ),
        ] {
            let _ = sp.handle_webllm_reply(
                WebLlmChatReply {
                    request_id: req_id,
                    ok: true,
                    text: payload.to_string(),
                    error: None,
                    model: "EigenThink-Qwen3.5-4B-q4f16_1-MLC".to_string(),
                },
                &mut canvas,
                &mut build,
                &mut ai,
            );
        }
        assert_eq!(canvas.design_overrides.design_code, crate::core::DesignCodeStandard::Eurocode2023);
        assert!(canvas.last_pareto_report.is_some());
        assert_eq!(canvas.review_pins_bcf.len(), 1);
        assert!(canvas.show_drainage_overlay);
        assert!(canvas.cached_drainage_report.is_some());
        assert_eq!(canvas.subsurface_ssi.site_boreholes.len(), 4);

        // 3. OpenSeesPy golden fixtures (5 cases) & V&V Trust Lab (12/12 PASS)
        let golden: serde_json::Value = serde_json::from_str(include_str!(
            "../../../../verification/opensees_ref/golden_cases.json"
        ))
        .expect("valid golden_cases.json");
        assert_eq!(golden["cases"].as_array().map(|a| a.len()), Some(5));
        assert!(include_str!("../../../../verification/opensees_ref/pinned_beam_and_modal.py")
            .contains("OPENSEES-MODAL-COL-4M"));
        let manifest = crate::core::run_open_vv_suite(&build.bim_bus.project);
        assert_eq!(manifest.total_cases, 12);
        assert_eq!(manifest.passed_cases, 12);
        assert_eq!(manifest.failed_cases, 0);
    }

    #[test]
    fn test_v1070_milestone_release_version_catalog_responsive_and_ci_parity() {
        assert_eq!(env!("CARGO_PKG_VERSION"), "1.0.7");
        let index_html = include_str!("../../../../index.html");
        assert!(index_html.contains("v1.0.7"));
        assert!(index_html.contains("\"softwareVersion\": \"1.0.7\""));
        assert!(index_html.contains("46 deterministic solvers"));
        assert!(index_html.contains("S-100 to S-123"));
        for forbidden in ["#ff2414", "#d9143f", "#511260", "#c084fc", "huggingface.co"] {
            assert!(!index_html.contains(forbidden), "index.html must not contain {forbidden}");
        }
        let sw_js = include_str!("../../../../sw.js");
        assert!(sw_js.contains("eigengraph-pwa-v1.0.7-cf1"));
        for js_rel in ["/js/vault_bridge.js", "/js/worker_webllm_bridge.js", "/js/earth_tiles_bridge.js"] {
            assert!(sw_js.contains(js_rel), "sw.js missing {js_rel}");
        }
        assert!(include_str!("../../../../README.md").contains("v1.0.7"));
        assert!(include_str!("../../../../llms.txt").contains("v1.0.7"));
        assert!(include_str!("../../../../docs/README.md").contains("v1.0.7"));
        let changelog = include_str!("../../../../docs/CHANGELOG.md");
        assert!(changelog.contains("[v1.0.7]"));
        assert!(changelog.contains("Phase 107"));

        let caps: serde_json::Value =
            serde_json::from_str(include_str!("../../../../api/capabilities.json"))
                .expect("valid api/capabilities.json");
        assert_eq!(caps["version"].as_str(), Some("1.0.7"));
        assert_eq!(caps["metrics"]["engineering_milestones"], 37);
        assert_eq!(caps["metrics"]["ai_tool_count"], 46);
        assert_eq!(caps["metrics"]["sheet_count"], 32);

        assert_eq!(crate::views::settings::ENGINEERING_MATH_CATALOG.len(), 37);
        assert!(crate::views::settings::ENGINEERING_MATH_CATALOG
            .iter()
            .any(|s| s.category_badge == "v1.0.7 Release"));

        let mut build = crate::views::build::BuildView::default();
        build.bim_bus =
            crate::core::BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        let vv = crate::core::run_open_vv_suite(&build.bim_bus.project);
        assert_eq!(vv.total_cases, 12);
        assert_eq!(vv.passed_cases, 12);
        assert_eq!(vv.failed_cases, 0);

        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        let mut ai = crate::views::ai_assistant::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();
        for (win_w, win_h) in [(1280.0_f32, 800.0_f32), (768.0, 900.0), (390.0, 844.0)] {
            let ctx = egui::Context::default();
            let mut sp = SpatialWorkspaceState::default();
            sp.mobile_deck_pinned = true;
            let mut canvas = UniversalCanvasState::default();
            for _ in 0..2 {
                let raw = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        egui::Pos2::ZERO,
                        Vec2::new(win_w, win_h),
                    )),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(raw, |ui| {
                    let _ = sp.render_hud_overlays(
                        ui.ctx(),
                        &theme,
                        &mut canvas,
                        &mut build,
                        &mut ai,
                        &members,
                        &projects,
                        &mut db_components,
                    );
                });
                out.textures_delta.clear();
            }
            assert_eq!(sp.hud_rects.len(), 1);
            let r = sp.hud_rects[0];
            assert!(
                r.left() >= -1.0 && r.right() <= win_w + 1.0,
                "Dynamic Island overflowed {win_w}: {r:?}"
            );
        }
    }
