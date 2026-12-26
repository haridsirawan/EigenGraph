use super::island_ui::BorrowedIslandHost;
use super::*;
use egui::{Color32, Frame, Margin, Vec2};
use crate::icons::AppIcon;
use crate::theme::MacTheme;

    #[test]
    fn test_phase46_slash_commands_cover_all_15_pillars_and_spatial_lenses() {
        let required = [
            "/earth",
            "/iso",
            "/top",
            "/lens dcr",
            "/lens eigengate",
            "/lens moment",
            "/lens 4d",
            "/vault",
            "/agent",
            "/planning",
            "/drafting",
            "/geometry",
            "/analysis",
            "/schedule",
            "/cost",
            "/sustainability",
            "/facility",
            "/safety",
            "/construction",
            "/automation",
            "/prediction",
            "/report",
            "/settings",
            "/classic",
        ];
        for cmd in required {
            assert!(
                SLASH_COMMANDS.iter().any(|s| s.cmd == cmd),
                "Missing required slash command {cmd}"
            );
        }
    }

    #[test]
    fn test_phase46_column_click_popup_and_transactional_resize() {
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus = crate::core::BimCommandBus::from_project(
            BimProject::sample_bimcraft_building(),
        );
        let first_col_id = build.bim_bus.project.columns[0].id;
        let fem_id = build
            .bim_bus
            .project
            .fem_id_for_bim_element(BimElementKind::Column, first_col_id)
            .expect("column maps deterministically to FEM element");
        assert!(fem_id >= 1);

        // Simulate 3D pick event
        build.last_spatial_bim_pick = Some((BimElementKind::Column, first_col_id));
        build.spatial_pick_seq = 1;
        spatial.sync_pick_events(&mut canvas, &mut build);
        assert_eq!(
            spatial.selected_target,
            Some(SmartSelectionTarget::Column(first_col_id))
        );
        assert!(spatial
            .active_context_mention(&build.bim_bus.project)
            .unwrap()
            .starts_with('@'));

        // Verify transactional ResizeColumn with Undo
        let orig_w = build.bim_bus.project.columns[0].width_mm;
        build
            .bim_bus
            .execute(BimCommand::ResizeColumn {
                column_id: first_col_id,
                width_mm: 550.0,
                depth_mm: 550.0,
                rotation_deg: 15.0,
                profile_name: "RC 550x550".to_string(),
            })
            .expect("resize column");
        assert!((build.bim_bus.project.columns[0].width_mm - 550.0).abs() < 1e-6);
        build.bim_bus.undo().expect("undo resize");
        assert!((build.bim_bus.project.columns[0].width_mm - orig_w).abs() < 1e-6);
    }

    #[test]
    fn test_phase46_spatial_hud_responsive_zero_overflow() {
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        for win_w in [1000.0_f32, 700.0, 390.0] {
            let mut spatial = SpatialWorkspaceState::default();
            let mut canvas = UniversalCanvasState::default();
            canvas.is_frozen = false;
            let mut build = BuildView::default();
            build.bim_bus = crate::core::BimCommandBus::from_project(
                BimProject::sample_bimcraft_building(),
            );
            let col_id = build.bim_bus.project.columns[0].id;
            spatial.selected_target = Some(SmartSelectionTarget::Column(col_id));
            spatial.command_input = "/".to_string();

            let mut ai = AiAssistantView::default();
            let members = vec![StructuralMember::default()];
            let projects = Vec::new();
            let mut db_components = Vec::new();
            let ctx = egui::Context::default();

            for _ in 0..2 {
                let input = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, 840.0))),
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

            for r in &spatial.hud_rects {
                assert!(
                    r.right() <= win_w + 1.0 && r.left() >= -1.0,
                    "HUD rect {r:?} overflowed viewport width {win_w}"
                );
            }
        }
    }

    #[test]
    fn test_phase46_command_dispatch_fly_lens_overlay_and_classic_toggle() {
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let mut ai = AiAssistantView::default();
        let members = vec![StructuralMember::default()];
        let projects = Vec::new();
        let mut db_components = Vec::new();

        // 1. /fly jakarta switches to EarthGlobe and anchors site
        let _ = spatial.execute_spatial_input(
            "/fly jakarta",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(spatial.active_canvas_mode, SpatialCanvasMode::EarthGlobe);
        assert!(canvas.ground_origin_anchored);
        assert!(matches!(
            spatial.selected_target,
            Some(SmartSelectionTarget::EarthSite { .. })
        ));

        // 2. /lens dcr keeps Earth 3D active with DCR% heatmap mode
        let _ = spatial.execute_spatial_input(
            "/lens dcr",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(spatial.active_lens, SpatialLens::DcrHeatmap);
        assert_eq!(spatial.active_canvas_mode, SpatialCanvasMode::EarthGlobe);
        assert!(canvas.globe_mode);
        assert_eq!(build.color_mode, "DCR%");
        assert_eq!(
            canvas.earth_bim_author.active_lens,
            crate::views::universal_canvas::EarthBimLens::DcrHeatmap
        );

        // 3. /cost summons CostBudgeting as an on-demand overlay sheet
        let _ = spatial.execute_spatial_input(
            "/cost",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(
            spatial.active_overlay_pillar,
            Some(NavigationPillar::CostBudgeting)
        );

        // 4. /classic flags switch back to classic 15-pillar sidebar mode
        let classic_act = spatial.execute_spatial_input(
            "/classic",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(classic_act.switch_to_classic_ui);
    }

    #[test]
    fn test_phase47_antigravity_add_context_and_vault_attach() {
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus = crate::core::BimCommandBus::from_project(
            BimProject::sample_bimcraft_building(),
        );
        let col_id = build.bim_bus.project.columns[0].id;
        spatial.selected_target = Some(SmartSelectionTarget::Column(col_id));

        let mut ai = AiAssistantView::default();
        let members = vec![StructuralMember::default()];
        let projects = Vec::new();
        let mut db_components = Vec::new();

        spatial.attach_context(AiContextAttachment::SelectedElement);
        spatial.attach_context(AiContextAttachment::SelectedElement);
        spatial.attach_context(AiContextAttachment::FemRedundancy);
        spatial.attach_local_file_context(
            "spec_notes.md".to_string(),
            "# ACI 318 Seismic Column Note\nUse confinement hoops @ 100mm.".into(),
        );
        assert_eq!(spatial.attached_contexts.len(), 3);

        let (chips, traces, markdown) = spatial.build_enriched_context_payload(
            &build.bim_bus.project,
            &members,
            &canvas,
        );
        assert_eq!(chips.len(), 3);
        assert!(traces.iter().any(|t| t.contains("Selected Element")));
        assert!(markdown.contains("spec_notes.md"));
        assert!(markdown.contains("FEM & EigenGate"));

        let _ = spatial.execute_spatial_input(
            "audit attached column and spec",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(spatial.turn_metadata.len() >= 2);
        assert!(ai.chat_history.last().unwrap().message.contains("Context Applied"));

        spatial.detach_context("domain:fem");
        assert_eq!(spatial.attached_contexts.len(), 2);
    }

    #[test]
    fn test_phase48_dynamic_island_hover_expand_and_responsive_zero_overflow() {
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        for win_w in [1280.0_f32, 840.0, 700.0, 390.0] {
            let mut spatial = SpatialWorkspaceState::default();
            let mut canvas = UniversalCanvasState::default();
            canvas.is_frozen = false;
            let mut build = BuildView::default();
            build.bim_bus = crate::core::BimCommandBus::from_project(
                BimProject::sample_bimcraft_building(),
            );
            let mut ai = AiAssistantView::default();
            let members = vec![StructuralMember::default()];
            let projects = Vec::new();
            let mut db_components = Vec::new();
            let ctx = egui::Context::default();

            let mut run_frame = |pointer: Option<egui::Pos2>,
                             spatial: &mut SpatialWorkspaceState,
                             canvas: &mut UniversalCanvasState,
                             build: &mut BuildView,
                             ai: &mut AiAssistantView| {
                let mut input = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, 840.0))),
                    ..Default::default()
                };
                if let Some(pos) = pointer {
                    input.events.push(egui::Event::PointerMoved(pos));
                }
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
                    let _ = spatial.render_hud_overlays_with_vault(
                        ui.ctx(),
                        &theme,
                        canvas,
                        build,
                        ai,
                        &members,
                        &projects,
                        &mut db_components,
                        &[],
                    );
                });
                out.textures_delta.clear();
            };

            // 1. Pointer away on canvas -> compact idle Dynamic Island pill
            run_frame(
                Some(egui::Pos2::new(100.0, 100.0)),
                &mut spatial,
                &mut canvas,
                &mut build,
                &mut ai,
            );
            assert!(!spatial.island_expanded_prev);
            let idle_rect = spatial.dynamic_island_rect;
            assert!(idle_rect.is_positive());

            // 2. Hover onto Dynamic Island -> automatically expands to show Vault, Context, AI & Draw controls
            run_frame(
                Some(idle_rect.center()),
                &mut spatial,
                &mut canvas,
                &mut build,
                &mut ai,
            );
            assert!(
                spatial.island_expanded_prev,
                "Dynamic Island should expand immediately on cursor hover at width {win_w}"
            );
            let hovered_rect = spatial.dynamic_island_rect;
            assert!(
                hovered_rect.height() >= idle_rect.height(),
                "Expanded Dynamic Island must grow upward cleanly"
            );

            // 3. Pin chat + context + Vault drawers open across multiple frames until full animation width and confirm zero overflow
            spatial.command_bar_expanded = true;
            spatial.context_picker_open = true;
            spatial.vault_drawer_open = true;
            spatial.attach_context(AiContextAttachment::BimGeometry);
            for _ in 0..8 {
                run_frame(
                    Some(hovered_rect.center()),
                    &mut spatial,
                    &mut canvas,
                    &mut build,
                    &mut ai,
                );
            }
            for r in &spatial.hud_rects {
                assert!(
                    r.right() <= win_w + 1.0 && r.left() >= -1.0,
                    "Dynamic Island HUD rect {r:?} overflowed viewport width {win_w}"
                );
            }

            // 4. Unpin and move cursor back to canvas -> Dynamic Island folds back to compact pill
            spatial.collapse_dynamic_island();
            run_frame(
                Some(egui::Pos2::new(60.0, 60.0)),
                &mut spatial,
                &mut canvas,
                &mut build,
                &mut ai,
            );
            assert!(!spatial.island_expanded_prev);
        }
    }

    #[test]
    fn test_phase48_manual_draw_commands_from_dynamic_island() {
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();

        let _ = SpatialManualTool::Column.apply(&mut spatial, &mut canvas, &mut build);
        assert_eq!(spatial.active_canvas_mode, SpatialCanvasMode::EarthGlobe);
        assert!(canvas.globe_mode);
        assert_eq!(build.ground_author_tool, Ground3DAuthorTool::Column);
        assert_eq!(
            canvas.earth_bim_author.active_tool,
            crate::views::universal_canvas::EarthBimTool::Column
        );
        assert!(SpatialManualTool::Column.is_active(
            spatial.active_canvas_mode,
            &canvas,
            &build
        ));

        let _ = SpatialManualTool::Line2D.apply(&mut spatial, &mut canvas, &mut build);
        assert_eq!(spatial.active_canvas_mode, SpatialCanvasMode::EarthGlobe);
        assert_eq!(canvas.active_tool, UniversalCanvasTool::Line);
        assert!(canvas.globe_mode);

        let _ = SpatialManualTool::Measure.apply(&mut spatial, &mut canvas, &mut build);
        assert!(canvas.measure_active);

        let _ = SpatialManualTool::Terraform.apply(&mut spatial, &mut canvas, &mut build);
        assert_eq!(spatial.active_canvas_mode, SpatialCanvasMode::EarthGlobe);
        assert!(canvas.globe_mode);
        assert!(canvas.active_tool.is_earth_tool());

        let _ = SpatialManualTool::OrbitPan.apply(&mut spatial, &mut canvas, &mut build);
        assert!(SpatialManualTool::OrbitPan.is_active(
            spatial.active_canvas_mode,
            &canvas,
            &build
        ));
    }

    #[test]
    fn test_phase47_antigravity_mode_model_and_new_chat_history() {
        let mut spatial = SpatialWorkspaceState::default();
        assert_eq!(spatial.agent_mode, AgentExecutionMode::Planning);
        assert_eq!(spatial.agent_mode.next(), AgentExecutionMode::Fast);
        assert_eq!(spatial.agent_model.short_label(), "EigenAI Pro");
        assert_eq!(spatial.agent_model.next(), AgentModelChoice::Gemini25Flash);

        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let mut ai = AiAssistantView::default();
        let members = vec![StructuralMember::default()];
        let projects = Vec::new();
        let mut db_components = Vec::new();

        let add_folder_act = spatial.execute_spatial_input(
            "/add-folder",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(add_folder_act.add_vault_folder);

        let ctx_act = spatial.execute_spatial_input(
            "/context",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(spatial.context_picker_open);
        assert!(!ctx_act.add_vault_folder);

        let _ = spatial.execute_spatial_input(
            "check redundancy",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(ai.chat_history.len() > 1);
        spatial.start_new_conversation(&mut ai);
        assert_eq!(spatial.conversation_archives.len(), 1);
        assert_eq!(ai.chat_history.len(), 1);
    }

    #[test]
    fn test_phase49_planning_proposal_apply_and_reject() {
        let mut spatial = SpatialWorkspaceState::default();
        assert_eq!(spatial.agent_mode, AgentExecutionMode::Planning);
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let mut ai = AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        // In Planning mode, "build portal" queues a proposal card instead of mutating BIM immediately
        let _ = spatial.execute_spatial_input(
            "build portal 3x2 @6m 2floors",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(spatial.pending_proposals.len(), 1);
        assert_eq!(spatial.pending_proposals[0].status, ProposalStatus::Pending);
        assert!(build.bim_bus.project.is_empty());

        let prop_id = spatial.pending_proposals[0].id;
        let apply_act = spatial.apply_proposal_by_id(prop_id, &mut canvas, &mut build, &mut ai);
        assert_eq!(spatial.pending_proposals[0].status, ProposalStatus::Applied);
        assert!(!build.bim_bus.project.is_empty());
        assert!(apply_act.sync_fem_and_earth);
        assert!(apply_act.fit_camera);

        // Second proposal rejected leaves BIM count unchanged
        let before_count = build.bim_bus.project.element_count();
        let id2 = spatial.queue_planning_proposal(
            "Add Repair",
            "Test rationale",
            "BimCommand::Repair",
            vec![PlannedProposalAction::AutoRepair],
        );
        spatial.reject_proposal_by_id(id2, &mut ai);
        assert_eq!(spatial.pending_proposals[1].status, ProposalStatus::Rejected);
        assert_eq!(build.bim_bus.project.element_count(), before_count);
    }

    #[test]
    fn test_phase49_gemini_response_and_directive_parsing() {
        let raw = "Recommended 2-bay ductile moment frame aligned to seismic zone. [[FLY:-6.2088,106.8456,15.5]] [[BIM:portal 2x2 @6m 2floors]] [[EIGENGATE_AUDIT]]";
        let (clean, dirs) = parse_gemini_action_directives(raw);
        assert_eq!(
            clean,
            "Recommended 2-bay ductile moment frame aligned to seismic zone."
        );
        assert_eq!(dirs.len(), 3);
        assert_eq!(
            dirs[0],
            GeminiDirective::Fly {
                lat: -6.2088,
                lon: 106.8456,
                zoom: 15.5
            }
        );
        assert_eq!(
            dirs[1],
            GeminiDirective::Bim("portal 2x2 @6m 2floors".to_string())
        );
        assert_eq!(dirs[2], GeminiDirective::EigenGateAudit);

        let api_json = r#"{
            "candidates": [{
                "content": {
                    "parts": [{"text": "Column C1 utilization is 48%."}]
                }
            }]
        }"#;
        let parsed = crate::core::web_bridge::parse_gemini_generate_content_response(api_json)
            .expect("Gemini candidate should parse");
        assert!(parsed.contains("48%"));
    }

    #[test]
    fn test_phase49_obsidian_vault_sessions_roundtrip_and_earth_build_here() {
        let temp_vault = std::env::temp_dir().join(format!(
            "eigengraph_phase49_vault_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&temp_vault);
        let mut spatial = SpatialWorkspaceState::default();
        spatial.conversation_title = "Jakarta Site Audit".to_string();
        let mut ai = AiAssistantView::default();
        ai.chat_history.push(crate::models::ChatMessage {
            is_user: true,
            message: "Audit Jakarta seismic columns".to_string(),
            time: "Now".to_string(),
        });
        let json = spatial.export_sessions_json(&ai);
        let saved_path = crate::core::InternalVault::save_ai_sessions_json_at(&temp_vault, &json)
            .expect("AI sessions JSON should save to AI_Context/");
        assert!(saved_path.ends_with("AI_Context/dynamic_island_sessions.json"));

        let loaded_json =
            crate::core::InternalVault::load_ai_sessions_json_at(&temp_vault).expect("Should reload");
        let mut spatial_restored = SpatialWorkspaceState::default();
        let mut ai_restored = AiAssistantView::default();
        assert!(spatial_restored.restore_sessions_json(&loaded_json, &mut ai_restored));
        assert_eq!(spatial_restored.conversation_title, "Jakarta Site Audit");
        assert_eq!(ai_restored.chat_history.len(), ai.chat_history.len());
        let _ = std::fs::remove_dir_all(&temp_vault);
    }

    #[test]
    fn test_phase50_dynamic_island_no_top_left_capsule_and_zero_overflow() {
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        for win_w in [1100.0_f32, 390.0] {
            let mut spatial = SpatialWorkspaceState::default();
            spatial.command_bar_expanded = true;
            spatial.api_key_popover_open = true;
            let mut canvas = UniversalCanvasState::default();
            let mut build = BuildView::default();
            let mut ai = AiAssistantView::default();
            let members = Vec::new();
            let projects = Vec::new();
            let mut db_components = Vec::new();
            let ctx = egui::Context::default();

            for _ in 0..6 {
                let input = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, 800.0))),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(input, |ui| {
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

            // Top-left corner has NO capsule in Clean + Orbit mode; only Dynamic Island rect is emitted
            assert_eq!(spatial.hud_rects.len(), 1);
            let r = spatial.hud_rects[0];
            assert!(
                r.right() <= win_w + 1.0 && r.left() >= -1.0 && r.bottom() <= 801.0,
                "Dynamic Island {r:?} overflowed viewport width {win_w}"
            );
        }
    }

    #[test]
    fn test_phase50_gemini_multiturn_and_extended_directives() {
        let payload = crate::core::web_bridge::build_gemini_generate_content_payload(
            "System context",
            &[
                (true, "Audit column 1".to_string()),
                (false, "Column 1 DCR is 88%".to_string()),
                (true, "Resize column 1 to 500x500".to_string()),
            ],
        );
        let contents = payload["contents"].as_array().expect("contents array");
        assert_eq!(contents.len(), 3);
        assert_eq!(contents[0]["role"], "user");
        assert_eq!(contents[1]["role"], "model");
        assert_eq!(contents[2]["role"], "user");

        let raw = "Upsizing column C1 to 500x500 mm and adding seismic sync. [[RESIZE_COL:1,500,500]] [[ADD_COL:6000,3000,450,450]] [[APPLY_SITE_SEISMIC]]";
        let (clean, dirs) = parse_gemini_action_directives(raw);
        assert_eq!(
            clean,
            "Upsizing column C1 to 500x500 mm and adding seismic sync."
        );
        assert_eq!(dirs.len(), 3);
        assert_eq!(
            dirs[0],
            GeminiDirective::ResizeColumn {
                id: 1,
                w_mm: 500.0,
                d_mm: 500.0
            }
        );
        assert_eq!(
            dirs[1],
            GeminiDirective::AddColumn {
                x_mm: 6000.0,
                y_mm: 3000.0,
                w_mm: 450.0,
                d_mm: 450.0
            }
        );
        assert_eq!(dirs[2], GeminiDirective::ApplySiteSeismic);
    }

    #[test]
    fn test_phase50_vault_markdown_note_and_optin_key_safety() {
        let temp_vault = std::env::temp_dir().join(format!(
            "eigengraph_phase50_vault_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&temp_vault);
        let rel = crate::core::InternalVault::save_markdown_note_at(
            &temp_vault,
            "Seismic Criteria",
            "# Jakarta Zone\n- Ss = 0.85 g\n",
        )
        .expect("Markdown note should save inside KnowledgeBase/");
        assert_eq!(rel, "KnowledgeBase/Seismic_Criteria.md");
        let saved_md = std::fs::read_to_string(temp_vault.join(&rel)).expect("Note readable");
        assert!(saved_md.contains("Jakarta Zone"));
        let _ = std::fs::remove_dir_all(&temp_vault);

        let key_path = std::env::temp_dir().join(format!(
            "eigengraph_phase50_optin_{}.json",
            std::process::id()
        ));
        crate::core::web_bridge::gemini_key_save_device_opt_in_at(
            &key_path,
            true,
            "AIzaSecretLocalOnly",
        );
        let (rem, loaded) = crate::core::web_bridge::gemini_key_load_device_opt_in_at(&key_path);
        assert!(rem);
        assert_eq!(loaded, "AIzaSecretLocalOnly");

        // Opt-out deletes file cleanly
        crate::core::web_bridge::gemini_key_save_device_opt_in_at(&key_path, false, "");
        let (rem2, loaded2) = crate::core::web_bridge::gemini_key_load_device_opt_in_at(&key_path);
        assert!(!rem2);
        assert!(loaded2.is_empty());

        // Verify UnifiedWorkspaceArchive / WorkspaceCanvasSettings never serialize any API key
        let mut settings = crate::views::settings::SettingsView::default();
        settings.gemini_api_key = "AIzaSecretLocalOnly".to_string();
        let canvas = UniversalCanvasState::default();
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        let ws = settings.workspace_settings_snapshot(&theme, &canvas, false);
        let ws_json = serde_json::to_string(&ws).unwrap_or_default();
        assert!(!ws_json.contains("gemini_api_key"));
        assert!(!ws_json.contains("AIzaSecretLocalOnly"));
    }

    #[test]
    fn test_phase51_gemini_model_ids_undo_redo_and_hover_deck_expansion() {
        assert_eq!(
            AgentModelChoice::EigenAiProFem.gemini_model_id(),
            ""
        );
        assert_eq!(
            AgentModelChoice::Gemini25Flash.gemini_model_id(),
            "gemini-2.5-flash"
        );
        assert_eq!(
            AgentModelChoice::Gemini25Pro.gemini_model_id(),
            "gemini-2.5-pro"
        );
        assert_eq!(AgentModelChoice::Gemini25Flash.next(), AgentModelChoice::Gemini25Pro);
        assert_eq!(AgentModelChoice::Gemini25Pro.next(), AgentModelChoice::WebLlmLocal);
        assert_eq!(AgentModelChoice::WebLlmLocal.next(), AgentModelChoice::EigenAiProFem);

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let mut ai = AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        let ctx = egui::Context::default();

        // Resting screenshot state renders 3-row dock at bottom-center without hover extension
        for _ in 0..4 {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(1100.0, 820.0))),
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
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
        assert!(!spatial.island_expanded_prev);
        let rest_rect = spatial.dynamic_island_rect;

        // Hover over resting Dynamic Island -> expands upward to expose Hover Extension Deck + Extended Draw
        let mut hover_rect = Rect::NOTHING;
        for _ in 0..6 {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(1100.0, 820.0))),
                events: vec![egui::Event::PointerMoved(rest_rect.center())],
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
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
            hover_rect = spatial.dynamic_island_rect;
        }
        assert!(spatial.island_expanded_prev);
        assert!(hover_rect.height() > rest_rect.height());
    }

    #[test]
    fn test_phase52_single_dynamic_island_frame_and_mobile_toggle() {
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let mut ai = AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        let ctx = egui::Context::default();

        // Mobile viewport (< 640px): starts compact, expands smoothly in ONE single outer capsule when `mobile_deck_pinned` is toggled
        let mut rest_mobile = Rect::NOTHING;
        for _ in 0..4 {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(390.0, 844.0))),
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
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
            rest_mobile = spatial.dynamic_island_rect;
        }
        assert!(!spatial.island_expanded_prev);
        assert!(rest_mobile.width() <= 386.0);

        spatial.mobile_deck_pinned = true;
        assert!(spatial.is_dynamic_island_expanded(&ctx));
        let mut exp_mobile = Rect::NOTHING;
        for _ in 0..5 {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(390.0, 844.0))),
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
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
            exp_mobile = spatial.dynamic_island_rect;
        }
        assert!(spatial.island_expanded_prev);
        assert!(exp_mobile.height() > rest_mobile.height());
        assert!(exp_mobile.width() <= 386.0);

        spatial.collapse_dynamic_island();
        assert!(!spatial.mobile_deck_pinned);
    }

    #[test]
    fn test_phase52_sketch_entity_edit_delete_and_open_sheet_directive() {
        let mut canvas = UniversalCanvasState::default();
        let initial_cnt = canvas.entities.len();
        let line_id = canvas.commit_parametric_2d_line(6.0, 0.0, "2D", "Drafting");
        assert_eq!(canvas.entities.len(), initial_cnt + 1);
        let (_, len_m, _, _, _, _, _) = canvas.entity_summary(line_id).expect("line summary");
        assert!((len_m - 6.0).abs() < 1e-6);

        let rect_id = canvas.commit_parametric_2d_rect(8.0, 5.0, "2D", "Drafting");
        let (_, _, area_m2, _, _, _, _) = canvas.entity_summary(rect_id).expect("rect summary");
        assert!((area_m2 - 40.0).abs() < 1e-6);

        let circ_id = canvas.commit_parametric_2d_circle(3.0, "2D", "Drafting");
        let (_, _, _, rad_m, _, _, _) = canvas.entity_summary(circ_id).expect("circle summary");
        assert!((rad_m - 3.0).abs() < 1e-6);

        assert!(canvas.update_entity_style(line_id, [16, 185, 129], 4.5));
        let (_, _, _, _, _, col, sw) = canvas.entity_summary(line_id).unwrap();
        assert_eq!(col, [16, 185, 129]);
        assert!((sw - 4.5).abs() < 1e-4);

        let dup_id = canvas.duplicate_offset_entity(line_id, 500.0, 500.0).expect("duplicate");
        assert_ne!(dup_id, line_id);
        assert!(canvas.delete_entity_by_id(dup_id));
        assert!(canvas.entity_summary(dup_id).is_none());
        canvas.undo();
        assert!(canvas.entity_summary(dup_id).is_some());

        let (clean, directives) = parse_gemini_action_directives(
            "Open the phased schedule and FEM checks. [[OPEN_SHEET:Scheduling]] [[OPEN_SHEET:Analysis]]",
        );
        assert_eq!(clean, "Open the phased schedule and FEM checks.");
        assert_eq!(
            directives,
            vec![
                GeminiDirective::OpenSheet(NavigationPillar::TimeScheduling),
                GeminiDirective::OpenSheet(NavigationPillar::AnalysisSimulation),
            ]
        );

        let mut spatial = SpatialWorkspaceState::default();
        let mut build = BuildView::default();
        let mut ai = AiAssistantView::default();
        let _ = spatial.apply_proposal_actions(
            &[PlannedProposalAction::OpenSheet(NavigationPillar::TimeScheduling)],
            &mut canvas,
            &mut build,
            &mut ai,
        );
        assert_eq!(spatial.active_overlay_pillar, Some(NavigationPillar::TimeScheduling));
    }

    #[test]
    fn test_phase52_gemini_pro_payload_and_escape_reset() {
        let history = vec![(true, "Inspect buckling safety factor.".to_string())];
        let pro_payload = crate::core::web_bridge::build_gemini_generate_content_payload_for_model(
            "Sys",
            &history,
            "gemini-2.5-pro",
        );
        assert_eq!(pro_payload["generationConfig"]["maxOutputTokens"], 4096);

        let flash_payload =
            crate::core::web_bridge::build_gemini_generate_content_payload_for_model(
                "Sys",
                &history,
                "gemini-2.5-flash",
            );
        assert_eq!(flash_payload["generationConfig"]["maxOutputTokens"], 2048);

        let mut spatial = SpatialWorkspaceState::default();
        let mut build = BuildView::default();
        let mut canvas = UniversalCanvasState::default();
        assert!(build.show_3d_map_backdrop);

        build.ground_author_tool = Ground3DAuthorTool::Beam;
        build.pending_3d_start_mm = Some([1000.0, 2000.0]);
        canvas.active_tool = UniversalCanvasTool::Line;
        canvas.measure_active = true;
        canvas.measure_points_lat_lon.push((-6.2, 106.8));

        assert!(spatial.has_active_manual_tool(&build, &canvas));
        spatial.reset_manual_tools_to_orbit(&mut build, &mut canvas);
        assert!(!spatial.has_active_manual_tool(&build, &canvas));
        assert_eq!(build.ground_author_tool, Ground3DAuthorTool::Orbit);
        assert!(build.pending_3d_start_mm.is_none());
        assert_eq!(canvas.active_tool, UniversalCanvasTool::SelectPan);
        assert!(!canvas.measure_active);
        canvas.clear_measure();
        assert!(canvas.measure_points_lat_lon.is_empty());
    }

    #[test]
    fn test_phase53_earth_site_in_dynamic_island_no_top_right_popup_and_zero_overflow() {
        let mut spatial = SpatialWorkspaceState::default();
        spatial.selected_target = Some(SmartSelectionTarget::EarthSite {
            lat: -6.2088,
            lon: 106.8456,
        });
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let mut ai = AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);

        for win_w in [1100.0_f32, 390.0] {
            let ctx = egui::Context::default();
            for _ in 0..5 {
                let input = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, 820.0))),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(input, |ui| {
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
            // EarthSite expands inside the ONE Dynamic Island (NO separate top-right Smart Pop-Up rect)
            assert_eq!(spatial.hud_rects.len(), 1);
            assert!(spatial.is_dynamic_island_expanded(&ctx));
            let r = spatial.hud_rects[0];
            assert!(
                r.right() <= win_w + 1.0 && r.left() >= -1.0,
                "Dynamic Island with Earth Site Location {r:?} overflowed viewport {win_w}"
            );
        }

        // Collapsing dismisses EarthSite smoothly back to idle pill
        spatial.collapse_dynamic_island();
        assert!(spatial.selected_target.is_none());
    }

    #[test]
    fn test_phase53_lifo_undo_story_slab_camera_and_measure_summary() {
        let mut spatial = SpatialWorkspaceState::default();
        let mut build = BuildView::default();
        let mut canvas = UniversalCanvasState::default();

        // 1. Chronological LIFO Undo/Redo across BIM 3D & 2D Canvas
        spatial.observe_undo_stacks(build.bim_bus.undo_stack.len(), canvas.undo_stack.len());
        let _ = build
            .bim_bus
            .execute_natural_language("portal 2x1 @6m 1floors")
            .unwrap();
        spatial.observe_undo_stacks(build.bim_bus.undo_stack.len(), canvas.undo_stack.len());
        let eid = canvas.commit_parametric_2d_line(6.0, 0.0, "2D", "Drafting");
        spatial.observe_undo_stacks(build.bim_bus.undo_stack.len(), canvas.undo_stack.len());

        assert_eq!(
            spatial.pop_undo_domain(build.bim_bus.undo_stack.len(), canvas.undo_stack.len()),
            Some(SpatialUndoDomain::Canvas2D)
        );
        assert!(canvas.undo());
        assert!(canvas.entity_summary(eid).is_none());
        assert_eq!(
            spatial.pop_undo_domain(build.bim_bus.undo_stack.len(), canvas.undo_stack.len()),
            Some(SpatialUndoDomain::Bim3D)
        );

        // 2. Story increment, Slab authoring, Slab selection mention, & Camera presets
        assert!(spatial.add_story_above_top(&mut build).is_ok());
        assert!(spatial.add_slab_at_active_story(&mut build).is_ok());
        let slab_id = build.bim_bus.project.slabs.last().unwrap().id;
        spatial.selected_target = Some(SmartSelectionTarget::Slab(slab_id));
        assert!(spatial
            .active_context_mention(&build.bim_bus.project)
            .unwrap()
            .contains("Slab"));

        spatial.apply_camera_preset(&mut build, &mut canvas, "top");
        assert!(!build.perspective);
        assert!((canvas.earth_world.camera.tilt_deg - 0.0).abs() < 1e-3);
        spatial.apply_camera_preset(&mut build, &mut canvas, "iso");
        assert!(build.perspective);
        assert!((canvas.earth_world.camera.tilt_deg - 42.0).abs() < 1e-3);

        // 3. Geodesic measure summary & local action routing
        canvas.measure_active = true;
        canvas.measure_points_lat_lon.push((-6.20, 106.84));
        canvas.measure_points_lat_lon.push((-6.21, 106.85));
        let (dist_m, _, pts_n) = canvas.geodesic_measure_summary();
        assert_eq!(pts_n, 2);
        assert!(dist_m > 1000.0);

        let mut ai = AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();
        let _ = spatial.execute_spatial_input(
            "open scheduling",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(
            spatial.active_overlay_pillar == Some(NavigationPillar::TimeScheduling)
                || !spatial.pending_proposals.is_empty()
        );
    }

    #[test]
    fn test_phase53_vault_subfolder_rename_and_delete() {
        let _guard = crate::core::vault::TEST_VAULT_LOCK
            .lock()
            .unwrap_or_else(|p| p.into_inner());
        let temp_vault = std::env::temp_dir().join(format!(
            "eigengraph_phase53_vault_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&temp_vault);
        crate::core::InternalVault::set_runtime_vault_dir(temp_vault.clone());

        let sub_rel = crate::core::InternalVault::create_vault_subfolder_at(&temp_vault, "Site_Data")
            .expect("Subfolder should create starter note");
        assert_eq!(sub_rel, "Site_Data/_index.md");
        assert!(temp_vault.join("Site_Data/_index.md").exists());

        let renamed = crate::core::InternalVault::rename_vault_file_at(
            &temp_vault,
            "Site_Data/_index.md",
            "Site_Data/Geotech_Overview.md",
        )
        .expect("Should rename file cleanly");
        assert_eq!(renamed, "Site_Data/Geotech_Overview.md");
        assert!(temp_vault.join("Site_Data/Geotech_Overview.md").exists());

        crate::core::InternalVault::delete_vault_context_file_at(
            &temp_vault,
            "Site_Data/Geotech_Overview.md",
        )
        .expect("Should delete file cleanly");
        assert!(!temp_vault.join("Site_Data/Geotech_Overview.md").exists());

        crate::core::InternalVault::reset_runtime_vault_dir();
        let _ = std::fs::remove_dir_all(&temp_vault);
    }

    #[test]
    fn test_phase54_restructured_dynamic_island_health_bar_and_mode_filters() {
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let mut ai = AiAssistantView::default();
        let _ = build
            .bim_bus
            .execute_natural_language("portal 2x1 @6m 1floors")
            .expect("Portal creation should succeed");
        let target_col_id = build.bim_bus.project.columns[0].id;
        let target_fem_id = build
            .bim_bus
            .project
            .fem_id_for_bim_element(crate::core::BimElementKind::Column, target_col_id)
            .expect("Column FEM mapping should exist");
        let mut critical = StructuralMember::default();
        critical.id = target_fem_id;
        critical.name = format!("Col #{target_col_id}");
        critical.utilization = 1.18;
        critical.eigengate = 0.42;
        critical.is_critical = true;
        let members = vec![critical];

        let (worst, max_dcr, min_eigengate, crit_cnt) =
            spatial.structural_health_summary(&build.bim_bus.project, &members);
        assert_eq!(worst, Some(SmartSelectionTarget::Column(target_col_id)));
        assert!((max_dcr - 118.0).abs() < 0.2);
        assert!((min_eigengate - 0.42).abs() < 1e-3);
        assert_eq!(crit_cnt, 1);
        assert!(!spatial.hover_more_tools_open);

        let projects = Vec::new();
        let mut db_components = Vec::new();
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        spatial.mobile_deck_pinned = true;

        spatial.active_canvas_mode = SpatialCanvasMode::EarthGlobe;
        for win_w in [1100.0_f32, 390.0] {
            let ctx = egui::Context::default();
            for _ in 0..4 {
                let input = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        egui::Pos2::ZERO,
                        Vec2::new(win_w, 820.0),
                    )),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(input, |ui| {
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
                r.right() <= win_w + 1.0 && r.left() >= -1.0,
                "Restructured Dynamic Island {r:?} overflowed viewport {win_w}"
            );
        }

        spatial.hover_more_tools_open = true;
        spatial.collapse_dynamic_island();
        assert!(!spatial.hover_more_tools_open);
        assert!(!spatial.mobile_deck_pinned);
    }

    #[test]
    fn test_phase54_enriched_gemini_ids_openings_and_2d_slab_picking() {
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let mut ai = AiAssistantView::default();
        let _ = build
            .bim_bus
            .execute_natural_language("portal 2x1 @6m 1floors")
            .expect("Portal creation should succeed");

        let col_id = build.bim_bus.project.columns[0].id;
        let fem_id = build
            .bim_bus
            .project
            .fem_id_for_bim_element(crate::core::BimElementKind::Column, col_id)
            .expect("Mapped FEM ID should exist");
        let mut m = StructuralMember::default();
        m.id = fem_id;
        m.utilization = 1.05;
        m.eigengate = 0.65;
        let members = vec![m];
        let ctx_str = SpatialWorkspaceState::format_critical_bim_context(&build.bim_bus.project, &members);
        assert!(ctx_str.contains(&format!("Column #{col_id}")));
        assert!(ctx_str.contains("DCR=105.0%"));
        assert!(ctx_str.contains("EigenGate=0.650"));

        let (cleaned, dirs) =
            parse_gemini_action_directives("Expand podium [[ADD_STORY]] [[ADD_SLAB]]");
        assert_eq!(cleaned.trim(), "Expand podium");
        assert!(matches!(dirs.as_slice(), [GeminiDirective::AddStory, GeminiDirective::AddSlab]));

        let prev_levels = build.bim_bus.project.levels.len();
        let prev_slabs = build.bim_bus.project.slabs.len();
        let _ = spatial.apply_proposal_actions(
            &[PlannedProposalAction::AddStory, PlannedProposalAction::AddSlab],
            &mut canvas,
            &mut build,
            &mut ai,
        );
        assert!(build.bim_bus.project.levels.len() > prev_levels);
        assert!(build.bim_bus.project.slabs.len() > prev_slabs);

        let base_level_id = build.bim_bus.project.levels[0].id;
        let _ = build
            .bim_bus
            .execute(BimCommand::AddWall {
                base_level_id,
                start: crate::core::P2(0.0, 0.0),
                end: crate::core::P2(5000.0, 0.0),
                thickness_mm: 200.0,
                is_structural: true,
            })
            .expect("Wall creation should succeed");
        let wall_id = build.bim_bus.project.walls.last().unwrap().id;
        let _ = build
            .bim_bus
            .execute(BimCommand::AddOpening {
                wall_id,
                kind: crate::core::OpeningKind::SingleDoor,
                offset_along_mm: 1500.0,
                width_mm: 900.0,
                height_mm: 2100.0,
                sill_height_mm: 0.0,
            })
            .expect("CSG door opening should insert cleanly");
        assert_eq!(
            build
                .bim_bus
                .project
                .walls
                .iter()
                .find(|w| w.id == wall_id)
                .unwrap()
                .openings
                .len(),
            1
        );

        canvas.globe_mode = false;
        canvas.world_map.center_lat_lon = canvas.ground_origin_lat_lon;
        canvas.world_map.zoom_level = 22.0;
        let slab = build.bim_bus.project.slabs.last().unwrap();
        let min_x = slab.boundary.iter().map(|p| p.0).fold(f64::INFINITY, f64::min);
        let min_y = slab.boundary.iter().map(|p| p.1).fold(f64::INFINITY, f64::min);
        let max_x = slab.boundary.iter().map(|p| p.0).fold(f64::NEG_INFINITY, f64::max);
        let max_y = slab.boundary.iter().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max);
        let interior = [
            min_x + (max_x - min_x) * 0.25,
            min_y + (max_y - min_y) * 0.50,
        ];
        let rect = Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(1000.0, 700.0));
        let screen_pt = canvas.world_to_screen(rect, interior);
        let picked = canvas.pick_bim_element_at_screen(screen_pt, rect, &build.bim_bus.project);
        assert_eq!(picked, Some((crate::core::BimElementKind::Slab, slab.id)));
    }

    #[test]
    fn test_phase54_vault_subfolder_notes_audit_markdown_and_ifc4() {
        let _guard = crate::core::vault::TEST_VAULT_LOCK
            .lock()
            .unwrap_or_else(|p| p.into_inner());
        let temp_vault = std::env::temp_dir().join(format!(
            "eigengraph_phase54_vault_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&temp_vault);
        crate::core::InternalVault::set_runtime_vault_dir(temp_vault.clone());

        let rel = crate::core::InternalVault::save_markdown_note_in_folder_at(
            &temp_vault,
            "Calculations",
            "Seismic Check",
            "Max DCR 82% verified.",
        )
        .expect("Custom folder Markdown note save should succeed");
        assert_eq!(rel, "Calculations/Seismic_Check.md");
        let saved = std::fs::read_to_string(temp_vault.join(&rel))
            .expect("Saved Markdown note should be readable");
        assert!(saved.contains("Max DCR 82% verified."));
        assert!(crate::core::InternalVault::list_vault_subfolders()
            .contains(&"Calculations".to_string()));

        let mut build = BuildView::default();
        let _ = build
            .bim_bus
            .execute_natural_language("portal 2x1 @6m 1floors")
            .expect("Portal creation should succeed");
        let _ = build
            .bim_bus
            .execute_natural_language("slab")
            .ok();
        let mut m = StructuralMember::default();
        m.id = 1;
        m.name = "Column C1".to_string();
        m.utilization = 0.82;
        m.eigengate = 0.91;
        let audit = crate::core::InternalVault::build_engineering_audit_markdown(
            &build.bim_bus.project,
            &[m],
            -6.2088,
            106.8456,
            12.0,
            0.85,
            32.0,
        );
        assert!(audit.contains("# Engineering Structural & Earth Audit"));
        assert!(audit.contains("(-6.2088 deg, 106.8456 deg)"));
        assert!(audit.contains("DCR 82.0%"));
        assert!(audit.contains("EigenGate 0.910"));

        let ifcx = build.bim_bus.project.export_ifcx_spatial();
        assert!(ifcx.contains("\"ifcxVersion\""));
        assert!(ifcx.contains("IfcBuilding"));

        crate::core::InternalVault::reset_runtime_vault_dir();
        let _ = std::fs::remove_dir_all(&temp_vault);
    }

    #[test]
    fn test_phase66_vault_recursive_ifcx_discovery_and_zero_demo_files() {
        let _guard = crate::core::vault::TEST_VAULT_LOCK
            .lock()
            .unwrap_or_else(|p| p.into_inner());
        let temp_vault = std::env::temp_dir().join(format!(
            "eigengraph_phase66_ifcx_vault_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&temp_vault);
        crate::core::InternalVault::set_custom_vault_dir(temp_vault.clone())
            .expect("Setting custom Vault dir should succeed");
        let _ = crate::core::InternalVault::ensure_subdirectories();

        // 1. Verify zero built-in demo/notice/Welcome files were auto-seeded
        assert!(!temp_vault.join("KnowledgeBase/Welcome.md").exists());
        assert!(!temp_vault.join("_VAULT_NOTICE.txt").exists());
        assert!(!temp_vault.join("README_DO_NOT_DELETE.txt").exists());

        // 2. Place a nested uppercase .IFCX file with UTF-8 BOM & native eigengraph::geo::wgs84
        let nested_dir = temp_vault.join("Imports").join("Client_A");
        std::fs::create_dir_all(&nested_dir).unwrap();
        let ifcx_path = nested_dir.join("Jakarta_Tower.IFCX");
        let ai_doc = crate::core::ifcx::IfcxDocument::sample_ai_real_building_capture_ifcx();
        let ifcx_content = format!("\u{FEFF}{}", ai_doc.to_json_pretty());
        std::fs::write(&ifcx_path, &ifcx_content).unwrap();

        let projs = crate::core::InternalVault::list_personal_vault_projects();
        let ifcx_entry = projs
            .iter()
            .find(|p| p.filename == "Jakarta_Tower.IFCX")
            .expect("Nested .IFCX file must be discovered in Vault projects");
        assert_eq!(ifcx_entry.rel_path, "Imports/Client_A/Jakarta_Tower.IFCX");
        assert!(ifcx_entry.name.contains("[IFCX]"));
        assert!(ifcx_entry.member_count >= 4);

        let ctx_files = crate::core::InternalVault::list_vault_context_files(64);
        assert!(ctx_files.iter().any(|f| f.rel_path == "Imports/Client_A/Jakarta_Tower.IFCX"));

        let raw = crate::core::InternalVault::load_personal_vault_raw(ifcx_entry)
            .expect("Loading Vault .IFCX content should succeed");
        let (bim, site_geo, _src, _addr, summary) =
            crate::core::ifcx::IfcxDocument::parse_to_bim_project_with_geo(
                &raw,
                &ifcx_entry.filename,
                &ifcx_entry.rel_path,
            )
            .expect("IFCX file should convert cleanly into editable BimProject");
        assert_eq!(bim.columns.len(), 4);
        assert_eq!(bim.runs.len(), 4);
        assert_eq!(bim.slabs.len(), 1);
        assert!(summary.contains("IFCX"));
        let (lat, lon) = site_geo.expect("eigengraph::geo::wgs84 lat/lon should parse cleanly");
        assert!((lat - (-6.8915)).abs() < 1e-4);
        assert!((lon - 107.6107).abs() < 1e-4);

        crate::core::InternalVault::reset_runtime_vault_dir();
        let _ = std::fs::remove_dir_all(&temp_vault);
    }

    #[test]
    fn test_phase55_earth3d_direct_bim_authoring_picking_and_camera_presets() {
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        canvas.is_frozen = false;
        canvas.globe_mode = true;

        // Selecting all BIM & Vector draw tools operates directly inside Earth 3D (no Bim3D/Plan2D workspace)
        for tool in [
            SpatialManualTool::Column,
            SpatialManualTool::Beam,
            SpatialManualTool::Wall,
            SpatialManualTool::Footing,
            SpatialManualTool::Line2D,
            SpatialManualTool::Rect2D,
        ] {
            let _ = tool.apply(&mut spatial, &mut canvas, &mut build);
            assert_eq!(spatial.active_canvas_mode, SpatialCanvasMode::EarthGlobe);
            assert!(canvas.globe_mode);
        }

        // Camera presets adjust tilted/nadir Earth 3D camera directly
        spatial.apply_camera_preset(&mut build, &mut canvas, "top");
        assert!((canvas.earth_world.camera.tilt_deg - 0.0).abs() < 1e-3);
        spatial.apply_camera_preset(&mut build, &mut canvas, "front");
        assert!((canvas.earth_world.camera.tilt_deg - 72.0).abs() < 1e-3);
        spatial.apply_camera_preset(&mut build, &mut canvas, "iso");
        assert!((canvas.earth_world.camera.tilt_deg - 42.0).abs() < 1e-3);

        // Place a column & test 3D height-aware picking directly on tilted Earth 3D
        let _ = build.bim_bus.execute_natural_language("portal 2x1 @6m 1floors").unwrap();
        let col = &build.bim_bus.project.columns[0];
        canvas.ground_origin_lat_lon = (-6.2088, 106.8456);
        canvas.ground_origin_anchored = true;
        canvas.world_map.center_lat_lon = (-6.2088, 106.8456);
        canvas.world_map.zoom_level = 19.0;
        let rect = Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(1000.0, 700.0));
        let xf = crate::core::gis::GlobeScreenTransform::from_view(
            rect,
            canvas.world_map.center_lat_lon.0,
            canvas.world_map.center_lat_lon.1,
            canvas.world_map.zoom_level,
            &canvas.earth_world.camera,
        );
        let top_ll = crate::core::gis::SlippyMapState::world_mm_to_lat_lon(
            canvas.ground_origin_lat_lon,
            [col.pos.0, col.pos.1],
        );
        let top_m = build.bim_bus.project.level_elevation(col.top_level_id) * 0.001;
        let (top_px, _, _) = xf.project_lat_lon_elev(top_ll.0, top_ll.1, top_m).unwrap();
        canvas.last_globe_xform = Some(xf);

        let picked = canvas.pick_bim_element_at_screen(top_px, rect, &build.bim_bus.project);
        assert_eq!(picked, Some((crate::core::BimElementKind::Column, col.id)));
    }

    #[test]
    fn test_phase55_no_sample_slash_commands_and_zero_hud_overflow() {
        assert!(!SLASH_COMMANDS.iter().any(|s| s.cmd == "/sample" || s.cmd == "/3d" || s.cmd == "/2d"));
        assert!(SLASH_COMMANDS.iter().any(|s| s.cmd == "/iso"));
        assert!(SLASH_COMMANDS.iter().any(|s| s.cmd == "/top"));

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let mut ai = AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        spatial.mobile_deck_pinned = true;

        for win_w in [1100.0_f32, 390.0] {
            let ctx = egui::Context::default();
            for _ in 0..4 {
                let input = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, 820.0))),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(input, |ui| {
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
            assert!(r.right() <= win_w + 1.0 && r.left() >= -1.0);
        }
    }

    #[test]
    fn test_phase56_earth3d_slab_door_window_isolation_and_unlimited_vault_ifc() {
        // 1. Browser WASM Vault bridge has no artificial 64 MB cap and streams via lazyFiles + startFileStream
        let html = include_str!("../../../index.html");
        assert!(!html.contains("64 * 1024 * 1024"), "Artificial 64 MB limit must be removed from index.html");
        assert!(html.contains("startFileStream") && html.contains("lazyFiles"));

        // 2. Slab, Door, and Window authoring tools activate directly on Earth 3D
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        for tool in [
            SpatialManualTool::Slab,
            SpatialManualTool::Door,
            SpatialManualTool::Window,
        ] {
            let _ = tool.apply(&mut spatial, &mut canvas, &mut build);
            assert_eq!(spatial.active_canvas_mode, SpatialCanvasMode::EarthGlobe);
            assert!(tool.is_active(spatial.active_canvas_mode, &canvas, &build));
        }

        // 3. Story Isolation filters picking to only the active level
        let _ = build.bim_bus.execute_natural_language("portal 2x1 @6m 2floors").unwrap();
        let lvl2_id = build.bim_bus.project.levels[1].id;
        let col_l2 = build
            .bim_bus
            .project
            .columns
            .iter()
            .find(|c| c.base_level_id == lvl2_id)
            .expect("Level 2 column")
            .clone();
        let col_l1 = build
            .bim_bus
            .project
            .columns
            .iter()
            .find(|c| c.base_level_id == build.bim_bus.project.levels[0].id && c.top_level_id != lvl2_id + 1)
            .unwrap_or(&build.bim_bus.project.columns[0])
            .clone();

        canvas.ground_origin_lat_lon = (-6.2088, 106.8456);
        canvas.ground_origin_anchored = true;
        canvas.world_map.center_lat_lon = (-6.2088, 106.8456);
        canvas.world_map.zoom_level = 19.0;
        let rect = Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(1000.0, 700.0));
        let xf = crate::core::gis::GlobeScreenTransform::from_view(
            rect,
            canvas.world_map.center_lat_lon.0,
            canvas.world_map.center_lat_lon.1,
            canvas.world_map.zoom_level,
            &canvas.earth_world.camera,
        );
        let l2_ll = crate::core::gis::SlippyMapState::world_mm_to_lat_lon(
            canvas.ground_origin_lat_lon,
            [col_l2.pos.0, col_l2.pos.1],
        );
        let l2_top_m = build.bim_bus.project.level_elevation(col_l2.top_level_id) * 0.001;
        let (l2_px, _, _) = xf.project_lat_lon_elev(l2_ll.0, l2_ll.1, l2_top_m).unwrap();
        canvas.last_globe_xform = Some(xf);

        // Isolate Level 1 -> Level 2-only top column shaft at L2 top cannot be picked when Level 2 isn't active
        canvas.earth_bim_author.base_level_id = build.bim_bus.project.levels[0].id;
        canvas.earth_bim_author.top_level_id = lvl2_id;
        canvas.earth_bim_author.isolate_active_story = true;
        let _ = col_l1.id;
        let picked_isolated_l2 = canvas.pick_bim_element_at_screen(l2_px, rect, &build.bim_bus.project);
        assert_ne!(picked_isolated_l2, Some((crate::core::BimElementKind::Column, col_l2.id)));
    }

    #[test]
    fn test_phase57_multi_building_earth3d_lod_picking_and_place_on_earth_pinning() {
        use crate::core::gis::{GeoPlacementSource, WorldBuildingProxy};
        use crate::views::universal_canvas::WorldPickOutcome;

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let mut ai = AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);

        // Populate 200 buildings in WorldSpatialIndex across Jakarta + Staging Campus
        for i in 0..200_usize {
            let rel = format!("Projects/Complex/Tower_{i:03}.ifc");
            let is_staging = i < 20;
            canvas.world_index.upsert_building(
                WorldBuildingProxy {
                    id: WorldBuildingProxy::stable_id_for_path(&rel),
                    rel_path: rel,
                    name: format!("Tower_{i:03}"),
                    filename: format!("Tower_{i:03}.ifc"),
                    lat: if is_staging { 0.0 } else { -6.2088 + (i % 10) as f64 * 0.0008 },
                    lon: if is_staging { 0.0 } else { 106.8456 + (i / 10) as f64 * 0.0008 },
                    elev_m: 0.0,
                    heading_deg: 0.0,
                    footprint_local_m: vec![[-12.0, -10.0], [12.0, -10.0], [12.0, 10.0], [-12.0, 10.0]],
                    total_height_m: 28.0,
                    story_count: 8,
                    member_count: 64,
                    max_dcr: 0.62,
                    min_eigengate: 0.88,
                    source: if is_staging {
                        GeoPlacementSource::StagingCampusAuto
                    } else {
                        GeoPlacementSource::FileNativeGeo
                    },
                    address_hint: if is_staging { String::new() } else { "Jakarta".to_string() },
                },
                true,
            );
        }
        assert_eq!(canvas.world_index.buildings.len(), 200);
        assert_eq!(canvas.world_index.unlocated_count(), 20);

        let rect = Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(1100.0, 760.0));

        // 1. LOD 0 orbital cluster picking returns FlyToCluster
        canvas.world_map.center_lat_lon = (-6.2088, 106.8456);
        canvas.world_map.zoom_level = 3.0;
        let xf0 = crate::core::gis::GlobeScreenTransform::from_view(
            rect,
            canvas.world_map.center_lat_lon.0,
            canvas.world_map.center_lat_lon.1,
            canvas.world_map.zoom_level,
            &canvas.earth_world.camera,
        );
        let clusters = canvas.world_index.query_clusters(-85.0, 85.0, -180.0, 180.0, 3.0);
        assert!(!clusters.is_empty());
        let (cl_px, _, _) = xf0.project_lat_lon_elev(clusters[0].lat, clusters[0].lon, 0.0).unwrap();
        canvas.last_globe_xform = Some(xf0);
        assert!(matches!(
            canvas.pick_world_building_or_cluster_at_screen(cl_px, rect),
            Some(WorldPickOutcome::FlyToCluster { .. })
        ));

        // 2. LOD 1/2 city scale: clicking any 3D extruded neighbor massing triggers HydrateBuilding
        let target_b = canvas.world_index.buildings[50].clone();
        canvas.world_map.center_lat_lon = (target_b.lat, target_b.lon);
        canvas.world_map.zoom_level = 16.5;
        let xf1 = crate::core::gis::GlobeScreenTransform::from_view(
            rect,
            canvas.world_map.center_lat_lon.0,
            canvas.world_map.center_lat_lon.1,
            canvas.world_map.zoom_level,
            &canvas.earth_world.camera,
        );
        let (roof_px, _, _) = xf1.project_lat_lon_elev(target_b.lat, target_b.lon, target_b.total_height_m).unwrap();
        canvas.last_globe_xform = Some(xf1);
        assert_eq!(
            canvas.pick_world_building_or_cluster_at_screen(roof_px, rect),
            Some(WorldPickOutcome::HydrateBuilding(target_b.rel_path.clone()))
        );

        // 3. Interactive "Place on Earth" pinning + HUD zero-overflow across Desktop & Mobile
        let staging_rel = canvas.world_index.buildings[0].rel_path.clone();
        canvas.placing_unlocated_rel_path = Some(staging_rel.clone());
        canvas.placing_heading_deg = 45.0;
        spatial.mobile_deck_pinned = true;
        for win_w in [1200.0_f32, 390.0] {
            let ctx = egui::Context::default();
            for _ in 0..3 {
                let input = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, 820.0))),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(input, |ui| {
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
            // Placement bar is integrated inside the single Unified Dynamic Island (Phase 62)
            assert_eq!(spatial.hud_rects.len(), 1);
            for r in &spatial.hud_rects {
                assert!(r.right() <= win_w + 1.0 && r.left() >= -1.0);
            }
        }

        assert!(canvas.world_index.pin_building_at(&staging_rel, -0.9730, 116.7090, 45.0));
        assert_eq!(canvas.world_index.unlocated_count(), 19);
    }

    #[test]
    fn test_phase58_vector_layers_tin_relief_portfolio_triage_and_hud_bounds() {
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let mut ai = crate::views::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();
        let theme = crate::theme::MacTheme::default();

        // 1. Default startup Earth theme is CityDaylight & cycling switches across visual modes
        assert_eq!(canvas.world_map.visual_layer_label(), "Daylight");
        assert_eq!(
            canvas.world_map.tile_provider,
            crate::core::gis::VectorEarthTheme::CityDaylight
        );
        canvas.world_map.cycle_basemap_visual_mode();
        assert_ne!(canvas.world_map.visual_layer_label(), "Daylight");

        // 2. Site TIN generation & local terrain relief sampling on Earth 3D
        canvas.ground_origin_lat_lon = (-6.9175, 107.6191);
        canvas.ground_origin_anchored = true;
        canvas.site_tin_preset = crate::core::gis::DemTerrainPreset::VolcanicFoothillsRidge;
        canvas.show_terrain_contours = true;
        canvas.ensure_site_tin_generated();
        assert!(canvas.active_site_tin.is_some());
        assert!(canvas.local_site_relief_m(-6.9175, 107.6191).abs() < 0.05);
        let offset_ll = crate::core::gis::SlippyMapState::world_mm_to_lat_lon(
            canvas.ground_origin_lat_lon,
            [120_000.0, 90_000.0],
        );
        assert!(canvas.local_site_relief_m(offset_ll.0, offset_ll.1).abs() > 0.1);

        // 3. Portfolio AI Context (@World Portfolio) injects global distribution into Gemini payload
        canvas.world_index.upsert_building(
            crate::core::gis::WorldBuildingProxy {
                id: 1,
                rel_path: "Projects/Bandung/Tower_A.ifc".to_string(),
                name: "Bandung Critical Frame".to_string(),
                filename: "Tower_A.ifc".to_string(),
                lat: -6.9175,
                lon: 107.6191,
                elev_m: 710.0,
                heading_deg: 20.0,
                footprint_local_m: crate::core::gis::WorldBuildingProxy::default_footprint_m(),
                total_height_m: 32.0,
                story_count: 9,
                member_count: 140,
                max_dcr: 1.08,
                min_eigengate: 0.64,
                source: crate::core::gis::GeoPlacementSource::UserPinnedOnEarth,
                address_hint: "Bandung".to_string(),
            },
            true,
        );
        canvas.active_world_project_rel_path = Some("Projects/Bandung/Tower_A.ifc".to_string());
        spatial.attach_context(AiContextAttachment::WorldPortfolio);
        let (chips, _, md) =
            spatial.build_enriched_context_payload(&build.bim_bus.project, &members, &canvas);
        assert!(chips.iter().any(|c| c == "@World Portfolio"));
        assert!(md.contains("Critical Risk=1"));
        assert!(md.contains("Bandung Critical Frame"));

        // 4. Expanded Hover Deck + Vault Filter Drawer fit cleanly inside 1200px Desktop and 390px Mobile
        spatial.mobile_deck_pinned = true;
        spatial.vault_drawer_open = true;
        for win_w in [1200.0_f32, 390.0] {
            let ctx = egui::Context::default();
            for _ in 0..3 {
                let input = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, 820.0))),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(input, |ui| {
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
            assert!(r.right() <= win_w + 1.0 && r.left() >= -1.0);
        }
    }

    #[test]
    fn test_phase59_osm_geojson_dem_neighborhood_batch_pin_and_gemini_tools() {
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let mut ai = crate::views::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();
        let theme = crate::theme::MacTheme::default();

        // 1. GeoJSON site parcel & road ingestion + vector snapping
        let geo = r#"{"type":"FeatureCollection","features":[{"type":"Feature","properties":{"name":"Access Rd","highway":"secondary"},"geometry":{"type":"LineString","coordinates":[[106.844,-6.2088],[106.847,-6.2088]]}}]}"#;
        let (ingested, _) = canvas.urban_vectors.ingest_geojson(geo, "Jakarta").expect("GeoJSON ok");
        assert_eq!(ingested, 1);

        // 2. Seed unlocated Staging models + nearby tight neighbor for Pounding + Wind + DEM test
        canvas.world_index.upsert_building(
            crate::core::gis::WorldBuildingProxy {
                id: 11,
                rel_path: "Projects/Surabaya/Warehouse_01.ifc".to_string(),
                name: "Warehouse_01".to_string(),
                filename: "Warehouse_01.ifc".to_string(),
                lat: 0.0,
                lon: 0.0,
                elev_m: 0.0,
                heading_deg: 0.0,
                footprint_local_m: vec![[-10.0, -8.0], [10.0, -8.0], [10.0, 8.0], [-10.0, 8.0]],
                total_height_m: 14.0,
                story_count: 4,
                member_count: 40,
                max_dcr: 0.72,
                min_eigengate: 0.85,
                source: crate::core::gis::GeoPlacementSource::StagingCampusAuto,
                address_hint: String::new(),
            },
            true,
        );
        let origin = (-6.2088, 106.8456);
        let nb_ll = crate::core::gis::SlippyMapState::world_mm_to_lat_lon(origin, [16_500.0, 0.0]);
        canvas.world_index.upsert_building(
            crate::core::gis::WorldBuildingProxy {
                id: 12,
                rel_path: "Projects/Jakarta/Neighbor_Tower.ifc".to_string(),
                name: "Neighbor_Tower".to_string(),
                filename: "Neighbor_Tower.ifc".to_string(),
                lat: nb_ll.0,
                lon: nb_ll.1,
                elev_m: 10.0,
                heading_deg: 0.0,
                footprint_local_m: vec![[-10.0, -8.0], [10.0, -8.0], [10.0, 8.0], [-10.0, 8.0]],
                total_height_m: 38.0,
                story_count: 10,
                member_count: 150,
                max_dcr: 0.94,
                min_eigengate: 0.65,
                source: crate::core::gis::GeoPlacementSource::UserPinnedOnEarth,
                address_hint: "Jakarta".to_string(),
            },
            true,
        );
        canvas.ground_origin_lat_lon = origin;
        canvas.ground_origin_anchored = true;
        build.bim_bus.execute_natural_language("portal 2x2 @6m 10floors").expect("build tower");

        // 3. Parse & execute multi-action Gemini directives (Batch Pin + Audit Neighborhood + Topo + Vector)
        let raw_ai = "Plan ready. [[BATCH_PIN_CITY:Surabaya, Surabaya]] [[AUDIT_NEIGHBORHOOD]] [[TOGGLE_TOPO]] [[TOGGLE_VECTOR]]";
        let (_, dirs) = parse_gemini_action_directives(raw_ai);
        assert_eq!(dirs.len(), 4);

        let _ = spatial.apply_proposal_actions(
            &[
                PlannedProposalAction::BatchPinCity {
                    query: "Surabaya".to_string(),
                    city_name: "Surabaya".to_string(),
                },
                PlannedProposalAction::AuditNeighborhood,
                PlannedProposalAction::EnableTerrainContours,
                PlannedProposalAction::SwitchPureVector,
            ],
            &mut canvas,
            &mut build,
            &mut ai,
        );
        assert_eq!(canvas.world_index.unlocated_count(), 0);
        assert!(canvas.neighborhood_report.neighbors_evaluated >= 1);
        assert!(canvas.neighborhood_report.pounding_risk_count >= 1);
        assert!(canvas.show_terrain_contours);
        assert_eq!(
            canvas.world_map.tile_provider,
            crate::core::gis::VectorEarthTheme::CoastalBlueprint
        );

        // 4. Expanded Dynamic Island + Neighborhood Pill + Batch Pin Vault Drawer stay inside bounds on Desktop & Mobile
        spatial.mobile_deck_pinned = true;
        spatial.vault_drawer_open = true;
        for win_w in [1200.0_f32, 390.0] {
            let ctx = egui::Context::default();
            for _ in 0..3 {
                let input = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, 820.0))),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(input, |ui| {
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
            assert!(!spatial.hud_rects.is_empty());
            for r in &spatial.hud_rects {
                assert!(r.right() <= win_w + 1.0 && r.left() >= -1.0);
            }
        }
    }

    #[test]
    fn test_phase60_revision_hash_sparse_eigengate_section_cut_colorbar_and_rebar_popup() {
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let mut ai = crate::views::AiAssistantView::default();
        let projects = Vec::new();
        let mut db_components = Vec::new();
        let theme = crate::theme::MacTheme::default();

        // 1. Reactive content-revision hash & monotonic BimCommandBus revision across in-place resizes
        build.bim_bus.execute_natural_language("portal 2x1 @6m 2floors").expect("portal");
        let h0 = build.bim_bus.project.content_revision_hash();
        let r0 = build.bim_bus.revision;

        let col_id = build.bim_bus.project.columns[0].id;
        build
            .bim_bus
            .execute(BimCommand::ResizeColumn {
                column_id: col_id,
                width_mm: 550.0,
                depth_mm: 550.0,
                rotation_deg: 15.0,
                profile_name: "RC 550x550".to_string(),
            })
            .expect("resize column");
        let h1 = build.bim_bus.project.content_revision_hash();
        let r1 = build.bim_bus.revision;
        assert_ne!(h1, h0, "Column resize must change content_revision_hash without changing element counts");
        assert_eq!(r1, r0 + 1);

        let run_id = build.bim_bus.project.runs[0].id;
        build
            .bim_bus
            .execute(BimCommand::ResizeRun {
                run_id,
                width_mm: 350.0,
                depth_mm: 650.0,
                profile_name: "RC 350x650".to_string(),
            })
            .expect("resize run");
        let h2 = build.bim_bus.project.content_revision_hash();
        let r2 = build.bim_bus.revision;
        assert_ne!(h2, h1);
        assert_eq!(r2, r1 + 1);

        let base_level_id = build.bim_bus.project.levels[0].id;
        build
            .bim_bus
            .execute(BimCommand::AddWall {
                base_level_id,
                start: crate::core::P2(0.0, 0.0),
                end: crate::core::P2(4000.0, 0.0),
                thickness_mm: 200.0,
                is_structural: true,
            })
            .expect("add wall");
        let wall_id = build.bim_bus.project.walls.last().unwrap().id;
        let h_wall_before = build.bim_bus.project.content_revision_hash();
        build
            .bim_bus
            .execute(BimCommand::ResizeWall {
                wall_id,
                thickness_mm: 300.0,
                is_structural: true,
            })
            .expect("resize wall");
        assert_ne!(build.bim_bus.project.content_revision_hash(), h_wall_before);

        let footing_id = build.bim_bus.project.footings[0].id;
        let h_ft_before = build.bim_bus.project.content_revision_hash();
        build
            .bim_bus
            .execute(BimCommand::ResizeFooting {
                footing_id,
                width_mm: 2000.0,
                length_mm: 2000.0,
                thickness_mm: 550.0,
            })
            .expect("resize footing");
        let h_ft_after = build.bim_bus.project.content_revision_hash();
        assert_ne!(h_ft_after, h_ft_before);

        assert!(build.bim_bus.undo().is_some());
        assert_eq!(build.bim_bus.project.content_revision_hash(), h_ft_before);
        assert!(build.bim_bus.redo().is_some());
        assert_eq!(build.bim_bus.project.content_revision_hash(), h_ft_after);

        // 2. Single-SVD verify_kinematics + sparse 6-DOF Sherman-Morrison EigenGate evaluation
        let fem = build.bim_bus.project.to_structural_model();
        let assessment = crate::core::EigenGateEngine::evaluate_redundancy(&fem).expect("EigenGate evaluation");
        assert!(assessment.kinematic_guard.is_stable);
        assert!(!assessment.member_results.is_empty());
        assert!(assessment.average_eigengate > 0.50);

        let members: Vec<StructuralMember> = assessment
            .member_results
            .iter()
            .map(|r| StructuralMember {
                id: r.member_id,
                name: r.member_name.clone(),
                force_kn: r.force_kn,
                capacity_kn: r.capacity_kn,
                utilization: r.utilization_initial,
                moment_my_knm: (r.force_kn.abs() * 0.18 + r.utilization_initial * 65.0).max(8.0),
                shear_vy_kn: (r.force_kn.abs() * 0.35 + r.utilization_initial * 42.0).max(12.0),
                eigengate: r.eigengate,
                eigengate_score: r.eigengate,
                svd_margin: r.svd_margin,
                is_critical: r.is_critical,
                ..Default::default()
            })
            .collect();

        // 3. `/section 4.5` slash command activates 3D horizontal section cut plane
        let _ = spatial.execute_spatial_input(
            "/section 4.5",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(canvas.earth_bim_author.section_cut_active);
        assert!((canvas.earth_bim_author.section_cut_elev_m - 4.5).abs() < 1e-6);

        // 4. Smart Element Pop-Up (2D Rebar Cross-Section) + Dynamic Island (DCR/Moment Colorbar + Sec Cut) fit viewport bounds
        spatial.mobile_deck_pinned = true;
        for (target, lens) in [
            (SmartSelectionTarget::Column(col_id), SpatialLens::DcrHeatmap),
            (SmartSelectionTarget::Beam(run_id), SpatialLens::BendingMoment),
        ] {
            spatial.selected_target = Some(target);
            spatial.apply_lens_to_views(lens, &mut build, &mut canvas);
            for win_w in [1200.0_f32, 390.0] {
                let ctx = egui::Context::default();
                for _ in 0..3 {
                    let input = egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, 820.0))),
                        ..Default::default()
                    };
                    let mut out = ctx.run_ui(input, |ui| {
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
                assert!(!spatial.hud_rects.is_empty());
                for r in &spatial.hud_rects {
                    assert!(
                        r.right() <= win_w + 1.0 && r.left() >= -1.0,
                        "Phase 60 HUD rect {r:?} overflowed viewport width {win_w}"
                    );
                }
            }
        }
    }

    #[test]
    fn test_phase61_liquid_glass_ui_segmented_dynamic_island_and_exclusive_drawers() {
        // 1. Frosted Liquid Glass UI translucency across ProDark & EngineeringLight
        for mode in [crate::theme::ThemeMode::ProDark, crate::theme::ThemeMode::EngineeringLight] {
            let t = crate::theme::MacTheme::for_mode(mode);
            let outer = t.glass_capsule_frame(20, Margin::same(12));
            let sub = t.glass_subpill_frame(10, Margin::same(6));
            assert!(
                (210..235).contains(&outer.fill.a()),
                "Outer frosted glass frame should use high-opacity translucent frost (alpha={}) in {mode:?}",
                outer.fill.a()
            );
            assert!(sub.fill.a() < 220, "Glass sub-pill should remain translucent in {mode:?}");
        }

        // 2. Exclusive Drawer Policy (only one popover drawer open at any time)
        let mut spatial = SpatialWorkspaceState::default();
        spatial.toggle_exclusive_drawer("vault");
        assert!(spatial.vault_drawer_open);
        assert!(!spatial.context_picker_open && !spatial.history_popover_open && !spatial.api_key_popover_open);

        spatial.toggle_exclusive_drawer("context");
        assert!(spatial.context_picker_open);
        assert!(!spatial.vault_drawer_open && !spatial.history_popover_open && !spatial.api_key_popover_open);

        spatial.toggle_exclusive_drawer("history");
        assert!(spatial.history_popover_open);
        assert!(!spatial.vault_drawer_open && !spatial.context_picker_open && !spatial.api_key_popover_open);

        spatial.toggle_exclusive_drawer("api_key");
        assert!(spatial.api_key_popover_open);
        assert!(!spatial.vault_drawer_open && !spatial.context_picker_open && !spatial.history_popover_open);

        // Close api_key drawer before cycling Studio Tabs
        spatial.toggle_exclusive_drawer("api_key");
        assert!(!spatial.api_key_popover_open);

        // 3. All 4 Segmented Studio Tabs render within bounds on Desktop (1200px) & Mobile (390px)
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let mut ai = crate::views::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();
        let theme = crate::theme::MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        let _ = build.bim_bus.execute_natural_language("portal 2x1 @6m 1floors");
        spatial.mobile_deck_pinned = true;

        for tab in DynamicIslandStudioTab::ALL {
            spatial.studio_tab = tab;
            spatial.hover_more_tools_open = tab == DynamicIslandStudioTab::CadAndExport;
            for win_w in [1200.0_f32, 390.0] {
                let ctx = egui::Context::default();
                for _ in 0..3 {
                    let input = egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, 820.0))),
                        ..Default::default()
                    };
                    let mut out = ctx.run_ui(input, |ui| {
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
                assert!(!spatial.hud_rects.is_empty());
                for r in &spatial.hud_rects {
                    assert!(
                        r.right() <= win_w + 1.0 && r.left() >= -1.0,
                        "Phase 61 HUD rect {r:?} for tab {tab:?} overflowed viewport width {win_w}"
                    );
                }
            }
        }
    }

    #[test]
    fn test_phase62_coastal_glass_palette_integrated_lens_tool_strip_story_clone_and_subsurface_footings() {
        // 1. Cloudflare Dark Mode Palette (#121214, #404041, #F48120, #FAAD3F) + Frosted Glass
        let dark = crate::theme::MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        assert_eq!(dark.bg_canvas, Color32::from_rgb(18, 18, 20));
        assert_eq!(dark.border_subtle, Color32::from_rgb(64, 64, 65));
        assert_eq!(dark.accent_blue, Color32::from_rgb(244, 129, 32));
        assert_eq!(dark.accent_orange, Color32::from_rgb(250, 173, 63));
        assert_eq!(dark.glass_capsule_frame(20, Margin::same(12)).fill.a(), 232);

        let light = crate::theme::MacTheme::for_mode(crate::theme::ThemeMode::EngineeringLight);
        assert_eq!(light.bg_canvas, Color32::from_rgb(246, 246, 247));
        assert_eq!(light.accent_blue, Color32::from_rgb(244, 129, 32));
        assert_eq!(light.text_primary, Color32::from_rgb(24, 24, 27));
        assert_eq!(light.glass_capsule_frame(20, Margin::same(12)).fill.a(), 232);

        // 2. Active Lens + Manual Tool Strip unified inside Dynamic Island (1 HUD rect, zero overflow on 1200px & 390px)
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let mut ai = crate::views::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        build
            .bim_bus
            .execute_natural_language("portal 2x1 @6m 1floors")
            .expect("portal");
        spatial.active_lens = SpatialLens::Erection4D;
        build.ground_author_tool = Ground3DAuthorTool::Column;
        spatial.mobile_deck_pinned = true;

        for win_w in [1200.0_f32, 390.0] {
            let ctx = egui::Context::default();
            for _ in 0..3 {
                let input = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, 820.0))),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(input, |ui| {
                    let _ = spatial.render_hud_overlays(
                        ui.ctx(),
                        &dark,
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
                "Active lens & manual tool controls must render inside the single Dynamic Island"
            );
            let r = spatial.hud_rects[0];
            assert!(
                r.right() <= win_w + 1.0 && r.left() >= -1.0,
                "Phase 62 integrated Dynamic Island {r:?} overflowed viewport width {win_w}"
            );
        }

        // 3. 1-Click Story Cloning upward + Auto-Foundation generation + Element Auto-Size
        let cols_before = build.bim_bus.project.columns.len();
        let runs_before = build.bim_bus.project.runs.len();
        let clone_msg = spatial
            .clone_active_story_upward(&mut build)
            .expect("story clone should succeed");
        assert!(clone_msg.contains("Cloned"));
        assert!(build.bim_bus.project.columns.len() >= cols_before * 2);
        assert!(build.bim_bus.project.runs.len() >= runs_before * 2);

        let ft_before = build.bim_bus.project.footings.len();
        let (base_id, top_id, _, _) = spatial.active_base_and_top_levels(&build.bim_bus.project);
        let mut sorted_lvls = build.bim_bus.project.levels.clone();
        sorted_lvls.sort_by(|a, b| a.elevation_mm.total_cmp(&b.elevation_mm));
        let ground_id = sorted_lvls.first().map(|l| l.id).unwrap_or(base_id);
        let top_ground_id = sorted_lvls.get(1).map(|l| l.id).unwrap_or(top_id);
        build
            .bim_bus
            .execute(BimCommand::AddColumn {
                base_level_id: ground_id,
                top_level_id: top_ground_id,
                pos: crate::core::P2(24_000.0, 0.0),
                width_mm: 400.0,
                depth_mm: 400.0,
                is_round: false,
                profile_name: "C400x400".to_string(),
            })
            .expect("add un-founded column");

        let ft_msg = spatial
            .auto_generate_missing_footings(&mut build)
            .expect("footing generator should succeed");
        assert!(ft_msg.contains("pile caps"), "Unexpected msg: {ft_msg}");
        assert_eq!(build.bim_bus.project.footings.len(), ft_before + 1);

        let col0_id = build.bim_bus.project.columns[0].id;
        let orig_w = build.bim_bus.project.columns[0].width_mm;
        spatial.selected_target = Some(SmartSelectionTarget::Column(col0_id));
        let _ = spatial
            .auto_size_selected_element(&mut build)
            .expect("auto-size should succeed");
        assert!(build.bim_bus.project.columns[0].width_mm > orig_w);
    }

    #[test]
    fn test_phase63_site_coupled_6dof_fem_modal_and_n1_disruption() {
        let mut build = BuildView::default();
        let _ = build.bim_bus.execute_natural_language("portal 3x2");
        let mut high_site = crate::core::SiteEnvironmentalCoupling::default();
        high_site.seismic_pga_ss_g = 1.25;
        high_site.seismic_pga_s1_g = 0.55;
        high_site.recommended_soil_class = "SD (Stiff Soil)".to_string();

        let mut low_site = high_site.clone();
        low_site.seismic_pga_ss_g = 0.25;
        low_site.seismic_pga_s1_g = 0.10;
        low_site.recommended_soil_class = "SB (Rock)".to_string();

        let (fem_hi, map_hi, load_hi) =
            build.bim_bus.project.to_structural_model_with_site_loads(&high_site);
        let (_, _, load_lo) =
            build.bim_bus.project.to_structural_model_with_site_loads(&low_site);

        assert!(load_hi.total_gravity_kn > 50.0, "Gravity weight should be positive");
        assert!(
            load_hi.seismic_base_shear_kn > load_lo.seismic_base_shear_kn,
            "High-seismic site ({:.1} kN) must produce greater base shear than rock site ({:.1} kN)",
            load_hi.seismic_base_shear_kn,
            load_lo.seismic_base_shear_kn
        );
        assert!(!map_hi.is_empty());

        let fea = crate::core::FemSolver::solve(&fem_hi)
            .expect("Site-coupled 6-DOF 3D frame should solve");
        assert!(fea.max_displacement_mm > 0.01 && fea.max_displacement_mm.is_finite());
        let any_nonzero_moment = fea
            .member_bending_moments
            .iter()
            .any(|&(my, mz)| my.abs().max(mz.abs()) > 10.0);
        assert!(any_nonzero_moment, "6-DOF solver must compute genuine non-zero bending moments");

        // Dynamic Modal Eigenmodes (Modes 1..3)
        let modal = crate::core::ModalEngine::analyze_for_earth_3d(&fem_hi, 3, load_hi.spectrum)
            .expect("Earth 3D modal engine should succeed");
        assert_eq!(modal.modes.len(), 3);
        assert!(modal.modes[0].period_s > 0.01 && modal.modes[0].frequency_hz > 0.05);
        assert_eq!(modal.modes[0].nodal_deformations.len(), fem_hi.nodes.len());

        // Interactive N-1 Single-Member Removal on redundant portal column
        let first_col_fid = map_hi
            .iter()
            .find(|&&(_, k, _)| k == BimElementKind::Column)
            .map(|&(fid, _, _)| fid)
            .expect("column FEM id");
        let n1_rep =
            crate::core::EigenGateEngine::simulate_single_member_removal(&fem_hi, &fea, first_col_fid);
        assert_eq!(n1_rep.removed_fem_id, first_col_fid);
        assert!(n1_rep.post_max_disp_mm >= n1_rep.baseline_max_disp_mm * 0.99);
        assert_eq!(n1_rep.post_nodal_displacements.len(), fem_hi.nodes.len());

        // Determinate single cantilever column removal MUST trigger kinematic mechanism guard
        let mut cant = crate::core::StructuralModel::new("Cantilever");
        cant.add_node(
            crate::core::Node3D::new(0, 0.0, 0.0, 0.0)
                .with_fixity(crate::core::BoundaryFixity::fixed()),
        );
        cant.add_node(crate::core::Node3D::new(1, 0.0, 3.5, 0.0));
        cant.add_element(
            crate::core::Element3D::new(1, "C1", 0, 1)
                .with_type(crate::core::ElementType::Frame3D)
                .with_section(crate::core::CrossSection::rectangular_rc("RC 400x400", 0.4, 0.4, 0.7))
                .with_material(crate::core::Material::reinforced_concrete_fc30()),
        );
        cant.add_load(crate::core::NodalLoad::force_y(1, -100_000.0));
        let cant_base = crate::core::FemSolver::solve(&cant).expect("cantilever solves intact");
        let cant_n1 = crate::core::EigenGateEngine::simulate_single_member_removal(&cant, &cant_base, 1);
        assert!(cant_n1.is_kinematic_mechanism);
        assert_eq!(cant_n1.residual_eigengate, 0.0);
    }

    #[test]
    fn test_phase63_earth_fem_cache_o1_lookup_and_slash_directives() {
        let mut uc = UniversalCanvasState::default();
        uc.earth_fem_cache.bim_to_fem.insert((BimElementKind::Column, 10), 1);
        uc.earth_fem_cache.fem_to_bim.insert(1, (BimElementKind::Column, 10));
        uc.earth_fem_cache.fem_to_member_idx.insert(1, 0);
        uc.earth_fem_cache.node_coords_m = vec![[0.0, 0.0, 0.0], [5.0, 3.5, 2.0]];
        uc.earth_fem_cache.static_nodal_disp_m = vec![[0.0, 0.0, 0.0], [0.010, -0.002, 0.004]];
        uc.earth_fem_cache.max_disp_mm = 11.0;

        let members = vec![StructuralMember {
            id: 1,
            name: "C10".to_string(),
            utilization: 0.72,
            eigengate: 0.84,
            ..Default::default()
        }];
        let hit = uc
            .earth_fem_cache
            .member_for_bim(BimElementKind::Column, 10, &members)
            .expect("O(1) lookup must resolve");
        assert_eq!(hit.id, 1);

        // Verify FEM (x, y_up, z) -> BIM (x_mm, y_mm, elev_m) coordinate mapping
        let ([dx_mm, dy_mm, dz_m], norm) = uc.earth_fem_cache.sample_displacement_at_mm(
            5000.0,
            2000.0,
            3.5,
            crate::views::universal_canvas::EarthBimLens::DeformedShape,
            20.0,
            0,
            0.0,
            false,
        );
        assert!((dx_mm - 200.0).abs() < 1e-6, "Expected dx_mm=200, got {dx_mm}");
        assert!((dy_mm - 80.0).abs() < 1e-6, "Expected dy_mm=80 (FEM dz), got {dy_mm}");
        assert!((dz_m - (-0.04)).abs() < 1e-6, "Expected dz_m=-0.04 (FEM dy_up), got {dz_m}");
        assert!(norm > 0.5);

        // Verify slash commands & Gemini directives
        let mut spatial = SpatialWorkspaceState::default();
        let mut build = BuildView::default();
        let mut ai = AiAssistantView::default();
        let mut db = Vec::new();
        let _ = spatial.execute_spatial_input(
            "/deform 45x",
            &mut uc,
            &mut build,
            &mut ai,
            &members,
            &[],
            &mut db,
        );
        assert_eq!(spatial.active_lens, SpatialLens::DeformedShape);
        assert_eq!(
            uc.earth_bim_author.active_lens,
            crate::views::universal_canvas::EarthBimLens::DeformedShape
        );
        assert!((uc.earth_bim_author.deform_scale - 45.0).abs() < 1e-6);

        let _ = spatial.execute_spatial_input(
            "/modal 2",
            &mut uc,
            &mut build,
            &mut ai,
            &members,
            &[],
            &mut db,
        );
        assert_eq!(spatial.active_lens, SpatialLens::ModalVibration);
        assert_eq!(uc.earth_bim_author.active_modal_mode, 1);

        let n1_act = spatial.execute_spatial_input(
            "/n1",
            &mut uc,
            &mut build,
            &mut ai,
            &members,
            &[],
            &mut db,
        );
        assert_eq!(n1_act.toggle_n1_member, Some(1));

        let restore_act = spatial.execute_spatial_input(
            "/restore",
            &mut uc,
            &mut build,
            &mut ai,
            &members,
            &[],
            &mut db,
        );
        assert!(restore_act.restore_n1_simulation);

        let (clean, dirs) = parse_gemini_action_directives(
            "Inspect sway [[LENS_DEFORM]] [[LENS_MODAL:3]] [[SIMULATE_N1:2]] [[RESTORE_N1]]",
        );
        assert_eq!(clean, "Inspect sway");
        assert_eq!(
            dirs,
            vec![
                GeminiDirective::ApplyDeformedLens,
                GeminiDirective::ApplyModalLens(2),
                GeminiDirective::SimulateN1(2),
                GeminiDirective::RestoreN1,
            ]
        );
    }

    #[test]
    fn test_phase64_pure_vector_earth_themes_and_zero_hud_overflow() {
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let mut ai = crate::views::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();
        let theme = crate::theme::MacTheme::default();

        // Default startup uses 100% Pure-Rust Vector Earth realistic CityDaylight theme
        assert_eq!(
            canvas.world_map.tile_provider,
            crate::core::gis::VectorEarthTheme::CityDaylight
        );
        spatial.mobile_deck_pinned = true;
        spatial.studio_tab = DynamicIslandStudioTab::GisAndSite;

        for vt in crate::core::gis::VectorEarthTheme::ALL {
            canvas.world_map.tile_provider = vt;
            for win_w in [1200.0_f32, 768.0, 390.0] {
                let ctx = egui::Context::default();
                let mut out = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, 820.0))),
                        ..Default::default()
                    },
                    |ui| {
                        let full = Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, 820.0));
                        let painter = ui.painter_at(full);
                        let _xf = canvas.earth_world.render_3d_globe(
                            ui,
                            &painter,
                            full,
                            &theme,
                            &canvas.world_map,
                            canvas.ground_origin_lat_lon,
                            canvas.ground_origin_anchored,
                            true,
                            None,
                            canvas.cursor_lat_lon,
                            false,
                        );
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
                    },
                );
                out.textures_delta.clear();
                assert_eq!(spatial.hud_rects.len(), 1);
                let r = spatial.hud_rects[0];
                assert!(
                    r.right() <= win_w + 1.0 && r.left() >= -1.0,
                    "Phase 64 Dynamic Island overflowed viewport {win_w} on theme {vt:?}: {r:?}"
                );
            }
        }
    }

    #[test]
    fn test_phase65_day_dusk_night_sun_presets_and_zero_hud_overflow() {
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let mut ai = crate::views::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();
        let theme = crate::theme::MacTheme::default();

        // 1. Slash commands control Day / Dusk / Night solar presets and Pure WebGPU toggle
        for cmd in ["/day", "/dusk", "/night", "/gpu"] {
            assert!(SLASH_COMMANDS.iter().any(|s| s.cmd == cmd));
        }
        let _ = spatial.execute_spatial_input(
            "/dusk",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(canvas.earth_world.camera.lighting_preset_label(), "Dusk");

        let _ = spatial.execute_spatial_input(
            "/night",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(canvas.earth_world.camera.lighting_preset_label(), "Night");

        let _ = spatial.execute_spatial_input(
            "/day",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(canvas.earth_world.camera.lighting_preset_label(), "Day");

        // 2. Expanded GIS & Site Dynamic Island with Sun + GPU 3D pills fits cleanly on Desktop, Tablet & Mobile
        spatial.mobile_deck_pinned = true;
        spatial.studio_tab = DynamicIslandStudioTab::GisAndSite;
        for win_w in [1200.0_f32, 768.0, 390.0] {
            let ctx = egui::Context::default();
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, 820.0))),
                    ..Default::default()
                },
                |ui| {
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
                },
            );
            out.textures_delta.clear();
            assert_eq!(spatial.hud_rects.len(), 1);
            let r = spatial.hud_rects[0];
            assert!(
                r.right() <= win_w + 1.0 && r.left() >= -1.0,
                "Phase 65 GIS & Site Dynamic Island overflowed viewport {win_w}: {r:?}"
            );
        }
    }

    #[test]
    fn test_phase67_unified_dynamic_island_all_popups_wide_expansion_and_city_slash_commands() {
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus = crate::core::BimCommandBus::from_project(
            crate::core::BimProject::sample_bimcraft_building(),
        );
        let mut ai = crate::views::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();
        let theme = crate::theme::MacTheme::default();

        // 1. Slash commands activate IFCX City-Builder tools & auto pad grading
        for cmd in ["/road", "/bridge", "/zone", "/gradepad"] {
            assert!(SLASH_COMMANDS.iter().any(|s| s.cmd == cmd));
        }
        let _ = spatial.execute_spatial_input(
            "/road",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(
            canvas.earth_bim_author.active_tool,
            crate::views::universal_canvas::EarthBimTool::Road
        );

        let _ = spatial.execute_spatial_input(
            "/bridge",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(
            canvas.earth_bim_author.active_tool,
            crate::views::universal_canvas::EarthBimTool::Bridge
        );

        let _ = spatial.execute_spatial_input(
            "/zone",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(
            canvas.earth_bim_author.active_tool,
            crate::views::universal_canvas::EarthBimTool::Zone
        );

        let _ = spatial.execute_spatial_input(
            "/gradepad",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(canvas.active_site_tin.is_some());
        assert!(!canvas.city_scene.graded_pads.is_empty());

        // 2. Smart Element Inspector renders INSIDE the single Dynamic Island (ZERO detached pop-up windows!)
        let col_id = build.bim_bus.project.columns[0].id;
        spatial.selected_target = Some(SmartSelectionTarget::Column(col_id));
        for win_w in [1200.0_f32, 768.0, 390.0] {
            let ctx = egui::Context::default();
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, 844.0))),
                    ..Default::default()
                },
                |ui| {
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
                },
            );
            out.textures_delta.clear();
            assert_eq!(
                spatial.hud_rects.len(),
                1,
                "Smart Inspector must live strictly inside the single Dynamic Island (0 detached popups)"
            );
            let r = spatial.hud_rects[0];
            assert!(
                r.right() <= win_w + 1.0 && r.left() >= -1.0,
                "Phase 67 Smart Inspector Dynamic Island overflowed viewport {win_w}: {r:?}"
            );
        }

        // 3. Embedded Settings / Module Sheet panel inside Dynamic Island expands wider on desktop & fits mobile cleanly
        spatial.selected_target = None;
        spatial.reset_manual_tools_to_orbit(&mut build, &mut canvas);
        let compact_w_desktop = {
            let ctx = egui::Context::default();
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(1280.0, 840.0))),
                    ..Default::default()
                },
                |ui| {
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
                },
            );
            out.textures_delta.clear();
            spatial.hud_rects[0].width()
        };

        for win_w in [1280.0_f32, 768.0, 390.0] {
            let ctx = egui::Context::default();
            let mut close_flag = false;
            let mut rendered_panel = false;
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, 844.0))),
                    ..Default::default()
                },
                |ui| {
                    let mut host = BorrowedIslandHost {
                        theme: &theme,
                        universal_canvas: &mut canvas,
                        build_view: &mut build,
                        ai_assistant: &mut ai,
                        members: &members,
                        projects: &projects,
                        db_components: &mut db_components,
                        vault_projects: &[],
                    };
                    let _ = spatial.render_hud_overlays_with_host(
                        ui.ctx(),
                        &mut host,
                        Some((
                            "Settings — Workspace & About",
                            AppIcon::SettingsGear,
                            &mut close_flag,
                        )),
                        |ui, _| {
                            rendered_panel = true;
                            ui.label("Embedded Settings panel inside Dynamic Island");
                        },
                    );
                },
            );
            out.textures_delta.clear();
            assert!(rendered_panel);
            assert_eq!(spatial.hud_rects.len(), 1);
            let r = spatial.hud_rects[0];
            assert!(
                r.right() <= win_w + 1.0 && r.left() >= -1.0,
                "Phase 67 Embedded Settings Dynamic Island overflowed viewport {win_w}: {r:?}"
            );
            if win_w >= 1200.0 {
                assert!(
                    r.width() > compact_w_desktop + 100.0,
                    "Desktop Dynamic Island should smoothly expand wider when hosting Settings ({} vs compact {})",
                    r.width(),
                    compact_w_desktop
                );
            }
        }
    }

    #[test]
    fn test_phase68_multi_hazard_and_ai_capture_slash_commands_and_zero_hud_overflow() {
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus = crate::core::BimCommandBus::from_project(
            crate::core::BimProject::sample_bimcraft_building(),
        );
        let mut ai = crate::views::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();
        let theme = crate::theme::MacTheme::default();

        for cmd in ["/seismic", "/wind", "/flood", "/hazard", "/ai-capture"] {
            assert!(SLASH_COMMANDS.iter().any(|s| s.cmd == cmd));
        }

        let act_f = spatial.execute_spatial_input(
            "/flood 3.5",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_f.run_district_hazard_audit);
        assert!(canvas.district_hazard.flood_plane_active);
        assert!((canvas.district_hazard.flood_water_level_m - 3.5).abs() < 1e-6);

        let act_h = spatial.execute_spatial_input(
            "/hazard",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_h.run_district_hazard_audit);
        assert!(canvas.district_hazard.seismic_wave_active);
        assert!(canvas.district_hazard.venturi_wind_active);
        assert!(canvas.district_hazard.pounding_overlay_active);
        canvas.refresh_district_hazard(&build.bim_bus.project);

        let act_ai = spatial.execute_spatial_input(
            "/ai-capture",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_ai.ingest_ai_real_building_capture);

        spatial.mobile_deck_pinned = true;
        spatial.studio_tab = DynamicIslandStudioTab::GisAndSite;
        for win_w in [1280.0_f32, 768.0, 390.0] {
            let ctx = egui::Context::default();
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, 844.0))),
                    ..Default::default()
                },
                |ui| {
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
                },
            );
            out.textures_delta.clear();
            assert_eq!(spatial.hud_rects.len(), 1);
            let r = spatial.hud_rects[0];
            assert!(
                r.right() <= win_w + 1.0 && r.left() >= -1.0,
                "Phase 68 Multi-Hazard Dynamic Island overflowed viewport {win_w}: {r:?}"
            );
        }
    }

    #[test]
    fn test_phase69_retrofit_slash_commands_and_zero_hud_overflow() {
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus = crate::core::BimCommandBus::from_project(
            crate::core::BimProject::sample_bimcraft_building(),
        );
        let mut ai = crate::views::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();
        let theme = crate::theme::MacTheme::default();

        for cmd in ["/retrofit", "/brb", "/jacket", "/retrofit-ifcx"] {
            assert!(SLASH_COMMANDS.iter().any(|s| s.cmd == cmd));
        }

        let act_brb = spatial.execute_spatial_input(
            "/brb",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(
            act_brb.run_structural_retrofit,
            Some(crate::core::retrofit::RetrofitStrategy::BrbBracingOnly)
        );

        let act_jkt = spatial.execute_spatial_input(
            "/jacket",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(
            act_jkt.run_structural_retrofit,
            Some(crate::core::retrofit::RetrofitStrategy::RcJacketingOnly)
        );

        let act_ifcx = spatial.execute_spatial_input(
            "/retrofit-ifcx",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_ifcx.export_retrofit_delta_ifcx);

        let site = canvas.active_site_coupling();
        let rep = crate::core::retrofit::synthesize_structural_retrofit(
            &build.bim_bus.project,
            crate::core::retrofit::RetrofitStrategy::AutoBalanced,
            &site,
        )
        .expect("Phase 69 retrofit report");
        canvas.pre_retrofit_baseline = Some(build.bim_bus.project.clone());
        build.bim_bus.project = rep.retrofitted_project.clone();
        canvas.last_retrofit_report = Some(rep);

        spatial.mobile_deck_pinned = true;
        spatial.studio_tab = DynamicIslandStudioTab::BimAndStory;
        for win_w in [1280.0_f32, 768.0, 390.0] {
            let ctx = egui::Context::default();
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, 844.0))),
                    ..Default::default()
                },
                |ui| {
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
                },
            );
            out.textures_delta.clear();
            assert_eq!(spatial.hud_rects.len(), 1);
            let r = spatial.hud_rects[0];
            assert!(
                r.right() <= win_w + 1.0 && r.left() >= -1.0,
                "Phase 69 Retrofit Dynamic Island overflowed viewport {win_w}: {r:?}"
            );
        }
    }

    #[test]
    fn test_phase70_crc_cascade_slash_commands_and_zero_hud_overflow() {
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus = crate::core::BimCommandBus::from_project(
            crate::core::BimProject::sample_bimcraft_building(),
        );
        let mut ai = crate::views::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();
        let theme = crate::theme::MacTheme::default();

        for cmd in ["/cascade", "/crc", "/cascade-ifcx"] {
            assert!(SLASH_COMMANDS.iter().any(|s| s.cmd == cmd));
        }

        let act_cas = spatial.execute_spatial_input(
            "/cascade 1.75",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(act_cas.run_crc_cascade_screening, Some(1.75));

        let act_crc = spatial.execute_spatial_input(
            "/crc",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_crc.run_crc_cascade_screening.is_some());

        let act_exp = spatial.execute_spatial_input(
            "/cascade-ifcx",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_exp.export_crc_cascade_ifcx);

        let site = canvas.active_site_coupling();
        let crc_rep = crate::core::cascade::run_two_stage_crc_and_cascade_for_bim(
            &build.bim_bus.project,
            &site,
            None,
            1.50,
        )
        .expect("Phase 70 CRC cascade report");
        canvas.last_crc_cascade_report = Some(crc_rep);
        canvas.active_cascade_step = 1;

        spatial.mobile_deck_pinned = true;
        spatial.studio_tab = DynamicIslandStudioTab::ViewAndLens;
        for win_w in [1280.0_f32, 768.0, 390.0] {
            let ctx = egui::Context::default();
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, 844.0))),
                    ..Default::default()
                },
                |ui| {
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
                },
            );
            out.textures_delta.clear();
            assert_eq!(spatial.hud_rects.len(), 1);
            let r = spatial.hud_rects[0];
            assert!(
                r.right() <= win_w + 1.0 && r.left() >= -1.0,
                "Phase 70 CRC Cascade Dynamic Island overflowed viewport {win_w}: {r:?}"
            );
        }
    }

    #[test]
    fn test_phase71_subsurface_ssi_slash_commands_and_zero_hud_overflow() {
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus = crate::core::BimCommandBus::from_project(
            crate::core::BimProject::sample_bimcraft_building(),
        );
        let mut ai = crate::views::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();
        let theme = crate::theme::MacTheme::default();

        for cmd in [
            "/ssi",
            "/borehole",
            "/liquefaction",
            "/subsurface",
            "/ssi-ifcx",
        ] {
            assert!(SLASH_COMMANDS.iter().any(|s| s.cmd == cmd));
        }

        let act_ssi = spatial.execute_spatial_input(
            "/ssi on",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_ssi.run_subsurface_ssi_sync);
        assert!(canvas.subsurface_ssi.ssi_coupling_enabled);

        let act_bh = spatial.execute_spatial_input(
            "/borehole liquefy",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_bh.run_subsurface_ssi_sync);
        assert_eq!(
            canvas.subsurface_ssi.borehole_preset,
            crate::core::geotech::BoreholePreset::CoastalLiquefiableSand
        );

        let act_liq = spatial.execute_spatial_input(
            "/liquefaction on",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_liq.run_subsurface_ssi_sync);
        assert!(canvas.subsurface_ssi.liquefaction_trigger_active);

        let act_sub = spatial.execute_spatial_input(
            "/subsurface on",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_sub.run_subsurface_ssi_sync);
        assert!(canvas.subsurface_ssi.xray_subsurface_visible);

        let act_exp = spatial.execute_spatial_input(
            "/ssi-ifcx",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_exp.export_subsurface_ssi_ifcx);

        let site = canvas.active_site_coupling();
        let rep = crate::core::geotech::evaluate_coupled_subsurface_ssi_for_bim(
            &build.bim_bus.project,
            &site,
            &canvas.subsurface_ssi,
        )
        .expect("Phase 71 Subsurface SSI report");
        canvas.last_subsurface_ssi_report = Some(rep);

        spatial.mobile_deck_pinned = true;
        spatial.studio_tab = DynamicIslandStudioTab::GisAndSite;
        for win_w in [1280.0_f32, 768.0, 390.0] {
            let ctx = egui::Context::default();
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, 844.0))),
                    ..Default::default()
                },
                |ui| {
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
                },
            );
            out.textures_delta.clear();
            assert_eq!(spatial.hud_rects.len(), 1);
            let r = spatial.hud_rects[0];
            assert!(
                r.right() <= win_w + 1.0 && r.left() >= -1.0,
                "Phase 71 Subsurface SSI Dynamic Island overflowed viewport {win_w}: {r:?}"
            );
        }
    }

    #[test]
    fn test_phase72_ifcx_diff_and_dossier_slash_commands_and_zero_hud_overflow() {
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus = crate::core::BimCommandBus::from_project(
            crate::core::BimProject::sample_bimcraft_building(),
        );
        let mut ai = crate::views::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();
        let theme = MacTheme::default();

        for cmd in ["/snapshot", "/diff", "/diff-ifcx", "/dossier"] {
            assert!(SLASH_COMMANDS.iter().any(|s| s.cmd == cmd));
        }

        let act_snap = spatial.execute_spatial_input(
            "/snapshot",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_snap.capture_ifcx_baseline);

        let act_diff = spatial.execute_spatial_input(
            "/diff added",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_diff.run_ifcx_visual_diff);
        assert!(spatial.ifcx_diff_drawer_open);
        assert!(canvas.ifcx_diff_overlay_active);
        assert_eq!(
            canvas.ifcx_diff_filter,
            crate::core::ifcx::IfcxDiffLayerFilter::AddedOnly
        );

        let act_dexp = spatial.execute_spatial_input(
            "/diff-ifcx",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_dexp.export_ifcx_diff_manifest);

        let act_dos = spatial.execute_spatial_input(
            "/dossier",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_dos.export_vector_dossier_svg);

        // Populate layered diff report with an added SSI overlay to exercise full widened UI
        canvas.capture_ifcx_baseline(&build.bim_bus.project, &members, "Initial");
        canvas.subsurface_ssi.ssi_coupling_enabled = true;
        canvas.refresh_subsurface_ssi(&build.bim_bus.project);
        canvas.refresh_ifcx_visual_diff(&build.bim_bus.project, &members);
        assert!(canvas.last_ifcx_visual_diff.is_some());

        spatial.mobile_deck_pinned = true;
        spatial.studio_tab = DynamicIslandStudioTab::CadAndExport;
        for win_w in [1280.0_f32, 768.0, 390.0] {
            let ctx = egui::Context::default();
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, 844.0))),
                    ..Default::default()
                },
                |ui| {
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
                },
            );
            out.textures_delta.clear();
            assert_eq!(spatial.hud_rects.len(), 1);
            let r = spatial.hud_rects[0];
            assert!(
                r.right() <= win_w + 1.0 && r.left() >= -1.0,
                "Phase 72 IFCX Diff & Dossier Dynamic Island overflowed viewport {win_w}: {r:?}"
            );
        }
    }

    #[test]
    fn test_phase73_portfolio_retrofit_pareto_slash_commands_and_zero_hud_overflow() {
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus = crate::core::BimCommandBus::from_project(
            crate::core::BimProject::sample_bimcraft_building(),
        );
        let mut ai = crate::views::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();
        let theme = MacTheme::default();

        for cmd in ["/portfolio", "/pareto", "/budget", "/portfolio-ifcx"] {
            assert!(SLASH_COMMANDS.iter().any(|s| s.cmd == cmd));
        }

        let act_bgt = spatial.execute_spatial_input(
            "/budget 350k",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_bgt.run_portfolio_retrofit);
        assert!((canvas.portfolio_retrofit_config.budget_cap_usd - 350_000.0).abs() < 1.0);
        assert!(spatial.portfolio_drawer_open);
        assert!(canvas.portfolio_retrofit_config.overlay_visible);

        let act_pf = spatial.execute_spatial_input(
            "/portfolio carbon",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_pf.run_portfolio_retrofit);
        assert_eq!(
            canvas.portfolio_retrofit_config.objective,
            crate::core::portfolio_retrofit::PortfolioOptimizationObjective::MinEmbodiedCarbon
        );

        let act_pexp = spatial.execute_spatial_input(
            "/portfolio-ifcx",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_pexp.export_portfolio_retrofit_ifcx);

        canvas.refresh_portfolio_retrofit(&build.bim_bus.project, &members);
        assert!(canvas.last_portfolio_retrofit_report.is_some());

        spatial.mobile_deck_pinned = true;
        spatial.studio_tab = DynamicIslandStudioTab::BimAndStory;
        for win_w in [1280.0_f32, 768.0, 390.0] {
            let ctx = egui::Context::default();
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, 844.0))),
                    ..Default::default()
                },
                |ui| {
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
                },
            );
            out.textures_delta.clear();
            assert_eq!(spatial.hud_rects.len(), 1);
            let r = spatial.hud_rects[0];
            assert!(
                r.right() <= win_w + 1.0 && r.left() >= -1.0,
                "Phase 73 Portfolio Pareto Dynamic Island overflowed viewport {win_w}: {r:?}"
            );
        }
    }

    #[test]
    fn test_phase74_ground_motion_replay_slash_commands_drawer_and_zero_hud_overflow() {
        use crate::core::ground_motion_replay::{
            run_ground_motion_replay_for_bim, GroundMotionReplayConfig,
        };
        use crate::core::time_history::GroundMotionRecord;

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus = crate::core::BimCommandBus::from_project(
            crate::core::BimProject::sample_bimcraft_building(),
        );
        let mut ai = crate::views::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();
        let theme = MacTheme::default();

        for cmd in ["/replay", "/record", "/hinges", "/replay-ifcx"] {
            assert!(SLASH_COMMANDS.iter().any(|s| s.cmd == cmd));
        }

        let act_rec = spatial.execute_spatial_input(
            "/record sumatra",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_rec.run_async_ground_motion_replay);
        assert_eq!(
            canvas.ground_motion_replay_config.record,
            GroundMotionRecord::SumatraSubduction2004
        );
        assert_eq!(spatial.active_lens, SpatialLens::TimeHistoryReplay);
        assert!(spatial.ground_motion_drawer_open);

        // Exclusive drawer switching must close ground_motion_drawer_open when opening portfolio
        spatial.toggle_exclusive_drawer("portfolio");
        assert!(spatial.portfolio_drawer_open);
        assert!(!spatial.ground_motion_drawer_open);
        spatial.toggle_exclusive_drawer("ground_motion");
        assert!(spatial.ground_motion_drawer_open);
        assert!(!spatial.portfolio_drawer_open);

        let act_rep = spatial.execute_spatial_input(
            "/replay",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_rep.run_async_ground_motion_replay);

        let act_exp = spatial.execute_spatial_input(
            "/replay-ifcx",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_exp.export_ground_motion_replay_ifcx);

        let site = canvas.active_site_coupling();
        let rep = run_ground_motion_replay_for_bim(
            &build.bim_bus.project,
            &site,
            None,
            &GroundMotionReplayConfig {
                record: GroundMotionRecord::NorthridgeSylmar1994,
                scale_factor: 1.50,
                ..Default::default()
            },
            "UiResponsiveTest",
            None,
        )
        .expect("Ground-motion replay report");
        canvas.last_ground_motion_replay_report = Some(rep);

        let initial_hinges = canvas.ground_motion_replay_config.show_plastic_hinges;
        let _ = spatial.execute_spatial_input(
            "/hinges",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_ne!(
            canvas.ground_motion_replay_config.show_plastic_hinges,
            initial_hinges
        );

        spatial.mobile_deck_pinned = true;
        spatial.studio_tab = DynamicIslandStudioTab::ViewAndLens;
        for win_w in [1280.0_f32, 768.0, 390.0] {
            let ctx = egui::Context::default();
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, 844.0))),
                    ..Default::default()
                },
                |ui| {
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
                },
            );
            out.textures_delta.clear();
            assert_eq!(spatial.hud_rects.len(), 1);
            let r = spatial.hud_rects[0];
            assert!(
                r.right() <= win_w + 1.0 && r.left() >= -1.0,
                "Phase 74 Ground-Motion Replay Dynamic Island overflowed viewport {win_w}: {r:?}"
            );
        }
    }

    #[test]
    fn test_phase75_peer_at2_tridir_fragility_slash_commands_and_zero_hud_overflow() {
        use crate::core::ground_motion_replay::{
            run_ground_motion_replay_for_bim, GroundMotionReplayConfig, TriDirectionalMode,
        };

        for cmd in ["/at2", "/tridir", "/match-sa", "/fragility", "/fragility-ifcx"] {
            assert!(
                SLASH_COMMANDS.iter().any(|s| s.cmd == cmd),
                "Missing Phase 75 slash command {cmd}"
            );
        }

        let (text_no_tags, directives) = parse_gemini_action_directives(
            "Applying tri-directional matched PEER analysis [[TOGGLE_TRIDIR:XYZ]] [[MATCH_SA_SPECTRUM]] [[OPEN_FRAGILITY]]",
        );
        assert_eq!(text_no_tags, "Applying tri-directional matched PEER analysis");
        assert_eq!(directives.len(), 3);
        assert_eq!(
            directives[0],
            GeminiDirective::ToggleTriDirectional(Some(TriDirectionalMode::TriDirectionalXYZ))
        );
        assert_eq!(directives[1], GeminiDirective::ToggleAutoMatchSa);
        assert_eq!(directives[2], GeminiDirective::OpenFragilityTab);

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let mut ai = crate::views::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();
        let theme = crate::theme::MacTheme::default();
        let _ = build
            .bim_bus
            .execute_natural_language("portal 3x2 @6m 2floors");

        let act_at2 = spatial.execute_spatial_input(
            "/at2 sample",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_at2.run_async_ground_motion_replay);
        assert!(canvas.ground_motion_replay_config.custom_accelerogram.is_some());

        let act_tri = spatial.execute_spatial_input(
            "/tridir xyz",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_tri.run_async_ground_motion_replay);
        assert_eq!(
            canvas.ground_motion_replay_config.tridirectional_mode,
            TriDirectionalMode::TriDirectionalXYZ
        );

        let act_sa = spatial.execute_spatial_input(
            "/match-sa",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_sa.run_async_ground_motion_replay);
        assert!(canvas.ground_motion_replay_config.auto_match_sa_t1);
        assert_eq!(spatial.ground_motion_drawer_tab, 1);

        let _ = spatial.execute_spatial_input(
            "/fragility",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(canvas.ground_motion_replay_config.show_fragility_loss_overlay);
        assert!(spatial.ground_motion_drawer_open);

        let act_ifcx = spatial.execute_spatial_input(
            "/fragility-ifcx",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_ifcx.export_fragility_loss_ifcx);

        let site = canvas.active_site_coupling();
        let rep = run_ground_motion_replay_for_bim(
            &build.bim_bus.project,
            &site,
            None,
            &GroundMotionReplayConfig {
                tridirectional_mode: TriDirectionalMode::TriDirectionalXYZ,
                custom_accelerogram: canvas.ground_motion_replay_config.custom_accelerogram.clone(),
                auto_match_sa_t1: true,
                show_fragility_loss_overlay: true,
                ..Default::default()
            },
            "Phase75HudTest",
            None,
        )
        .expect("Phase 75 replay report");
        canvas.last_ground_motion_replay_report = Some(rep);

        spatial.mobile_deck_pinned = true;
        spatial.studio_tab = DynamicIslandStudioTab::ViewAndLens;
        for tab_idx in [0_usize, 1_usize] {
            spatial.ground_motion_drawer_tab = tab_idx;
            for win_w in [1280.0_f32, 768.0, 390.0] {
                let ctx = egui::Context::default();
                let mut out = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, 844.0))),
                        ..Default::default()
                    },
                    |ui| {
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
                    },
                );
                out.textures_delta.clear();
                assert_eq!(spatial.hud_rects.len(), 1);
                let r = spatial.hud_rects[0];
                assert!(
                    r.right() <= win_w + 1.0 && r.left() >= -1.0,
                    "Phase 75 tab={tab_idx} Dynamic Island overflowed viewport {win_w}: {r:?}"
                );
            }
        }
    }

    #[test]
    fn test_phase76_shm_digital_twin_atc20_slash_commands_and_zero_hud_overflow() {
        for cmd in ["/shm", "/sensors", "/placard", "/shm-fault", "/shm-ifcx"] {
            assert!(
                SLASH_COMMANDS.iter().any(|c| c.cmd == cmd),
                "Missing Phase 76 slash command {cmd} in SLASH_COMMANDS"
            );
        }

        let raw_ai = "Soft-story detected [[OPEN_SHM_TWIN]] [[INJECT_SHM_FAULT:soft_story:85:1]] [[RUN_ATC20_TRIAGE]]";
        let (clean, directives) = parse_gemini_action_directives(raw_ai);
        assert_eq!(clean, "Soft-story detected");
        assert_eq!(directives.len(), 3);
        assert!(matches!(directives[0], GeminiDirective::OpenShmDigitalTwin));
        assert!(matches!(
            directives[1],
            GeminiDirective::InjectShmFault {
                ref scenario,
                severity_pct,
                story
            } if scenario == "soft_story" && (severity_pct - 85.0).abs() < 1e-6 && story == 1
        ));
        assert!(matches!(directives[2], GeminiDirective::RunAtc20Triage));

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let mut ai = AiAssistantView::default();
        let members: Vec<StructuralMember> = Vec::new();
        let projects: Vec<crate::models::ProjectItem> = Vec::new();
        let mut db_components: Vec<crate::models::DatabaseComponent> = Vec::new();

        build.bim_bus.project = BimProject::sample_bimcraft_building();

        let act_shm = spatial.execute_spatial_input(
            "/shm",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_shm.run_shm_digital_twin);
        assert!(spatial.shm_drawer_open);
        assert_eq!(spatial.shm_drawer_tab, 0);
        assert_eq!(spatial.active_lens, SpatialLens::ShmDigitalTwin);

        // Idempotent open_shm_drawer on repeated /placard command must NOT collapse drawer
        let act_placard = spatial.execute_spatial_input(
            "/placard",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_placard.run_shm_digital_twin);
        assert!(spatial.shm_drawer_open);
        assert_eq!(spatial.shm_drawer_tab, 1);

        // Exclusive drawer switching: opening ground_motion closes shm_drawer_open
        spatial.toggle_exclusive_drawer("ground_motion");
        assert!(!spatial.shm_drawer_open);
        spatial.open_shm_drawer();
        assert!(spatial.shm_drawer_open);
        assert!(!spatial.ground_motion_drawer_open);

        let act_fault = spatial.execute_spatial_input(
            "/shm-fault soft_story 88 1",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_fault.run_shm_digital_twin);
        assert_eq!(
            canvas.shm_twin_config.fault_scenario,
            crate::core::ShmFaultScenario::SoftStoryFirstFloor
        );
        assert!((canvas.shm_twin_config.severity_pct - 88.0).abs() < 1e-6);

        let act_sample = spatial.execute_spatial_input(
            "/sensors sample",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_sample.run_shm_digital_twin);
        assert!(canvas.shm_twin_config.custom_telemetry.is_some());

        let act_ifcx = spatial.execute_spatial_input(
            "/shm-ifcx",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_ifcx.export_shm_atc20_ifcx);

        canvas
            .run_shm_digital_twin(&build.bim_bus.project)
            .expect("SHM evaluation succeeds");

        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        let ctx = egui::Context::default();
        for tab_idx in [0usize, 1usize] {
            spatial.shm_drawer_tab = tab_idx;
            spatial.open_shm_drawer();
            for win_w in [1280.0_f32, 768.0, 390.0] {
                let raw = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::Vec2::new(win_w, 800.0),
                    )),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(raw, |ui| {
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
                assert_eq!(spatial.hud_rects.len(), 1);
                let r = spatial.hud_rects[0];
                assert!(
                    r.right() <= win_w + 1.0 && r.left() >= -1.0,
                    "Phase 76 tab={tab_idx} Dynamic Island overflowed viewport {win_w}: {r:?}"
                );
            }
        }
    }

    #[test]
    fn test_phase77_evacuation_lifelines_slash_commands_and_zero_hud_overflow() {
        for cmd in ["/evac", "/lifelines", "/safezone", "/evac-ifcx"] {
            assert!(
                SLASH_COMMANDS.iter().any(|c| c.cmd == cmd),
                "Missing Phase 77 slash command {cmd} in SLASH_COMMANDS"
            );
        }

        let raw_ai = "Red cordon active [[RUN_EVACUATION_ROUTING]] [[OPEN_EVAC_DRAWER]]";
        let (clean, directives) = parse_gemini_action_directives(raw_ai);
        assert_eq!(clean, "Red cordon active");
        assert_eq!(directives.len(), 2);
        assert!(matches!(directives[0], GeminiDirective::RunEvacuationRouting));
        assert!(matches!(directives[1], GeminiDirective::OpenEvacuationDrawer));

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let mut ai = AiAssistantView::default();
        let members: Vec<StructuralMember> = Vec::new();
        let projects: Vec<crate::models::ProjectItem> = Vec::new();
        let mut db_components: Vec<crate::models::DatabaseComponent> = Vec::new();

        build.bim_bus.project = BimProject::sample_bimcraft_building();

        let act_evac = spatial.execute_spatial_input(
            "/evac",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_evac.run_evacuation_routing);
        assert!(spatial.evacuation_drawer_open);
        assert!(canvas.evacuation_config.overlay_visible);

        let act_life = spatial.execute_spatial_input(
            "/lifelines",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_life.run_evacuation_routing);
        assert!(spatial.evacuation_drawer_open);

        spatial.toggle_exclusive_drawer("shm");
        assert!(!spatial.evacuation_drawer_open);
        spatial.open_evacuation_drawer();
        assert!(spatial.evacuation_drawer_open);
        assert!(!spatial.shm_drawer_open);

        let act_safe = spatial.execute_spatial_input(
            "/safezone",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_safe.run_evacuation_routing);
        assert!(canvas
            .city_scene
            .zones
            .iter()
            .any(|z| z.kind == crate::core::IfcxZoneKind::Park));

        let act_ifcx = spatial.execute_spatial_input(
            "/evac-ifcx",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_ifcx.export_evacuation_ifcx);

        canvas
            .run_evacuation_lifeline_routing(&build.bim_bus.project)
            .expect("Evacuation routing succeeds");

        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        let ctx = egui::Context::default();
        spatial.open_evacuation_drawer();
        for win_w in [1280.0_f32, 768.0, 390.0] {
            let raw = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::Vec2::new(win_w, 800.0),
                )),
                ..Default::default()
            };
            let mut out = ctx.run_ui(raw, |ui| {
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
            assert_eq!(spatial.hud_rects.len(), 1);
            let r = spatial.hud_rects[0];
            assert!(
                r.right() <= win_w + 1.0 && r.left() >= -1.0,
                "Phase 77 Dynamic Island overflowed viewport {win_w}: {r:?}"
            );
        }
    }

    #[test]
    fn test_phase78_watchdog_slash_commands_and_width_first_dynamic_island() {
        for cmd in ["/watchdog", "/ws", "/ws-stop", "/ws-sim", "/watchdog-ifcx"] {
            assert!(
                SLASH_COMMANDS.iter().any(|c| c.cmd == cmd),
                "Missing Phase 78 slash command {cmd} in SLASH_COMMANDS"
            );
        }

        let raw_ai = "Watchdog armed [[START_SHM_WATCHDOG]] [[CONNECT_SHM_WS:wss://shm.eigengraph.net/ws]] [[TRIGGER_WATCHDOG_SIM:aftershock]]";
        let (clean, directives) = parse_gemini_action_directives(raw_ai);
        assert_eq!(clean, "Watchdog armed");
        assert_eq!(directives.len(), 3);
        assert!(matches!(directives[0], GeminiDirective::StartShmWatchdog));
        assert!(matches!(directives[1], GeminiDirective::ConnectShmWs(ref u) if u == "wss://shm.eigengraph.net/ws"));
        assert!(matches!(directives[2], GeminiDirective::TriggerWatchdogSim(ref m) if m == "aftershock"));

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let mut ai = AiAssistantView::default();
        let members: Vec<StructuralMember> = Vec::new();
        let projects: Vec<crate::models::ProjectItem> = Vec::new();
        let mut db_components: Vec<crate::models::DatabaseComponent> = Vec::new();

        build.bim_bus.project = BimProject::sample_bimcraft_building();

        let _ = spatial.execute_spatial_input(
            "/ws-sim aftershock",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(spatial.shm_drawer_open);
        assert_eq!(spatial.shm_drawer_tab, 2);
        assert_eq!(
            canvas.shm_watchdog.config.sim_mode,
            crate::core::WatchdogSimMode::AftershockPulse
        );
        for _ in 0..85 {
            let _ = canvas.tick_live_shm_watchdog(0.05, &build.bim_bus.project);
        }

        let act_ifcx = spatial.execute_spatial_input(
            "/watchdog-ifcx",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_ifcx.export_watchdog_ifcx);

        // Width-first Dynamic Island verification:
        // On a 1600px wide screen with Studio Deck expanded, Dynamic Island expands wide (> 1200px)
        // before stacking vertically; on narrow viewports (768px / 390px) it fits with zero overflow.
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        let ctx = egui::Context::default();
        spatial.shm_drawer_open = false;
        spatial.mobile_deck_pinned = true;
        let raw_wide = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::Vec2::new(1600.0, 900.0),
            )),
            ..Default::default()
        };
        let mut out_wide = ctx.run_ui(raw_wide, |ui| {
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
        out_wide.textures_delta.clear();
        assert_eq!(spatial.hud_rects.len(), 1);
        assert!(
            spatial.hud_rects[0].width() > 1200.0
                && spatial.hud_rects[0].right() <= 1601.0
                && spatial.hud_rects[0].left() >= -1.0,
            "Wide 1600px screen Studio Deck should expand horizontally first without overflow (got rect {:?})",
            spatial.hud_rects[0]
        );

        spatial.mobile_deck_pinned = false;
        spatial.shm_drawer_tab = 2;
        spatial.open_shm_drawer();
        for win_w in [1600.0_f32, 1280.0, 768.0, 390.0] {
            let raw = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::Vec2::new(win_w, 800.0),
                )),
                ..Default::default()
            };
            let mut out = ctx.run_ui(raw, |ui| {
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
            assert_eq!(spatial.hud_rects.len(), 1);
            let r = spatial.hud_rects[0];
            assert!(
                r.right() <= win_w + 1.0 && r.left() >= -1.0,
                "Phase 78 Dynamic Island overflowed viewport {win_w}: {r:?}"
            );
        }
    }

    #[test]
    fn test_phase79_gpu_compute_slash_commands_and_width_first_zero_overflow() {
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus.project = BimProject::sample_bimcraft_building();
        let mut ai = AiAssistantView::default();
        let members = vec![StructuralMember {
            id: 1,
            name: "C1".to_string(),
            section: "RC 400x400".to_string(),
            force_kn: -310.0,
            capacity_kn: 800.0,
            utilization: 0.62,
            moment_my_knm: 28.0,
            moment_mz_knm: 19.0,
            is_critical: false,
            is_active: true,
            eigengate_score: 0.86,
            svd_sensitivity: 0.08,
            eigengate: 0.86,
            dcr_interaction: 0.68,
            shear_vy_kn: 42.0,
            svd_margin: 0.45,
            ci: 0.14,
            rr: 0.88,
        }];
        let projects = Vec::new();
        let mut db_components = Vec::new();

        for cmd in ["/gpu-compute", "/mc", "/particles", "/mc-ifcx"] {
            assert!(
                SLASH_COMMANDS.iter().any(|s| s.cmd == cmd),
                "Missing Phase 79 slash command {cmd}"
            );
        }

        let act_mc = spatial.execute_spatial_input(
            "/mc 1024",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(act_mc.run_gpu_monte_carlo, Some(1024));
        assert!(spatial.ground_motion_drawer_open);
        assert_eq!(spatial.ground_motion_drawer_tab, 2);

        let _ = canvas.run_monte_carlo_fragility_assessment(&build.bim_bus.project);
        assert!(canvas.last_monte_carlo_report.is_some());

        let _ = spatial.execute_spatial_input(
            "/particles 2048",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(canvas.monte_carlo_config.gpu_particles_enabled);
        assert_eq!(canvas.monte_carlo_config.gpu_particle_count, 2048);

        let act_ifcx = spatial.execute_spatial_input(
            "/mc-ifcx",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_ifcx.export_monte_carlo_ifcx);

        let (clean_txt, dirs) = parse_gemini_action_directives(
            "Running GPU compute [[RUN_GPU_MONTE_CARLO:2048]] [[TOGGLE_GPU_PARTICLES]] [[EXPORT_MC_IFCX]]",
        );
        assert_eq!(clean_txt, "Running GPU compute");
        assert_eq!(
            dirs,
            vec![
                GeminiDirective::RunGpuMonteCarlo(2048),
                GeminiDirective::ToggleGpuParticles,
                GeminiDirective::ExportMcIfcx,
            ]
        );

        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        let ctx = egui::Context::default();
        for win_w in [1600.0_f32, 1280.0, 768.0, 390.0] {
            let raw = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::Vec2::new(win_w, 820.0),
                )),
                ..Default::default()
            };
            let mut out = ctx.run_ui(raw, |ui| {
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
            assert_eq!(spatial.hud_rects.len(), 1);
            let r = spatial.hud_rects[0];
            assert!(
                r.right() <= win_w + 1.0 && r.left() >= -1.0,
                "Phase 79 Dynamic Island overflowed viewport {win_w}: {r:?}"
            );
        }
    }

    #[test]
    fn test_phase80_collab_and_risk_map_slash_commands_zero_overflow() {
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let mut ai = AiAssistantView::default();
        let members = vec![StructuralMember {
            id: 1,
            name: "Col-A1".to_string(),
            section: "RC 400x400".to_string(),
            force_kn: -380.0,
            capacity_kn: 720.0,
            utilization: 0.74,
            moment_my_knm: 38.0,
            moment_mz_knm: 26.0,
            is_critical: false,
            is_active: true,
            eigengate_score: 0.81,
            svd_sensitivity: 0.14,
            eigengate: 0.81,
            dcr_interaction: 0.76,
            shear_vy_kn: 50.0,
            svd_margin: 0.44,
            ci: 0.16,
            rr: 0.87,
        }];
        let projects = Vec::new();
        let mut db_components = Vec::new();

        for cmd in ["/checkpoint", "/approve", "/merge-ifcx", "/risk-map", "/collab-ifcx"] {
            assert!(
                SLASH_COMMANDS.iter().any(|s| s.cmd == cmd),
                "Missing Phase 80 slash command {cmd}"
            );
        }

        let act_cp = spatial.execute_spatial_input(
            "/checkpoint Baseline Audit",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(
            act_cp.create_checkpoint_label.as_deref(),
            Some("Baseline Audit")
        );
        assert!(spatial.collab_drawer_open);
        assert_eq!(spatial.collab_drawer_tab, 0);
        let _ = canvas.create_signed_ifcx_checkpoint(&build.bim_bus.project, &members, "Baseline Audit");

        let act_app = spatial.execute_spatial_input(
            "/approve",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_app.approve_checkpoint);
        let _ = canvas
            .collab_state
            .approve_active_checkpoint("Lead Reviewer");

        let act_merge = spatial.execute_spatial_input(
            "/merge-ifcx",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_merge.run_ifcx_three_way_merge);
        let _ = canvas.run_peer_three_way_ifcx_merge(&build.bim_bus.project, &members);

        let act_risk = spatial.execute_spatial_input(
            "/risk-map pml90",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_risk.refresh_district_risk_field);
        assert_eq!(spatial.collab_drawer_tab, 1);
        assert!(canvas.collab_state.config.risk_heatmap_visible);
        assert_eq!(
            canvas.collab_state.config.risk_metric,
            crate::core::ifcx_collab::DistrictRiskMetric::McPml90Loss
        );
        let _ = canvas.refresh_district_risk_field(&build.bim_bus.project, &members);

        let act_bundle = spatial.execute_spatial_input(
            "/collab-ifcx",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_bundle.export_collab_bundle_ifcx);

        let (clean_txt, dirs) = parse_gemini_action_directives(
            "Governance update [[CREATE_CHECKPOINT:Peer Handover]] [[APPROVE_CHECKPOINT]] [[TOGGLE_RISK_HEATMAP:EigenGate]]",
        );
        assert_eq!(clean_txt, "Governance update");
        assert_eq!(
            dirs,
            vec![
                GeminiDirective::CreateCheckpoint("Peer Handover".to_string()),
                GeminiDirective::ApproveCheckpoint,
                GeminiDirective::ToggleRiskHeatmap(Some(
                    crate::core::ifcx_collab::DistrictRiskMetric::StructuralEigenGate
                )),
            ]
        );

        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        let ctx = egui::Context::default();
        for tab_idx in [0_usize, 1] {
            spatial.open_collab_drawer(tab_idx);
            for win_w in [1600.0_f32, 1280.0, 768.0, 390.0] {
                let raw = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::Vec2::new(win_w, 840.0),
                    )),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(raw, |ui| {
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
                assert_eq!(spatial.hud_rects.len(), 1);
                let r = spatial.hud_rects[0];
                assert!(
                    r.right() <= win_w + 1.0 && r.left() >= -1.0,
                    "Phase 80 Dynamic Island (tab={tab_idx}) overflowed viewport {win_w}: {r:?}"
                );
            }
        }
    }

    #[test]
    fn test_phase81_trade_study_permit_and_relay_slash_commands_zero_overflow() {
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let mut ai = AiAssistantView::default();
        let members = vec![StructuralMember {
            id: 1,
            name: "Col-A1".to_string(),
            section: "RC 400x400".to_string(),
            force_kn: -380.0,
            capacity_kn: 720.0,
            utilization: 0.74,
            moment_my_knm: 38.0,
            moment_mz_knm: 26.0,
            is_critical: false,
            is_active: true,
            eigengate_score: 0.81,
            svd_sensitivity: 0.14,
            eigengate: 0.81,
            dcr_interaction: 0.76,
            shear_vy_kn: 50.0,
            svd_margin: 0.44,
            ci: 0.16,
            rr: 0.87,
        }];
        let projects = Vec::new();
        let mut db_components = Vec::new();

        for cmd in ["/trade-study", "/permit-check", "/permit-svg", "/relay", "/sync-peer"] {
            assert!(
                SLASH_COMMANDS.iter().any(|s| s.cmd == cmd),
                "Missing Phase 81 slash command {cmd}"
            );
        }

        let act_ts = spatial.execute_spatial_input(
            "/trade-study carbon",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(
            act_ts.run_trade_study,
            Some(crate::core::trade_study::TradeStudyObjective::MinCarbon)
        );
        assert!(spatial.collab_drawer_open);
        assert_eq!(spatial.collab_drawer_tab, 2);
        let _ = canvas.run_trade_study_analysis(&build.bim_bus.project, &members);

        let act_perm = spatial.execute_spatial_input(
            "/permit-check",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_perm.run_permit_compliance);
        let _ = canvas.refresh_permit_compliance(&build.bim_bus.project, &members);

        let act_svg = spatial.execute_spatial_input(
            "/permit-svg",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_svg.export_permit_annex_svg);

        let act_relay = spatial.execute_spatial_input(
            "/relay wss://relay.eigengraph.net/test",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(
            act_relay.connect_collab_relay.as_deref(),
            Some("wss://relay.eigengraph.net/test")
        );
        assert_eq!(spatial.collab_drawer_tab, 0);

        let act_sync = spatial.execute_spatial_input(
            "/sync-peer",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_sync.sync_peer_relay_delta);
        let _ = canvas.simulate_peer_relay_sync(&build.bim_bus.project, &members);

        let (clean_txt, dirs) = parse_gemini_action_directives(
            "Trade check [[RUN_TRADE_STUDY:SAFETY]] [[EXPORT_PERMIT_ANNEX]] [[SYNC_PEER_RELAY:wss://relay.eigengraph.net/room1]]",
        );
        assert_eq!(clean_txt, "Trade check");
        assert_eq!(
            dirs,
            vec![
                GeminiDirective::RunTradeStudy(Some(
                    crate::core::trade_study::TradeStudyObjective::MaxSafetyEigenGate
                )),
                GeminiDirective::ExportPermitAnnex,
                GeminiDirective::SyncPeerRelay(Some(
                    "wss://relay.eigengraph.net/room1".to_string()
                )),
            ]
        );

        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        let ctx = egui::Context::default();
        for tab_idx in [0_usize, 1, 2] {
            spatial.open_collab_drawer(tab_idx);
            for win_w in [1600.0_f32, 1280.0, 768.0, 390.0] {
                let raw = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::Vec2::new(win_w, 860.0),
                    )),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(raw, |ui| {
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
                assert_eq!(spatial.hud_rects.len(), 1);
                let r = spatial.hud_rects[0];
                assert!(
                    r.right() <= win_w + 1.0 && r.left() >= -1.0,
                    "Phase 81 Dynamic Island (tab={tab_idx}) overflowed viewport {win_w}: {r:?}"
                );
            }
        }
    }

    #[test]
    fn phase82_field_qaqc_bbs_drawer_responsive_and_commands_and_directives() {
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus.project = BimProject::sample_bimcraft_building();
        build
            .bim_bus
            .project
            .reinforce_all_concrete(&crate::core::bim::RebarPreset::default());
        let mut ai = AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        for cmd in [
            "/bbs",
            "/cutlist",
            "/qaqc-3d",
            "/waypoint",
            "/shop-svg",
            "/eigengate",
            "/eigenflow",
        ] {
            assert!(
                SLASH_COMMANDS.iter().any(|s| s.cmd == cmd),
                "Missing Phase 82 slash command {cmd}"
            );
        }

        let act_bbs = spatial.execute_spatial_input(
            "/bbs 6",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(act_bbs.run_field_fabrication, Some(6.0));
        assert!(spatial.field_qaqc_drawer_open);
        assert_eq!(spatial.field_qaqc_drawer_tab, 0);
        let _ = canvas.run_field_fabrication_audit(&build.bim_bus.project);

        let act_3d = spatial.execute_spatial_input(
            "/qaqc-3d",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_3d.toggle_field_qaqc_3d);
        assert_eq!(spatial.field_qaqc_drawer_tab, 1);

        let act_wp = spatial.execute_spatial_input(
            "/waypoint 2",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(act_wp.fly_to_waypoint_idx, Some(1));

        let act_svg = spatial.execute_spatial_input(
            "/shop-svg",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_svg.export_shop_drawing_svg);

        let _ = spatial.execute_spatial_input(
            "/ari",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        let _ = spatial.execute_spatial_input(
            "/eigenflow",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );

        let (clean, dirs) = parse_gemini_action_directives(
            "Shop ready [[RUN_BBS_OPTIMIZE:6m]] [[TOGGLE_QAQC_3D]] [[EXPORT_SHOP_SVG]] [[RUN_EIGENFLOW]]",
        );
        assert_eq!(clean, "Shop ready");
        assert_eq!(
            dirs,
            vec![
                GeminiDirective::RunBbsOptimize(6.0),
                GeminiDirective::ToggleQaqc3d,
                GeminiDirective::ExportShopSvg,
                GeminiDirective::RunEigenFlow,
            ]
        );

        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        let ctx = egui::Context::default();
        for tab_idx in [0_usize, 1] {
            spatial.open_field_qaqc_drawer(tab_idx);
            for win_w in [1600.0_f32, 1280.0, 768.0, 390.0] {
                let raw = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::Vec2::new(win_w, 860.0),
                    )),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(raw, |ui| {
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
                assert_eq!(spatial.hud_rects.len(), 1);
                let r = spatial.hud_rects[0];
                assert!(
                    r.right() <= win_w + 1.0 && r.left() >= -1.0,
                    "Phase 82 Field QA/QC Dynamic Island (tab={tab_idx}) overflowed viewport {win_w}: {r:?}"
                );
            }
        }
    }

    #[test]
    fn phase83_eigenflow_studio_drawer_responsive_and_commands_and_directives() {
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = crate::views::build::BuildView::default();
        let mut ai = crate::views::ai_assistant::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        let act_studio = spatial.execute_spatial_input(
            "/eigenflow-studio",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_studio.run_eigenflow_studio);
        assert!(spatial.eigenflow_drawer_open);
        assert_eq!(spatial.eigenflow_drawer_tab, 0);

        let act_push = spatial.execute_spatial_input(
            "/pushover triangular",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(
            act_push.eigenflow_set_pattern,
            Some(crate::core::pushover::LateralLoadPattern::InvertedTriangular)
        );
        assert_eq!(spatial.eigenflow_drawer_tab, 1);

        let act_svg = spatial.execute_spatial_input(
            "/eigenflow-svg",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_svg.export_eigenflow_svg);

        let act_ifcx = spatial.execute_spatial_input(
            "/eigenflow-ifcx",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_ifcx.export_eigenflow_ifcx);

        let act_3d = spatial.execute_spatial_input(
            "/eigenflow-3d",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_3d.toggle_eigenflow_3d);

        let (clean, dirs) = parse_gemini_action_directives(
            "Non-linear ready [[OPEN_EIGENFLOW_STUDIO]] [[RUN_PUSHOVER:TRIANGULAR]] [[TOGGLE_EIGENFLOW_3D]] [[EXPORT_EIGENFLOW_ANNEX]]",
        );
        assert_eq!(clean, "Non-linear ready");
        assert_eq!(
            dirs,
            vec![
                GeminiDirective::OpenEigenFlowStudio,
                GeminiDirective::RunPushover(
                    crate::core::pushover::LateralLoadPattern::InvertedTriangular
                ),
                GeminiDirective::ToggleEigenFlow3d,
                GeminiDirective::ExportEigenFlowAnnex,
            ]
        );

        let _ = canvas.run_eigenflow_studio(&build.bim_bus.project);
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        let ctx = egui::Context::default();
        for tab_idx in [0_usize, 1] {
            spatial.open_eigenflow_drawer(tab_idx);
            for win_w in [1600.0_f32, 1280.0, 768.0, 390.0] {
                let raw = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::Vec2::new(win_w, 860.0),
                    )),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(raw, |ui| {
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
                assert_eq!(spatial.hud_rects.len(), 1);
                let r = spatial.hud_rects[0];
                assert!(
                    r.right() <= win_w + 1.0 && r.left() >= -1.0,
                    "Phase 83 EigenFlow Dynamic Island (tab={tab_idx}) overflowed viewport {win_w}: {r:?}"
                );
            }
        }
    }

    #[test]
    fn phase84_extreme_events_drawer_responsive_and_commands_and_directives() {
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = crate::views::build::BuildView::default();
        let mut ai = crate::views::ai_assistant::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        let act_blast = spatial.execute_spatial_input(
            "/blast 400 9",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_blast.run_extreme_events);
        assert_eq!(canvas.extreme_events_config.explosive_mass_kg, 400.0);
        assert_eq!(canvas.extreme_events_config.standoff_distance_m, 9.0);
        assert!(spatial.extreme_events_drawer_open);
        assert_eq!(spatial.extreme_events_drawer_tab, 0);

        let act_fire = spatial.execute_spatial_input(
            "/fire 120",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_fire.run_extreme_events);
        assert_eq!(canvas.extreme_events_config.exposure_minutes, 120.0);
        assert_eq!(spatial.extreme_events_drawer_tab, 1);

        let act_story = spatial.execute_spatial_input(
            "/fire-story 2",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_story.run_extreme_events);
        assert_eq!(canvas.extreme_events_config.fire_story_idx, 1);

        assert!(spatial
            .execute_spatial_input(
                "/extreme-3d",
                &mut canvas,
                &mut build,
                &mut ai,
                &members,
                &projects,
                &mut db_components,
            )
            .toggle_extreme_events_3d);
        assert!(spatial
            .execute_spatial_input(
                "/extreme-ifcx",
                &mut canvas,
                &mut build,
                &mut ai,
                &members,
                &projects,
                &mut db_components,
            )
            .export_extreme_events_ifcx);
        assert!(spatial
            .execute_spatial_input(
                "/extreme-svg",
                &mut canvas,
                &mut build,
                &mut ai,
                &members,
                &projects,
                &mut db_components,
            )
            .export_extreme_events_svg);

        let (clean, dirs) = parse_gemini_action_directives(
            "Hazard audit [[RUN_BLAST:500kg,8m]] [[RUN_FIRE:120min,L2]] [[TOGGLE_EXTREME_3D]] [[EXPORT_EXTREME_ANNEX]]",
        );
        assert_eq!(clean, "Hazard audit");
        assert_eq!(
            dirs,
            vec![
                GeminiDirective::RunBlast {
                    mass_kg: 500.0,
                    standoff_m: 8.0,
                },
                GeminiDirective::RunFire {
                    minutes: 120.0,
                    story: Some(1),
                },
                GeminiDirective::ToggleExtreme3d,
                GeminiDirective::ExportExtremeAnnex,
            ]
        );

        let _ = canvas.run_extreme_events_audit(&build.bim_bus.project);
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        let ctx = egui::Context::default();
        for tab_idx in [0_usize, 1] {
            spatial.open_extreme_events_drawer(tab_idx);
            for win_w in [1600.0_f32, 1280.0, 768.0, 390.0] {
                let raw = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::Vec2::new(win_w, 860.0),
                    )),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(raw, |ui| {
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
                assert_eq!(spatial.hud_rects.len(), 1);
                let r = spatial.hud_rects[0];
                assert!(
                    r.right() <= win_w + 1.0 && r.left() >= -1.0,
                    "Phase 84 Extreme Events Dynamic Island (tab={tab_idx}) overflowed viewport {win_w}: {r:?}"
                );
            }
        }
    }

    #[test]
    fn phase84_1_isolation_studio_drawer_responsive_and_commands_and_directives() {
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = crate::views::build::BuildView::default();
        let mut ai = crate::views::ai_assistant::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        let act_fps = spatial.execute_spatial_input(
            "/fps",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_fps.run_isolation_studio);
        assert_eq!(
            canvas.isolation_studio_config.isolator_type,
            crate::core::isolation::IsolatorType::FrictionPendulum
        );
        assert!(spatial.isolation_drawer_open);

        assert!(spatial
            .execute_spatial_input(
                "/isolation-3d",
                &mut canvas,
                &mut build,
                &mut ai,
                &members,
                &projects,
                &mut db_components,
            )
            .toggle_isolation_3d);
        assert!(spatial
            .execute_spatial_input(
                "/isolation-ifcx",
                &mut canvas,
                &mut build,
                &mut ai,
                &members,
                &projects,
                &mut db_components,
            )
            .export_isolation_ifcx);
        assert!(spatial
            .execute_spatial_input(
                "/isolation-svg",
                &mut canvas,
                &mut build,
                &mut ai,
                &members,
                &projects,
                &mut db_components,
            )
            .export_isolation_svg);

        let (clean, dirs) = parse_gemini_action_directives(
            "Isolate base [[RUN_ISOLATION:LRB]] [[TOGGLE_ISOLATION_3D]] [[EXPORT_ISOLATION_ANNEX]]",
        );
        assert_eq!(clean, "Isolate base");
        assert_eq!(
            dirs,
            vec![
                GeminiDirective::RunIsolation(
                    crate::core::isolation::IsolatorType::LeadRubberBearing
                ),
                GeminiDirective::ToggleIsolation3d,
                GeminiDirective::ExportIsolationAnnex,
            ]
        );

        let _ = canvas.run_isolation_studio(&build.bim_bus.project);
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        let ctx = egui::Context::default();
        for tab_idx in [0_usize, 1] {
            spatial.open_isolation_drawer(tab_idx);
            for win_w in [1600.0_f32, 1280.0, 768.0, 390.0] {
                let raw = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::Vec2::new(win_w, 860.0),
                    )),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(raw, |ui| {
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
                assert_eq!(spatial.hud_rects.len(), 1);
                let r = spatial.hud_rects[0];
                assert!(
                    r.right() <= win_w + 1.0 && r.left() >= -1.0,
                    "Phase 84.1 Isolation Dynamic Island (tab={tab_idx}) overflowed viewport {win_w}: {r:?}"
                );
            }
        }
    }

    #[test]
    fn phase84_2_wind_studio_drawer_responsive_and_commands_and_directives() {
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = crate::views::build::BuildView::default();
        let mut ai = crate::views::ai_assistant::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        let act_dir = spatial.execute_spatial_input(
            "/wind-dir 52 135",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_dir.run_wind_studio);
        assert!((canvas.wind_studio_config.basic_wind_speed_ms - 52.0).abs() < 1e-6);
        assert!((canvas.wind_studio_config.wind_azimuth_deg - 135.0).abs() < 1e-6);
        assert!(spatial.wind_drawer_open);

        let act_exp = spatial.execute_spatial_input(
            "/wind-exposure d",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_exp.run_wind_studio);
        assert_eq!(
            canvas.wind_studio_config.exposure,
            crate::core::wind::ExposureCategory::ExposureD
        );

        assert!(spatial
            .execute_spatial_input(
                "/wind-3d",
                &mut canvas,
                &mut build,
                &mut ai,
                &members,
                &projects,
                &mut db_components,
            )
            .toggle_wind_3d);
        assert!(spatial
            .execute_spatial_input(
                "/wind-ifcx",
                &mut canvas,
                &mut build,
                &mut ai,
                &members,
                &projects,
                &mut db_components,
            )
            .export_wind_ifcx);
        assert!(spatial
            .execute_spatial_input(
                "/wind-svg",
                &mut canvas,
                &mut build,
                &mut ai,
                &members,
                &projects,
                &mut db_components,
            )
            .export_wind_svg);

        let (clean, dirs) = parse_gemini_action_directives(
            "Wind check [[RUN_WIND:48:D:270]] [[TOGGLE_WIND_3D]] [[EXPORT_WIND_ANNEX]]",
        );
        assert_eq!(clean, "Wind check");
        assert_eq!(
            dirs,
            vec![
                GeminiDirective::RunWind {
                    speed_ms: Some(48.0),
                    exposure: Some(crate::core::wind::ExposureCategory::ExposureD),
                    azimuth_deg: Some(270.0),
                },
                GeminiDirective::ToggleWind3d,
                GeminiDirective::ExportWindAnnex,
            ]
        );

        let _ = canvas.run_wind_studio(&build.bim_bus.project);
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        let ctx = egui::Context::default();
        for tab_idx in [0_usize, 1] {
            spatial.open_wind_drawer(tab_idx);
            for win_w in [1600.0_f32, 1280.0, 768.0, 390.0] {
                let raw = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::Vec2::new(win_w, 860.0),
                    )),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(raw, |ui| {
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
                assert_eq!(spatial.hud_rects.len(), 1);
                let r = spatial.hud_rects[0];
                assert!(
                    r.right() <= win_w + 1.0 && r.left() >= -1.0,
                    "Phase 84.2 Wind Dynamic Island (tab={tab_idx}) overflowed viewport {win_w}: {r:?}"
                );
            }
        }
    }

    #[test]
    fn phase84_3_shear_wall_studio_drawer_responsive_and_commands_and_directives() {
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = crate::views::build::BuildView::default();
        let mut ai = crate::views::ai_assistant::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        let act_sbe = spatial.execute_spatial_input(
            "/sbe 400 45",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_sbe.run_shear_wall_studio);
        assert!((canvas.shear_wall_studio_config.wall_thickness_mm - 400.0).abs() < 1e-6);
        assert!((canvas.shear_wall_studio_config.fc_mpa - 45.0).abs() < 1e-6);
        assert!(spatial.shear_wall_drawer_open);

        let act_cb = spatial.execute_spatial_input(
            "/coupling-beam 1.4 0.90",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_cb.run_shear_wall_studio);
        assert!((canvas.shear_wall_studio_config.cb_clear_span_m - 1.4).abs() < 1e-6);
        assert_eq!(spatial.shear_wall_drawer_tab, 1);

        assert!(spatial
            .execute_spatial_input(
                "/shear-wall-3d",
                &mut canvas,
                &mut build,
                &mut ai,
                &members,
                &projects,
                &mut db_components,
            )
            .toggle_shear_wall_3d);
        assert!(spatial
            .execute_spatial_input(
                "/shear-wall-ifcx",
                &mut canvas,
                &mut build,
                &mut ai,
                &members,
                &projects,
                &mut db_components,
            )
            .export_shear_wall_ifcx);
        assert!(spatial
            .execute_spatial_input(
                "/shear-wall-svg",
                &mut canvas,
                &mut build,
                &mut ai,
                &members,
                &projects,
                &mut db_components,
            )
            .export_shear_wall_svg);

        let (clean, dirs) = parse_gemini_action_directives(
            "Wall audit [[RUN_SHEAR_WALL:350:40:0.015]] [[TOGGLE_SHEAR_WALL_3D]] [[EXPORT_SHEAR_WALL_ANNEX]]",
        );
        assert_eq!(clean, "Wall audit");
        assert_eq!(
            dirs,
            vec![
                GeminiDirective::RunShearWall {
                    tw_mm: Some(350.0),
                    fc_mpa: Some(40.0),
                    drift_ratio: Some(0.015),
                },
                GeminiDirective::ToggleShearWall3d,
                GeminiDirective::ExportShearWallAnnex,
            ]
        );

        let _ = canvas.run_shear_wall_studio(&build.bim_bus.project);
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        let ctx = egui::Context::default();
        for tab_idx in [0_usize, 1] {
            spatial.open_shear_wall_drawer(tab_idx);
            for win_w in [1600.0_f32, 1280.0, 768.0, 390.0] {
                let raw = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::Vec2::new(win_w, 860.0),
                    )),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(raw, |ui| {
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
                assert_eq!(spatial.hud_rects.len(), 1);
                let r = spatial.hud_rects[0];
                assert!(
                    r.right() <= win_w + 1.0 && r.left() >= -1.0,
                    "Phase 84.3 Shear Wall Dynamic Island (tab={tab_idx}) overflowed viewport {win_w}: {r:?}"
                );
            }
        }
    }

    #[test]
    fn phase84_4_connection_studio_drawer_responsive_and_commands_and_directives() {
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = crate::views::build::BuildView::default();
        let mut ai = crate::views::ai_assistant::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        let act_ep = spatial.execute_spatial_input(
            "/endplate 27 28",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_ep.run_connection_studio);
        assert_eq!(
            canvas.connection_studio_config.connection_type,
            crate::core::connection::ConnectionType::ExtendedEndPlate4E
        );
        assert!((canvas.connection_studio_config.bolt_diameter_mm - 27.0).abs() < 1e-6);
        assert!((canvas.connection_studio_config.plate_thickness_mm - 28.0).abs() < 1e-6);
        assert!(spatial.connection_drawer_open);

        assert!(spatial
            .execute_spatial_input(
                "/connection-3d",
                &mut canvas,
                &mut build,
                &mut ai,
                &members,
                &projects,
                &mut db_components,
            )
            .toggle_connection_3d);
        assert!(spatial
            .execute_spatial_input(
                "/connection-ifcx",
                &mut canvas,
                &mut build,
                &mut ai,
                &members,
                &projects,
                &mut db_components,
            )
            .export_connection_ifcx);
        assert!(spatial
            .execute_spatial_input(
                "/connection-svg",
                &mut canvas,
                &mut build,
                &mut ai,
                &members,
                &projects,
                &mut db_components,
            )
            .export_connection_svg);

        let (clean, dirs) = parse_gemini_action_directives(
            "Check joints [[RUN_CONNECTION:ENDPLATE:24:26]] [[TOGGLE_CONNECTION_3D]] [[EXPORT_CONNECTION_ANNEX]]",
        );
        assert_eq!(clean, "Check joints");
        assert_eq!(
            dirs,
            vec![
                GeminiDirective::RunConnection {
                    conn_type: Some(crate::core::connection::ConnectionType::ExtendedEndPlate4E),
                    bolt_dia_mm: Some(24.0),
                    plate_thick_mm: Some(26.0),
                },
                GeminiDirective::ToggleConnection3d,
                GeminiDirective::ExportConnectionAnnex,
            ]
        );

        let _ = canvas.run_connection_studio(&build.bim_bus.project);
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        let ctx = egui::Context::default();
        for tab_idx in [0_usize, 1] {
            spatial.open_connection_drawer(tab_idx);
            for win_w in [1600.0_f32, 1280.0, 768.0, 390.0] {
                let raw = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::Vec2::new(win_w, 860.0),
                    )),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(raw, |ui| {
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
                assert_eq!(spatial.hud_rects.len(), 1);
                let r = spatial.hud_rects[0];
                assert!(
                    r.right() <= win_w + 1.0 && r.left() >= -1.0,
                    "Phase 84.4 Connection Dynamic Island (tab={tab_idx}) overflowed viewport {win_w}: {r:?}"
                );
            }
        }
    }

    #[test]
    fn phase84_5_prestress_studio_drawer_responsive_and_commands_and_directives() {
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = crate::views::build::BuildView::default();
        let mut ai = crate::views::ai_assistant::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        let act_pt = spatial.execute_spatial_input(
            "/tendon harped 22",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_pt.run_prestress_studio);
        assert_eq!(
            canvas.prestress_studio_config.profile_kind,
            crate::core::prestressed_concrete::TendonProfileKind::HarpedTwoPoint
        );
        assert_eq!(canvas.prestress_studio_config.num_strands, 22);
        assert!(spatial.prestress_drawer_open);

        assert!(spatial
            .execute_spatial_input(
                "/prestress-3d",
                &mut canvas,
                &mut build,
                &mut ai,
                &members,
                &projects,
                &mut db_components,
            )
            .toggle_prestress_3d);
        assert!(spatial
            .execute_spatial_input(
                "/prestress-ifcx",
                &mut canvas,
                &mut build,
                &mut ai,
                &members,
                &projects,
                &mut db_components,
            )
            .export_prestress_ifcx);
        assert!(spatial
            .execute_spatial_input(
                "/prestress-svg",
                &mut canvas,
                &mut build,
                &mut ai,
                &members,
                &projects,
                &mut db_components,
            )
            .export_prestress_svg);

        let (clean, dirs) = parse_gemini_action_directives(
            "Check PT [[RUN_PRESTRESS:PARABOLIC:20:50]] [[TOGGLE_PRESTRESS_3D]] [[EXPORT_PRESTRESS_ANNEX]]",
        );
        assert_eq!(clean, "Check PT");
        assert_eq!(
            dirs,
            vec![
                GeminiDirective::RunPrestress {
                    profile: Some(crate::core::prestressed_concrete::TendonProfileKind::Parabolic),
                    num_strands: Some(20),
                    fc_mpa: Some(50.0),
                },
                GeminiDirective::TogglePrestress3d,
                GeminiDirective::ExportPrestressAnnex,
            ]
        );

        let _ = canvas.run_prestress_studio(&build.bim_bus.project);
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        let ctx = egui::Context::default();
        for tab_idx in [0_usize, 1] {
            spatial.open_prestress_drawer(tab_idx);
            for win_w in [1600.0_f32, 1280.0, 768.0, 390.0] {
                let raw = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::Vec2::new(win_w, 860.0),
                    )),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(raw, |ui| {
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
                assert_eq!(spatial.hud_rects.len(), 1);
                let r = spatial.hud_rects[0];
                assert!(
                    r.right() <= win_w + 1.0 && r.left() >= -1.0,
                    "Phase 84.5 Prestress Dynamic Island (tab={tab_idx}) overflowed viewport {win_w}: {r:?}"
                );
            }
        }
    }

    #[test]
    fn phase84_6_composite_studio_drawer_responsive_and_commands_and_directives() {
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = crate::views::build::BuildView::default();
        let mut ai = crate::views::ai_assistant::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        let act_st = spatial.execute_spatial_input(
            "/studs 56 parallel",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_st.run_composite_studio);
        assert_eq!(canvas.composite_studio_config.studs_provided, 56);
        assert_eq!(
            canvas.composite_studio_config.deck_orientation,
            crate::core::composite::DeckOrientation::Parallel
        );
        assert!(spatial.composite_drawer_open);

        assert!(spatial
            .execute_spatial_input(
                "/composite-3d",
                &mut canvas,
                &mut build,
                &mut ai,
                &members,
                &projects,
                &mut db_components,
            )
            .toggle_composite_3d);
        assert!(spatial
            .execute_spatial_input(
                "/composite-ifcx",
                &mut canvas,
                &mut build,
                &mut ai,
                &members,
                &projects,
                &mut db_components,
            )
            .export_composite_ifcx);
        assert!(spatial
            .execute_spatial_input(
                "/composite-svg",
                &mut canvas,
                &mut build,
                &mut ai,
                &members,
                &projects,
                &mut db_components,
            )
            .export_composite_svg);

        let (clean, dirs) = parse_gemini_action_directives(
            "Deck check [[RUN_COMPOSITE:48:PERPENDICULAR:UNSHORED]] [[TOGGLE_COMPOSITE_3D]] [[EXPORT_COMPOSITE_ANNEX]]",
        );
        assert_eq!(clean, "Deck check");
        assert_eq!(
            dirs,
            vec![
                GeminiDirective::RunComposite {
                    studs: Some(48),
                    orientation: Some(crate::core::composite::DeckOrientation::Perpendicular),
                    unshored: Some(true),
                },
                GeminiDirective::ToggleComposite3d,
                GeminiDirective::ExportCompositeAnnex,
            ]
        );

        let _ = canvas.run_composite_studio(&build.bim_bus.project);
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        let ctx = egui::Context::default();
        for tab_idx in [0_usize, 1] {
            spatial.open_composite_drawer(tab_idx);
            for win_w in [1600.0_f32, 1280.0, 768.0, 390.0] {
                let raw = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::Vec2::new(win_w, 860.0),
                    )),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(raw, |ui| {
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
                assert_eq!(spatial.hud_rects.len(), 1);
                let r = spatial.hud_rects[0];
                assert!(
                    r.right() <= win_w + 1.0 && r.left() >= -1.0,
                    "Phase 84.6 Composite Dynamic Island (tab={tab_idx}) overflowed viewport {win_w}: {r:?}"
                );
            }
        }
    }

    #[test]
    fn phase84_7_reliability_studio_drawer_responsive_and_commands_and_directives() {
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = crate::views::build::BuildView::default();
        let mut ai = crate::views::ai_assistant::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        let act_rel = spatial.execute_spatial_input(
            "/sorm 3.8 drift",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_rel.run_reliability_studio);
        assert!((canvas.reliability_studio_config.target_beta - 3.8).abs() < 1e-6);
        assert_eq!(
            canvas.reliability_studio_config.method,
            crate::core::reliability_studio::ReliabilityMethod::SormBreitung
        );
        assert_eq!(
            canvas.reliability_studio_config.limit_state,
            crate::core::reliability_studio::LimitStateKind::InterstoryDrift
        );
        assert!(spatial.reliability_drawer_open);

        assert!(spatial
            .execute_spatial_input(
                "/reliability-3d",
                &mut canvas,
                &mut build,
                &mut ai,
                &members,
                &projects,
                &mut db_components,
            )
            .toggle_reliability_3d);
        assert!(spatial
            .execute_spatial_input(
                "/reliability-ifcx",
                &mut canvas,
                &mut build,
                &mut ai,
                &members,
                &projects,
                &mut db_components,
            )
            .export_reliability_ifcx);
        assert!(spatial
            .execute_spatial_input(
                "/reliability-svg",
                &mut canvas,
                &mut build,
                &mut ai,
                &members,
                &projects,
                &mut db_components,
            )
            .export_reliability_svg);

        let (clean, dirs) = parse_gemini_action_directives(
            "Probabilistic audit [[RUN_RELIABILITY:FORM:3.8:DRIFT]] [[TOGGLE_RELIABILITY_3D]] [[EXPORT_RELIABILITY_ANNEX]]",
        );
        assert_eq!(clean, "Probabilistic audit");
        assert_eq!(
            dirs,
            vec![
                GeminiDirective::RunReliability {
                    method: Some(crate::core::reliability_studio::ReliabilityMethod::FormHasoferLind),
                    target_beta: Some(3.8),
                    limit_state: Some(crate::core::reliability_studio::LimitStateKind::InterstoryDrift),
                },
                GeminiDirective::ToggleReliability3d,
                GeminiDirective::ExportReliabilityAnnex,
            ]
        );

        let _ = canvas.run_reliability_studio(&build.bim_bus.project);
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        let ctx = egui::Context::default();
        for tab_idx in [0_usize, 1] {
            spatial.open_reliability_drawer(tab_idx);
            for win_w in [1600.0_f32, 1280.0, 768.0, 390.0] {
                let raw = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::Vec2::new(win_w, 860.0),
                    )),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(raw, |ui| {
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
                assert_eq!(spatial.hud_rects.len(), 1);
                let r = spatial.hud_rects[0];
                assert!(
                    r.right() <= win_w + 1.0 && r.left() >= -1.0,
                    "Phase 84.7 Reliability Dynamic Island (tab={tab_idx}) overflowed viewport {win_w}: {r:?}"
                );
            }
        }
    }

    #[test]
    fn phase84_8_foundation_studio_drawer_responsive_and_commands_and_directives() {
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = crate::views::build::BuildView::default();
        let mut ai = crate::views::ai_assistant::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        let act_fnd = spatial.execute_spatial_input(
            "/pile-group 3x3 24m soft",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_fnd.run_foundation_studio);
        assert_eq!(canvas.foundation_studio_config.piles_x, 3);
        assert_eq!(canvas.foundation_studio_config.piles_y, 3);
        assert!((canvas.foundation_studio_config.pile_length_m - 24.0).abs() < 1e-6);
        assert_eq!(
            canvas.foundation_studio_config.soil_type,
            crate::core::geotech::SoilType::SoftClay
        );
        assert!(spatial.foundation_drawer_open);

        assert!(spatial
            .execute_spatial_input(
                "/foundation-3d",
                &mut canvas,
                &mut build,
                &mut ai,
                &members,
                &projects,
                &mut db_components,
            )
            .toggle_foundation_3d);
        assert!(spatial
            .execute_spatial_input(
                "/foundation-ifcx",
                &mut canvas,
                &mut build,
                &mut ai,
                &members,
                &projects,
                &mut db_components,
            )
            .export_foundation_ifcx);
        assert!(spatial
            .execute_spatial_input(
                "/foundation-svg",
                &mut canvas,
                &mut build,
                &mut ai,
                &members,
                &projects,
                &mut db_components,
            )
            .export_foundation_svg);

        let (clean, dirs) = parse_gemini_action_directives(
            "Deep piles [[RUN_FOUNDATION:SOFT_CLAY:3X3:24]] [[TOGGLE_FOUNDATION_3D]] [[EXPORT_FOUNDATION_ANNEX]]",
        );
        assert_eq!(clean, "Deep piles");
        assert_eq!(
            dirs,
            vec![
                GeminiDirective::RunFoundation {
                    soil_type: Some(crate::core::geotech::SoilType::SoftClay),
                    piles_x: Some(3),
                    piles_y: Some(3),
                    pile_length_m: Some(24.0),
                },
                GeminiDirective::ToggleFoundation3d,
                GeminiDirective::ExportFoundationAnnex,
            ]
        );

        let _ = canvas.run_foundation_studio(&build.bim_bus.project);
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        let ctx = egui::Context::default();
        for tab_idx in [0_usize, 1] {
            spatial.open_foundation_drawer(tab_idx);
            for win_w in [1600.0_f32, 1280.0, 768.0, 390.0] {
                let raw = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::Vec2::new(win_w, 860.0),
                    )),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(raw, |ui| {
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
                assert_eq!(spatial.hud_rects.len(), 1);
                let r = spatial.hud_rects[0];
                assert!(
                    r.right() <= win_w + 1.0 && r.left() >= -1.0,
                    "Phase 84.8 Deep Foundation Dynamic Island (tab={tab_idx}) overflowed viewport {win_w}: {r:?}"
                );
            }
        }
    }

    #[test]
    fn phase84_9_construction_lca_studio_drawer_responsive_and_commands_and_directives() {
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = crate::views::build::BuildView::default();
        let mut ai = crate::views::ai_assistant::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        let act_lca = spatial.execute_spatial_input(
            "/sequence 120 dri geopolymer",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_lca.run_construction_lca_studio);
        assert_eq!(canvas.construction_lca_config.active_day, 120);
        assert_eq!(
            canvas.construction_lca_config.steel_route,
            crate::core::construction_lca_studio::SteelSmeltingRoute::GreenHydrogenDri
        );
        assert_eq!(
            canvas.construction_lca_config.concrete_mix,
            crate::core::construction_lca_studio::ConcreteMixGrade::GeopolymerGreen
        );
        assert!(spatial.construction_lca_drawer_open);

        assert!(spatial
            .execute_spatial_input(
                "/4d-3d",
                &mut canvas,
                &mut build,
                &mut ai,
                &members,
                &projects,
                &mut db_components,
            )
            .toggle_construction_3d);
        assert!(spatial
            .execute_spatial_input(
                "/4d-ifcx",
                &mut canvas,
                &mut build,
                &mut ai,
                &members,
                &projects,
                &mut db_components,
            )
            .export_construction_ifcx);
        assert!(spatial
            .execute_spatial_input(
                "/4d-svg",
                &mut canvas,
                &mut build,
                &mut ai,
                &members,
                &projects,
                &mut db_components,
            )
            .export_construction_svg);

        let (clean, dirs) = parse_gemini_action_directives(
            "4D/5D/6D update [[RUN_CONSTRUCTION_LCA:DAY120:DRI:GEOPOLYMER]] [[TOGGLE_CONSTRUCTION_3D]] [[EXPORT_CONSTRUCTION_ANNEX]]",
        );
        assert_eq!(clean, "4D/5D/6D update");
        assert_eq!(
            dirs,
            vec![
                GeminiDirective::RunConstructionLca {
                    active_day: Some(120),
                    steel_route: Some(
                        crate::core::construction_lca_studio::SteelSmeltingRoute::GreenHydrogenDri
                    ),
                    concrete_mix: Some(
                        crate::core::construction_lca_studio::ConcreteMixGrade::GeopolymerGreen
                    ),
                },
                GeminiDirective::ToggleConstruction3d,
                GeminiDirective::ExportConstructionAnnex,
            ]
        );

        let _ = canvas.run_construction_lca_studio(&build.bim_bus.project);
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        let ctx = egui::Context::default();
        for tab_idx in [0_usize, 1] {
            spatial.open_construction_lca_drawer(tab_idx);
            for win_w in [1600.0_f32, 1280.0, 768.0, 390.0] {
                let raw = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::Vec2::new(win_w, 860.0),
                    )),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(raw, |ui| {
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
                assert_eq!(spatial.hud_rects.len(), 1);
                let r = spatial.hud_rects[0];
                assert!(
                    r.right() <= win_w + 1.0 && r.left() >= -1.0,
                    "Phase 84.9 4D/5D/6D Construction LCA Dynamic Island (tab={tab_idx}) overflowed viewport {win_w}: {r:?}"
                );
            }
        }
    }

    #[test]
    fn phase85_0_master_dossier_index_s000_to_s114_commands_and_directives() {
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = crate::views::build::BuildView::default();
        let mut ai = crate::views::ai_assistant::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        assert!(spatial
            .execute_spatial_input(
                "/master-dossier",
                &mut canvas,
                &mut build,
                &mut ai,
                &members,
                &projects,
                &mut db_components,
            )
            .export_master_dossier_svg);
        assert!(spatial
            .execute_spatial_input(
                "/dossier-index",
                &mut canvas,
                &mut build,
                &mut ai,
                &members,
                &projects,
                &mut db_components,
            )
            .export_master_dossier_svg);

        let (clean, dirs) = parse_gemini_action_directives(
            "Full index [[EXPORT_MASTER_DOSSIER_INDEX]]",
        );
        assert_eq!(clean, "Full index");
        assert_eq!(dirs, vec![GeminiDirective::ExportMasterDossierIndex]);
    }

    #[test]
    fn test_v0862_smart_layered_ribbon_dynamic_island() {
        assert_eq!(RibbonCategoryTab::ALL.len(), 11);
        let expected_labels = [
            "Planning",
            "Drafting",
            "Modeling",
            "Scheduling",
            "Budgeting",
            "Sustainability",
            "Facility",
            "Safety",
            "Construction",
            "Industrialization",
            "Export",
        ];
        for (tab, exp) in RibbonCategoryTab::ALL.iter().zip(expected_labels.iter()) {
            assert_eq!(tab.label(), *exp);
        }

        let theme = MacTheme::for_mode(crate::theme::ThemeMode::EngineeringLight);
        let ctx = egui::Context::default();
        let mut build = crate::views::build::BuildView::default();
        build.bim_bus =
            crate::core::BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        let mut ai = crate::views::ai_assistant::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        // Layer 1: Categorized Ribbon across all 10 AEC categories on Desktop, Tablet & Mobile
        for tab in RibbonCategoryTab::ALL {
            for win_w in [1000.0_f32, 700.0, 390.0] {
                let mut spatial = SpatialWorkspaceState::default();
                let mut canvas = UniversalCanvasState::default();
                spatial.active_ribbon_tab = tab;
                spatial.mobile_deck_pinned = true;

                let raw = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::Vec2::new(win_w, 840.0),
                    )),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(raw, |ui| {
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
                assert_eq!(spatial.hud_rects.len(), 1);
                let r = spatial.hud_rects[0];
                assert!(
                    r.right() <= win_w + 1.0 && r.left() >= -1.0,
                    "Ribbon tab {} overflowed viewport {win_w}: {r:?}",
                    tab.label()
                );
                assert!(
                    r.height() <= 270.0,
                    "Ribbon tab {} expanded excessively in height ({}): {r:?}",
                    tab.label(),
                    r.height()
                );
            }
        }

        // Layer 2: Exclusive Project Browser overlay replaces Ribbon cleanly and returns via breadcrumb
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        spatial.mobile_deck_pinned = true;
        spatial.vault_drawer_open = true;
        assert_eq!(
            spatial.active_focus_layer_info(false),
            Some(("Project Browser & Vault", AppIcon::Folder))
        );
        let raw = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::Vec2::new(1000.0, 840.0),
            )),
            ..Default::default()
        };
        let mut out = ctx.run_ui(raw, |ui| {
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
        assert_eq!(spatial.hud_rects.len(), 1);
        assert!(spatial.hud_rects[0].right() <= 1001.0);

        spatial.close_focus_layer_return_to_ribbon();
        assert_eq!(spatial.active_focus_layer_info(false), None);
        assert!(spatial.mobile_deck_pinned);
    }

    #[test]
    fn test_v0871_dynamic_island_strict_height_and_width_stability() {
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        let mut build = crate::views::build::BuildView::default();
        build.bim_bus =
            crate::core::BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        let mut ai = crate::views::ai_assistant::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        for (win_w, win_h, is_desktop) in [
            (1440.0_f32, 900.0_f32, true),
            (768.0_f32, 900.0_f32, false),
            (390.0_f32, 844.0_f32, false),
        ] {
            // 1. Layer 0 (Collapsed) over 6 frames
            let ctx0 = egui::Context::default();
            let mut spatial0 = SpatialWorkspaceState::default();
            let mut canvas0 = UniversalCanvasState::default();
            let mut rect0_f4 = Rect::NOTHING;
            let mut rect0_f6 = Rect::NOTHING;
            for frame_idx in 0..6 {
                let raw = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, win_h))),
                    ..Default::default()
                };
                let mut out = ctx0.run_ui(raw, |ui| {
                    let _ = spatial0.render_hud_overlays(
                        ui.ctx(),
                        &theme,
                        &mut canvas0,
                        &mut build,
                        &mut ai,
                        &members,
                        &projects,
                        &mut db_components,
                    );
                });
                out.textures_delta.clear();
                assert_eq!(spatial0.hud_rects.len(), 1);
                let r = spatial0.hud_rects[0];
                assert!(
                    r.left() >= -1.0 && r.right() <= win_w + 1.0,
                    "Collapsed island overflowed viewport {win_w}: {r:?}"
                );
                let max_collapsed_h = if win_w < MacTheme::MOBILE_BREAKPOINT {
                    165.0
                } else {
                    130.0
                };
                assert!(
                    r.height() <= max_collapsed_h,
                    "Collapsed island too tall ({}) at {win_w}x{win_h}: {r:?}",
                    r.height()
                );
                if is_desktop {
                    assert!(
                        r.width() <= 430.0,
                        "Desktop collapsed island too wide ({}): {r:?}",
                        r.width()
                    );
                } else {
                    assert!(
                        r.width() <= win_w + 1.0,
                        "Mobile/tablet collapsed island exceeded viewport {win_w}: {r:?}"
                    );
                }
                if frame_idx >= 3 {
                    assert!(
                        r.top() >= -1.0 && r.bottom() <= win_h + 1.0,
                        "Collapsed island escaped vertical bounds at {win_w}x{win_h}: {r:?}"
                    );
                }
                if frame_idx == 3 {
                    rect0_f4 = r;
                } else if frame_idx == 5 {
                    rect0_f6 = r;
                }
            }
            assert!(
                (rect0_f6.width() - rect0_f4.width()).abs() <= 1.5
                    && (rect0_f6.height() - rect0_f4.height()).abs() <= 1.5,
                "Collapsed island drifted across frames: f4={rect0_f4:?}, f6={rect0_f6:?}"
            );

            // 2. Layer 1 (Categorized Ribbon) across ALL 10 tabs over 6 frames each
            for tab in RibbonCategoryTab::ALL {
                let ctx1 = egui::Context::default();
                let mut spatial1 = SpatialWorkspaceState::default();
                let mut canvas1 = UniversalCanvasState::default();
                spatial1.active_ribbon_tab = tab;
                spatial1.mobile_deck_pinned = true;
                let mut rect1_f4 = Rect::NOTHING;
                let mut rect1_f6 = Rect::NOTHING;
                for frame_idx in 0..6 {
                    let raw = egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(
                            egui::Pos2::ZERO,
                            Vec2::new(win_w, win_h),
                        )),
                        ..Default::default()
                    };
                    let mut out = ctx1.run_ui(raw, |ui| {
                        let _ = spatial1.render_hud_overlays(
                            ui.ctx(),
                            &theme,
                            &mut canvas1,
                            &mut build,
                            &mut ai,
                            &members,
                            &projects,
                            &mut db_components,
                        );
                    });
                    out.textures_delta.clear();
                    assert_eq!(spatial1.hud_rects.len(), 1);
                    let r = spatial1.hud_rects[0];
                    assert!(
                        r.left() >= -1.0 && r.right() <= win_w + 1.0,
                        "Layer 1 Ribbon {} overflowed {win_w}: {r:?}",
                        tab.label()
                    );
                    if is_desktop {
                        assert!(
                            r.width() <= 1140.0,
                            "Desktop Ribbon {} too wide ({}): {r:?}",
                            tab.label(),
                            r.width()
                        );
                    }
                    assert!(
                        r.height() <= 270.0,
                        "Ribbon {} blew up vertically ({}) at {win_w}x{win_h}: {r:?}",
                        tab.label(),
                        r.height()
                    );
                    if frame_idx >= 3 {
                        assert!(
                            r.top() >= -1.0 && r.bottom() <= win_h + 1.0,
                            "Ribbon {} escaped vertical bounds at {win_w}x{win_h}: {r:?}",
                            tab.label()
                        );
                    }
                    if frame_idx == 3 {
                        rect1_f4 = r;
                    } else if frame_idx == 5 {
                        rect1_f6 = r;
                    }
                }
                assert!(
                    (rect1_f6.width() - rect1_f4.width()).abs() <= 1.5
                        && (rect1_f6.height() - rect1_f4.height()).abs() <= 1.5,
                    "Ribbon {} drifted f4->f6 at {win_w}x{win_h}: f4={rect1_f4:?}, f6={rect1_f6:?}",
                    tab.label()
                );
            }

            // 3. Layer 2 (Vault / Focus Overlay) over 6 frames
            let ctx2 = egui::Context::default();
            let mut spatial2 = SpatialWorkspaceState::default();
            let mut canvas2 = UniversalCanvasState::default();
            spatial2.mobile_deck_pinned = true;
            spatial2.vault_drawer_open = true;
            for frame_idx in 0..6 {
                let raw = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, win_h))),
                    ..Default::default()
                };
                let mut out = ctx2.run_ui(raw, |ui| {
                    let _ = spatial2.render_hud_overlays(
                        ui.ctx(),
                        &theme,
                        &mut canvas2,
                        &mut build,
                        &mut ai,
                        &members,
                        &projects,
                        &mut db_components,
                    );
                });
                out.textures_delta.clear();
                assert_eq!(spatial2.hud_rects.len(), 1);
                let r = spatial2.hud_rects[0];
                assert!(
                    r.left() >= -1.0 && r.right() <= win_w + 1.0,
                    "Layer 2 overlay overflowed {win_w}: {r:?}"
                );
                if frame_idx >= 3 {
                    assert!(
                        r.top() >= -1.0 && r.bottom() <= win_h + 1.0,
                        "Layer 2 overlay escaped vertical bounds at {win_w}x{win_h}: {r:?}"
                    );
                }
                if is_desktop {
                    assert!(
                        r.width() <= 1170.0,
                        "Desktop Layer 2 overlay too wide ({}): {r:?}",
                        r.width()
                    );
                }
                assert!(
                    r.height() <= (win_h - 20.0).min(875.0),
                    "Layer 2 overlay exceeded height ceiling ({}) at {win_w}x{win_h}: {r:?}",
                    r.height()
                );
            }
        }
    }

    #[test]
    fn test_v0873_ribbon_no_redundant_file_pill_and_section_box_responsive() {
        for cmd in ["/section", "/level-cut", "/section-reset"] {
            assert!(
                SLASH_COMMANDS.iter().any(|c| c.cmd == cmd),
                "Missing v0.8.7.3 section slash command {cmd} in SLASH_COMMANDS"
            );
        }

        // Verify redundant blue "File" pill was removed from Row B ribbon tabs
        let ribbon_src = include_str!("ribbon_ui.rs");
        assert!(
            !ribbon_src.contains("RichText::new(\"File\")"),
            "Redundant Row B File pill must be removed next to Planning"
        );

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus =
            crate::core::BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        let mut ai = AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        let _ = spatial.execute_spatial_input(
            "/section",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(canvas.section_box.enabled && !canvas.section_box.level_cut_mode);

        let _ = spatial.execute_spatial_input(
            "/section site",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(canvas.section_box.clip_terrain_and_city);

        let _ = spatial.execute_spatial_input(
            "/level-cut 4.8",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(canvas.section_box.enabled && canvas.section_box.level_cut_mode);
        assert!((canvas.section_box.max_enu_m[2] - 4.8).abs() < 1e-4);

        let _ = spatial.execute_spatial_input(
            "/section-reset",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(!canvas.section_box.enabled);
        assert!(!canvas.section_box.clip_terrain_and_city);

        // Render Modeling Ribbon with live Section Box bar active across Desktop / Tablet / Mobile
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        canvas.toggle_section_box(&build.bim_bus.project);
        assert!(canvas.section_box.enabled);
        for (win_w, win_h) in [(1440.0_f32, 900.0_f32), (768.0, 900.0), (390.0, 844.0)] {
            let ctx = egui::Context::default();
            spatial.mobile_deck_pinned = true;
            spatial.active_ribbon_tab = RibbonCategoryTab::Modeling;
            for _ in 0..4 {
                let raw = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, win_h))),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(raw, |ui| {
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
                "Modeling Ribbon with Section Box overflowed {win_w}: {r:?}"
            );
            assert!(
                r.height() <= 320.0,
                "Modeling Ribbon with Section Box too tall ({}) at {win_w}x{win_h}: {r:?}",
                r.height()
            );
        }
    }

    #[test]
    fn test_v0874_gemini_function_calling_loop_custom_model_and_ribbon_scrollbar_clearance() {
        for cmd in ["/model", "/tools"] {
            assert!(
                SLASH_COMMANDS.iter().any(|c| c.cmd == cmd),
                "Missing v0.8.7.4 slash command {cmd} in SLASH_COMMANDS"
            );
        }

        // 1. Native Gemini functionCall + thoughtSignature parsing and payload schema
        let raw_fc_json = r#"{
            "candidates": [{
                "content": {
                    "role": "model",
                    "parts": [
                        { "text": "Inspecting model and applying level cut." },
                        {
                            "thoughtSignature": "sig_v0874_abc",
                            "functionCall": {
                                "name": "set_section_box",
                                "args": { "mode": "level_cut", "z_cut_m": 4.2 }
                            }
                        }
                    ]
                }
            }]
        }"#;
        let parsed = crate::core::web_bridge::parse_gemini_turn_response(raw_fc_json)
            .expect("Parsed functionCall turn");
        assert_eq!(parsed.function_calls.len(), 1);
        assert_eq!(parsed.function_calls[0].name, "set_section_box");
        assert!(parsed.raw_model_content.is_some());

        let tools_schema = crate::core::agent_tools::gemini_function_declarations();
        let payload = crate::core::web_bridge::build_gemini_tool_contents_payload(
            "System",
            &[serde_json::json!({ "role": "user", "parts": [{ "text": "Audit" }] })],
            Some(&tools_schema),
            "gemini-4-pro",
        );
        assert!(payload["tools"][0]["functionDeclarations"].as_array().is_some());
        assert_eq!(payload["generationConfig"]["maxOutputTokens"], 4096);

        // 2. Custom model ID + /tools slash commands & preserved AgentModelChoice::next()
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus =
            crate::core::BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        let mut ai = AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        assert_eq!(AgentModelChoice::Gemini25Pro.next(), AgentModelChoice::WebLlmLocal);
        assert_eq!(AgentModelChoice::WebLlmLocal.next(), AgentModelChoice::EigenAiProFem);
        let _ = spatial.execute_spatial_input(
            "/model gemini-3.5-pro",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(spatial.active_gemini_model_id(), "gemini-3.5-pro");
        let _ = spatial.execute_spatial_input(
            "/model reset",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(spatial.custom_gemini_model_id.is_empty());

        let _ = spatial.execute_spatial_input(
            "/tools off",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(!spatial.gemini_native_tools_enabled);
        let _ = spatial.execute_spatial_input(
            "/tools on",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(spatial.gemini_native_tools_enabled);

        // 3. Simulated Gemini tool call execution via handle_gemini_reply
        let col_id = build.bim_bus.project.columns[0].id;
        let sim_reply = crate::core::web_bridge::GeminiApiReply {
            request_id: 99,
            model: "gemini-3.5-pro".to_string(),
            ok: true,
            text: parsed.text.clone(),
            error: None,
            function_calls: vec![
                crate::core::agent_tools::GeminiToolCall {
                    name: "inspect_model".to_string(),
                    args: serde_json::json!({}),
                },
                crate::core::agent_tools::GeminiToolCall {
                    name: "set_section_box".to_string(),
                    args: serde_json::json!({ "mode": "level_cut", "z_cut_m": 4.2 }),
                },
                crate::core::agent_tools::GeminiToolCall {
                    name: "resize_column".to_string(),
                    args: serde_json::json!({ "column_id": col_id, "width_mm": 525, "depth_mm": 525 }),
                },
            ],
            raw_model_content: parsed.raw_model_content,
        };
        let hud_act =
            spatial.handle_gemini_reply(sim_reply, &mut canvas, &mut build, &mut ai);
        assert!(hud_act.sync_fem_and_earth);
        assert!(canvas.section_box.enabled && canvas.section_box.level_cut_mode);
        assert!((canvas.section_box.max_enu_m[2] - 4.2).abs() < 1e-4);
        assert!((build.bim_bus.project.columns[0].width_mm - 525.0).abs() < 1e-6);
        assert_eq!(spatial.gemini_tool_loop_contents.len(), 2);
        assert_eq!(
            spatial.gemini_tool_loop_contents[1]["parts"][1]["functionResponse"]["name"],
            "set_section_box"
        );

        // 4. Ribbon dedicated solid scrollbar clearance + API Key / Custom Model popover responsiveness
        let ribbon_src = include_str!("ribbon_ui.rs");
        assert!(ribbon_src.contains("ScrollStyle::solid()"));
        assert!(ribbon_src.contains("bar_inner_margin = 5.0"));

        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        for (win_w, win_h) in [(1440.0_f32, 900.0_f32), (768.0, 900.0), (390.0, 844.0)] {
            for tab in RibbonCategoryTab::ALL {
                let ctx = egui::Context::default();
                let mut sp = SpatialWorkspaceState::default();
                sp.mobile_deck_pinned = true;
                sp.active_ribbon_tab = tab;
                for _ in 0..4 {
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
                    r.height() <= 270.0,
                    "Ribbon tab {} exceeded 270px with scrollbar clearance ({}) at {win_w}x{win_h}",
                    tab.label(),
                    r.height()
                );
            }

            let ctx_key = egui::Context::default();
            let mut sp_key = SpatialWorkspaceState::default();
            sp_key.mobile_deck_pinned = true;
            sp_key.api_key_popover_open = true;
            for _ in 0..4 {
                let raw = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        egui::Pos2::ZERO,
                        Vec2::new(win_w, win_h),
                    )),
                    ..Default::default()
                };
                let mut out = ctx_key.run_ui(raw, |ui| {
                    let _ = sp_key.render_hud_overlays(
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
            assert_eq!(sp_key.hud_rects.len(), 1);
            assert!(sp_key.hud_rects[0].right() <= win_w + 1.0);
        }
    }

    #[test]
    fn test_v0875_mep_studio_ribbon_slash_commands_and_headless_tool() {
        for cmd in ["/mep", "/hvac", "/plumbing", "/sprinkler", "/mep-3d", "/mep-ifcx"] {
            assert!(
                SLASH_COMMANDS.iter().any(|c| c.cmd == cmd),
                "Missing v0.8.7.5 MEP slash command {cmd} in SLASH_COMMANDS"
            );
        }

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus =
            crate::core::BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        let mut ai = AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        let act_mep = spatial.execute_spatial_input(
            "/mep",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_mep.run_mep_systems);
        assert!(spatial.mep_drawer_open && spatial.mep_drawer_tab == 0);

        let act_sprinkler = spatial.execute_spatial_input(
            "/sprinkler",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_sprinkler.run_mep_systems);
        assert!(spatial.mep_drawer_open && spatial.mep_drawer_tab == 1);

        let act_3d = spatial.execute_spatial_input(
            "/mep-3d",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_3d.toggle_mep_3d);

        let _ = canvas.run_mep_systems(&build.bim_bus.project);
        assert!(canvas.last_mep_report.is_some());
        assert!(canvas.mep_overlay_visible);

        // Gemini native tool loop executing `run_mep_systems`
        let sim_reply = crate::core::web_bridge::GeminiApiReply {
            request_id: 105,
            model: "gemini-3.5-pro".to_string(),
            ok: true,
            text: String::new(),
            error: None,
            function_calls: vec![crate::core::agent_tools::GeminiToolCall {
                name: "run_mep_systems".to_string(),
                args: serde_json::json!({ "hvac_preset": "vrf", "fire_hazard": "light" }),
            }],
            raw_model_content: None,
        };
        let _ = spatial.handle_gemini_reply(sim_reply, &mut canvas, &mut build, &mut ai);
        assert!(spatial.gemini_tool_loop_contents.len() >= 2);

        // Render Modeling Ribbon + MEP Studio Drawer cleanly across Desktop / Tablet / Mobile
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        for (win_w, win_h) in [(1440.0_f32, 900.0_f32), (768.0, 900.0), (390.0, 844.0)] {
            let ctx = egui::Context::default();
            spatial.mobile_deck_pinned = true;
            spatial.open_mep_drawer(0);
            for _ in 0..4 {
                let raw = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, win_h))),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(raw, |ui| {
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
            assert!(
                spatial.hud_rects[0].right() <= win_w + 1.0,
                "MEP Studio Drawer overflowed {win_w}: {:?}",
                spatial.hud_rects[0]
            );
        }
    }

    #[test]
    fn test_v0876_clash_guardrail_drawer_slash_commands_and_gemini_tool() {
        for cmd in ["/clash", "/clash-3d", "/clash-fix", "/clash-ifcx", "/bcf"] {
            assert!(
                SLASH_COMMANDS.iter().any(|c| c.cmd == cmd),
                "Missing v0.8.7.6 Clash slash command {cmd} in SLASH_COMMANDS"
            );
        }

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus =
            crate::core::BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        let mut ai = AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        let act_clash = spatial.execute_spatial_input(
            "/clash",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_clash.run_clash_guardrail);
        assert!(spatial.clash_drawer_open && spatial.clash_drawer_tab == 0);

        let act_bcf = spatial.execute_spatial_input(
            "/bcf",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_bcf.run_clash_guardrail);
        assert!(spatial.clash_drawer_open && spatial.clash_drawer_tab == 1);

        let act_fix = spatial.execute_spatial_input(
            "/clash-fix",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_fix.auto_resolve_clashes);

        canvas.mep_config.plenum_drop_below_slab_m = 0.25;
        let _ = canvas.run_mep_systems(&build.bim_bus.project);
        let initial = canvas.run_clash_guardrail(&build.bim_bus.project);
        assert!(!initial.clashes.is_empty());

        let resolved = canvas.auto_resolve_mep_clashes(&build.bim_bus.project);
        assert!(resolved.hard_clashes <= initial.hard_clashes);

        // Gemini tool #12 `run_clash_detection`
        let sim_reply = crate::core::web_bridge::GeminiApiReply {
            request_id: 106,
            model: "gemini-3.5-pro".to_string(),
            ok: true,
            text: String::new(),
            error: None,
            function_calls: vec![crate::core::agent_tools::GeminiToolCall {
                name: "run_clash_detection".to_string(),
                args: serde_json::json!({ "clearance_mm": 50.0, "auto_resolve": true }),
            }],
            raw_model_content: None,
        };
        let _ = spatial.handle_gemini_reply(sim_reply, &mut canvas, &mut build, &mut ai);
        assert!(spatial.gemini_tool_loop_contents.len() >= 2);

        // Render Clash Guardrail Drawer cleanly across Desktop / Tablet / Mobile
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        for (win_w, win_h) in [(1440.0_f32, 900.0_f32), (768.0, 900.0), (390.0, 844.0)] {
            let ctx = egui::Context::default();
            spatial.mobile_deck_pinned = true;
            spatial.open_clash_drawer(0);
            for _ in 0..4 {
                let raw = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, win_h))),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(raw, |ui| {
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
            assert!(
                spatial.hud_rects[0].right() <= win_w + 1.0,
                "Clash Guardrail Drawer overflowed {win_w}: {:?}",
                spatial.hud_rects[0]
            );
        }
    }

    #[test]
    fn test_v0877_urban_utilities_drawer_slash_commands_and_gemini_tool() {
        for cmd in [
            "/utilities",
            "/water-net",
            "/sewer-net",
            "/power-grid",
            "/xray-util",
            "/utilities-ifcx",
        ] {
            assert!(
                SLASH_COMMANDS.iter().any(|c| c.cmd == cmd),
                "Missing v0.8.7.7 Urban Utilities slash command {cmd} in SLASH_COMMANDS"
            );
        }

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus =
            crate::core::BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        let mut ai = AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        canvas.city_scene.add_road(
            [-45.0, -14.0],
            [45.0, 14.0],
            crate::core::gis::IfcxRoadKind::Collector,
            false,
        );
        canvas.city_scene.add_zone(
            [0.0, 20.0],
            24.0,
            20.0,
            0.0,
            crate::core::gis::IfcxZoneKind::Commercial,
        );

        let act_util = spatial.execute_spatial_input(
            "/utilities",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_util.run_urban_utilities);
        assert!(spatial.utilities_drawer_open && spatial.utilities_drawer_tab == 0);

        let act_pwr = spatial.execute_spatial_input(
            "/power-grid",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_pwr.run_urban_utilities);
        assert!(spatial.utilities_drawer_open && spatial.utilities_drawer_tab == 1);

        let act_xray = spatial.execute_spatial_input(
            "/xray-util",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_xray.toggle_urban_utilities_xray);

        let rep = canvas.run_urban_utilities(&build.bim_bus.project);
        assert_eq!(rep.road_corridor_count, 1);
        assert_eq!(rep.connected_parcels, 1);
        assert!(canvas.urban_utilities_overlay_visible);

        // Gemini tool #13 `run_urban_utilities`
        let sim_reply = crate::core::web_bridge::GeminiApiReply {
            request_id: 107,
            model: "gemini-3.5-pro".to_string(),
            ok: true,
            text: String::new(),
            error: None,
            function_calls: vec![crate::core::agent_tools::GeminiToolCall {
                name: "run_urban_utilities".to_string(),
                args: serde_json::json!({ "rainfall_mm_hr": 120.0, "substation_mva": 18.0 }),
            }],
            raw_model_content: None,
        };
        let _ = spatial.handle_gemini_reply(sim_reply, &mut canvas, &mut build, &mut ai);
        assert!(spatial.gemini_tool_loop_contents.len() >= 2);

        // Render Urban Utilities Drawer cleanly across Desktop / Tablet / Mobile
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        for (win_w, win_h) in [(1440.0_f32, 900.0_f32), (768.0, 900.0), (390.0, 844.0)] {
            let ctx = egui::Context::default();
            spatial.mobile_deck_pinned = true;
            spatial.open_utilities_drawer(0);
            for _ in 0..4 {
                let raw = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, win_h))),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(raw, |ui| {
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
            assert!(
                spatial.hud_rects[0].right() <= win_w + 1.0,
                "Urban Utilities Drawer overflowed {win_w}: {:?}",
                spatial.hud_rects[0]
            );
        }
    }

    #[test]
    fn test_v0878_city_to_bim_drawer_slash_commands_and_gemini_tools() {
        for cmd in [
            "/promote-bim",
            "/intersections",
            "/roundabout",
            "/intersections-ifcx",
        ] {
            assert!(
                SLASH_COMMANDS.iter().any(|c| c.cmd == cmd),
                "Missing v0.8.7.8 City Hub slash command {cmd} in SLASH_COMMANDS"
            );
        }

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus =
            crate::core::BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        let mut ai = AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        canvas.city_scene.add_road(
            [-55.0, 0.0],
            [55.0, 0.0],
            crate::core::gis::IfcxRoadKind::Arterial,
            false,
        );
        canvas.city_scene.add_road(
            [0.0, -50.0],
            [0.0, 50.0],
            crate::core::gis::IfcxRoadKind::Collector,
            false,
        );
        canvas.city_scene.add_zone(
            [24.0, 22.0],
            26.0,
            22.0,
            0.0,
            crate::core::gis::IfcxZoneKind::Commercial,
        );

        let act_int = spatial.execute_spatial_input(
            "/intersections",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_int.run_road_intersections);
        assert!(spatial.city_hub_drawer_open && spatial.city_hub_drawer_tab == 1);

        let act_rb = spatial.execute_spatial_input(
            "/roundabout",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_rb.toggle_roundabout_mode);

        let act_promo = spatial.execute_spatial_input(
            "/promote-bim",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_promo.promote_city_zone_to_bim.is_some());
        assert!(spatial.city_hub_drawer_open && spatial.city_hub_drawer_tab == 0);

        let (promoted_bim, promo_sum) = canvas
            .promote_city_zone_to_bim(None)
            .expect("promoted zone to BIM");
        assert!(promoted_bim.columns.len() >= 6);
        assert_eq!(canvas.city_scene.promoted_zone_id, Some(promo_sum.zone_id));

        // Gemini tools #14 & #15
        let sim_reply = crate::core::web_bridge::GeminiApiReply {
            request_id: 108,
            model: "gemini-3.5-pro".to_string(),
            ok: true,
            text: String::new(),
            error: None,
            function_calls: vec![
                crate::core::agent_tools::GeminiToolCall {
                    name: "evaluate_road_intersections".to_string(),
                    args: serde_json::json!({ "prefer_roundabouts": true }),
                },
                crate::core::agent_tools::GeminiToolCall {
                    name: "promote_city_building_to_bim".to_string(),
                    args: serde_json::json!({}),
                },
            ],
            raw_model_content: None,
        };
        let _ = spatial.handle_gemini_reply(sim_reply, &mut canvas, &mut build, &mut ai);
        assert!(spatial.gemini_tool_loop_contents.len() >= 2);

        // Render City Hub Drawer cleanly across Desktop / Tablet / Mobile
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        for (win_w, win_h) in [(1440.0_f32, 900.0_f32), (768.0, 900.0), (390.0, 844.0)] {
            let ctx = egui::Context::default();
            spatial.mobile_deck_pinned = true;
            spatial.open_city_hub_drawer(0);
            for _ in 0..4 {
                let raw = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, win_h))),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(raw, |ui| {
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
            assert!(
                spatial.hud_rects[0].right() <= win_w + 1.0,
                "City Hub Drawer overflowed {win_w}: {:?}",
                spatial.hud_rects[0]
            );
        }
    }

    #[test]
    fn test_v0879_sheets_s116_s118_slash_commands_and_copilot_prompt_polish() {
        for cmd in ["/sheet-s116", "/sheet-s117", "/sheet-s118"] {
            assert!(
                SLASH_COMMANDS.iter().any(|c| c.cmd == cmd),
                "Missing v0.8.7.9 Deliverable slash command {cmd} in SLASH_COMMANDS"
            );
        }

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus =
            crate::core::BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        let mut ai = AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        let act116 = spatial.execute_spatial_input(
            "/sheet-s116",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act116.export_mep_s116);

        let act117 = spatial.execute_spatial_input(
            "/sheet-s117",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act117.export_clash_s117);

        let act118 = spatial.execute_spatial_input(
            "/sheet-s118",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act118.export_city_infra_s118);

        // Populate live MEP, Clash, Urban Utilities & Road Intersections telemetry
        canvas.city_scene.add_road(
            [-50.0, 0.0],
            [50.0, 0.0],
            crate::core::gis::IfcxRoadKind::Arterial,
            false,
        );
        canvas.city_scene.add_road(
            [0.0, -45.0],
            [0.0, 45.0],
            crate::core::gis::IfcxRoadKind::Collector,
            false,
        );
        let _ = canvas.run_mep_systems(&build.bim_bus.project);
        let _ = canvas.run_clash_guardrail(&build.bim_bus.project);
        let _ = canvas.run_urban_utilities(&build.bim_bus.project);
        let _ = canvas.run_road_intersections();

        let sys_prompt = spatial.build_gemini_copilot_system_prompt(
            &canvas,
            &build.bim_bus.project,
            &members,
        );
        for tool_name in crate::core::agent_tools::registered_tool_names() {
            assert!(
                sys_prompt.contains(tool_name),
                "Gemini Copilot system prompt must expose registered tool '{tool_name}'"
            );
        }
        assert!(sys_prompt.contains("MEP:"));
        assert!(sys_prompt.contains("Clash BCF:"));
        assert!(sys_prompt.contains("Urban Utilities:"));
        assert!(sys_prompt.contains("Road Junctions:"));
        assert!(sys_prompt.contains("S-100..S-1"));

        // Verify Deliverables ribbon tab with S-116..S-118 tiles has zero overflow
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        for (win_w, win_h) in [(1440.0_f32, 900.0_f32), (768.0, 900.0), (390.0, 844.0)] {
            let ctx = egui::Context::default();
            spatial.mobile_deck_pinned = true;
            spatial.close_focus_layer_return_to_ribbon();
            spatial.active_ribbon_tab = RibbonCategoryTab::Drafting;
            for _ in 0..4 {
                let raw = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, win_h))),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(raw, |ui| {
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
            assert!(
                spatial.hud_rects[0].right() <= win_w + 1.0,
                "Deliverables ribbon overflowed {win_w}: {:?}",
                spatial.hud_rects[0]
            );
        }
    }

    #[test]
    fn test_v0881_row_a_project_browser_properties_and_layers_vg_responsive() {
        // 1. Slash commands registration & execution
        for cmd in ["/browser", "/properties", "/layers", "/vg"] {
            assert!(
                SLASH_COMMANDS.iter().any(|s| s.cmd == cmd),
                "Missing v0.8.8.1 slash command {cmd}"
            );
        }

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus =
            crate::core::BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        let mut ai = AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        let _ = spatial.execute_spatial_input(
            "/vg",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(spatial.project_browser_drawer_open);
        assert_eq!(spatial.project_browser_tab, 1);

        let _ = spatial.execute_spatial_input(
            "/properties",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(spatial.properties_drawer_open);
        assert!(!spatial.project_browser_drawer_open);

        // 2. Visibility/Graphics BIM mesh pruning + custom 2D CAD layers + archive persistence
        let all_tris = crate::views::webgpu_earth::build_rtc_active_bim_fem_mesh_with_visibility(
            &crate::views::webgpu_earth::ActiveBimGpuInput {
                project: &build.bim_bus.project,
                members: &members,
                lens: crate::views::universal_canvas::EarthBimLens::Clean,
                erection_day_limit: 90,
                deform_scale: 25.0,
                active_modal_mode: 0,
                modal_phase_sin: 0.0,
                n1_removed_bim: None,
                cascade_failed_bim: &[],
                cascade_step_progress: 0.0,
                subsurface_pile_depth_m: 6.0,
                heading_deg: 0.0,
                diff_overlay_active: false,
                diff_added_bim: &[],
                diff_modified_bim: &[],
                diff_deleted_ghosts: &[],
                replay_story_elevs_m: &[],
                replay_story_disp_xyz_m: &[],
                replay_ground_shake_xyz_m: [0.0; 3],
                replay_hinge_states: &[],
                shm_story_retention: &[],
            },
            &canvas.visibility_graphics.bim,
        )
        .indices
        .len();
        canvas.visibility_graphics.bim.show_columns = false;
        let no_col_tris = crate::views::webgpu_earth::build_rtc_active_bim_fem_mesh_with_visibility(
            &crate::views::webgpu_earth::ActiveBimGpuInput {
                project: &build.bim_bus.project,
                members: &members,
                lens: crate::views::universal_canvas::EarthBimLens::Clean,
                erection_day_limit: 90,
                deform_scale: 25.0,
                active_modal_mode: 0,
                modal_phase_sin: 0.0,
                n1_removed_bim: None,
                cascade_failed_bim: &[],
                cascade_step_progress: 0.0,
                subsurface_pile_depth_m: 6.0,
                heading_deg: 0.0,
                diff_overlay_active: false,
                diff_added_bim: &[],
                diff_modified_bim: &[],
                diff_deleted_ghosts: &[],
                replay_story_elevs_m: &[],
                replay_story_disp_xyz_m: &[],
                replay_ground_shake_xyz_m: [0.0; 3],
                replay_hinge_states: &[],
                shm_story_retention: &[],
            },
            &canvas.visibility_graphics.bim,
        )
        .indices
        .len();
        assert!(no_col_tris < all_tris, "Hiding Columns must reduce BIM triangle count");

        assert!(canvas.visibility_graphics.add_custom_layer("A-Furn", [200, 120, 255]));
        assert_eq!(canvas.visibility_graphics.active_cad_layer_id, "A-Furn");
        canvas.mep_overlay_visible = true;
        canvas.clash_overlay_visible = true;
        canvas.hide_all_engineering_overlays();
        assert!(!canvas.mep_overlay_visible && !canvas.clash_overlay_visible);

        // Roundtrip persistence inside .eigen.json
        let ws = crate::views::universal_canvas::WorkspaceCanvasSettings {
            theme_mode: crate::theme::ThemeMode::ProDark,
            canvas_height_ratio: 0.82,
            freeze_by_default: true,
            show_grid: true,
            snap_to_grid: true,
            grid_spacing_mm: 500.0,
            show_bim_base_layer: true,
            show_domain_overlay: true,
            sync_all_layers: true,
            show_floating_inspector: false,
            show_ai_copilot: false,
            unit_system: "SI".to_string(),
            design_standard: "SNI".to_string(),
            solver_threads: 4,
            enable_svd_guard: true,
            enable_anti_leakage: true,
        };
        let archive = canvas.build_unified_archive(&build.bim_bus.project, &members, &[], ws);
        let json = archive.to_pretty_json().expect("archive json");
        let mut canvas2 = UniversalCanvasState::default();
        let mut bim2 = BimProject::empty();
        let mut m2 = Vec::new();
        let mut v2 = Vec::new();
        canvas2
            .apply_unified_archive(&json, &mut bim2, &mut m2, &mut v2)
            .expect("apply roundtrip");
        assert!(!canvas2.visibility_graphics.bim.show_columns);
        assert!(canvas2
            .visibility_graphics
            .cad_layers
            .iter()
            .any(|l| l.id == "A-Furn"));

        // 3. Responsive single-capsule layout verification across Desktop, Tablet, and Mobile
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        for (tab, open_props) in [(0usize, false), (1, false), (0, true)] {
            for (win_w, win_h) in [(1440.0_f32, 900.0_f32), (768.0, 900.0), (390.0, 844.0)] {
                let ctx = egui::Context::default();
                spatial.mobile_deck_pinned = true;
                if open_props {
                    spatial.open_properties_drawer();
                    spatial.selected_target = build.bim_bus.project.columns.first().map(|c| SmartSelectionTarget::Column(c.id));
                } else {
                    spatial.selected_target = None;
                    spatial.open_project_browser_drawer(tab);
                }
                for _ in 0..4 {
                    let raw = egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, win_h))),
                        ..Default::default()
                    };
                    let mut out = ctx.run_ui(raw, |ui| {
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
                assert!(
                    spatial.hud_rects[0].right() <= win_w + 1.0,
                    "Project Browser / Properties overflowed {win_w}: {:?}",
                    spatial.hud_rects[0]
                );
            }
        }
    }

    #[test]
    fn test_v0882_layer_lock_enforcement_dxf_export_and_drafting_ribbon() {
        // 1. Slash command & BIM lock helpers
        assert!(!SLASH_COMMANDS.iter().any(|s| s.cmd == "/export-dxf"));
        assert!(SLASH_COMMANDS.iter().any(|s| s.cmd == "/export-drafting-ifcx"));
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus =
            crate::core::BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        let mut ai = AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        // Draw on default layer "0-Sketch", lock it, and verify translate/rotate/delete are blocked
        let eid = canvas.commit_parametric_2d_line(6.0, 0.0, "G", "Drafting");
        canvas.selected_entity_id = Some(eid);
        canvas
            .visibility_graphics
            .set_cad_layer_locked("0-Sketch", true);
        assert!(canvas.visibility_graphics.is_active_cad_layer_locked());
        assert!(!canvas.translate_selected_or_last(1000.0, 500.0));
        assert!(!canvas.rotate_selected_or_last(45.0));
        assert!(!canvas.delete_selected_or_last());
        assert_eq!(canvas.entities.len(), 1);

        // Unlock restores mutation cleanly
        canvas
            .visibility_graphics
            .set_cad_layer_locked("0-Sketch", false);
        assert!(canvas.translate_selected_or_last(1000.0, 500.0));

        // Add custom layer, draw entity, and test layer-aware IFCX & SVG exports
        assert!(canvas
            .visibility_graphics
            .add_custom_layer("A-Furn", [200, 120, 255]));
        let _furn_id = canvas.commit_parametric_2d_rect(3.0, 2.0, "G", "Drafting");
        assert_eq!(canvas.entities.len(), 2);

        let full_ifcx = canvas.export_drafting_ifcx(&build.bim_bus.project);
        let full_doc = crate::core::ifcx::IfcxDocument::parse(&full_ifcx).expect("valid drafting IFCX");
        let full_ov = full_doc
            .extract_drafting_sketch_overlay()
            .expect("drafting overlay");
        assert!(full_ov.layers.iter().any(|l| l.id == "A-Furn"));
        assert!(full_ov.entities.iter().any(|e| e.layer_id == "A-Furn"));
        assert!(full_doc.data.iter().any(|n| n.path.contains("/columns/")));

        // Hide Columns BIM category and hide A-Furn CAD layer -> both omitted from drafting IFCX & SVG
        canvas.visibility_graphics.bim.show_columns = false;
        if let Some(l) = canvas
            .visibility_graphics
            .cad_layers
            .iter_mut()
            .find(|l| l.id == "A-Furn")
        {
            l.visible = false;
        }
        let filtered_ifcx = canvas.export_drafting_ifcx(&build.bim_bus.project);
        let filtered_doc =
            crate::core::ifcx::IfcxDocument::parse(&filtered_ifcx).expect("filtered drafting IFCX");
        let filtered_ov = filtered_doc
            .extract_drafting_sketch_overlay()
            .expect("filtered drafting overlay");
        assert!(!filtered_ov.entities.iter().any(|e| e.layer_id == "A-Furn"));
        assert!(!filtered_doc.data.iter().any(|n| n.path.contains("/columns/")));

        let filtered_svg = canvas.export_svg(&build.bim_bus.project, NavigationPillar::ParametricDED);
        assert!(filtered_svg.contains(r#"data-layer="0-Sketch""#));
        assert!(!filtered_svg.contains(r#"data-layer="A-Furn""#));

        // 2. BIM category lock helper & Smart Inspector lock banner
        canvas
            .visibility_graphics
            .bim
            .set_bim_kind_locked(crate::core::BimElementKind::Column, true);
        assert!(canvas
            .visibility_graphics
            .bim
            .is_bim_kind_locked(crate::core::BimElementKind::Column));
        let col_id = build.bim_bus.project.columns[0].id;
        spatial.selected_target = Some(SmartSelectionTarget::Column(col_id));

        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        let ctx_lock = egui::Context::default();
        let mut out_lock = ctx_lock.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    egui::Pos2::ZERO,
                    Vec2::new(1280.0, 900.0),
                )),
                ..Default::default()
            },
            |ui| {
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
            },
        );
        out_lock.textures_delta.clear();

        // 3. Drafting ribbon with new "Layers" group fits cleanly without overflow across Desktop, Tablet, Mobile
        let act = spatial.execute_spatial_input(
            "/export-drafting-ifcx",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act.export_drafting_ifcx);

        for (win_w, win_h) in [(1440.0_f32, 900.0_f32), (768.0, 900.0), (390.0, 844.0)] {
            let ctx = egui::Context::default();
            spatial.mobile_deck_pinned = true;
            spatial.close_focus_layer_return_to_ribbon();
            spatial.active_ribbon_tab = RibbonCategoryTab::Drafting;
            for _ in 0..4 {
                let raw = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, win_h))),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(raw, |ui| {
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
            assert!(
                spatial.hud_rects[0].right() <= win_w + 1.0,
                "Drafting Layers ribbon overflowed {win_w}: {:?}",
                spatial.hud_rects[0]
            );
        }
    }

    #[test]
    fn test_v0883_viewport_vg_picking_ifcx_filter_and_context_bar() {
        assert!(SLASH_COMMANDS.iter().any(|s| s.cmd == "/export-vg-ifcx"));

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus =
            crate::core::BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        let mut ai = AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        // 1. VG BIM project filtering & reset_all
        let orig_cols = build.bim_bus.project.columns.len();
        assert!(orig_cols > 0);
        canvas.visibility_graphics.bim.show_columns = false;
        canvas.visibility_graphics.bim.lock_walls = true;
        let filtered = canvas
            .visibility_graphics
            .bim
            .filter_bim_project(&build.bim_bus.project);
        assert!(filtered.columns.is_empty());
        assert_eq!(filtered.walls.len(), build.bim_bus.project.walls.len());

        // 2. VG-filtered IFCX view export
        let vg_ifcx = canvas.export_vg_filtered_ifcx(&build.bim_bus.project);
        let parsed = crate::core::ifcx::IfcxDocument::parse(&vg_ifcx).expect("valid VG IFCX");
        assert!(vg_ifcx.contains("eigengraph::view::visibility_graphics"));
        assert!(
            parsed
                .data
                .iter()
                .all(|n| !n.path.contains("/columns/")),
            "Hidden Columns category must be omitted from VG-filtered IFCX export"
        );
        assert!(parsed.data.iter().any(|n| n.path.contains("/walls/")));

        let act = spatial.execute_spatial_input(
            "/export-vg-ifcx",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act.export_vg_filtered_ifcx);

        // 3. Contextual VG Filter strip renders responsively with zero overflow across Desktop, Tablet, Mobile
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::ProDark);
        for (win_w, win_h) in [(1440.0_f32, 900.0_f32), (768.0, 900.0), (390.0, 844.0)] {
            let ctx = egui::Context::default();
            spatial.mobile_deck_pinned = true;
            spatial.close_focus_layer_return_to_ribbon();
            spatial.active_ribbon_tab = RibbonCategoryTab::Modeling;
            for _ in 0..4 {
                let raw = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, win_h))),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(raw, |ui| {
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
            assert!(
                spatial.hud_rects[0].right() <= win_w + 1.0,
                "VG Filter contextual strip overflowed {win_w}: {:?}",
                spatial.hud_rects[0]
            );
        }

        canvas.visibility_graphics.bim.reset_all();
        assert!(canvas.visibility_graphics.bim.is_all_visible());
        assert!(!canvas.visibility_graphics.bim.any_locked());
    }

    #[test]
    fn test_v0884_gemini_tools_vg_cad_layers_and_prompt_telemetry() {
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let mut ai = AiAssistantView::default();

        // 1. Registered tools & Gemini system prompt include #16 & #17 + initial telemetry.
        let prompt_before =
            spatial.build_gemini_copilot_system_prompt(&canvas, &build.bim_bus.project, &[]);
        assert!(prompt_before.contains("set_visibility_graphics"));
        assert!(prompt_before.contains("manage_cad_layers"));
        assert!(prompt_before.contains("VG: hidden=[none], locked=[none]"));
        assert!(prompt_before.contains("ActiveCADLayer=0-Sketch (vis=true, locked=false)"));

        // 2. Dispatch Tool #16 (hide beams & lock columns) + Tool #17 (add + lock custom layer)
        // via handle_gemini_reply without network key so it commits cleanly in-turn.
        spatial.gemini_api_key_draft.clear();
        let reply_mutate = crate::core::web_bridge::GeminiApiReply {
            request_id: 1,
            model: "gemini-2.5-flash".to_string(),
            ok: true,
            text: String::new(),
            function_calls: vec![
                crate::core::agent_tools::GeminiToolCall {
                    name: "set_visibility_graphics".to_string(),
                    args: serde_json::json!({
                        "mode": "set_category",
                        "category": "columns",
                        "locked": true,
                        "visible": true
                    }),
                },
                crate::core::agent_tools::GeminiToolCall {
                    name: "set_visibility_graphics".to_string(),
                    args: serde_json::json!({
                        "mode": "set_category",
                        "category": "beams",
                        "visible": false
                    }),
                },
                crate::core::agent_tools::GeminiToolCall {
                    name: "manage_cad_layers".to_string(),
                    args: serde_json::json!({
                        "mode": "add",
                        "layer_name": "S-FOUNDATION",
                        "color_hex": "#38BDF8"
                    }),
                },
                crate::core::agent_tools::GeminiToolCall {
                    name: "manage_cad_layers".to_string(),
                    args: serde_json::json!({
                        "mode": "configure",
                        "layer_name": "S-FOUNDATION",
                        "locked": true
                    }),
                },
            ],
            raw_model_content: None,
            error: None,
        };
        let _ = spatial.handle_gemini_reply(reply_mutate, &mut canvas, &mut build, &mut ai);
        assert!(canvas.visibility_graphics.bim.lock_columns);
        assert!(!canvas.visibility_graphics.bim.show_beams);
        assert_eq!(canvas.visibility_graphics.active_cad_layer_id, "S-FOUNDATION");
        assert!(canvas.visibility_graphics.is_cad_layer_locked("S-FOUNDATION"));

        let prompt_after =
            spatial.build_gemini_copilot_system_prompt(&canvas, &build.bim_bus.project, &[]);
        assert!(prompt_after.contains("VG: hidden=[Beams], locked=[Columns]"));
        assert!(prompt_after.contains("ActiveCADLayer=S-FOUNDATION (vis=true, locked=true)"));

        // 3. Export triggers & VG reset through native Gemini tools.
        let reply_export = crate::core::web_bridge::GeminiApiReply {
            request_id: 2,
            model: "gemini-2.5-flash".to_string(),
            ok: true,
            text: String::new(),
            function_calls: vec![
                crate::core::agent_tools::GeminiToolCall {
                    name: "set_visibility_graphics".to_string(),
                    args: serde_json::json!({ "mode": "export_vg_ifcx" }),
                },
                crate::core::agent_tools::GeminiToolCall {
                    name: "manage_cad_layers".to_string(),
                    args: serde_json::json!({ "mode": "export_drafting_ifcx" }),
                },
                crate::core::agent_tools::GeminiToolCall {
                    name: "set_visibility_graphics".to_string(),
                    args: serde_json::json!({ "mode": "reset_all" }),
                },
            ],
            raw_model_content: None,
            error: None,
        };
        let out_export =
            spatial.handle_gemini_reply(reply_export, &mut canvas, &mut build, &mut ai);
        assert!(out_export.export_vg_filtered_ifcx);
        assert!(out_export.export_drafting_ifcx);
        assert!(canvas.visibility_graphics.bim.is_all_visible());
        assert!(!canvas.visibility_graphics.bim.any_locked());

        // 4. 3D Selected/Locked element badge smoke check (offscreen painter).
        if let Some(col) = build.bim_bus.project.columns.first() {
            canvas.globe_mode = true;
            canvas.world_map.set_center(
                canvas.ground_origin_lat_lon.0,
                canvas.ground_origin_lat_lon.1,
            );
            canvas.world_map.zoom_level = 16.5;
            canvas.highlighted_bim_element = Some((crate::core::BimElementKind::Column, col.id));
            canvas.visibility_graphics.bim.lock_columns = true;
            let ctx = egui::Context::default();
            let raw = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(1280.0, 800.0))),
                ..Default::default()
            };
            let mut out = ctx.run_ui(raw, |ui| {
                let rect = Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(1280.0, 800.0));
                let xf = crate::core::gis::GlobeScreenTransform::from_view(
                    rect,
                    canvas.world_map.center_lat_lon.0,
                    canvas.world_map.center_lat_lon.1,
                    canvas.world_map.zoom_level,
                    &canvas.earth_world.camera,
                );
                canvas.paint_selected_element_badge_overlay(ui.painter(), &xf, &build.bim_bus.project);
            });
            out.textures_delta.clear();
        }
    }

    #[test]
    fn test_v0885_cad_bylayer_reassignment_delete_migration_and_model_tree_sync() {
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus =
            crate::core::BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        let mut ai = AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        // 1. VisibilityGraphicsState ByLayer flag + JSON roundtrip + layer color cycle & isolate
        canvas.visibility_graphics.color_by_layer = true;
        let roundtrip_json = serde_json::to_string(&canvas.visibility_graphics).expect("serialize vg");
        let parsed_vg: crate::views::universal_canvas::VisibilityGraphicsState =
            serde_json::from_str(&roundtrip_json).expect("deserialize vg");
        assert!(parsed_vg.color_by_layer);

        let prev_col = canvas
            .visibility_graphics
            .layer_color_rgb("0-Sketch")
            .expect("base layer color");
        let next_col = canvas
            .visibility_graphics
            .cycle_layer_color("0-Sketch")
            .expect("cycled color");
        assert_ne!(prev_col, next_col);

        assert!(canvas
            .visibility_graphics
            .add_custom_layer("S-SHEAR", [168, 85, 247]));
        canvas.visibility_graphics.isolate_cad_layer("S-SHEAR");
        assert_eq!(canvas.visibility_graphics.active_cad_layer_id, "S-SHEAR");
        assert!(canvas.visibility_graphics.is_cad_layer_visible("S-SHEAR"));
        assert!(!canvas.visibility_graphics.is_cad_layer_visible("0-Sketch"));
        canvas.visibility_graphics.show_all_cad_layers();
        assert!(canvas.visibility_graphics.is_cad_layer_visible("0-Sketch"));

        // 2. Lock-guarded entity layer reassignment + ByLayer color sync
        let line_id = canvas.commit_parametric_2d_line(5.0, 0.0, "G", "Drafting");
        let rect_id = canvas.commit_parametric_2d_rect(4.0, 2.0, "G", "Drafting");
        assert_eq!(canvas.entities.len(), 2);

        canvas
            .visibility_graphics
            .set_cad_layer_locked("A-Anno", true);
        assert!(!canvas.reassign_entity_layer(line_id, "A-Anno"));
        canvas
            .visibility_graphics
            .set_cad_layer_locked("A-Anno", false);
        canvas
            .visibility_graphics
            .set_cad_layer_locked("S-SHEAR", true);
        assert!(!canvas.reassign_entity_layer(line_id, "S-SHEAR"));
        canvas
            .visibility_graphics
            .set_cad_layer_locked("S-SHEAR", false);
        assert!(canvas.reassign_entity_layer(line_id, "A-Anno"));
        let moved_ent = canvas
            .entities
            .iter()
            .find(|e| e.id == line_id)
            .expect("line present");
        assert_eq!(moved_ent.layer_id, "A-Anno");
        assert_eq!(
            Some(moved_ent.color_rgb),
            canvas.visibility_graphics.layer_color_rgb("A-Anno")
        );

        // 3. Delete custom layer protection & automatic entity migration to "0-Sketch"
        assert_eq!(canvas.delete_cad_layer_and_reassign_entities("0-Sketch"), None);
        canvas
            .visibility_graphics
            .set_cad_layer_locked("S-SHEAR", true);
        assert_eq!(canvas.delete_cad_layer_and_reassign_entities("S-SHEAR"), None);
        canvas
            .visibility_graphics
            .set_cad_layer_locked("S-SHEAR", false);
        let migrated = canvas
            .delete_cad_layer_and_reassign_entities("S-SHEAR")
            .expect("custom unlocked layer deletes cleanly");
        assert_eq!(migrated, 1);
        assert_eq!(
            canvas
                .entities
                .iter()
                .find(|e| e.id == rect_id)
                .map(|e| e.layer_id.as_str()),
            Some("0-Sketch")
        );
        assert_eq!(canvas.visibility_graphics.active_cad_layer_id, "0-Sketch");

        // 4. Dynamic Island responsive zero-overflow check for Model Tree + Layers/VG tabs
        for (win_w, win_h) in [(1440.0_f32, 900.0_f32), (768.0, 900.0), (390.0, 844.0)] {
            for tab_idx in [0usize, 1usize] {
                spatial.open_project_browser_drawer(tab_idx);
                let ctx = egui::Context::default();
                for _ in 0..2 {
                    let raw = egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(
                            egui::Pos2::ZERO,
                            Vec2::new(win_w, win_h),
                        )),
                        ..Default::default()
                    };
                    let mut out = ctx.run_ui(raw, |ui| {
                        let _ = spatial.render_hud_overlays(
                            ui.ctx(),
                            &theme_helper_for_test(),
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
                assert!(
                    spatial.hud_rects[0].right() <= win_w + 1.0,
                    "Dynamic Island overflow on tab {tab_idx} @ {win_w}px: {:?}",
                    spatial.hud_rects[0]
                );
            }
        }
    }

    fn theme_helper_for_test() -> crate::theme::MacTheme {
        crate::theme::MacTheme::for_mode(crate::theme::ThemeMode::ProDark)
    }

    #[test]
    fn test_v0886_cad_presets_svg_bylayer_and_extended_tool17() {
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus =
            crate::core::BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        let mut ai = AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        // 1. AIA & ISO 13567 presets are non-destructive & idempotent.
        let aia_added_1 = canvas.visibility_graphics.apply_standard_preset(
            crate::views::universal_canvas::CadLayerStandardPreset::AiaStructural,
        );
        assert_eq!(aia_added_1, 9);
        assert_eq!(
            canvas.visibility_graphics.apply_standard_preset(
                crate::views::universal_canvas::CadLayerStandardPreset::AiaStructural
            ),
            0
        );
        let iso_added_1 = canvas.visibility_graphics.apply_standard_preset(
            crate::views::universal_canvas::CadLayerStandardPreset::Iso13567,
        );
        assert_eq!(iso_added_1, 8);
        assert_eq!(
            canvas.visibility_graphics.apply_standard_preset(
                crate::views::universal_canvas::CadLayerStandardPreset::Iso13567
            ),
            0
        );

        // 2. SVG export color parity under ByLayer = false vs true.
        let line_id = canvas.commit_parametric_2d_line(4.0, 0.0, "G", "Drafting");
        let layer_before = canvas
            .visibility_graphics
            .layer_color_rgb("0-Sketch")
            .expect("0-Sketch color");
        let cycled = canvas
            .visibility_graphics
            .cycle_layer_color("0-Sketch")
            .expect("cycle color");
        assert_ne!(layer_before, cycled);
        let ent_rgb = canvas
            .entities
            .iter()
            .find(|e| e.id == line_id)
            .expect("line entity")
            .color_rgb;
        assert_ne!(ent_rgb, cycled);

        canvas.visibility_graphics.color_by_layer = false;
        let svg_entity_col = canvas.export_svg(
            &build.bim_bus.project,
            crate::models::NavigationPillar::ParametricDED,
        );
        assert!(svg_entity_col.contains(&format!(
            "rgb({},{},{})",
            ent_rgb[0], ent_rgb[1], ent_rgb[2]
        )));

        canvas.visibility_graphics.color_by_layer = true;
        let svg_bylayer_col = canvas.export_svg(
            &build.bim_bus.project,
            crate::models::NavigationPillar::ParametricDED,
        );
        assert!(svg_bylayer_col.contains(&format!(
            "rgb({},{},{})",
            cycled[0], cycled[1], cycled[2]
        )));

        // 3. Extended Tool #17 modes via Gemini Copilot dispatch & telemetry.
        let mut tool_canvas = UniversalCanvasState::default();
        spatial.gemini_api_key_draft.clear();
        let reply = crate::core::web_bridge::GeminiApiReply {
            request_id: 6,
            model: "gemini-2.5-flash".to_string(),
            ok: true,
            text: String::new(),
            function_calls: vec![
                crate::core::agent_tools::GeminiToolCall {
                    name: "manage_cad_layers".to_string(),
                    args: serde_json::json!({ "mode": "apply_preset", "preset": "aia" }),
                },
                crate::core::agent_tools::GeminiToolCall {
                    name: "manage_cad_layers".to_string(),
                    args: serde_json::json!({ "mode": "set_by_layer", "by_layer": true }),
                },
                crate::core::agent_tools::GeminiToolCall {
                    name: "manage_cad_layers".to_string(),
                    args: serde_json::json!({ "mode": "isolate", "layer_name": "S-COLS" }),
                },
            ],
            raw_model_content: None,
            error: None,
        };
        let _ = spatial.handle_gemini_reply(reply, &mut tool_canvas, &mut build, &mut ai);
        assert!(tool_canvas.visibility_graphics.color_by_layer);
        assert_eq!(tool_canvas.visibility_graphics.active_cad_layer_id, "S-COLS");
        assert!(tool_canvas.visibility_graphics.is_cad_layer_visible("S-COLS"));
        assert!(!tool_canvas.visibility_graphics.is_cad_layer_visible("0-Sketch"));

        let prompt =
            spatial.build_gemini_copilot_system_prompt(&tool_canvas, &build.bim_bus.project, &[]);
        assert!(prompt.contains("ByLayer=true"));

        let reply_cleanup = crate::core::web_bridge::GeminiApiReply {
            request_id: 7,
            model: "gemini-2.5-flash".to_string(),
            ok: true,
            text: String::new(),
            function_calls: vec![
                crate::core::agent_tools::GeminiToolCall {
                    name: "manage_cad_layers".to_string(),
                    args: serde_json::json!({ "mode": "show_all" }),
                },
                crate::core::agent_tools::GeminiToolCall {
                    name: "manage_cad_layers".to_string(),
                    args: serde_json::json!({ "mode": "delete", "layer_name": "S-REBR" }),
                },
            ],
            raw_model_content: None,
            error: None,
        };
        let _ = spatial.handle_gemini_reply(reply_cleanup, &mut tool_canvas, &mut build, &mut ai);
        assert!(tool_canvas.visibility_graphics.is_cad_layer_visible("0-Sketch"));
        assert!(!tool_canvas
            .visibility_graphics
            .cad_layers
            .iter()
            .any(|l| l.id == "S-REBR"));

        // 4. Responsive Drafting Ribbon + Layers/VG zero-overflow check.
        spatial.mobile_deck_pinned = true;
        spatial.close_focus_layer_return_to_ribbon();
        spatial.active_ribbon_tab = RibbonCategoryTab::Drafting;
        spatial.open_project_browser_drawer(1);
        for (win_w, win_h) in [(1440.0_f32, 900.0_f32), (768.0, 900.0), (390.0, 844.0)] {
            let ctx = egui::Context::default();
            for _ in 0..2 {
                let raw = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, win_h))),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(raw, |ui| {
                    let _ = spatial.render_hud_overlays(
                        ui.ctx(),
                        &theme_helper_for_test(),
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
            assert!(
                spatial.hud_rects[0].right() <= win_w + 1.0,
                "Drafting + Layers/VG overflow @ {win_w}px: {:?}",
                spatial.hud_rects[0]
            );
        }
    }

    #[test]
    fn test_v0887_hide_floating_checkmark_dxf_bylayer_aci_and_cad_slash_commands() {
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus =
            crate::core::BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        let mut ai = AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        // 1. Resting Dynamic Island height is identical with vs without trace chips (no floating checkmark badge outside).
        for (win_w, win_h) in [(1440.0_f32, 900.0_f32), (768.0, 900.0), (390.0, 844.0)] {
            spatial.recent_trace_chips.clear();
            let ctx_empty = egui::Context::default();
            for _ in 0..3 {
                let raw = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, win_h))),
                    ..Default::default()
                };
                let mut out = ctx_empty.run_ui(raw, |ui| {
                    let _ = spatial.render_hud_overlays(
                        ui.ctx(),
                        &theme_helper_for_test(),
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
            let h_without_trace = spatial.hud_rects[0].height();

            spatial.push_trace("Model verified cleanly", true);
            let ctx_trace = egui::Context::default();
            for _ in 0..3 {
                let raw = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, win_h))),
                    ..Default::default()
                };
                let mut out = ctx_trace.run_ui(raw, |ui| {
                    let _ = spatial.render_hud_overlays(
                        ui.ctx(),
                        &theme_helper_for_test(),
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
            assert!(spatial.hud_rects[0].right() <= win_w + 1.0);
            let h_with_trace = spatial.hud_rects[0].height();
            assert!(
                (h_with_trace - h_without_trace).abs() < 0.5,
                "Floating trace row changed Dynamic Island height @ {win_w}px: without={h_without_trace:.1}, with={h_with_trace:.1}",
            );
        }

        // 2. Slash commands (/bylayer, /preset-aia, /preset-iso) registered & functional.
        assert!(SLASH_COMMANDS.iter().any(|s| s.cmd == "/bylayer"));
        assert!(SLASH_COMMANDS.iter().any(|s| s.cmd == "/preset-aia"));
        assert!(SLASH_COMMANDS.iter().any(|s| s.cmd == "/preset-iso"));

        let _ = spatial.execute_spatial_input(
            "/preset-aia",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(canvas
            .visibility_graphics
            .cad_layers
            .iter()
            .any(|l| l.id == "S-REBR"));
        assert_eq!(spatial.project_browser_tab, 1);

        let _ = spatial.execute_spatial_input(
            "/bylayer",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(canvas.visibility_graphics.color_by_layer);

        let _ = spatial.execute_spatial_input(
            "/preset-iso",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(canvas
            .visibility_graphics
            .cad_layers
            .iter()
            .any(|l| l.id == "S-28-COLS"));

        // 3. IFCX 2D drafting export embeds effectiveColorRgb matching the layer RGB when color_by_layer is true,
        //    and explicit entity RGB when color_by_layer is false.
        let line_id = canvas.commit_parametric_2d_line(6.0, 0.0, "G", "Drafting");
        let _ = canvas.visibility_graphics.cycle_layer_color("0-Sketch");
        let layer_rgb = canvas
            .visibility_graphics
            .layer_color_rgb("0-Sketch")
            .unwrap_or([250, 204, 21]);
        let ent_rgb = canvas
            .entities
            .iter()
            .find(|e| e.id == line_id)
            .expect("line entity")
            .color_rgb;
        assert_ne!(layer_rgb, ent_rgb);

        canvas.visibility_graphics.color_by_layer = true;
        let ifcx_bylayer = canvas.export_drafting_ifcx(&build.bim_bus.project);
        let doc_bylayer =
            crate::core::ifcx::IfcxDocument::parse(&ifcx_bylayer).expect("bylayer IFCX");
        let node_bylayer = doc_bylayer
            .data
            .iter()
            .find(|n| n.path == format!("/earth/drafting/sketch_2d/entity_{line_id}"))
            .expect("entity node");
        assert_eq!(
            node_bylayer.attributes[crate::core::ifcx::ns::BSI_PROP]["effectiveColorRgb"],
            serde_json::json!(layer_rgb)
        );

        canvas.visibility_graphics.color_by_layer = false;
        let ifcx_explicit = canvas.export_drafting_ifcx(&build.bim_bus.project);
        let doc_explicit =
            crate::core::ifcx::IfcxDocument::parse(&ifcx_explicit).expect("explicit IFCX");
        let node_explicit = doc_explicit
            .data
            .iter()
            .find(|n| n.path == format!("/earth/drafting/sketch_2d/entity_{line_id}"))
            .expect("entity node");
        assert_eq!(
            node_explicit.attributes[crate::core::ifcx::ns::BSI_PROP]["effectiveColorRgb"],
            serde_json::json!(ent_rgb)
        );
    }

    #[test]
    fn test_v0888_dynamic_island_uniform_margins_and_zero_overflow() {
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus =
            crate::core::BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        let mut ai = AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        for (win_w, win_h) in [(1440.0_f32, 900.0_f32), (768.0, 900.0), (390.0, 844.0)] {
            // 1. Resting Dynamic Island
            spatial.close_focus_layer_return_to_ribbon();
            spatial.project_browser_drawer_open = false;
            spatial.properties_drawer_open = false;
            spatial.mobile_deck_pinned = false;
            for tab in [0usize, 1usize] {
                if tab == 1 {
                    spatial.open_project_browser_drawer(1);
                }
                let ctx = egui::Context::default();
                for _ in 0..3 {
                    let raw = egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(
                            egui::Pos2::ZERO,
                            Vec2::new(win_w, win_h),
                        )),
                        ..Default::default()
                    };
                    let mut out = ctx.run_ui(raw, |ui| {
                        let _ = spatial.render_hud_overlays(
                            ui.ctx(),
                            &theme_helper_for_test(),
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
                assert!(
                    spatial.hud_rects[0].right() <= win_w + 1.0,
                    "Dynamic Island overflow with uniform padding @ {win_w}px (tab={tab}): {:?}",
                    spatial.hud_rects[0]
                );
            }
        }
    }

    #[test]
    fn test_v0889_eigenflow_cascade_tab_retrofit_advisor_and_slash_commands() {
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus =
            crate::core::BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        let mut ai = AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        // 1. Slash commands /eigenflow-cascade & /retrofit-advisor registered and populate live cascade + sensitivity state
        assert!(SLASH_COMMANDS.iter().any(|s| s.cmd == "/eigenflow-cascade"));
        assert!(SLASH_COMMANDS.iter().any(|s| s.cmd == "/retrofit-advisor"));

        let _ = spatial.execute_spatial_input(
            "/eigenflow-cascade",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(spatial.eigenflow_drawer_open);
        assert_eq!(spatial.eigenflow_drawer_tab, 2);
        assert!(canvas.eigenflow_overlay_visible);
        let ef_rep = canvas
            .last_eigenflow_report
            .as_ref()
            .expect("EigenFlow report populated");
        assert!(!ef_rep.cascade.waves.is_empty());
        let sens_rep = canvas
            .last_eigengate_sensitivity
            .as_ref()
            .expect("EigenGate sensitivity populated");
        assert!(!sens_rep.candidates.is_empty());

        let mesh = crate::views::webgpu_earth::build_rtc_eigenflow_mesh(
            &crate::views::webgpu_earth::EigenFlowGpuInput {
                report: ef_rep,
                active_step_idx: 0,
                active_cascade_wave: ef_rep.cascade.waves.len().saturating_sub(1),
                heading_deg: 0.0,
                visible: true,
            },
        );
        assert!(!mesh.vertices.is_empty());
        assert!(!mesh.indices.is_empty());

        // 2. Responsive Cascade & Retrofit Studio Tab 2 zero-overflow check across Desktop, Tablet & Mobile
        for (win_w, win_h) in [(1440.0_f32, 900.0_f32), (768.0, 900.0), (390.0, 844.0)] {
            let ctx = egui::Context::default();
            for _ in 0..2 {
                let raw = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        egui::Pos2::ZERO,
                        Vec2::new(win_w, win_h),
                    )),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(raw, |ui| {
                    let _ = spatial.render_hud_overlays(
                        ui.ctx(),
                        &theme_helper_for_test(),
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
            assert!(
                spatial.hud_rects[0].right() <= win_w + 1.0,
                "EigenFlow Cascade & Retrofit Tab 2 overflow @ {win_w}px: {:?}",
                spatial.hud_rects[0]
            );
        }
    }

    #[test]
    fn test_v089_release_tools18_19_cascade_ifcx_s104_and_copilot_telemetry() {
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus =
            crate::core::BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        let mut ai = AiAssistantView::default();

        // 1. Dispatch Tools #18 & #19 through handle_gemini_reply cleanly
        spatial.gemini_api_key_draft.clear();
        let reply = crate::core::web_bridge::GeminiApiReply {
            request_id: 10,
            model: "gemini-2.5-flash".to_string(),
            ok: true,
            text: String::new(),
            function_calls: vec![
                crate::core::agent_tools::GeminiToolCall {
                    name: "run_eigengate_n2_sensitivity".to_string(),
                    args: serde_json::json!({ "open_studio": true }),
                },
                crate::core::agent_tools::GeminiToolCall {
                    name: "run_eigenflow_cascade".to_string(),
                    args: serde_json::json!({ "lambda": 0.0, "show_3d": true }),
                },
            ],
            raw_model_content: None,
            error: None,
        };
        let _ = spatial.handle_gemini_reply(reply, &mut canvas, &mut build, &mut ai);
        assert!(spatial.eigenflow_drawer_open);
        assert_eq!(spatial.eigenflow_drawer_tab, 2);
        assert!(canvas.eigenflow_overlay_visible);

        let ef_rep = canvas
            .last_eigenflow_report
            .as_ref()
            .expect("EigenFlow studio report after Tool #19");
        assert!(!ef_rep.cascade.waves.is_empty());

        // 2. Copilot system prompt enumerates Tools #18-#19 and includes Cascade + Sensitivity telemetry
        let sys_prompt =
            spatial.build_gemini_copilot_system_prompt(&canvas, &build.bim_bus.project, &[]);
        assert!(sys_prompt.contains("run_eigengate_n2_sensitivity"));
        assert!(sys_prompt.contains("run_eigenflow_cascade"));
        assert!(sys_prompt.contains("EigenFlow Cascade:"));
        assert!(sys_prompt.contains("EigenGate Sensitivity:"));

        // 3. EigenFlow IFCX overlay carries cascade telemetry without exposing forbidden "ARI" label
        let overlay = ef_rep.to_ifcx_overlay();
        assert_eq!(overlay.cascade_waves_count, ef_rep.cascade.waves.len());
        assert_eq!(overlay.cascade_failed_elements, ef_rep.cascade.total_failed_elements);
        let overlay_json = serde_json::to_string(&overlay).expect("serialize overlay");
        assert!(!overlay_json.contains("ARI"));

        // 4. Archival Sheet S-104 SVG includes cascade summary verdict
        let s104 = crate::core::vector_dossier::build_eigenflow_nonlinear_annex_svg(
            &build.bim_bus.project.project_name,
            ef_rep,
            "S-104",
            None,
        );
        assert!(s104.svg_content.contains("CASCADE VERDICT"));
        assert!(s104.svg_content.contains("UFC DIF="));
    }

    #[test]
    fn test_v0893_ifcx_drafting_roundtrip_dxf_retirement_and_row_a_icon_spacing() {
        // 1. Slash commands & Tool #17 enforce IFCX-first policy (no /export-dxf, reject export_dxf).
        assert!(!SLASH_COMMANDS.iter().any(|s| s.cmd == "/export-dxf"));
        assert!(SLASH_COMMANDS.iter().any(|s| s.cmd == "/export-drafting-ifcx"));

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus =
            crate::core::BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        let mut ai = AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        let act = spatial.execute_spatial_input(
            "/export-drafting-ifcx",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act.export_drafting_ifcx);

        let site = crate::core::SiteEnvironmentalCoupling::default();
        let rejected = crate::core::execute_headless_tool(
            &crate::core::GeminiToolCall {
                name: "manage_cad_layers".to_string(),
                args: serde_json::json!({ "mode": "export_dxf" }),
            },
            &mut build.bim_bus,
            &site,
            (-6.2088, 106.8456),
            0,
            false,
        );
        assert!(!rejected.ok);
        assert!(rejected.summary.contains("IFCX-first"));

        let accepted = crate::core::execute_headless_tool(
            &crate::core::GeminiToolCall {
                name: "manage_cad_layers".to_string(),
                args: serde_json::json!({ "mode": "export_drafting_ifcx" }),
            },
            &mut build.bim_bus,
            &site,
            (-6.2088, 106.8456),
            0,
            false,
        );
        assert!(accepted.ok);
        assert_eq!(
            accepted.cad_layer_command,
            Some(crate::core::ToolCadLayerCommand::ExportDraftingIfcx)
        );

        // 2. Full lossless IFCX 2D drafting round-trip across all shape kinds, custom layers & ByLayer.
        assert!(canvas
            .visibility_graphics
            .add_custom_layer("S-AXIS", [34, 197, 94]));
        assert!(canvas
            .visibility_graphics
            .add_custom_layer("A-HIDE", [244, 63, 94]));
        canvas.visibility_graphics.active_cad_layer_id = "S-AXIS".to_string();
        canvas.visibility_graphics.color_by_layer = true;
        canvas
            .visibility_graphics
            .set_cad_layer_locked("S-AXIS", true);

        canvas.entities.clear();
        let shapes = [
            (
                "0-Sketch",
                crate::views::universal_canvas::CanvasShapeKind::Line {
                    start_mm: [0.0, 0.0],
                    end_mm: [6000.0, 0.0],
                },
            ),
            (
                "S-AXIS",
                crate::views::universal_canvas::CanvasShapeKind::Rectangle {
                    min_mm: [0.0, 0.0],
                    max_mm: [4000.0, 3000.0],
                },
            ),
            (
                "S-AXIS",
                crate::views::universal_canvas::CanvasShapeKind::Circle {
                    center_mm: [2000.0, 1500.0],
                    radius_mm: 750.0,
                },
            ),
            (
                "A-Anno",
                crate::views::universal_canvas::CanvasShapeKind::Dimension {
                    start_mm: [0.0, -500.0],
                    end_mm: [6000.0, -500.0],
                },
            ),
            (
                "A-Anno",
                crate::views::universal_canvas::CanvasShapeKind::Callout {
                    pos_mm: [1200.0, 1800.0],
                    text: "GRID A-1".to_string(),
                },
            ),
            (
                "0-Sketch",
                crate::views::universal_canvas::CanvasShapeKind::Freehand {
                    points_mm: vec![[100.0, 100.0], [250.0, 320.0], [500.0, 280.0]],
                },
            ),
            (
                "A-HIDE",
                crate::views::universal_canvas::CanvasShapeKind::Line {
                    start_mm: [10.0, 10.0],
                    end_mm: [90.0, 90.0],
                },
            ),
        ];
        for (idx, (layer_id, kind)) in shapes.into_iter().enumerate() {
            canvas
                .entities
                .push(crate::views::universal_canvas::CanvasEntity {
                    id: idx + 1,
                    pillar_badge: "D".to_string(),
                    pillar_name: "Drafting".to_string(),
                    kind,
                    color_rgb: [255, 165, 0],
                    stroke_width: 2.0,
                    layer_id: layer_id.to_string(),
                });
        }
        if let Some(hide_layer) = canvas
            .visibility_graphics
            .cad_layers
            .iter_mut()
            .find(|l| l.id == "A-HIDE")
        {
            hide_layer.visible = false;
        }

        let exported_ifcx = canvas.export_drafting_ifcx(&build.bim_bus.project);
        assert!(exported_ifcx.contains(crate::core::ifcx::ns::EG_DRAFTING_SKETCH_2D));
        let parsed =
            crate::core::ifcx::IfcxDocument::parse(&exported_ifcx).expect("valid drafting IFCX");
        let extracted = parsed
            .extract_drafting_sketch_overlay()
            .expect("extracted drafting overlay");
        // Hidden A-HIDE entity is omitted on export, while all 6 visible entities survive.
        assert_eq!(extracted.entities.len(), 6);
        assert!(!extracted.entities.iter().any(|e| e.layer_id == "A-HIDE"));

        let mut restored = UniversalCanvasState::default();
        let (layer_cnt, ent_cnt) = restored.apply_ifcx_drafting_overlay(&extracted);
        assert_eq!(ent_cnt, 6);
        assert!(layer_cnt >= 6);
        assert!(restored.visibility_graphics.color_by_layer);
        assert_eq!(restored.visibility_graphics.active_cad_layer_id, "S-AXIS");
        assert!(restored.visibility_graphics.is_cad_layer_locked("S-AXIS"));
        assert!(!restored.visibility_graphics.is_cad_layer_visible("A-HIDE"));
        assert!(restored.entities.iter().any(|e| matches!(
            &e.kind,
            crate::views::universal_canvas::CanvasShapeKind::Callout { text, .. } if text == "GRID A-1"
        )));

        // 3. Responsive check across Desktop, Laptop, Tablet, and Mobile for Resting & Expanded Ribbon Row A spacing.
        let theme = theme_helper_for_test();
        for (win_w, win_h) in [
            (1440.0_f32, 900.0_f32),
            (1024.0, 768.0),
            (768.0, 900.0),
            (390.0, 844.0),
        ] {
            for pinned in [false, true] {
                let ctx = egui::Context::default();
                spatial.mobile_deck_pinned = pinned;
                spatial.close_focus_layer_return_to_ribbon();
                spatial.active_ribbon_tab = RibbonCategoryTab::Drafting;
                for _ in 0..3 {
                    let raw = egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(
                            egui::Pos2::ZERO,
                            Vec2::new(win_w, win_h),
                        )),
                        ..Default::default()
                    };
                    let mut out = ctx.run_ui(raw, |ui| {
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
                assert!(
                    spatial.hud_rects[0].right() <= win_w + 1.0,
                    "Dynamic Island overflowed @ {win_w}x{win_h} (pinned={pinned}): {:?}",
                    spatial.hud_rects[0]
                );
            }
        }
    }

    #[test]
    fn test_v0894_ifcx_multi_layer_stage_stack_delta_composition_and_responsive_ui() {
        // 1. Slash commands registration & execution
        for cmd in ["/ifcx-stack", "/delta-layer", "/flatten-ifcx", "/stage-delta-ifcx"] {
            assert!(
                SLASH_COMMANDS.iter().any(|s| s.cmd == cmd),
                "Missing slash command {cmd}"
            );
        }

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus =
            crate::core::BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        let mut ai = AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        let _ = spatial.execute_spatial_input(
            "/ifcx-stack",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(spatial.project_browser_drawer_open);
        assert_eq!(spatial.project_browser_tab, 2);
        assert_eq!(canvas.ifcx_stage_stack.layers.len(), 1);
        assert_eq!(canvas.ifcx_stage_stack.layers[0].id, "base_bim");

        let act_flat = spatial.execute_spatial_input(
            "/flatten-ifcx",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_flat.export_flattened_ifcx);

        let act_delta = spatial.execute_spatial_input(
            "/stage-delta-ifcx",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_delta.export_delta_ifcx);

        // 2. Non-destructive sparse delta capture, mute/solo/reorder/opacity/lock, and apply-stack rollback
        let col_id = build.bim_bus.project.columns[0].id;
        let orig_w = build.bim_bus.project.columns[0].width_mm;
        let resized_w = orig_w + 150.0;
        build.bim_bus.project.columns[0].width_mm = resized_w;

        let (delta_id, changed_nodes) =
            canvas.capture_ifcx_delta_layer(&build.bim_bus.project, Some("Column Retrofit Delta"));
        assert!(changed_nodes > 0, "Expected non-empty sparse delta");
        assert!(
            changed_nodes < canvas.ifcx_stage_stack.layers[0].node_count(),
            "Sparse delta ({changed_nodes}) must have fewer nodes than full base ({})",
            canvas.ifcx_stage_stack.layers[0].node_count()
        );
        assert_eq!(canvas.ifcx_stage_stack.layers.len(), 2);

        // Capture a 2D drafting layer too
        let _eid = canvas.commit_parametric_2d_line(5.0, 0.0, "D", "Drafting");
        let (draft_id, ent_cnt) = canvas.capture_drafting_2d_stage_layer(Some("Grid Sketch"));
        assert_eq!(ent_cnt, 1);
        assert_eq!(canvas.ifcx_stage_stack.layers.len(), 3);

        // Solo / Mute / Reorder / Opacity / Lock checks
        assert!(canvas.ifcx_stage_stack.solo_layer(&delta_id));
        assert_eq!(canvas.ifcx_stage_stack.active_layer_count(), 1);
        assert!(canvas.ifcx_stage_stack.solo_layer(&delta_id)); // toggles back to unmuted all
        assert_eq!(canvas.ifcx_stage_stack.active_layer_count(), 3);

        assert!(canvas.ifcx_stage_stack.move_layer_up(&delta_id));
        assert_eq!(canvas.ifcx_stage_stack.layers[2].id, delta_id);
        assert!(canvas.ifcx_stage_stack.move_layer_down(&delta_id));
        assert_eq!(canvas.ifcx_stage_stack.layers[1].id, delta_id);

        assert_eq!(
            canvas.ifcx_stage_stack.cycle_ghost_opacity(&draft_id),
            Some(0.6)
        );
        assert_eq!(
            canvas.ifcx_stage_stack.cycle_ghost_opacity(&draft_id),
            Some(0.3)
        );
        assert!(canvas.ifcx_stage_stack.toggle_lock(&draft_id));
        assert!(!canvas.ifcx_stage_stack.remove_layer(&draft_id)); // locked layer protected

        // Mute delta -> apply composed stage -> reverts column width to base L0
        assert!(canvas.ifcx_stage_stack.toggle_mute(&delta_id));
        let msg_reverted = canvas
            .apply_composed_ifcx_stage_to_bim(&mut build.bim_bus)
            .expect("apply stage with muted delta");
        assert!(msg_reverted.contains("2/3 active layers"));
        let col_after_mute = build
            .bim_bus
            .project
            .columns
            .iter()
            .find(|c| c.id == col_id)
            .expect("column");
        assert!(
            (col_after_mute.width_mm - orig_w).abs() < 1e-6,
            "Expected base width {orig_w}, got {}",
            col_after_mute.width_mm
        );

        // Unmute delta -> apply composed stage -> restores delta L1 width
        assert!(canvas.ifcx_stage_stack.toggle_mute(&delta_id));
        let msg_applied = canvas
            .apply_composed_ifcx_stage_to_bim(&mut build.bim_bus)
            .expect("apply stage with active delta");
        assert!(msg_applied.contains("3/3 active layers"));
        let col_after_unmute = build
            .bim_bus
            .project
            .columns
            .iter()
            .find(|c| c.id == col_id)
            .expect("column");
        assert!(
            (col_after_unmute.width_mm - resized_w).abs() < 1e-6,
            "Expected delta width {resized_w}, got {}",
            col_after_unmute.width_mm
        );

        // Flattened & active delta exports + archive round-trip
        let flattened = canvas.export_flattened_stage_ifcx(&build.bim_bus.project);
        assert!(flattened.contains(crate::core::ifcx::ns::EG_LAYER_STACK));
        let flat_doc = crate::core::ifcx::IfcxDocument::parse(&flattened).expect("flattened IFCX");
        assert!(flat_doc
            .data
            .iter()
            .any(|n| n.path == "/earth/ifcx/layer_stack"));

        canvas.ifcx_stage_stack.active_layer_id = delta_id.clone();
        let delta_json = canvas.export_active_layer_delta_ifcx(&build.bim_bus.project);
        let delta_doc = crate::core::ifcx::IfcxDocument::parse(&delta_json).expect("delta IFCX");
        assert_eq!(delta_doc.data.len(), changed_nodes);

        let ws = crate::views::universal_canvas::WorkspaceCanvasSettings {
            theme_mode: crate::theme::ThemeMode::ProDark,
            canvas_height_ratio: 0.82,
            freeze_by_default: true,
            show_grid: true,
            snap_to_grid: true,
            grid_spacing_mm: 500.0,
            show_bim_base_layer: true,
            show_domain_overlay: true,
            sync_all_layers: true,
            show_floating_inspector: false,
            show_ai_copilot: false,
            unit_system: "SI".to_string(),
            design_standard: "SNI".to_string(),
            solver_threads: 4,
            enable_svd_guard: true,
            enable_anti_leakage: true,
        };
        let archive = canvas.build_unified_archive(&build.bim_bus.project, &members, &[], ws);
        let archive_json = archive.to_pretty_json().expect("archive json");
        let mut restored_canvas = UniversalCanvasState::default();
        let mut restored_bim = BimProject::empty();
        let mut restored_m = Vec::new();
        let mut restored_v = Vec::new();
        restored_canvas
            .apply_unified_archive(
                &archive_json,
                &mut restored_bim,
                &mut restored_m,
                &mut restored_v,
            )
            .expect("restore archive");
        assert_eq!(restored_canvas.ifcx_stage_stack.layers.len(), 3);

        // 3. Responsive check for Project Browser Tab 2 (IFCX Stack) across Desktop, Tablet, Mobile
        let theme = theme_helper_for_test();
        for (win_w, win_h) in [(1440.0_f32, 900.0_f32), (768.0, 900.0), (390.0, 844.0)] {
            spatial.open_project_browser_drawer(2);
            let ctx = egui::Context::default();
            for _ in 0..3 {
                let raw = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, win_h))),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(raw, |ui| {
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
            assert!(
                spatial.hud_rects[0].right() <= win_w + 1.0,
                "IFCX Stack overflowed @ {win_w}x{win_h}: {:?}",
                spatial.hud_rects[0]
            );
        }
    }

    #[test]
    fn test_v0895_ifcx_variant_sets_research_matrix_exports_and_responsive_ui() {
        // 1. Slash commands registration & dispatch
        for cmd in [
            "/variants",
            "/variant-suite",
            "/variant-capture",
            "/variant-ifcx",
            "/variant-csv",
            "/variant-latex",
        ] {
            assert!(
                SLASH_COMMANDS.iter().any(|s| s.cmd == cmd),
                "Missing slash command {cmd}"
            );
        }

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus =
            crate::core::BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        let mut ai = AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        let orig_col_w = build.bim_bus.project.columns[0].width_mm;

        let _ = spatial.execute_spatial_input(
            "/variant-suite",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(spatial.project_browser_drawer_open);
        assert_eq!(spatial.project_browser_tab, 2);
        assert_eq!(spatial.ifcx_stack_subtab, 1);
        assert_eq!(canvas.ifcx_variant_set.variants.len(), 5);

        // 2. Verify real deterministic physics metrics & sparse delta nodes
        for v in &canvas.ifcx_variant_set.variants {
            assert!(v.metrics.element_count > 0);
            assert!(v.metrics.min_eigengate > 0.0);
            assert!(v.metrics.fundamental_period_t1_s > 0.0);
            assert!(v.metrics.concrete_volume_m3 > 0.0);
            assert!(!v.metrics.cascade_verdict.is_empty());
            if v.id != "baseline" {
                assert!(
                    v.delta_node_count() > 0,
                    "Variant '{}' expected non-empty sparse delta",
                    v.id
                );
            }
        }

        // 3. 1-click 3D variant switching & rollback to baseline
        let cols_var_id = canvas
            .ifcx_variant_set
            .variants
            .iter()
            .find(|v| v.name.contains("Cols +100"))
            .expect("Cols +100mm variant")
            .id
            .clone();
        let sw_msg = canvas
            .switch_ifcx_variant(&cols_var_id, &mut build.bim_bus)
            .expect("switch variant");
        assert!(sw_msg.contains("Cols +100"));
        assert!((build.bim_bus.project.columns[0].width_mm - (orig_col_w + 100.0)).abs() < 1e-6);

        let _ = canvas
            .switch_ifcx_variant("baseline", &mut build.bim_bus)
            .expect("switch back to baseline");
        assert!((build.bim_bus.project.columns[0].width_mm - orig_col_w).abs() < 1e-6);

        // 4. Single-file multi-variant .ifcx round-trip + CSV & LaTeX research exports
        let act_ifcx = spatial.execute_spatial_input(
            "/variant-ifcx",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_ifcx.export_variant_set_ifcx);
        let act_csv = spatial.execute_spatial_input(
            "/variant-csv",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_csv.export_variant_csv);
        let act_tex = spatial.execute_spatial_input(
            "/variant-latex",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_tex.export_variant_latex);

        let variant_ifcx = canvas.export_variant_set_ifcx(&build.bim_bus.project);
        assert!(variant_ifcx.contains(crate::core::ifcx::ns::EG_VARIANT_SET));
        let parsed = crate::core::ifcx::IfcxDocument::parse(&variant_ifcx).expect("variant IFCX");
        let extracted = parsed.extract_variant_set().expect("extracted variant set");
        assert_eq!(extracted.variants.len(), 5);

        let csv = canvas.export_variant_set_csv(&build.bim_bus.project);
        assert!(csv.starts_with("variant_id,name,elements,min_eigengate"));
        assert_eq!(csv.lines().count(), 6);

        let tex = canvas.export_variant_set_latex(&build.bim_bus.project);
        assert!(tex.contains("\\begin{table}"));
        assert!(tex.contains("\\toprule"));
        assert!(tex.contains("\\bottomrule"));

        // 5. .eigen.json archive persistence
        let ws = crate::views::universal_canvas::WorkspaceCanvasSettings {
            theme_mode: crate::theme::ThemeMode::ProDark,
            canvas_height_ratio: 0.82,
            freeze_by_default: true,
            show_grid: true,
            snap_to_grid: true,
            grid_spacing_mm: 500.0,
            show_bim_base_layer: true,
            show_domain_overlay: true,
            sync_all_layers: true,
            show_floating_inspector: false,
            show_ai_copilot: false,
            unit_system: "SI".to_string(),
            design_standard: "SNI".to_string(),
            solver_threads: 4,
            enable_svd_guard: true,
            enable_anti_leakage: true,
        };
        let archive = canvas.build_unified_archive(&build.bim_bus.project, &members, &[], ws);
        let archive_json = archive.to_pretty_json().expect("archive json");
        let mut restored_canvas = UniversalCanvasState::default();
        let mut restored_bim = BimProject::empty();
        let mut restored_m = Vec::new();
        let mut restored_v = Vec::new();
        restored_canvas
            .apply_unified_archive(
                &archive_json,
                &mut restored_bim,
                &mut restored_m,
                &mut restored_v,
            )
            .expect("restore archive");
        assert_eq!(restored_canvas.ifcx_variant_set.variants.len(), 5);

        // 6. Responsive check for Project Browser Tab 2 -> Variant Sets across Desktop, Tablet, Mobile
        let theme = theme_helper_for_test();
        for (win_w, win_h) in [(1440.0_f32, 900.0_f32), (768.0, 900.0), (390.0, 844.0)] {
            spatial.ifcx_stack_subtab = 1;
            spatial.open_project_browser_drawer(2);
            let ctx = egui::Context::default();
            for _ in 0..3 {
                let raw = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, win_h))),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(raw, |ui| {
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
            assert!(
                spatial.hud_rects[0].right() <= win_w + 1.0,
                "Variant Sets overflowed @ {win_w}x{win_h}: {:?}",
                spatial.hud_rects[0]
            );
        }
    }

    #[test]
    fn test_v0896_retrofit_delta_validation_and_unified_export_ribbon_tab() {
        // 1. Export tab sits right beside Industrialization & slash commands dispatch cleanly
        let all_tabs = RibbonCategoryTab::ALL;
        assert_eq!(all_tabs.len(), 11);
        assert_eq!(all_tabs[9], RibbonCategoryTab::Industrialization);
        assert_eq!(all_tabs[10], RibbonCategoryTab::Export);
        assert!(SLASH_COMMANDS.iter().any(|s| s.cmd == "/apply-retrofit"));
        assert!(SLASH_COMMANDS.iter().any(|s| s.cmd == "/export-tab"));

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus =
            crate::core::BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        let mut ai = AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        let _ = spatial.execute_spatial_input(
            "/export-tab",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(spatial.active_ribbon_tab, RibbonCategoryTab::Export);

        // 2. /apply-retrofit dispatches candidate action & opens EigenFlow Studio Tab 2
        let act_ret = spatial.execute_spatial_input(
            "/apply-retrofit",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_ret.apply_eigengate_retrofit_candidate.is_some());
        assert!(spatial.eigenflow_drawer_open);
        assert_eq!(spatial.eigenflow_drawer_tab, 2);

        // 3. Apply Retrofit Candidate as non-destructive Delta .ifcx + Before/After validation
        let (mid, _strat) = act_ret
            .apply_eigengate_retrofit_candidate
            .expect("candidate");
        let orig_col_w = build.bim_bus.project.columns[0].width_mm;
        let val = canvas.apply_eigengate_retrofit_as_delta_ifcx(
            &mut build.bim_bus,
            mid,
            crate::core::RetrofitStrategyKind::SectionUpgrade50Pct,
        );
        assert!(val.before_min_eigengate > 0.0);
        assert!(val.after_min_eigengate > 0.0);
        assert!(val.delta_node_count > 0);
        assert!(!val.before_cascade_verdict.is_empty());
        assert!(!val.after_cascade_verdict.is_empty());
        assert!(canvas.last_retrofit_delta_validation.is_some());
        assert!(canvas
            .ifcx_stage_stack
            .layers
            .iter()
            .any(|l| l.id == val.delta_layer_id
                && l.kind == crate::core::ifcx::IfcxStageLayerKind::EngineeringOverlay));
        assert!(canvas
            .ifcx_variant_set
            .variants
            .iter()
            .any(|v| v.id == val.variant_id));

        // Muting the Retrofit Delta layer and applying stage reverts to baseline dimensions cleanly
        assert!(canvas.ifcx_stage_stack.toggle_mute(&val.delta_layer_id));
        let _ = canvas
            .apply_composed_ifcx_stage_to_bim(&mut build.bim_bus)
            .expect("apply stage after muting retrofit delta");
        assert!(
            (build.bim_bus.project.columns[0].width_mm - orig_col_w).abs() < 1e-6,
            "Muting retrofit delta should restore baseline column width {orig_col_w}, got {}",
            build.bim_bus.project.columns[0].width_mm
        );

        // 4. Responsive zero-overflow check for Export Ribbon tab & EigenFlow Retrofit Studio
        let theme = theme_helper_for_test();
        for (win_w, win_h) in [(1440.0_f32, 900.0_f32), (768.0, 900.0), (390.0, 844.0)] {
            // Export Ribbon tab
            spatial.close_focus_layer_return_to_ribbon();
            spatial.active_ribbon_tab = RibbonCategoryTab::Export;
            spatial.mobile_deck_pinned = true;
            let ctx1 = egui::Context::default();
            for _ in 0..3 {
                let raw = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, win_h))),
                    ..Default::default()
                };
                let mut out = ctx1.run_ui(raw, |ui| {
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
            assert!(
                spatial.hud_rects[0].right() <= win_w + 1.0,
                "Export Ribbon overflowed @ {win_w}x{win_h}: {:?}",
                spatial.hud_rects[0]
            );

            // EigenFlow Cascade & Retrofit Studio Tab 2 with Validation Scorecard
            spatial.open_eigenflow_drawer(2);
            let ctx2 = egui::Context::default();
            for _ in 0..3 {
                let raw = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, win_h))),
                    ..Default::default()
                };
                let mut out = ctx2.run_ui(raw, |ui| {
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
            assert!(
                spatial.hud_rects[0].right() <= win_w + 1.0,
                "EigenFlow Retrofit Studio overflowed @ {win_w}x{win_h}: {:?}",
                spatial.hud_rects[0]
            );
        }
    }

    #[test]
    fn test_v0897_parametric_experiment_sweep_ifcx_exports_and_responsive_ui() {
        // 1. Slash commands registration
        for cmd in [
            "/sweep",
            "/sweep-ifcx",
            "/sweep-csv",
            "/sweep-latex",
            "/sweep-svg",
        ] {
            assert!(
                SLASH_COMMANDS.iter().any(|s| s.cmd == cmd),
                "Missing slash command {cmd}"
            );
        }

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus =
            crate::core::BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        let mut ai = AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        // 2. 3-step ColumnSizeScale sweep via /sweep
        canvas.experiment_sweep_config = crate::core::ExperimentSweepConfig {
            parameter: crate::core::ExperimentSweepParameter::ColumnSizeScale,
            start_value: 0.85,
            end_value: 1.25,
            steps: 3,
        };
        let _ = spatial.execute_spatial_input(
            "/sweep",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(spatial.project_browser_drawer_open);
        assert_eq!(spatial.project_browser_tab, 2);
        assert_eq!(spatial.ifcx_stack_subtab, 2);

        let rep = canvas
            .last_experiment_sweep
            .as_ref()
            .expect("cached sweep report")
            .clone();
        assert_eq!(rep.points.len(), 3);
        assert!(rep.points[0].metrics.concrete_volume_m3 < rep.points[2].metrics.concrete_volume_m3);
        for pt in &rep.points {
            assert!(pt.metrics.min_eigengate > 0.0);
            assert!(pt.metrics.fundamental_period_t1_s > 0.0);
        }
        assert!(rep.best_eigengate_idx < 3);
        assert!(rep.lowest_carbon_idx < 3);

        // 3. 3-step DamageRetentionLambda sweep
        canvas.experiment_sweep_config = crate::core::ExperimentSweepConfig {
            parameter: crate::core::ExperimentSweepParameter::DamageRetentionLambda,
            start_value: 0.0,
            end_value: 0.80,
            steps: 3,
        };
        let lam_rep = canvas.run_experiment_sweep(&build.bim_bus.project);
        assert_eq!(lam_rep.points.len(), 3);

        // 4. IFCX round-trip + CSV + LaTeX + Pure-Vector SVG Chart
        let act_ifcx = spatial.execute_spatial_input(
            "/sweep-ifcx",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_ifcx.export_sweep_ifcx);
        assert!(
            spatial
                .execute_spatial_input(
                    "/sweep-csv",
                    &mut canvas,
                    &mut build,
                    &mut ai,
                    &members,
                    &projects,
                    &mut db_components
                )
                .export_sweep_csv
        );
        assert!(
            spatial
                .execute_spatial_input(
                    "/sweep-latex",
                    &mut canvas,
                    &mut build,
                    &mut ai,
                    &members,
                    &projects,
                    &mut db_components
                )
                .export_sweep_latex
        );
        assert!(
            spatial
                .execute_spatial_input(
                    "/sweep-svg",
                    &mut canvas,
                    &mut build,
                    &mut ai,
                    &members,
                    &projects,
                    &mut db_components
                )
                .export_sweep_svg
        );

        let sweep_ifcx = canvas.export_experiment_sweep_ifcx(&build.bim_bus.project);
        assert!(sweep_ifcx.contains(crate::core::ifcx::ns::EG_EXPERIMENT_SWEEP));
        let parsed = crate::core::ifcx::IfcxDocument::parse(&sweep_ifcx).expect("sweep IFCX");
        let extracted = parsed.extract_experiment_sweep().expect("extracted sweep");
        assert_eq!(extracted.points.len(), 3);

        let csv = canvas.export_experiment_sweep_csv(&build.bim_bus.project);
        assert!(csv.starts_with("step,parameter,value,unit,min_eigengate"));
        assert_eq!(csv.lines().count(), 4);

        let tex = canvas.export_experiment_sweep_latex(&build.bim_bus.project);
        assert!(tex.contains("\\begin{table}"));
        assert!(tex.contains("\\toprule"));
        assert!(tex.contains("\\bottomrule"));

        let svg = canvas.export_experiment_sweep_svg(&build.bim_bus.project);
        assert!(svg.contains("<svg"));
        assert!(svg.contains("<polyline"));
        assert!(!svg.contains("<image"));
        assert!(svg.contains("SHA-256:"));

        // 5. Responsive check for Sweep Sub-Tab & Export Ribbon Tab across Desktop, Tablet, Mobile
        let theme = theme_helper_for_test();
        for (win_w, win_h) in [(1440.0_f32, 900.0_f32), (768.0, 900.0), (390.0, 844.0)] {
            spatial.ifcx_stack_subtab = 2;
            spatial.open_project_browser_drawer(2);
            let ctx = egui::Context::default();
            for _ in 0..3 {
                let raw = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, win_h))),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(raw, |ui| {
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
            assert!(
                spatial.hud_rects[0].right() <= win_w + 1.0,
                "Sweep Sub-Tab overflowed @ {win_w}x{win_h}: {:?}",
                spatial.hud_rects[0]
            );
        }
    }

    #[test]
    fn test_v0898_webllm_qwen35_bridge_and_settings_consolidation() {
        use crate::core::web_bridge::{
            WebLlmChatReply, WebLlmConfigPrefs, parse_webllm_geobim_tool_calls,
            webllm_load_prefs_at, webllm_save_prefs_at,
        };

        // 1. AgentModelChoice cycle & exclusivity with Gemini Cloud
        let mut spatial = SpatialWorkspaceState::default();
        assert_eq!(spatial.agent_model, AgentModelChoice::EigenAiProFem);
        assert_eq!(spatial.agent_model.next(), AgentModelChoice::Gemini25Flash);
        assert_eq!(
            AgentModelChoice::Gemini25Flash.next(),
            AgentModelChoice::Gemini25Pro
        );
        assert_eq!(AgentModelChoice::Gemini25Pro.next(), AgentModelChoice::WebLlmLocal);
        assert_eq!(
            AgentModelChoice::WebLlmLocal.next(),
            AgentModelChoice::EigenAiProFem
        );

        spatial.gemini_api_key_draft = "AIzaTestKeyForUnitCheck".to_string();
        spatial.agent_model = AgentModelChoice::WebLlmLocal;
        assert!(spatial.is_webllm_armed());
        assert!(!spatial.is_live_gemini_armed());
        assert_eq!(spatial.active_model_display_label(), "EigenThink (Qwen 3.5 4B)");
        spatial.webllm_custom_model_url =
            "https://models.eigengraph.net/eigenthink-4b/".to_string();
        assert_eq!(spatial.active_model_display_label(), "EigenThink (Qwen 3.5 4B)");

        // 2. Qwen 3.5 <tool_call> and JSON envelope parsing
        let qwen_raw = "Checking model state.\n<tool_call>{\"name\":\"inspect_model\",\"arguments\":{}}</tool_call>";
        let (prose, calls) = parse_webllm_geobim_tool_calls(qwen_raw);
        assert_eq!(prose, "Checking model state.");
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].name, "inspect_model");

        let fenced_raw = "```json\n{\"tool_calls\":[{\"name\":\"run_structural_audit\",\"args\":{\"max_elements\":12}}],\"reply\":\"Running audit\"}\n```";
        let (reply_txt, fenced_calls) = parse_webllm_geobim_tool_calls(fenced_raw);
        assert_eq!(reply_txt, "Running audit");
        assert_eq!(fenced_calls.len(), 1);
        assert_eq!(fenced_calls[0].name, "run_structural_audit");

        let plain_raw = "Concrete columns should follow SNI 2847 confinement spacing.";
        let (plain_txt, plain_calls) = parse_webllm_geobim_tool_calls(plain_raw);
        assert_eq!(plain_txt, plain_raw);
        assert!(plain_calls.is_empty());

        // 3. Device-local WebLLM prefs persistence round-trip
        let tmp_dir = std::env::temp_dir().join("eigengraph_test_v0898_webllm");
        let _ = std::fs::create_dir_all(&tmp_dir);
        let prefs_path = tmp_dir.join("webllm_prefs.json");
        let saved_prefs = WebLlmConfigPrefs {
            model_id: "Qwen3.5-4B-q4f16_1-MLC".to_string(),
            custom_model_url: "https://huggingface.co/test/Qwen3.5-4B-GeoBIM/resolve/main/".to_string(),
            custom_model_lib_url: "https://huggingface.co/test/qwen35.wasm".to_string(),
            use_json_tool_router: true,
            workspace_profile_key: Some("core".to_string()),
            launchpad_dismissed: false,
            gpu_quality_tier_key: Some("balanced".to_string()),
            title_block_json: None,
        };
        webllm_save_prefs_at(&prefs_path, &saved_prefs);
        let loaded_prefs = webllm_load_prefs_at(&prefs_path);
        assert_eq!(loaded_prefs, saved_prefs);
        let _ = std::fs::remove_dir_all(&tmp_dir);

        // 4. Deterministic tool routing from WebLLM reply (`handle_webllm_reply`)
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let _ = build.bim_bus.execute_natural_language("portal 2x1 @6m 1floors");
        let mut ai = AiAssistantView::default();
        let members = vec![StructuralMember::default()];
        let projects = Vec::new();
        let mut db_components = Vec::new();

        spatial.webllm_tool_loop_depth = 3; // avoid re-dispatch on native stub so deterministic summary renders directly
        let _ = spatial.handle_webllm_reply(
            WebLlmChatReply {
                request_id: 99,
                model: "Qwen3.5-2B-q4f16_1-MLC".to_string(),
                ok: true,
                text: "<tool_call>{\"name\":\"inspect_model\",\"arguments\":{}}</tool_call>".to_string(),
                error: None,
            },
            &mut canvas,
            &mut build,
            &mut ai,
        );
        let last_msg = ai.chat_history.last().expect("chat reply").message.clone();
        assert!(last_msg.contains("inspect_model"), "expected deterministic tool summary in: {last_msg}");

        // Slash command switches
        let _ = spatial.execute_spatial_input(
            "/model webllm",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(spatial.agent_model, AgentModelChoice::WebLlmLocal);

        let webllm_act = spatial.execute_spatial_input(
            "/webllm",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(webllm_act.open_settings);

        // 5. Consolidated SettingsView UI renders cleanly across Desktop (1280px) & Mobile (390px)
        let mut settings = crate::views::SettingsView::default();
        settings.agent_model = AgentModelChoice::WebLlmLocal;
        settings.agent_mode = AgentExecutionMode::Planning;
        settings.webllm_custom_model_url = saved_prefs.custom_model_url.clone();
        let mut theme = theme_helper_for_test();
        let mut ai_visible = true;
        let mut registry = crate::features::FeatureRegistry::default();
        let mut pillar = crate::models::NavigationPillar::GeometryAssembly;

        for (win_w, win_h) in [(1280.0_f32, 840.0_f32), (390.0, 844.0)] {
            let ctx = egui::Context::default();
            for _ in 0..3 {
                let raw = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, win_h))),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(raw, |ui| {
                    let _ = settings.show(
                        ui,
                        &mut theme,
                        &mut canvas,
                        &mut ai_visible,
                        &build.bim_bus.project,
                        &members,
                        &[],
                        &mut registry,
                        &mut pillar,
                    );
                });
                out.textures_delta.clear();
            }

            // Expanded Dynamic Island Ribbon renders with AI icons moved out to Settings
            let mut sp = SpatialWorkspaceState::default();
            sp.command_bar_expanded = true;
            for _ in 0..3 {
                let raw = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, win_h))),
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
            assert!(sp.hud_rects[0].right() <= win_w + 1.0);
        }
    }

    #[test]
    fn test_v0899_ifcxql_research_tools_20_to_23_and_low_profile_horizontal_island() {
        use crate::core::agent_tools::{
            execute_headless_tool, gemini_function_declarations, registered_tool_names,
            GeminiToolCall, ToolResearchCommand,
        };
        use crate::core::ifcx::{parse_ifcxql_expression, IfcxDocument};
        use crate::core::lifecycle_ops::SiteEnvironmentalCoupling;
        use crate::core::web_bridge::WebLlmChatReply;

        // 1. Registered tools (32 total including autonomous pipeline & Update 2/10 compositional primitives)
        let tool_names = registered_tool_names();
        assert_eq!(tool_names.len(), 42);
        for req in [
            "query_ifcx_graph",
            "manage_ifcx_stack",
            "manage_ifcx_variants",
            "run_parametric_sweep",
            "create_building",
            "design_detailed_building",
            "run_autonomous_engineering_pipeline",
            "draw_bim_element",
            "modify_bim_element",
            "transform_building",
            "run_eigen_fusion_loop",
            "batch_bim_commands",
            "run_what_if_branch",
        ] {
            assert!(tool_names.contains(&req), "missing tool {req}");
        }
        let decls = gemini_function_declarations();
        assert_eq!(
            decls[0]["functionDeclarations"]
                .as_array()
                .map(|a| a.len())
                .unwrap_or(0),
            42
        );

        // 2. IFCXQL parser + deterministic query_graph + SHA-256 provenance + CSV
        let mut bus = crate::core::BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        let doc = IfcxDocument::from_bim_project(&bus.project, None, 0.0, None, None, None);
        let col_filter = parse_ifcxql_expression("class:IfcColumn has:eigengraph limit:20");
        assert_eq!(col_filter.class_filter.as_deref(), Some("IfcColumn"));
        assert_eq!(col_filter.has_namespace.as_deref(), Some("eigengraph"));
        assert_eq!(col_filter.limit, 20);
        let col_res = doc.query_graph(&col_filter, "class:IfcColumn has:eigengraph limit:20");
        assert_eq!(col_res.document_sha256_prefix.len(), 16);
        assert!(col_res.matched_count > 0, "expected columns in sample BIM");
        assert!(col_res.hits.iter().all(|h| h.ifc_class == "IfcColumn"));
        let csv = col_res.to_csv();
        assert!(csv.starts_with("path,ifc_class,name,storey,dcr_ratio,eigengate_ari,namespaces"));

        // 3. Direct headless execution of Tools #20..#23
        let site = SiteEnvironmentalCoupling::default();
        let q_out = execute_headless_tool(
            &GeminiToolCall {
                name: "query_ifcx_graph".to_string(),
                args: serde_json::json!({ "expression": "class:IfcBeam", "limit": 10 }),
            },
            &mut bus,
            &site,
            (-6.2088, 106.8456),
            0,
            false,
        );
        assert!(q_out.ok);
        assert!(matches!(
            q_out.research_command,
            Some(ToolResearchCommand::QueryIfcxGraph { .. })
        ));
        assert!(q_out.result_json["matched_count"].as_u64().unwrap_or(0) > 0);

        let sw_out = execute_headless_tool(
            &GeminiToolCall {
                name: "run_parametric_sweep".to_string(),
                args: serde_json::json!({
                    "parameter": "column_scale",
                    "start_value": 0.9,
                    "end_value": 1.2,
                    "steps": 3,
                    "apply_top_retrofit": false
                }),
            },
            &mut bus,
            &site,
            (-6.2088, 106.8456),
            0,
            false,
        );
        assert!(sw_out.ok);
        assert_eq!(sw_out.result_json["points"].as_array().map(|a| a.len()), Some(3));

        // 4. WebLLM Qwen 3.5 -> Tool #20 & #23 routing + /ifcxql slash command
        let mut spatial = SpatialWorkspaceState::default();
        assert!(!spatial.island_height_expanded);
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus =
            crate::core::BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        let mut ai = AiAssistantView::default();
        let members = vec![StructuralMember::default()];
        let projects = Vec::new();
        let mut db_components = Vec::new();

        spatial.webllm_tool_loop_depth = 3;
        let _ = spatial.handle_webllm_reply(
            WebLlmChatReply {
                request_id: 404,
                model: "Qwen3.5-2B-q4f16_1-MLC".to_string(),
                ok: true,
                text: "<tool_call>{\"name\":\"query_ifcx_graph\",\"arguments\":{\"expression\":\"class:IfcColumn\"}}</tool_call>\n<tool_call>{\"name\":\"run_parametric_sweep\",\"arguments\":{\"parameter\":\"column_scale\",\"steps\":3}}</tool_call>".to_string(),
                error: None,
            },
            &mut canvas,
            &mut build,
            &mut ai,
        );
        assert!(spatial.last_ifcxql_result.is_some());
        assert!(canvas.last_experiment_sweep.is_some());

        let _ = spatial.execute_spatial_input(
            "/ifcxql class:IfcColumn",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(spatial.ifcx_stack_subtab, 3);
        assert!(spatial.project_browser_drawer_open);

        // 5. Low-Profile Horizontal-Slide Dynamic Island Guardrail (<= 360px tall, 0 horizontal overflow)
        canvas.generate_research_variant_suite(&build.bim_bus.project);
        let _ = canvas.run_experiment_sweep(&build.bim_bus.project);
        let theme = theme_helper_for_test();
        for (win_w, win_h) in [(1440.0_f32, 900.0_f32), (768.0, 900.0), (390.0, 844.0)] {
            // (a) IFCXQL / Variant Sets / Sweep inside Project Browser
            for subtab in [0usize, 1, 2, 3] {
                let mut sp = SpatialWorkspaceState::default();
                sp.ifcx_stack_subtab = subtab;
                sp.last_ifcxql_result = spatial.last_ifcxql_result.clone();
                sp.open_project_browser_drawer(2);
                let ctx = egui::Context::default();
                for _ in 0..3 {
                    let raw = egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, win_h))),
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
                    r.height() <= 360.0 && r.right() <= win_w + 1.0,
                    "IFCX subtab {subtab} @ {win_w}x{win_h} violated low-profile/overflow: {r:?}"
                );
            }

            // (b) Horizontal-slide Slash Palette (/) & Context Picker (@)
            for mode_is_slash in [true, false] {
                let mut sp = SpatialWorkspaceState::default();
                if mode_is_slash {
                    sp.command_input = "/".to_string();
                } else {
                    sp.toggle_exclusive_drawer("context");
                }
                let ctx = egui::Context::default();
                for _ in 0..3 {
                    let raw = egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, win_h))),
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
                    r.height() <= 360.0 && r.right() <= win_w + 1.0,
                    "Overlay (slash={mode_is_slash}) @ {win_w}x{win_h} violated low-profile/overflow: {r:?}"
                );
            }
        }
    }

    #[test]
    fn test_v0901_eigenthink_9b_single_model_streaming_think_strip_and_settings() {
        use crate::core::web_bridge::{
            EIGENTHINK_DISPLAY_NAME, EIGENTHINK_FALLBACK_F32_MODEL_ID, EIGENTHINK_HF_MODEL_URL,
            EIGENTHINK_MODEL_ID, WEBLLM_PRESETS, parse_webllm_geobim_tool_calls,
            strip_qwen_think_blocks,
        };
        use crate::views::settings::SHOW_EXTERNAL_API_SETTINGS;

        // 1. Single built-in EigenThink Qwen 3.5 4B prebuilt constants & hidden external API flag
        assert!(!SHOW_EXTERNAL_API_SETTINGS);
        assert_eq!(EIGENTHINK_MODEL_ID, "Qwen3.5-4B-q4f16_1-MLC");
        assert_eq!(EIGENTHINK_FALLBACK_F32_MODEL_ID, "Qwen3.5-4B-q4f32_1-MLC");
        assert!(EIGENTHINK_HF_MODEL_URL.is_empty());
        assert_eq!(WEBLLM_PRESETS.len(), 1);
        assert_eq!(WEBLLM_PRESETS[0].model_id, EIGENTHINK_MODEL_ID);
        assert_eq!(WEBLLM_PRESETS[0].label, EIGENTHINK_DISPLAY_NAME);
        assert_eq!(AgentModelChoice::WebLlmLocal.short_label(), "EigenThink 4B");

        // 2. <think>...</think> stripping (closed, unclosed streaming, and combined with <tool_call> + trailing comma)
        let (vis1, th1) = strip_qwen_think_blocks(
            "<think>Evaluating SNI 2847 flexure ratio...</think>\nBeam B1 passes with DCR = 0.71.",
        );
        assert_eq!(vis1, "Beam B1 passes with DCR = 0.71.");
        assert_eq!(th1.as_deref(), Some("Evaluating SNI 2847 flexure ratio..."));

        let (vis2, th2) = strip_qwen_think_blocks(
            "Checking beam capacity...\n<think>unfinished streaming thought",
        );
        assert_eq!(vis2, "Checking beam capacity...");
        assert_eq!(th2.as_deref(), Some("unfinished streaming thought"));

        let raw_tool = "<think>Need to resize column 1 first.</think><tool_call>{\"name\":\"resize_column\",\"arguments\":{\"column_id\":1,\"width_mm\":500,\"depth_mm\":500,}}</tool_call>";
        let (prose, calls) = parse_webllm_geobim_tool_calls(raw_tool);
        assert!(prose.is_empty());
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].name, "resize_column");
        assert_eq!(calls[0].args["width_mm"], 500);

        // 3. /eigenthink & /model eigenthink slash commands + graceful native non-WebGPU fallback
        let mut spatial = SpatialWorkspaceState::default();
        assert_eq!(spatial.webllm_model_id, EIGENTHINK_MODEL_ID);
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let mut ai = AiAssistantView::default();
        let members = vec![StructuralMember::default()];
        let projects = Vec::new();
        let mut db_components = Vec::new();

        let _ = spatial.execute_spatial_input(
            "/model eigenthink",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(spatial.agent_model, AgentModelChoice::WebLlmLocal);
        assert_eq!(spatial.active_model_display_label(), "EigenThink (Qwen 3.5 4B)");
        let sys_prompt =
            spatial.build_webllm_geobim_system_prompt(&canvas, &build.bim_bus.project, &members);
        assert!(sys_prompt.contains("EigenThink (Qwen 3.5 4B)"));
        assert!(sys_prompt.contains("run_structural_audit"));

        let et_act = spatial.execute_spatial_input(
            "/eigenthink",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(et_act.open_settings);

        // Sending a prompt on native/non-WebGPU falls through to EigenAI Pro deterministic solver cleanly
        let before_msgs = ai.chat_history.len();
        let _ = spatial.execute_spatial_input(
            "audit model",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(ai.chat_history.len() > before_msgs);
        assert!(
            spatial
                .recent_trace_chips
                .iter()
                .any(|c| c.label.contains("EigenAI Pro")),
            "expected graceful fallback trace"
        );

        // 4. Simplified SettingsView + Dynamic Island pending/streaming render across Desktop, Tablet & Mobile
        let mut settings = crate::views::SettingsView::default();
        let mut theme = theme_helper_for_test();
        let mut ai_visible = true;
        let mut registry = crate::features::FeatureRegistry::default();
        let mut pillar = crate::models::NavigationPillar::GeometryAssembly;

        for (win_w, win_h) in [(1280.0_f32, 840.0_f32), (820.0, 900.0), (390.0, 844.0)] {
            let ctx = egui::Context::default();
            for _ in 0..3 {
                let raw = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, win_h))),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(raw, |ui| {
                    let _ = settings.show(
                        ui,
                        &mut theme,
                        &mut canvas,
                        &mut ai_visible,
                        &build.bim_bus.project,
                        &members,
                        &[],
                        &mut registry,
                        &mut pillar,
                    );
                });
                out.textures_delta.clear();
            }

            let mut sp = SpatialWorkspaceState::default();
            sp.agent_model = AgentModelChoice::WebLlmLocal;
            sp.command_bar_expanded = true;
            sp.webllm_pending_prompt = Some((
                "sys".to_string(),
                vec![serde_json::json!({"role": "user", "content": "audit"})],
            ));
            sp.webllm_inflight_req_id = Some(42);
            for _ in 0..3 {
                let raw = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, win_h))),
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
            assert!(
                sp.hud_rects[0].right() <= win_w + 1.0,
                "EigenThink Dynamic Island overflowed @ {win_w}x{win_h}: {:?}",
                sp.hud_rects[0]
            );
        }
    }

    #[test]
    fn test_v0905_real_world_earth_streamer_dem_osm_and_ui() {
        use crate::core::gis::{
            build_real_world_bundle_from_payloads, build_real_world_ifcx_node,
            parse_nominatim_geocode_json, parse_open_meteo_elevation_to_tin,
            parse_overpass_osm_to_geobim, parse_raw_lat_lon, search_offline_city_catalog,
            NS_EG_REAL_WORLD_SITE,
        };

        // 1. Raw coordinate parsing, offline catalog & Nominatim JSON
        assert_eq!(parse_raw_lat_lon("-6.9175, 107.6191"), Some((-6.9175, 107.6191)));
        assert_eq!(parse_raw_lat_lon("99.0, 107.0"), None);
        let offline = search_offline_city_catalog("Bandung");
        assert!(!offline.is_empty());
        assert_eq!(offline[0].display_name, "Bandung");

        let nom_json = r#"[{"display_name":"Jalan Ir. H. Juanda, Bandung","lat":"-6.8901","lon":"107.6132","type":"road"}]"#;
        let nom_hits = parse_nominatim_geocode_json(nom_json).unwrap();
        assert_eq!(nom_hits.len(), 1);
        assert!((nom_hits[0].lat - (-6.8901)).abs() < 1e-4);

        // 2. Open-Meteo 5x5 elevation grid -> watertight TinSurfaceMesh
        let elevs: Vec<f32> = (0..25).map(|i| 700.0 + (i as f32) * 0.8).collect();
        let elev_json = serde_json::json!({ "elevation": elevs }).to_string();
        let tin = parse_open_meteo_elevation_to_tin(&elev_json, -6.9175, 107.6191, 200.0, 5).unwrap();
        assert_eq!(tin.points.len(), 25);
        assert_eq!(tin.triangles.len(), 32); // (5-1)*(5-1)*2
        assert!((tin.min_elevation - 700.0).abs() < 1e-3);
        assert!((tin.max_elevation - 719.2).abs() < 1e-2);

        // 3. Overpass OSM out geom -> buildings (IfcxSpatialZone), roads (IfcRoad), waterways
        let osm_json = serde_json::json!({
            "elements": [
                {
                    "type": "way",
                    "id": 1001,
                    "tags": { "building": "commercial", "name": "Dago Tower", "building:levels": "6" },
                    "geometry": [
                        { "lat": -6.9175, "lon": 107.6191 },
                        { "lat": -6.9175, "lon": 107.6193 },
                        { "lat": -6.9177, "lon": 107.6193 },
                        { "lat": -6.9177, "lon": 107.6191 },
                        { "lat": -6.9175, "lon": 107.6191 }
                    ]
                },
                {
                    "type": "way",
                    "id": 1002,
                    "tags": { "highway": "primary", "name": "Jl. Dago" },
                    "geometry": [
                        { "lat": -6.9180, "lon": 107.6185 },
                        { "lat": -6.9170, "lon": 107.6195 }
                    ]
                },
                {
                    "type": "way",
                    "id": 1003,
                    "tags": { "waterway": "river", "name": "Cikapundung" },
                    "geometry": [
                        { "lat": -6.9182, "lon": 107.6180 },
                        { "lat": -6.9168, "lon": 107.6182 }
                    ]
                }
            ]
        })
        .to_string();
        let (uv, roads, zones) =
            parse_overpass_osm_to_geobim(&osm_json, -6.9175, 107.6191, Some(&tin)).unwrap();
        assert_eq!(uv.len(), 3);
        assert_eq!(roads.len(), 1);
        assert_eq!(zones.len(), 1);
        assert_eq!(zones[0].name, "Dago Tower");

        let bundle = build_real_world_bundle_from_payloads(
            -6.9175,
            107.6191,
            "Bandung Dago",
            200.0,
            5,
            Some(&elev_json),
            Some(&osm_json),
        );
        assert!(bundle.source_label.contains("Live Open-Meteo DEM"));
        assert!(bundle.source_label.contains("Live OSM Overpass"));
        let ifcx_node = build_real_world_ifcx_node(&bundle);
        assert!(ifcx_node.attributes.contains_key(NS_EG_REAL_WORLD_SITE));

        // 4. UniversalCanvasState + /real-earth slash command + poll_geo_stream_events
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let mut ai = AiAssistantView::default();
        let members = vec![StructuralMember::default()];
        let projects = Vec::new();
        let mut db_components = Vec::new();

        let _ = spatial.execute_spatial_input(
            "/real-earth -6.9175, 107.6191",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(spatial.city_hub_drawer_open);
        assert_eq!(spatial.city_hub_drawer_tab, 2);
        spatial.poll_geo_stream_events(&mut canvas);
        assert!(!spatial.geo_stream_busy);
        assert!(canvas.active_site_tin.is_some());
        assert!(canvas.last_real_world_bundle_meta.is_some());
        assert!(!canvas.city_scene.zones.is_empty());

        // 5. Responsive zero-overflow rendering across Desktop, Tablet & Mobile
        let theme = theme_helper_for_test();
        for (win_w, win_h) in [(1280.0_f32, 840.0_f32), (820.0, 900.0), (390.0, 844.0)] {
            let mut sp = SpatialWorkspaceState::default();
            sp.open_city_hub_drawer(2);
            sp.geo_search_hits = offline.clone();
            let ctx = egui::Context::default();
            for _ in 0..3 {
                let raw = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, win_h))),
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
            assert!(
                sp.hud_rects[0].right() <= win_w + 1.0,
                "Real-World Earth drawer overflowed @ {win_w}x{win_h}: {:?}",
                sp.hud_rects[0]
            );
        }
    }

    #[test]
    fn test_v0906_eigenthink_building_authoring_and_modification_tools() {
        use crate::core::agent_tools::{
            execute_headless_tool, gemini_function_declarations, registered_tool_names,
            GeminiToolCall, ToolResearchCommand,
        };
        use crate::core::lifecycle_ops::SiteEnvironmentalCoupling;
        use crate::core::web_bridge::WebLlmChatReply;

        let _guard =
            crate::core::vault::TEST_VAULT_LOCK.lock().unwrap_or_else(|p| p.into_inner());

        // 1. Registry & Gemini functionDeclarations expose all 34 tools including authoring, compositional & autopilot suite
        let names = registered_tool_names();
        assert_eq!(names.len(), 42);
        for tool in [
            "create_building",
            "design_detailed_building",
            "run_autonomous_engineering_pipeline",
            "draw_bim_element",
            "modify_bim_element",
            "transform_building",
            "batch_bim_commands",
            "run_what_if_branch",
            "run_eigen_fusion_loop",
        ] {
            assert!(names.contains(&tool), "Missing tool {tool}");
        }
        let decls = gemini_function_declarations();
        assert_eq!(decls[0]["functionDeclarations"].as_array().unwrap().len(), 42);

        let mut bus = crate::core::BimCommandBus::new();
        let site = SiteEnvironmentalCoupling::default();

        // 2. create_building synthesizes complete multi-story structural & architectural building + passes 6-DOF FEM audit
        let built = execute_headless_tool(
            &GeminiToolCall {
                name: "create_building".to_string(),
                args: serde_json::json!({
                    "project_name": "Jakarta Tech Hub",
                    "typology": "office",
                    "bays_x": 3,
                    "bays_y": 2,
                    "span_x_m": 6.0,
                    "span_y_m": 5.0,
                    "stories": 3,
                    "include_walls": true,
                    "include_openings": true,
                    "include_footings": true,
                    "include_roof": true
                }),
            },
            &mut bus,
            &site,
            (-6.2088, 106.8456),
            0,
            false,
        );
        assert!(built.ok, "create_building failed: {}", built.summary);
        assert!(built.mutated_bim && built.sync_fem_and_earth && built.fit_camera);
        assert_eq!(bus.project.levels.len(), 4);
        assert_eq!(bus.project.columns.len(), 36); // (3+1)*(2+1)*3
        assert_eq!(bus.project.runs.len(), 51); // ((3+1)*2 + (2+1)*3)*3 = 17*3
        assert_eq!(bus.project.walls.len(), 12); // 4 per story * 3
        assert_eq!(bus.project.footings.len(), 12);
        assert!(bus.project.walls.iter().map(|w| w.openings.len()).sum::<usize>() >= 4);

        let audit = execute_headless_tool(
            &GeminiToolCall {
                name: "run_structural_audit".to_string(),
                args: serde_json::json!({}),
            },
            &mut bus,
            &site,
            (-6.2088, 106.8456),
            0,
            false,
        );
        assert!(audit.ok, "structural audit failed on created building: {}", audit.summary);
        assert_eq!(audit.result_json["kinematic_stable"].as_bool(), Some(true));

        // 3. draw_bim_element draws individual wall, door, window, column, beam, brace, footing, roof
        let draw_wall = execute_headless_tool(
            &GeminiToolCall {
                name: "draw_bim_element".to_string(),
                args: serde_json::json!({
                    "kind": "wall",
                    "start_m": [6.0, 0.0],
                    "end_m": [6.0, 10.0],
                    "thickness_mm": 180.0,
                    "is_structural": true
                }),
            },
            &mut bus,
            &site,
            (-6.2088, 106.8456),
            0,
            false,
        );
        assert!(draw_wall.ok, "draw wall failed: {}", draw_wall.summary);
        let new_wall_id = draw_wall.result_json["element_id"].as_u64().unwrap() as usize;

        let draw_door = execute_headless_tool(
            &GeminiToolCall {
                name: "draw_bim_element".to_string(),
                args: serde_json::json!({
                    "kind": "door",
                    "wall_id": new_wall_id,
                    "opening_kind": "single_door",
                    "width_mm": 900.0
                }),
            },
            &mut bus,
            &site,
            (-6.2088, 106.8456),
            0,
            false,
        );
        assert!(draw_door.ok, "draw door failed: {}", draw_door.summary);

        let draw_brace = execute_headless_tool(
            &GeminiToolCall {
                name: "draw_bim_element".to_string(),
                args: serde_json::json!({
                    "kind": "brace",
                    "start_m": [0.0, 0.0],
                    "end_m": [6.0, 5.0],
                    "width_mm": 220.0,
                    "depth_mm": 220.0
                }),
            },
            &mut bus,
            &site,
            (-6.2088, 106.8456),
            1,
            false,
        );
        assert!(draw_brace.ok, "draw brace failed: {}", draw_brace.summary);
        let brace_id = draw_brace.result_json["element_id"].as_u64().unwrap() as usize;

        // 4. modify_bim_element: move, rotate, resize_wall, reinforce_all, delete, undo, redo
        let move_wall = execute_headless_tool(
            &GeminiToolCall {
                name: "modify_bim_element".to_string(),
                args: serde_json::json!({
                    "action": "move",
                    "element_id": new_wall_id,
                    "dx_m": 1.5,
                    "dy_m": 0.0
                }),
            },
            &mut bus,
            &site,
            (-6.2088, 106.8456),
            0,
            false,
        );
        assert!(move_wall.ok, "move failed: {}", move_wall.summary);

        let resize_wall = execute_headless_tool(
            &GeminiToolCall {
                name: "modify_bim_element".to_string(),
                args: serde_json::json!({
                    "action": "resize_wall",
                    "wall_id": new_wall_id,
                    "thickness_mm": 250.0,
                    "is_structural": true
                }),
            },
            &mut bus,
            &site,
            (-6.2088, 106.8456),
            0,
            false,
        );
        assert!(resize_wall.ok, "resize_wall failed: {}", resize_wall.summary);

        let rebar_res = execute_headless_tool(
            &GeminiToolCall {
                name: "modify_bim_element".to_string(),
                args: serde_json::json!({ "action": "reinforce_all" }),
            },
            &mut bus,
            &site,
            (-6.2088, 106.8456),
            0,
            false,
        );
        assert!(rebar_res.ok && !bus.project.rebars.is_empty());

        let del_brace = execute_headless_tool(
            &GeminiToolCall {
                name: "modify_bim_element".to_string(),
                args: serde_json::json!({ "action": "delete", "element_id": brace_id }),
            },
            &mut bus,
            &site,
            (-6.2088, 106.8456),
            0,
            false,
        );
        assert!(del_brace.ok);
        assert!(!bus.project.runs.iter().any(|r| r.id == brace_id));

        // 5. transform_building: add_stories, scale_all_columns, add_sloped_roof (with IFCX delta), remove_top_story
        let add_st = execute_headless_tool(
            &GeminiToolCall {
                name: "transform_building".to_string(),
                args: serde_json::json!({
                    "operation": "add_stories",
                    "count": 1,
                    "story_height_mm": 3600.0
                }),
            },
            &mut bus,
            &site,
            (-6.2088, 106.8456),
            0,
            false,
        );
        assert!(add_st.ok, "add_stories failed: {}", add_st.summary);
        assert_eq!(bus.project.levels.len(), 5);

        let roof_tx = execute_headless_tool(
            &GeminiToolCall {
                name: "transform_building".to_string(),
                args: serde_json::json!({
                    "operation": "add_sloped_roof",
                    "roof_slope_deg": 15.0,
                    "capture_renovation_delta": true,
                    "delta_layer_name": "Roof Retrofit Delta"
                }),
            },
            &mut bus,
            &site,
            (-6.2088, 106.8456),
            0,
            false,
        );
        assert!(roof_tx.ok, "add_sloped_roof failed: {}", roof_tx.summary);
        assert_eq!(
            roof_tx.research_command,
            Some(ToolResearchCommand::ManageIfcxStack {
                action: "add_delta".to_string(),
                layer_name: Some("Roof Retrofit Delta".to_string()),
            })
        );

        let scale_cols = execute_headless_tool(
            &GeminiToolCall {
                name: "transform_building".to_string(),
                args: serde_json::json!({
                    "operation": "scale_all_columns",
                    "width_mm": 550.0,
                    "depth_mm": 550.0
                }),
            },
            &mut bus,
            &site,
            (-6.2088, 106.8456),
            0,
            false,
        );
        assert!(scale_cols.ok);
        assert!((bus.project.columns[0].width_mm - 550.0).abs() < 1e-6);

        let rem_st = execute_headless_tool(
            &GeminiToolCall {
                name: "transform_building".to_string(),
                args: serde_json::json!({ "operation": "remove_top_story" }),
            },
            &mut bus,
            &site,
            (-6.2088, 106.8456),
            0,
            false,
        );
        assert!(rem_st.ok && bus.project.levels.len() == 4);

        // 6. Indonesian natural-language offline synthesis
        let mut nl_bus = crate::core::BimCommandBus::new();
        let nl_msg = nl_bus
            .execute_natural_language("buat gedung kantor 3 lantai 2x2 bentang 5m")
            .expect("Indonesian building synthesis should succeed");
        assert!(nl_msg.contains("3F"));
        assert_eq!(nl_bus.project.levels.len(), 4);
        assert_eq!(nl_bus.project.columns.len(), 27); // (2+1)*(2+1)*3

        // 7. End-to-end EigenThink WebGPU multi-tool authoring loop & system prompt examples
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let mut ai = AiAssistantView::default();
        let prompt = spatial.build_webllm_geobim_system_prompt(
            &canvas,
            &build.bim_bus.project,
            &[],
        );
        assert!(prompt.contains("create_building"));
        assert!(prompt.contains("draw_bim_element"));
        assert!(prompt.contains("modify_bim_element"));
        assert!(prompt.contains("transform_building"));

        spatial.webllm_tool_loop_depth = 4; // return directly after deterministic execution
        let reply = WebLlmChatReply {
            request_id: 99,
            ok: true,
            model: "Qwen3.5-4B-q4f16_1-MLC".to_string(),
            text: "<think>Creating house and adding partition wall</think>\n\
                   <tool_call>{\"name\":\"create_building\",\"arguments\":{\"typology\":\"residential\",\"bays_x\":2,\"bays_y\":2,\"stories\":2,\"roof_slope_deg\":14}}</tool_call>\n\
                   <tool_call>{\"name\":\"draw_bim_element\",\"arguments\":{\"kind\":\"wall\",\"start_m\":[4.5,0],\"end_m\":[4.5,9.0],\"thickness_mm\":150}}</tool_call>\n\
                   <tool_call>{\"name\":\"run_structural_audit\",\"arguments\":{}}</tool_call>"
                .to_string(),
            error: None,
        };
        let hud = spatial.handle_webllm_reply(reply, &mut canvas, &mut build, &mut ai);
        assert!(hud.sync_fem_and_earth && hud.fit_camera);
        assert_eq!(spatial.active_canvas_mode, SpatialCanvasMode::EarthGlobe);
        assert!(canvas.ground_origin_anchored);
        assert_eq!(build.bim_bus.project.levels.len(), 3);
        assert_eq!(build.bim_bus.project.walls.len(), 9); // 4*2 perimeter + 1 partition
        assert!(ai
            .chat_history
            .last()
            .is_some_and(|m| m.message.contains("create_building") && m.message.contains("draw_bim_element")));
    }

    #[test]
    fn test_v0907_eigen_fusion_four_pillar_closed_loop_pipeline() {
        use crate::core::agent_tools::{
            gemini_function_declarations, registered_tool_names,
        };
        use crate::core::eigen_fusion::{run_eigen_fusion_pipeline, EigenFusionConfig};
        use crate::core::lifecycle_ops::SiteEnvironmentalCoupling;
        use crate::core::web_bridge::WebLlmChatReply;

        let _guard =
            crate::core::vault::TEST_VAULT_LOCK.lock().unwrap_or_else(|p| p.into_inner());

        // 1. Registered tools (34 total)
        let names = registered_tool_names();
        assert_eq!(names.len(), 42);
        assert!(names.contains(&"run_eigen_fusion_loop"));
        let decls = gemini_function_declarations();
        assert_eq!(decls[0]["functionDeclarations"].as_array().unwrap().len(), 42);

        // 2. Diagnostic Eigen-Fusion run (forced non-linear escalation check)
        let mut bus = crate::core::BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        let site = SiteEnvironmentalCoupling::default();
        let diag_cfg = EigenFusionConfig {
            auto_retrofit: false,
            force_nonlinear: true,
            ..Default::default()
        };
        let diag_rep =
            run_eigen_fusion_pipeline(&mut bus, &site, (-6.2088, 106.8456), &diag_cfg)
                .expect("Diagnostic Eigen-Fusion pipeline should succeed");
        assert_eq!(diag_rep.baseline_ifcx_sha256_prefix.len(), 16);
        assert_eq!(
            diag_rep.final_ifcx_sha256_prefix,
            diag_rep.baseline_ifcx_sha256_prefix
        );
        assert_eq!(diag_rep.total_retrofit_steps, 0);
        assert!(diag_rep.eigenflow_studio.is_some());
        assert!(diag_rep.compute_savings_pct > 0.0);
        let overlay = diag_rep.to_ifcx_overlay();
        assert_eq!(overlay.schema_version, "eigenfusion-ifcx-v1");
        let latex = diag_rep.to_latex_table();
        assert!(latex.contains(r"\begin{table}") && latex.contains("Min ARI"));
        let csv = diag_rep.to_csv();
        assert!(csv.starts_with("iteration,action,kinematic_stable,gate_decision"));

        // 3. Closed-loop auto-retrofit under strict tau=0.92 + atomic single-step undo
        let before_cols = bus.project.columns.clone();
        let before_runs = bus.project.runs.len();
        let auto_cfg = EigenFusionConfig {
            ari_threshold_tau: 0.92,
            dcr_threshold: 0.70,
            auto_retrofit: true,
            max_iterations: 2,
            ..Default::default()
        };
        let auto_rep =
            run_eigen_fusion_pipeline(&mut bus, &site, (-6.2088, 106.8456), &auto_cfg)
                .expect("Auto-retrofit Eigen-Fusion pipeline should succeed");
        assert!(auto_rep.total_retrofit_steps >= 1);
        assert!(auto_rep.iterations.len() >= 2);
        assert_ne!(
            auto_rep.final_ifcx_sha256_prefix,
            auto_rep.baseline_ifcx_sha256_prefix
        );
        bus.undo().expect("Undo should atomically revert fusion auto-retrofit");
        assert_eq!(bus.project.runs.len(), before_runs);
        assert!((bus.project.columns[0].width_mm - before_cols[0].width_mm).abs() < 1e-6);

        // 4. End-to-end EigenThink WebGPU multi-tool chain + /fusion auto slash command
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let mut ai = AiAssistantView::default();
        let prompt = spatial.build_webllm_geobim_system_prompt(
            &canvas,
            &build.bim_bus.project,
            &[],
        );
        assert!(prompt.contains("run_eigen_fusion_loop"));

        spatial.webllm_tool_loop_depth = 4;
        let reply = WebLlmChatReply {
            request_id: 107,
            ok: true,
            model: "Qwen3.5-4B-q4f16_1-MLC".to_string(),
            text: "<tool_call>{\"name\":\"create_building\",\"arguments\":{\"typology\":\"office\",\"bays_x\":2,\"bays_y\":2,\"stories\":2}}</tool_call>\n\
                   <tool_call>{\"name\":\"run_eigen_fusion_loop\",\"arguments\":{\"ari_threshold_tau\":0.92,\"auto_retrofit\":true,\"max_iterations\":1,\"capture_ifcx_delta\":true}}</tool_call>"
                .to_string(),
            error: None,
        };
        let hud = spatial.handle_webllm_reply(reply, &mut canvas, &mut build, &mut ai);
        assert!(hud.sync_fem_and_earth);
        assert!(canvas.ifcx_stage_stack.layers.len() >= 2);

        let slash_actions = spatial.execute_spatial_input(
            "/fusion auto",
            &mut canvas,
            &mut build,
            &mut ai,
            &[],
            &Vec::new(),
            &mut Vec::new(),
        );
        assert!(canvas.last_eigen_fusion_report.is_some());
        assert!(ai
            .chat_history
            .last()
            .is_some_and(|m| m.message.contains("Eigen-Fusion 4-Pillar Pipeline")));
        let _ = slash_actions;
    }

    #[test]
    fn test_v0908_eigenthink_reference_image_upload_and_geo_anchored_building() {
        use crate::core::web_bridge::{
            analyze_reference_image_metadata, build_reference_image_from_bytes,
            parse_image_dimensions_from_bytes, WebLlmChatReply,
        };

        let _guard =
            crate::core::vault::TEST_VAULT_LOCK.lock().unwrap_or_else(|p| p.into_inner());

        // 1. Verify PNG (IHDR) & JPEG (SOF0) pure-Rust dimension parsers & base64 encoding
        let mut png_bytes = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
        png_bytes.extend_from_slice(&13u32.to_be_bytes());
        png_bytes.extend_from_slice(b"IHDR");
        png_bytes.extend_from_slice(&800u32.to_be_bytes());
        png_bytes.extend_from_slice(&600u32.to_be_bytes());
        png_bytes.extend_from_slice(&[8, 2, 0, 0, 0]);
        assert_eq!(
            parse_image_dimensions_from_bytes(&png_bytes),
            Some((800, 600, "image/png"))
        );

        let jpg_bytes: Vec<u8> = vec![
            0xFF, 0xD8, // SOI
            0xFF, 0xC0, 0x00, 0x11, 0x08, // SOF0, len=17, 8-bit
            0x03, 0x00, // height = 768
            0x04, 0x00, // width = 1024
            0x03, 0x01, 0x11, 0x00,
        ];
        assert_eq!(
            parse_image_dimensions_from_bytes(&jpg_bytes),
            Some((1024, 768, "image/jpeg"))
        );

        let img_payload =
            build_reference_image_from_bytes("rumah-minimalis-2lantai.jpg", &jpg_bytes);
        assert_eq!(img_payload.width_px, 1024);
        assert_eq!(img_payload.height_px, 768);
        assert!(img_payload.data_url.starts_with("data:image/jpeg;base64,"));
        let hints = analyze_reference_image_metadata(
            &img_payload.filename,
            img_payload.width_px,
            img_payload.height_px,
            img_payload.metrics.as_ref(),
        );
        assert_eq!(hints.suggested_typology, "residential");
        assert_eq!(hints.suggested_stories, 2);
        assert!(hints.suggested_roof_slope_deg > 5.0);

        // 2. Attach reference image + point Earth coordinate -> enriched prompt & offline Visual-to-BIM synthesis
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let mut ai = AiAssistantView::default();

        spatial.selected_target = Some(SmartSelectionTarget::EarthSite {
            lat: -6.9175,
            lon: 107.6191,
        });
        spatial.attach_reference_image(img_payload);
        assert_eq!(spatial.attached_contexts.len(), 1);
        let (chips, _, md) = spatial.build_enriched_context_payload(
            &build.bim_bus.project,
            &[],
            &canvas,
        );
        assert!(chips[0].starts_with("IMG:") && chips[0].contains("1024x768"));
        assert!(md.contains("-6.91750") && md.contains("107.61910"));

        // Offline /ref-image slash action triggers picker flag
        let pick_actions = spatial.execute_spatial_input(
            "/ref-image",
            &mut canvas,
            &mut build,
            &mut ai,
            &[],
            &Vec::new(),
            &mut Vec::new(),
        );
        assert!(pick_actions.pick_reference_image);

        // Disable Gemini/WebGPU so offline Visual-to-BIM path runs deterministically in unit test
        spatial.agent_model = AgentModelChoice::EigenAiProFem;
        spatial.gemini_api_key_draft.clear();
        let offline_actions = spatial.execute_spatial_input(
            "gambarkan rumah ini di lokasi yang saya tunjuk",
            &mut canvas,
            &mut build,
            &mut ai,
            &[],
            &Vec::new(),
            &mut Vec::new(),
        );
        assert!(offline_actions.sync_fem_and_earth && offline_actions.fit_camera);
        assert!(canvas.ground_origin_anchored);
        assert!((canvas.ground_origin_lat_lon.0 - (-6.9175)).abs() < 1e-4);
        assert!((canvas.ground_origin_lat_lon.1 - 107.6191).abs() < 1e-4);
        assert_eq!(build.bim_bus.project.levels.len(), 3); // Ground + 2 stories
        assert!(build.bim_bus.project.walls.len() >= 8);

        // 3. WebGPU create_building with explicit target_lat / target_lon moves anchor & builds
        spatial.webllm_tool_loop_depth = 4;
        let reply = WebLlmChatReply {
            request_id: 108,
            ok: true,
            model: "Qwen3.5-4B-q4f16_1-MLC".to_string(),
            text: "<tool_call>{\"name\":\"create_building\",\"arguments\":{\"typology\":\"residential\",\"bays_x\":2,\"bays_y\":2,\"stories\":2,\"roof_slope_deg\":14,\"target_lat\":-7.2575,\"target_lon\":112.7521}}</tool_call>".to_string(),
            error: None,
        };
        let web_hud = spatial.handle_webllm_reply(reply, &mut canvas, &mut build, &mut ai);
        assert!(web_hud.sync_fem_and_earth && web_hud.fit_camera);
        assert!((canvas.ground_origin_lat_lon.0 - (-7.2575)).abs() < 1e-4);
        assert!((canvas.ground_origin_lat_lon.1 - 112.7521).abs() < 1e-4);

        // 4. Responsive zero-overflow rendering with Upload Reference Photo button + attached IMG chip
        let theme = theme_helper_for_test();
        let members = vec![StructuralMember::default()];
        let projects = Vec::new();
        let mut db_components = Vec::new();
        for (win_w, win_h) in [(1280.0_f32, 840.0_f32), (820.0, 900.0), (390.0, 844.0)] {
            spatial.command_bar_expanded = true;
            let ctx = egui::Context::default();
            for _ in 0..3 {
                let raw = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, win_h))),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(raw, |ui| {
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
            assert!(!spatial.hud_rects.is_empty());
            for rect in &spatial.hud_rects {
                assert!(
                    rect.right() <= win_w + 1.0,
                    "Composer with Upload Photo button overflowed @ {win_w}x{win_h}: {rect:?}"
                );
            }
        }
    }

    #[test]
    fn test_v0909_detailed_architectural_building_synthesizer_and_3x3_facade_vision() {
        use crate::core::agent_tools::{
            execute_headless_tool, gemini_function_declarations, registered_tool_names,
            GeminiToolCall,
        };
        use crate::core::bim::BuildingPlanShape;
        use crate::core::lifecycle_ops::SiteEnvironmentalCoupling;
        use crate::core::web_bridge::{
            analyze_reference_image_metadata, ReferenceImagePixelMetrics, WebLlmChatReply,
        };

        let _guard =
            crate::core::vault::TEST_VAULT_LOCK.lock().unwrap_or_else(|p| p.into_inner());

        // 1. Tool #29 registered in registry & schema (34 total tools)
        let names = registered_tool_names();
        assert_eq!(names.len(), 42);
        assert!(names.contains(&"design_detailed_building"));
        let decls = gemini_function_declarations();
        assert_eq!(decls[0]["functionDeclarations"].as_array().unwrap().len(), 42);

        let site = SiteEnvironmentalCoupling::default();

        // 2. Test all 4 morphologies (rectangular, l_shape, u_shape, podium_setback) + full FEM stability
        for (shape_str, expected_shape, typology, stories) in [
            ("rectangular", BuildingPlanShape::Rectangular, "residential", 2usize),
            ("l_shape", BuildingPlanShape::LShape, "villa", 2usize),
            ("u_shape", BuildingPlanShape::UShape, "office", 2usize),
            ("podium_setback", BuildingPlanShape::PodiumSetback, "commercial", 3usize),
        ] {
            let mut bus = crate::core::BimCommandBus::new();
            let res = execute_headless_tool(
                &GeminiToolCall {
                    name: "design_detailed_building".to_string(),
                    args: serde_json::json!({
                        "project_name": format!("Detailed {shape_str}"),
                        "typology": typology,
                        "plan_shape": shape_str,
                        "bays_x": 3,
                        "bays_y": 2,
                        "stories": stories,
                        "windows_per_bay": 2,
                        "include_interior_rooms": true,
                        "include_balcony_canopy": true,
                        "include_core_stairwell": true,
                        "include_rebar_3d": true,
                        "include_dimensions": true,
                    }),
                },
                &mut bus,
                &site,
                (-6.2088, 106.8456),
                0,
                false,
            );
            assert!(res.ok, "design_detailed_building ({shape_str}) failed: {}", res.summary);
            assert_eq!(
                res.result_json["plan_shape"].as_str(),
                Some(expected_shape.label())
            );
            assert!(res.result_json["counts"]["interior_partitions"].as_u64().unwrap_or(0) > 0);
            assert!(res.result_json["counts"]["openings"].as_u64().unwrap_or(0) >= 6);
            assert!(res.result_json["counts"]["rooms"].as_u64().unwrap_or(0) > 0);
            assert!(res.result_json["rebar_weight_kg"].as_f64().unwrap_or(0.0) > 0.0);
            assert!(res.result_json["counts"]["dimensions"].as_u64().unwrap_or(0) >= 2);
            assert_eq!(res.result_json["has_balcony_canopy"].as_bool(), Some(true));
            assert_eq!(res.result_json["has_core_stairwell"].as_bool(), Some(true));

            let audit = execute_headless_tool(
                &GeminiToolCall {
                    name: "run_structural_audit".to_string(),
                    args: serde_json::json!({}),
                },
                &mut bus,
                &site,
                (-6.2088, 106.8456),
                0,
                false,
            );
            assert!(
                audit.ok,
                "Structural audit failed for shape {shape_str}: {}",
                audit.summary
            );
            assert_eq!(
                audit.result_json["kinematic_stable"].as_bool(),
                Some(true),
                "Shape {shape_str} must be kinematically stable"
            );

            // Atomic 1-step Undo reverts back to empty workspace
            bus.undo().expect("Undo should revert detailed building atomically");
            assert!(bus.project.is_empty());
        }

        // 3. Verify 3x3 facade pixel telemetry inference
        let px_metrics = ReferenceImagePixelMetrics {
            aspect_ratio: 1.45,
            upper_sky_ratio: 0.48,
            roof_slope_hint: "pitched_or_gable".to_string(),
            horizontal_band_score: 0.65,
            dark_opening_ratio: 0.19,
            dominant_hex: "#E2E8F0".to_string(),
            estimated_window_bays: 3,
            estimated_floors_visual: 2,
            has_canopy_or_porch: true,
            roof_hex: "#475569".to_string(),
        };
        let hints = analyze_reference_image_metadata(
            "villa-l-shape-2lantai-balkon.jpg",
            1024,
            706,
            Some(&px_metrics),
        );
        assert_eq!(hints.suggested_plan_shape, "l_shape");
        assert_eq!(hints.suggested_windows_per_bay, 3);
        assert!(hints.suggested_balcony_canopy);
        assert_eq!(hints.suggested_stories, 2);

        // 4. End-to-end EigenThink chain: design_detailed_building + run_eigen_fusion_loop
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let mut ai = AiAssistantView::default();
        let prompt = spatial.build_webllm_geobim_system_prompt(
            &canvas,
            &build.bim_bus.project,
            &[],
        );
        assert!(prompt.contains("design_detailed_building"));

        spatial.webllm_tool_loop_depth = 4;
        let reply = WebLlmChatReply {
            request_id: 109,
            ok: true,
            model: "Qwen3.5-4B-q4f16_1-MLC".to_string(),
            text: "<tool_call>{\"name\":\"design_detailed_building\",\"arguments\":{\"typology\":\"residential\",\"plan_shape\":\"l_shape\",\"stories\":2,\"windows_per_bay\":2,\"target_lat\":-6.9175,\"target_lon\":107.6191}}</tool_call>\n\
                   <tool_call>{\"name\":\"run_eigen_fusion_loop\",\"arguments\":{\"force_nonlinear\":true}}</tool_call>"
                .to_string(),
            error: None,
        };
        let hud = spatial.handle_webllm_reply(reply, &mut canvas, &mut build, &mut ai);
        assert!(hud.sync_fem_and_earth && hud.fit_camera);
        assert!((canvas.ground_origin_lat_lon.0 - (-6.9175)).abs() < 1e-4);
        assert!((canvas.ground_origin_lat_lon.1 - 107.6191).abs() < 1e-4);
        assert!(!build.bim_bus.project.rooms.is_empty());
        assert!(!build.bim_bus.project.rebars.is_empty());
    }

    #[test]
    fn test_v0910_eigen_fusion_cockpit_ui_and_v091_release_readiness() {
        assert_eq!(env!("CARGO_PKG_VERSION"), "1.0.6");

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let mut ai = AiAssistantView::default();
        let theme = MacTheme::for_mode(crate::theme::ThemeMode::EngineeringLight);
        let ctx = egui::Context::default();

        // 1. Pre-report Tab 3 (Eigen-Fusion) opens and renders cleanly at Desktop, Tablet & Mobile
        spatial.open_eigenflow_drawer(3);
        assert!(spatial.eigenflow_drawer_open);
        assert_eq!(spatial.eigenflow_drawer_tab, 3);

        for (w, h) in [(1280.0_f32, 800.0_f32), (820.0, 900.0), (390.0, 844.0)] {
            let raw = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::Vec2::new(w, h),
                )),
                ..Default::default()
            };
            let mut max_x = 0.0_f32;
            let mut out = ctx.run_ui(raw, |ui| {
                let cap_w = (w - 16.0).min(620.0);
                let mut acts = SpatialHudActions::default();
                ui.allocate_ui_with_layout(
                    egui::Vec2::new(cap_w, 420.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        spatial.eigenflow_ribbon_layer = EigenFlowRibbonLayer::EigenFusion;
                        spatial.render_eigenflow_ribbon_deck(
                            ui,
                            &theme,
                            &mut canvas,
                            &mut acts,
                            cap_w,
                        );
                    },
                );
                max_x = max_x.max(ui.min_rect().right());
            });
            out.textures_delta.clear();
            assert!(
                max_x <= w + 0.5,
                "Eigen-Fusion cockpit pre-report overflowed {w}px viewport (max_x={max_x})"
            );
        }

        // 2. Seed compact 2x2x2 structural building, run closed-loop Eigen-Fusion pipeline and verify exporters & Cockpit UI
        let spec = crate::core::bim::ParametricBuildingSpec {
            bays_x: 2,
            bays_y: 2,
            stories: 2,
            ..Default::default()
        };
        build
            .bim_bus
            .create_parametric_building(&spec)
            .expect("Compact 2x2x2 building synthesis should succeed");
        let cfg = crate::core::eigen_fusion::EigenFusionConfig {
            auto_retrofit: true,
            max_iterations: 1,
            force_nonlinear: true,
            capture_ifcx_delta: true,
            ..Default::default()
        };
        let rep = canvas
            .run_eigen_fusion_studio(&mut build.bim_bus, &cfg)
            .expect("Eigen-Fusion studio run must succeed on 2x2x2 building");
        assert!(!rep.to_latex_table().trim().is_empty());
        assert!(rep.to_latex_table().contains(r"\begin{table}"));
        assert!(rep.to_csv().contains("iteration,action,kinematic_stable,gate_decision"));
        assert_eq!(rep.to_ifcx_overlay().schema_version, "eigenfusion-ifcx-v1");

        let slash_acts = spatial.execute_spatial_input(
            "/fusion",
            &mut canvas,
            &mut build,
            &mut ai,
            &[],
            &Vec::new(),
            &mut Vec::new(),
        );
        let _ = slash_acts;
        assert!(spatial.eigenflow_drawer_open);
        assert_eq!(spatial.eigenflow_drawer_tab, 3);

        for (w, h) in [(1280.0_f32, 800.0_f32), (820.0, 900.0), (390.0, 844.0)] {
            let raw = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::Vec2::new(w, h),
                )),
                ..Default::default()
            };
            let mut max_x = 0.0_f32;
            let mut out = ctx.run_ui(raw, |ui| {
                let cap_w = (w - 16.0).min(620.0);
                let mut acts = SpatialHudActions::default();
                ui.allocate_ui_with_layout(
                    egui::Vec2::new(cap_w, 420.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        spatial.eigenflow_ribbon_layer = EigenFlowRibbonLayer::EigenFusion;
                        spatial.render_eigenflow_ribbon_deck(
                            ui,
                            &theme,
                            &mut canvas,
                            &mut acts,
                            cap_w,
                        );
                    },
                );
                max_x = max_x.max(ui.min_rect().right());
            });
            out.textures_delta.clear();
            assert!(
                max_x <= w + 0.5,
                "Eigen-Fusion cockpit post-report overflowed {w}px viewport (max_x={max_x})"
            );
        }
    }

    #[test]
    fn test_v0911_cloudflare_dark_palette_clean_settings_horizontal_slide_and_autoload() {
        use crate::core::web_bridge::parse_image_dimensions_from_bytes;
        use crate::views::settings::{
            SettingsSubTab, SettingsView, SHOW_EIGENTHINK_RUNTIME_DIAGNOSTICS,
            SHOW_EXTERNAL_API_SETTINGS,
        };

        // 1. Verify Cloudflare Dark Mode palette defaults (#121214, #404041, #F48120, #FAAD3F)
        let dark = MacTheme::default();
        assert_eq!(dark.mode, crate::theme::ThemeMode::ProDark);
        assert_eq!(dark.mode.label(), "Cloudflare Dark");
        assert_eq!(dark.bg_canvas, Color32::from_rgb(18, 18, 20));
        assert_eq!(dark.border_subtle, Color32::from_rgb(64, 64, 65));
        assert_eq!(dark.accent_blue, Color32::from_rgb(244, 129, 32));
        assert_eq!(dark.accent_orange, Color32::from_rgb(250, 173, 63));

        // 2. Clean zero-diagnostic AI settings flags
        assert!(!SHOW_EXTERNAL_API_SETTINGS);
        assert!(!SHOW_EIGENTHINK_RUNTIME_DIAGNOSTICS);

        // 3. New EigenGraph wireframe horse icons exist and parse cleanly as PNG
        let mark_bytes = include_bytes!("../../../assets/eigengraph-mark.png");
        let icon_bytes = include_bytes!("../../../assets/icon.png");
        assert_eq!(parse_image_dimensions_from_bytes(mark_bytes), Some((512, 512, "image/png")));
        assert_eq!(parse_image_dimensions_from_bytes(icon_bytes), Some((1024, 1024, "image/png")));

        // 4. Horizontal-slide Settings & About render with zero horizontal overflow at Desktop, Tablet & Mobile
        let mut settings = SettingsView::default();
        let mut theme = MacTheme::default();
        let mut canvas = UniversalCanvasState::default();
        let mut ai_vis = true;
        let bim = BimProject::default();
        let members: Vec<crate::models::StructuralMember> = Vec::new();
        let vars: Vec<crate::models::ParametricVariable> = Vec::new();
        let mut reg = crate::features::FeatureRegistry::default();
        let mut pillar = crate::models::NavigationPillar::GeometryAssembly;
        let ctx = egui::Context::default();

        for subtab in [SettingsSubTab::WorkspaceSettings, SettingsSubTab::About] {
            settings.active_subtab = subtab;
            for (w, h) in [(1280.0_f32, 800.0_f32), (820.0, 900.0), (390.0, 844.0)] {
                let raw = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::Vec2::new(w, h),
                    )),
                    ..Default::default()
                };
                let mut max_x = 0.0_f32;
                let mut out = ctx.run_ui(raw, |ui| {
                    let _ = settings.show(
                        ui,
                        &mut theme,
                        &mut canvas,
                        &mut ai_vis,
                        &bim,
                        &members,
                        &vars,
                        &mut reg,
                        &mut pillar,
                    );
                    max_x = max_x.max(ui.min_rect().right());
                });
                out.textures_delta.clear();
                assert!(
                    max_x <= w + 0.5,
                    "Settings {subtab:?} horizontal slide overflowed {w}px viewport (max_x={max_x})"
                );
            }
        }
    }

    #[test]
    fn test_v0912_cloudflare_theme_parity_hidden_eigenthink_settings_and_auto_enable() {
        use crate::core::web_bridge::WebLlmEngineSnapshot;
        use crate::theme::{MacTheme, ThemeMode};
        use crate::views::settings::{
            SettingsSubTab, SettingsView, SHOW_EIGENTHINK_RUNTIME_DIAGNOSTICS,
            SHOW_EIGENTHINK_SETTINGS_CARD, SHOW_EXTERNAL_API_SETTINGS,
        };

        // 1. EigenThink Settings card, diagnostics, and external API panels remain hidden
        assert!(!SHOW_EIGENTHINK_SETTINGS_CARD);
        assert!(!SHOW_EIGENTHINK_RUNTIME_DIAGNOSTICS);
        assert!(!SHOW_EXTERNAL_API_SETTINGS);

        // 2. Cloudflare Dark & Engineering Daylight surface parity helpers (no Coastal Teal #2B4963)
        let dark = MacTheme::for_mode(ThemeMode::ProDark);
        let light = MacTheme::for_mode(ThemeMode::EngineeringLight);
        let coastal_teal_fill = Color32::from_rgba_unmultiplied(43, 73, 99, 148);
        assert_eq!(dark.chart_surface_fill(), Color32::from_rgba_unmultiplied(18, 18, 20, 145));
        assert_eq!(light.chart_surface_fill(), Color32::from_rgba_unmultiplied(236, 236, 240, 210));
        assert_eq!(dark.ribbon_tray_fill(), Color32::from_rgba_unmultiplied(24, 24, 27, 178));
        assert_eq!(light.ribbon_tray_fill(), Color32::from_rgba_unmultiplied(244, 244, 246, 228));
        assert_eq!(dark.ribbon_group_footer_fill(), Color32::from_rgba_unmultiplied(64, 64, 65, 92));
        assert_eq!(light.ribbon_group_footer_fill(), Color32::from_rgba_unmultiplied(64, 64, 65, 22));
        assert_eq!(dark.user_chat_bubble_fill(), Color32::from_rgb(44, 34, 26));
        assert_eq!(light.user_chat_bubble_fill(), light.accent_blue.gamma_multiply(0.12));

        let (comp_fill_idle, comp_stroke_idle) = dark.composer_surface(false);
        let (_, comp_stroke_focus) = dark.composer_surface(true);
        assert_ne!(comp_fill_idle, coastal_teal_fill);
        assert_eq!(comp_fill_idle, Color32::from_rgba_unmultiplied(30, 30, 34, 212));
        assert_eq!(comp_stroke_idle, Color32::from_rgba_unmultiplied(64, 64, 65, 195));
        assert_eq!(comp_stroke_focus, Color32::from_rgba_unmultiplied(244, 129, 32, 220));

        // 3. Auto-download and auto-enable EigenThink lifecycle transitions
        let mut spatial = SpatialWorkspaceState::default();
        assert_eq!(spatial.agent_model, AgentModelChoice::EigenAiProFem);
        assert!(!spatial.webllm_autoload_triggered);
        assert!(!spatial.webllm_user_overrode_model);

        let supported_idle = WebLlmEngineSnapshot {
            supported: true,
            status: "idle".to_string(),
            ..Default::default()
        };
        assert!(spatial.apply_eigenthink_auto_lifecycle_snapshot(&supported_idle));
        assert_eq!(spatial.agent_model, AgentModelChoice::WebLlmLocal);
        assert!(spatial.webllm_autoload_triggered);

        // Second poll while idle does not re-trigger duplicate download
        assert!(!spatial.apply_eigenthink_auto_lifecycle_snapshot(&supported_idle));

        // Unsupported adapter silently falls back to EigenAiProFem when not overridden
        let unsupported = WebLlmEngineSnapshot {
            supported: false,
            status: "unsupported".to_string(),
            ..Default::default()
        };
        assert!(!spatial.apply_eigenthink_auto_lifecycle_snapshot(&unsupported));
        assert_eq!(spatial.agent_model, AgentModelChoice::EigenAiProFem);

        // Explicit user override is respected even when WebGPU is supported
        spatial.webllm_user_overrode_model = true;
        spatial.webllm_autoload_triggered = false;
        spatial.agent_model = AgentModelChoice::EigenAiProFem;
        assert!(!spatial.apply_eigenthink_auto_lifecycle_snapshot(&supported_idle));
        assert_eq!(spatial.agent_model, AgentModelChoice::EigenAiProFem);
        assert!(!spatial.webllm_autoload_triggered);

        // 4. SettingsView without EigenThink card renders cleanly at 1280/820/390px in Dark & Light
        let mut settings = SettingsView::default();
        let mut canvas = UniversalCanvasState::default();
        let mut ai_vis = true;
        let bim = BimProject::default();
        let members: Vec<crate::models::StructuralMember> = Vec::new();
        let vars: Vec<crate::models::ParametricVariable> = Vec::new();
        let mut reg = crate::features::FeatureRegistry::default();
        let mut pillar = crate::models::NavigationPillar::GeometryAssembly;
        let ctx = egui::Context::default();

        for mode in [ThemeMode::ProDark, ThemeMode::EngineeringLight] {
            let mut theme = MacTheme::for_mode(mode);
            for subtab in [SettingsSubTab::WorkspaceSettings, SettingsSubTab::About] {
                settings.active_subtab = subtab;
                for (w, h) in [(1280.0_f32, 800.0_f32), (820.0, 900.0), (390.0, 844.0)] {
                    let raw = egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::Vec2::new(w, h),
                        )),
                        ..Default::default()
                    };
                    let mut max_x = 0.0_f32;
                    let mut out = ctx.run_ui(raw, |ui| {
                        let _ = settings.show(
                            ui,
                            &mut theme,
                            &mut canvas,
                            &mut ai_vis,
                            &bim,
                            &members,
                            &vars,
                            &mut reg,
                            &mut pillar,
                        );
                        max_x = max_x.max(ui.min_rect().right());
                    });
                    out.textures_delta.clear();
                    assert!(
                        max_x <= w + 0.5,
                        "Settings {mode:?}/{subtab:?} overflowed {w}px viewport (max_x={max_x})"
                    );
                }
            }
        }
    }

    #[test]
    fn test_v0913_architectural_lod400_webgpu_and_always_on_pure_webgpu() {
        use crate::core::bim::{BuildingPlanShape, DetailedBuildingSpec};
        use crate::views::universal_canvas::{BimCategoryVisibility, EarthBimLens};
        use crate::views::webgpu_earth::{
            ActiveBimGpuInput, ALWAYS_ON_PURE_WEBGPU, SHOW_PURE_WEBGPU_TOGGLE,
            WebGpuEarthState, build_rtc_active_bim_fem_mesh_with_visibility,
        };

        // 1. 100% Pure WebGPU is always enabled and hidden from the Ribbon toggle
        assert!(ALWAYS_ON_PURE_WEBGPU);
        assert!(!SHOW_PURE_WEBGPU_TOGGLE);
        assert!(WebGpuEarthState::default().enabled);

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        assert!(canvas.webgpu_earth.enabled);
        let mut build = BuildView::default();
        let mut ai = crate::views::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();
        let _ = spatial.execute_spatial_input(
            "/gpu",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(
            canvas.webgpu_earth.enabled,
            "/gpu must keep Pure WebGPU always enabled"
        );

        // 2. Architectural LOD 400 geometry: openings, Fresnel glazing (34.0), trim/roof/stairs (35.0)
        let mut spec =
            DetailedBuildingSpec::for_typology_and_shape("residential", BuildingPlanShape::Rectangular);
        spec.base.stories = 2;
        spec.base.bays_x = 2;
        spec.base.bays_y = 2;
        spec.base.span_x_m = 4.5;
        spec.base.span_y_m = 4.5;
        spec.base.story_height_mm = 3400.0;
        spec.base.roof_slope_deg = 22.0;
        spec.base.include_roof = true;
        spec.base.include_openings = true;
        spec.include_balcony_canopy = true;
        spec.include_core_stairwell = true;

        let mut bus = crate::core::BimCommandBus::default();
        let rep = bus.create_detailed_building(&spec).expect("detailed building");
        assert!(rep.openings > 0);

        let input = ActiveBimGpuInput {
            project: &bus.project,
            members: &[],
            lens: EarthBimLens::Clean,
            erection_day_limit: 999,
            deform_scale: 1.0,
            active_modal_mode: 0,
            modal_phase_sin: 0.0,
            n1_removed_bim: None,
            cascade_failed_bim: &[],
            cascade_step_progress: 0.0,
            subsurface_pile_depth_m: 6.0,
            heading_deg: 0.0,
            diff_overlay_active: false,
            diff_added_bim: &[],
            diff_modified_bim: &[],
            diff_deleted_ghosts: &[],
            replay_story_elevs_m: &[],
            replay_story_disp_xyz_m: &[],
            replay_ground_shake_xyz_m: [0.0; 3],
            replay_hinge_states: &[],
            shm_story_retention: &[],
        };
        let mesh = build_rtc_active_bim_fem_mesh_with_visibility(
            &input,
            &BimCategoryVisibility::default(),
        );
        assert!(!mesh.vertices.is_empty());

        let has_fresnel_glass = mesh
            .vertices
            .iter()
            .any(|v| (v.meta[0] - 34.0).abs() < 0.1);
        let has_lod400_detail = mesh
            .vertices
            .iter()
            .any(|v| (v.meta[0] - 35.0).abs() < 0.1);
        assert!(has_fresnel_glass, "expected LOD 400 glazing vertices (material_kind = 34.0)");
        assert!(has_lod400_detail, "expected LOD 400 frame/roof/stair vertices (material_kind = 35.0)");

        let roof_base_z = 2.0 * 3.4_f32;
        let max_z = mesh
            .vertices
            .iter()
            .map(|v| v.pos[2])
            .fold(f32::NEG_INFINITY, f32::max);
        assert!(
            max_z > roof_base_z + 0.5,
            "expected pitched roof ridge above {roof_base_z}m, got {max_z}m"
        );

        // Verify stairwell treads exist between Ground (0.0m) and Level 2 (3.4m) inside the core bay
        let has_stair_mid_tread = mesh.vertices.iter().any(|v| {
            (v.meta[0] - 35.0).abs() < 0.1
                && v.pos[2] > 0.35
                && v.pos[2] < 3.05
                && v.pos[0] >= 0.5
                && v.pos[0] <= 4.0
                && v.pos[1] >= 4.5
                && v.pos[1] <= 9.0
        });
        assert!(has_stair_mid_tread, "expected 3D staircase tread vertices inside stairwell cutout");

        // 3. BIM GPU hash invalidation when roof_slope_deg or openings change
        let hash_before = WebGpuEarthState::compute_active_bim_hash(&input);
        let mut proj_slope = bus.project.clone();
        if let Some(roof) = proj_slope.slabs.iter_mut().find(|s| s.is_roof) {
            roof.roof_slope_deg = 12.0;
        }
        let mut input_slope = input;
        input_slope.project = &proj_slope;
        let hash_after_slope = WebGpuEarthState::compute_active_bim_hash(&input_slope);
        assert_ne!(hash_before, hash_after_slope, "roof slope change must invalidate BIM GPU hash");

        let mut proj_op = bus.project.clone();
        if let Some(w) = proj_op.walls.iter_mut().find(|w| !w.openings.is_empty()) {
            w.openings[0].width_mm += 250.0;
        }
        let mut input_op = input_slope;
        input_op.project = &proj_op;
        let hash_after_op = WebGpuEarthState::compute_active_bim_hash(&input_op);
        assert_ne!(hash_after_slope, hash_after_op, "opening width change must invalidate BIM GPU hash");

        // 4. Expanded Ribbon UI renders with zero horizontal overflow at Desktop, Tablet & Mobile
        let theme = MacTheme::default();
        spatial.command_bar_expanded = true;
        spatial.active_ribbon_tab = RibbonCategoryTab::Planning;
        for (win_w, win_h) in [(1280.0_f32, 840.0_f32), (820.0, 900.0), (390.0, 844.0)] {
            let ctx = egui::Context::default();
            let raw = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, win_h))),
                ..Default::default()
            };
            let mut out = ctx.run_ui(raw, |ui| {
                let mut actions = SpatialHudActions::default();
                let is_mobile = win_w < 640.0;
                let cap_w = (win_w - 24.0).clamp(240.0, 1200.0);
                spatial.render_categorized_ribbon_deck(
                    ui,
                    &theme,
                    &mut canvas,
                    &mut build,
                    &members,
                    false,
                    "Vault",
                    &mut actions,
                    cap_w,
                    is_mobile,
                );
                assert!(
                    ui.min_rect().right() <= win_w + 0.5,
                    "Ribbon overflowed {win_w}px viewport (right={})",
                    ui.min_rect().right()
                );
            });
            out.textures_delta.clear();
        }
    }

    #[test]
    fn test_v0914_real_world_earth_v2_osm_semantics_hazard_replace_and_white_favicon() {
        use crate::core::gis::{
            build_real_world_bundle_from_payloads, build_real_world_ifcx_node,
            parse_overpass_osm_to_geobim_with_semantics, OsmRoofShape,
        };
        use crate::core::web_bridge::parse_image_dimensions_from_bytes;

        // 1. Restored white circular browser favicon assets & index.html cache-busting ?v=5
        let fav_circle = include_bytes!("../../../assets/favicon-circle.png");
        let fav_48 = include_bytes!("../../../assets/favicon-48.png");
        let fav_ico = include_bytes!("../../../favicon.ico");
        assert_eq!(parse_image_dimensions_from_bytes(fav_circle), Some((384, 384, "image/png")));
        assert_eq!(parse_image_dimensions_from_bytes(fav_48), Some((48, 48, "image/png")));
        assert!(!fav_ico.is_empty());
        let index_html = include_str!("../../../index.html");
        assert!(index_html.contains("/assets/favicon-circle.png?v=5"));
        assert!(index_html.contains("/assets/favicon-48.png?v=5"));
        assert!(index_html.contains("/favicon.ico?v=5"));

        // 2. OSM Overpass semantics parsing (building:levels, roof:shape, roof:angle, amenity)
        let osm_json = r#"{
            "elements": [
                {
                    "type": "way",
                    "id": 9001,
                    "tags": {
                        "building": "school",
                        "name": "SDN Harapan",
                        "building:levels": "3",
                        "roof:shape": "gabled",
                        "roof:angle": "24",
                        "amenity": "school"
                    },
                    "geometry": [
                        {"lat": -6.91750, "lon": 107.61900},
                        {"lat": -6.91750, "lon": 107.61922},
                        {"lat": -6.91764, "lon": 107.61922},
                        {"lat": -6.91764, "lon": 107.61900},
                        {"lat": -6.91750, "lon": 107.61900}
                    ]
                }
            ]
        }"#;
        let (_uv, _roads, zones, sems) =
            parse_overpass_osm_to_geobim_with_semantics(osm_json, -6.9175, 107.6191, None)
                .expect("OSM semantics parse");
        assert_eq!(zones.len(), 1);
        assert_eq!(sems.len(), 1);
        assert_eq!(sems[0].name, "SDN Harapan");
        assert_eq!(sems[0].levels, 3);
        assert_eq!(sems[0].roof_shape, OsmRoofShape::Gabled);
        assert!((sems[0].roof_slope_deg - 24.0).abs() < 1e-6);
        assert_eq!(sems[0].amenity, "school");
        assert_eq!(sems[0].typology, "commercial");

        // 3. Auto-coupled site hazard profile + enriched IFCX RealWorldContext node
        let mut elev_vals = Vec::new();
        for iy in 0..9 {
            for ix in 0..9 {
                elev_vals.push(710.0 + (ix as f64) * 1.2 + (iy as f64) * 0.8);
            }
        }
        let elev_json = serde_json::json!({ "elevation": elev_vals }).to_string();
        let bundle = build_real_world_bundle_from_payloads(
            -6.9175,
            107.6191,
            "Bandung Campus",
            220.0,
            9,
            Some(&elev_json),
            Some(osm_json),
        );
        assert!(bundle.site_hazard_profile.seismic_ss_g > 0.0);
        assert!(bundle.site_hazard_profile.design_wind_ms > 0.0);
        assert!(!bundle.site_hazard_profile.recommended_site_class.is_empty());
        let ifcx_node = build_real_world_ifcx_node(&bundle);
        let site_attr = ifcx_node
            .attributes
            .get(crate::core::gis::NS_EG_REAL_WORLD_SITE)
            .expect("real_world_site attr");
        assert!(site_attr["seismic_ss_g"].as_f64().unwrap_or(0.0) > 0.0);
        assert!(site_attr["pitched_roof_count"].as_u64().unwrap_or(0) >= 1);

        // 4. 1-click Replace OSM Footprint -> LOD 400 BIM + Auto-Grade Cut/Fill pad
        let mut canvas = UniversalCanvasState::default();
        canvas.apply_real_world_site_bundle(bundle);
        assert_eq!(canvas.last_real_world_semantics.len(), 1);
        assert!(canvas.last_real_world_hazard.is_some());

        let mut bus = crate::core::BimCommandBus::default();
        let (rep, pad) = canvas
            .replace_osm_footprint_with_lod400_bim(None, &mut bus)
            .expect("replace OSM footprint with LOD 400");
        assert_eq!(rep.levels, 4); // Ground + 3 stories
        assert!(rep.openings > 0);
        assert!(bus
            .project
            .slabs
            .iter()
            .any(|s| s.is_roof && (s.roof_slope_deg - 24.0).abs() < 1e-6));
        assert_eq!(canvas.city_scene.promoted_zone_id, Some(sems[0].zone_id));
        assert!(pad.cut_volume_m3 >= 0.0 && pad.fill_volume_m3 >= 0.0);

        // 5. /replace-osm slash command & City Hub Tab 2 zero-overflow UI across Desktop, Tablet & Mobile
        let mut spatial = SpatialWorkspaceState::default();
        let mut build = BuildView::default();
        build.bim_bus = bus;
        let mut ai = crate::views::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();
        let slash_act = spatial.execute_spatial_input(
            "/replace-osm",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(slash_act.replace_osm_footprint_lod400.is_some());

        spatial.open_city_hub_drawer(2);
        let theme = MacTheme::default();
        for (win_w, win_h) in [(1280.0_f32, 840.0_f32), (820.0, 900.0), (390.0, 844.0)] {
            let ctx = egui::Context::default();
            let raw = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, win_h))),
                ..Default::default()
            };
            let mut out = ctx.run_ui(raw, |ui| {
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
                assert!(
                    ui.min_rect().right() <= win_w + 0.5,
                    "City Hub Tab 2 overflowed {win_w}px viewport (right={})",
                    ui.min_rect().right()
                );
            });
            out.textures_delta.clear();
        }
    }

    #[test]
    fn test_v0915_eigen_fusion_3d_s119_wrapper_only_toolbox_and_daylight_initial_earth() {
        use crate::core::eigen_fusion::{EigenFusionConfig, run_eigen_fusion_pipeline};
        use crate::core::gis::{GlobeCamera, SlippyMapState, VectorEarthTheme};
        use crate::core::lifecycle_ops::SiteEnvironmentalCoupling;
        use crate::core::{
            BimCommandBus, ParametricBuildingSpec, build_eigen_fusion_proof_svg,
            build_master_dossier_index_svg, evaluate_master_dossier_entries,
        };
        use crate::views::webgpu_earth::{EigenFusionGpuInput, build_rtc_eigen_fusion_mesh};
        use egui::{Rect, Vec2};

        // 1. Realistic Daylight Initial Earth defaults & vivid palette
        assert_eq!(VectorEarthTheme::default(), VectorEarthTheme::CityDaylight);
        let map_default = SlippyMapState::default();
        assert_eq!(map_default.tile_provider, VectorEarthTheme::CityDaylight);
        let globe_cam = GlobeCamera::default();
        assert!(
            (11.0..=14.0).contains(&globe_cam.sun_time_of_day),
            "Default sun time should be bright daylight, got {}",
            globe_cam.sun_time_of_day
        );
        let daylight = VectorEarthTheme::CityDaylight.palette();
        assert!(
            daylight.deep_ocean.b() > 140,
            "CityDaylight deep ocean should be vivid blue, got {:?}",
            daylight.deep_ocean
        );
        assert!(
            daylight.land_base.g() > 130,
            "CityDaylight land base should be vivid green, got {:?}",
            daylight.land_base
        );

        // 2. 3D WebGPU Eigen-Fusion lens mesh generation (material_kind = 36.0)
        let mut bus = BimCommandBus::new();
        bus.create_parametric_building(&ParametricBuildingSpec::default())
            .expect("create parametric building");
        let site = SiteEnvironmentalCoupling::default();
        let report = run_eigen_fusion_pipeline(
            &mut bus,
            &site,
            (site.lat_deg, site.lon_deg),
            &EigenFusionConfig::default(),
        )
        .expect("Eigen-Fusion pipeline succeeds");
        let gpu_mesh = build_rtc_eigen_fusion_mesh(&EigenFusionGpuInput {
            project: &bus.project,
            report: &report,
            heading_deg: 0.0,
        });
        assert!(
            !gpu_mesh.vertices.is_empty() && !gpu_mesh.indices.is_empty(),
            "3D Eigen-Fusion GPU mesh should emit vertices and indices"
        );
        assert!(
            gpu_mesh
                .vertices
                .iter()
                .all(|v| (v.meta[0] - 36.0).abs() < 0.01),
            "All 3D Eigen-Fusion GPU vertices must carry material_kind = 36.0"
        );

        // 3. Pure-vector Archival Sheet S-119 & Master Index S-000 (20 sheets: S-100..S-119)
        let s119 = build_eigen_fusion_proof_svg(&bus.project.project_name, &report, Some("s119seal"));
        assert!(s119.svg_content.starts_with("<svg"));
        assert!(!s119.svg_content.contains("<image"));
        assert!(s119.svg_content.contains("SHEET S-119"));
        assert_eq!(s119.sha256_seal.len(), 64);

        let master_entries = evaluate_master_dossier_entries(
            &bus.project,
            Some(&site),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        );
        assert_eq!(master_entries.len(), 24);
        let s000 =
            build_master_dossier_index_svg(&bus.project.project_name, &master_entries, Some("seal"));
        assert!(s000.svg_content.contains("S-119"));
        assert!(s000.svg_content.contains("S-120"));
        assert!(s000.svg_content.contains("S-121"));
        assert!(s000.svg_content.contains("S-122"));
        assert!(s000.svg_content.contains("S-123"));

        // 4. Slash commands /fusion-3d and /fusion-svg dispatch cleanly
        assert!(SLASH_COMMANDS.iter().any(|s| s.cmd == "/fusion-3d"));
        assert!(SLASH_COMMANDS.iter().any(|s| s.cmd == "/fusion-svg"));

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus = bus;
        let mut ai = crate::views::ai_assistant::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        let act_3d = spatial.execute_spatial_input(
            "/fusion-3d",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_3d.toggle_eigen_fusion_3d);

        let act_svg = spatial.execute_spatial_input(
            "/fusion-svg",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_svg.export_eigen_fusion_s119);

        // 5. Responsive Ribbon (active tile wrapper) & Eigen-Fusion Tab 3 render with zero overflow
        spatial.active_ribbon_tab = RibbonCategoryTab::Planning;
        spatial.command_bar_expanded = true;
        spatial.mobile_deck_pinned = true;
        spatial.open_eigenflow_drawer(3);
        let theme = MacTheme::default();
        for (win_w, win_h) in [(1280.0_f32, 840.0_f32), (820.0, 900.0), (390.0, 844.0)] {
            let ctx = egui::Context::default();
            let raw = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, win_h))),
                ..Default::default()
            };
            let mut out = ctx.run_ui(raw, |ui| {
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
                assert!(
                    ui.min_rect().right() <= win_w + 0.5,
                    "Ribbon + Eigen-Fusion Tab 3 overflowed {win_w}px viewport (right={})",
                    ui.min_rect().right()
                );
            });
            out.textures_delta.clear();
        }
    }

    #[test]
    fn test_v0916_eigenthink_autonomous_pipeline_and_polished_settings_layout() {
        use crate::core::agent_tools::{
            execute_headless_tool, gemini_function_declarations, registered_tool_names,
            GeminiToolCall,
        };
        use crate::core::eigen_pipeline::{
            is_autonomous_pipeline_intent, parse_autonomous_brief,
            run_autonomous_engineering_pipeline, AutonomousStepStatus,
        };
        use crate::core::gis::PlanetaryWorldState;
        use crate::core::BimCommandBus;
        use crate::theme::ThemeMode;
        use crate::views::settings::{
            SettingsSubTab, SettingsView, SHOW_EIGENTHINK_RUNTIME_DIAGNOSTICS,
            SHOW_EIGENTHINK_SETTINGS_CARD, SHOW_EXTERNAL_API_SETTINGS,
        };
        use egui::{Rect, Vec2};

        let _guard =
            crate::core::vault::TEST_VAULT_LOCK.lock().unwrap_or_else(|p| p.into_inner());

        // 1. Bilingual intent detection & brief parsing
        let id_prompt = "Desain ruko 4 lantai tahan gempa di Surabaya dan siapkan laporan lengkap";
        assert!(is_autonomous_pipeline_intent(id_prompt, false));
        let parsed = parse_autonomous_brief(id_prompt, (-6.2088, 106.8456), None);
        assert_eq!(parsed.location_query.as_deref(), Some("surabaya"));
        assert_eq!(parsed.typology.as_deref(), Some("commercial"));
        assert_eq!(parsed.stories, Some(4));

        // 2. Direct 4-stage pipeline execution (fast S-119 verification)
        let mut req_fast = parsed.clone();
        req_fast.bays_x = Some(2);
        req_fast.bays_y = Some(1);
        req_fast.stories = Some(2);
        req_fast.include_master_index_s000 = false;
        let mut bus = BimCommandBus::new();
        let rep = run_autonomous_engineering_pipeline(
            &mut bus,
            &PlanetaryWorldState::default(),
            &req_fast,
        )
        .expect("Autonomous 4-stage pipeline succeeds");
        assert!(rep.resolved_site_label.contains("Surabaya"));
        assert_eq!(rep.steps.len(), 4);
        assert!(rep.building_report.columns >= 6);
        assert!(rep.building_report.rooms_count >= 1);
        let s119 = rep
            .s119_dossier
            .as_ref()
            .expect("Sheet S-119 pure-vector dossier generated");
        assert!(s119.svg_content.starts_with("<svg"));
        assert!(!s119.svg_content.contains("<image"));
        assert!(s119.svg_content.contains("SHEET S-119"));
        assert_eq!(s119.sha256_seal.len(), 64);
        assert_eq!(rep.steps[3].status, AutonomousStepStatus::Completed);

        // 3. Tool #30 registration & deterministic headless execution
        let names = registered_tool_names();
        assert_eq!(names.len(), 42);
        assert!(names.contains(&"run_autonomous_engineering_pipeline"));
        let decls = gemini_function_declarations();
        assert_eq!(decls[0]["functionDeclarations"].as_array().unwrap().len(), 42);

        let mut tool_bus = BimCommandBus::new();
        let site = crate::core::lifecycle_ops::SiteEnvironmentalCoupling::default();
        let tool_out = execute_headless_tool(
            &GeminiToolCall {
                name: "run_autonomous_engineering_pipeline".to_string(),
                args: serde_json::json!({
                    "prompt": "Build 2-story seismic office in Bandung",
                    "location_query": "Bandung",
                    "typology": "office",
                    "stories": 2,
                    "bays_x": 2,
                    "bays_y": 1,
                    "include_master_index": false
                }),
            },
            &mut tool_bus,
            &site,
            (-6.9175, 107.6191),
            0,
            false,
        );
        assert!(tool_out.ok, "Tool #30 failed: {}", tool_out.summary);
        assert!(tool_out.mutated_bim);
        assert!(tool_out.sync_fem_and_earth);
        assert!(
            tool_out.result_json["resolved_site"]
                .as_str()
                .unwrap_or("")
                .contains("Bandung"),
            "Expected Bandung site label, got {:?}",
            tool_out.result_json["resolved_site"]
        );

        // 4. `/autopilot` slash command, Dynamic Island stepper card & zero-overflow rendering
        assert!(SLASH_COMMANDS.iter().any(|s| s.cmd == "/autopilot"));
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let mut ai = crate::views::ai_assistant::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        let act = spatial.execute_spatial_input(
            "/autopilot 2-story seismic residential villa in Bandung",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act.sync_fem_and_earth);
        assert!(act.fit_camera);
        assert!(spatial.active_autonomous_pipeline.is_some());
        assert!(spatial.autonomous_pipeline_card_visible);
        assert!(canvas.eigen_fusion_overlay_visible);

        let dark_theme = MacTheme::for_mode(ThemeMode::ProDark);
        for (win_w, win_h) in [(1280.0_f32, 840.0_f32), (820.0, 900.0), (390.0, 844.0)] {
            let ctx = egui::Context::default();
            let raw = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, win_h))),
                ..Default::default()
            };
            let mut out = ctx.run_ui(raw, |ui| {
                let _ = spatial.render_hud_overlays(
                    ui.ctx(),
                    &dark_theme,
                    &mut canvas,
                    &mut build,
                    &mut ai,
                    &members,
                    &projects,
                    &mut db_components,
                );
                assert!(
                    ui.min_rect().right() <= win_w + 0.5,
                    "Autopilot stepper card overflowed {win_w}px viewport (right={})",
                    ui.min_rect().right()
                );
            });
            out.textures_delta.clear();
        }

        // 5. Polished Settings -> Workspace & About responsive grid zero-overflow in Dark & Light
        assert!(!SHOW_EXTERNAL_API_SETTINGS);
        assert!(!SHOW_EIGENTHINK_RUNTIME_DIAGNOSTICS);
        assert!(!SHOW_EIGENTHINK_SETTINGS_CARD);

        let mut settings = SettingsView::default();
        let mut ai_vis = true;
        let vars: Vec<crate::models::ParametricVariable> = Vec::new();
        let mut reg = crate::features::FeatureRegistry::default();
        let mut pillar = crate::models::NavigationPillar::GeometryAssembly;

        for mode in [ThemeMode::ProDark, ThemeMode::EngineeringLight] {
            let mut settings_theme = MacTheme::for_mode(mode);
            for subtab in [SettingsSubTab::WorkspaceSettings, SettingsSubTab::About] {
                settings.active_subtab = subtab;
                for (win_w, win_h) in [(1280.0_f32, 800.0_f32), (820.0, 900.0), (390.0, 844.0)] {
                    let ctx = egui::Context::default();
                    let raw = egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(
                            egui::Pos2::ZERO,
                            Vec2::new(win_w, win_h),
                        )),
                        ..Default::default()
                    };
                    let mut out = ctx.run_ui(raw, |ui| {
                        let _ = settings.show(
                            ui,
                            &mut settings_theme,
                            &mut canvas,
                            &mut ai_vis,
                            &build.bim_bus.project,
                            &members,
                            &vars,
                            &mut reg,
                            &mut pillar,
                        );
                        assert!(
                            ui.min_rect().right() <= win_w + 0.5,
                            "Polished Settings {mode:?} {subtab:?} overflowed {win_w}px viewport (right={})",
                            ui.min_rect().right()
                        );
                    });
                    out.textures_delta.clear();
                }
            }
        }
    }

    #[test]
    fn test_v0917_direct_manip_3d_halo_xyz_gizmo_snap_and_bottleneck_retrofit() {
        use crate::core::eigen_fusion::{run_eigen_fusion_pipeline, EigenFusionConfig};
        use crate::core::lifecycle_ops::SiteEnvironmentalCoupling;
        use crate::core::{BimCommandBus, BimElementKind, BimProject};
        use crate::views::webgpu_earth::{
            build_rtc_direct_manip_mesh, DirectManipGpuInput, GizmoAxis,
        };
        use egui::{Rect, Vec2};

        // 1. WebGPU 3D Selection/Hover Halo & XYZ Gizmo mesh (material_kind = 37.0)
        let mut bus = BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        let col_id = bus.project.columns[0].id;
        let col2_id = bus.project.columns.get(1).map(|c| c.id).unwrap_or(col_id);
        let mesh = build_rtc_direct_manip_mesh(&DirectManipGpuInput {
            project: &bus.project,
            selected: Some((BimElementKind::Column, col_id)),
            extra_selected: &[],
            hovered: Some((BimElementKind::Column, col2_id)),
            active_axis: GizmoAxis::AxisX,
            drag_preview_delta_mm: [500.0, 0.0, 0.0],
            heading_deg: 0.0,
            show_gizmo: true,
        });
        assert!(!mesh.vertices.is_empty() && !mesh.indices.is_empty());
        assert!(
            mesh.vertices.iter().all(|v| (v.meta[0] - 37.0).abs() < 0.01),
            "All 3D Direct Manipulation vertices must carry material_kind = 37.0"
        );
        assert!(
            mesh.vertices.iter().any(|v| v.meta[3] > 0.90),
            "Gizmo XYZ arrows & grip must emit solid gizmo phase > 0.90"
        );

        // 2. Interactive 3D Gizmo snapped drag + atomic MoveElement & Undo
        let mut canvas = UniversalCanvasState::default();
        canvas.globe_mode = true;
        canvas.world_map.zoom_level = 18.0;
        let rect = Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(1280.0, 800.0));
        canvas.highlighted_bim_element = Some((BimElementKind::Column, col_id));
        canvas.gizmo_snap_step_mm = 250.0;
        canvas.snap_to_grid = true;

        let snapped_delta = canvas.compute_gizmo_drag_delta_mm(
            GizmoAxis::AxisX,
            Vec2::new(60.0, 0.0),
            rect,
            &bus.project,
        );
        assert_eq!(snapped_delta[1], 0.0);
        assert_eq!(snapped_delta[2], 0.0);
        assert!(
            ((snapped_delta[0] / 250.0).round() * 250.0 - snapped_delta[0]).abs() < 1e-6,
            "AxisX drag delta must snap cleanly to 250 mm grid, got {}",
            snapped_delta[0]
        );

        canvas.gizmo_drag_delta_mm = [500.0, 0.0, 0.0];
        let commit_msg = canvas
            .commit_gizmo_drag_to_bim_commands(&bus.project)
            .expect("commit_gizmo_drag_to_bim_commands produces MoveElement");
        assert!(commit_msg.contains("+500"));
        assert_eq!(canvas.pending_earth_bim_commands.len(), 1);
        let orig_x = bus.project.columns[0].pos.0;
        let cmd = canvas.pending_earth_bim_commands.pop().unwrap();
        bus.execute(cmd).expect("MoveElement executes cleanly");
        assert!((bus.project.columns[0].pos.0 - (orig_x + 500.0)).abs() < 1e-4);
        assert!(bus.undo().is_some());
        assert!((bus.project.columns[0].pos.0 - orig_x).abs() < 1e-4);

        // 3. `/gizmo` slash command & Eigen-Fusion bottleneck SmartPopup zero-overflow rendering
        assert!(SLASH_COMMANDS.iter().any(|s| s.cmd == "/gizmo"));
        let mut spatial = SpatialWorkspaceState::default();
        let mut build = BuildView::default();
        let site = SiteEnvironmentalCoupling::default();
        let report = run_eigen_fusion_pipeline(
            &mut bus,
            &site,
            (site.lat_deg, site.lon_deg),
            &EigenFusionConfig {
                auto_retrofit: false,
                force_nonlinear: false,
                capture_ifcx_delta: false,
                ..Default::default()
            },
        )
        .expect("Eigen-Fusion baseline audit succeeds");
        let target_col_id = report
            .bottleneck_member_ids
            .iter()
            .find_map(|&fid| bus.project.bim_ref_for_fem_id(fid))
            .map(|(_, id)| id)
            .unwrap_or(col_id);
        canvas.last_eigen_fusion_report = Some(report);
        build.bim_bus = bus;
        let mut ai = crate::views::ai_assistant::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        let _ = spatial.execute_spatial_input(
            "/gizmo 500",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!((canvas.gizmo_snap_step_mm - 500.0).abs() < 1e-6);
        let _ = spatial.execute_spatial_input(
            "/gizmo off",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(!canvas.gizmo_enabled);
        let _ = spatial.execute_spatial_input(
            "/gizmo on",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(canvas.gizmo_enabled);

        spatial.selected_target = Some(SmartSelectionTarget::Column(target_col_id));
        spatial.popup_pinned = true;
        spatial.popup_tab = SmartPopupTab::Properties;
        canvas.highlighted_bim_element = Some((BimElementKind::Column, target_col_id));
        let theme = MacTheme::default();
        for (win_w, win_h) in [(1280.0_f32, 840.0_f32), (820.0, 900.0), (390.0, 844.0)] {
            let ctx = egui::Context::default();
            let raw = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, win_h))),
                ..Default::default()
            };
            let mut out = ctx.run_ui(raw, |ui| {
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
                assert!(
                    ui.min_rect().right() <= win_w + 0.5,
                    "SmartPopup Bottleneck + Gizmo Nudge overflowed {win_w}px viewport (right={})",
                    ui.min_rect().right()
                );
            });
            out.textures_delta.clear();
        }
    }

    #[test]
    fn test_v0918_webgpu_3d_rebar_cages_concrete_xray_and_galloping_horse_splash() {
        use crate::core::{BimCommandBus, P2};
        use crate::views::universal_canvas::UniversalCanvasState;
        use crate::views::webgpu_earth::{
            build_rtc_rebar_cage_mesh, RebarCageGpuInput, WebGpuEarthState,
        };

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        if build.bim_bus.project.columns.is_empty() {
            let mut bus = BimCommandBus::default();
            let lvl0 = bus.project.levels[0].id;
            let lvl1 = bus.project.levels.get(1).unwrap_or(&bus.project.levels[0]).id;
            let _ = bus.execute(BimCommand::AddColumn {
                pos: P2(0.0, 0.0),
                width_mm: 500.0,
                depth_mm: 500.0,
                base_level_id: lvl0,
                top_level_id: lvl1,
                is_round: false,
                profile_name: "K-500x500".into(),
            });
            build.bim_bus = bus;
        }
        let mut ai = crate::views::ai_assistant::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        build.bim_bus.project.rebars.clear();
        assert!(!canvas.rebar_3d_visible);
        assert!(!canvas.concrete_xray_mode);

        let _ = spatial.execute_spatial_input(
            "/xray-concrete on",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(canvas.concrete_xray_mode);
        assert!(canvas.rebar_3d_visible);
        assert!(
            !build.bim_bus.project.rebars.is_empty(),
            "/xray-concrete on should auto-populate SNI 2847 rebar cages when empty"
        );

        let highlight_col_id = build.bim_bus.project.columns.first().map(|c| c.id);
        let mesh = build_rtc_rebar_cage_mesh(&RebarCageGpuInput {
            project: &build.bim_bus.project,
            heading_deg: 0.0,
            highlight_host_id: highlight_col_id,
        });
        assert!(!mesh.vertices.is_empty());
        assert!(!mesh.indices.is_empty());
        assert!(mesh
            .vertices
            .iter()
            .all(|v| (v.meta[0] - 38.0).abs() < 0.01));
        assert!(mesh.vertices.iter().any(|v| (v.meta[3] - 0.2).abs() < 0.05));
        assert!(mesh.vertices.iter().any(|v| (v.meta[3] - 0.8).abs() < 0.05));

        let gpu_state = WebGpuEarthState::default();
        assert!(!gpu_state.rebar_3d_visible);
        assert!(!gpu_state.concrete_xray_mode);

        let _ = spatial.execute_spatial_input(
            "/rebar-3d off",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(!canvas.rebar_3d_visible);

        // Verify redesigned galloping wireframe graph-horse splash page in index.html
        let index_html = include_str!("../../../index.html");
        assert!(index_html.contains("id=\"eg_horse_stage\""));
        assert!(index_html.contains("class=\"eg-boot-dock\""));
        assert!(index_html.contains("id=\"eg_load_stage\""));
        assert!(index_html.contains("id=\"eg_load_pct\""));
        assert!(index_html.contains("id=\"eg_load_bar_fill\""));
        assert!(index_html.contains("id=\"eg_load_bytes\""));
        assert!(index_html.contains("id=\"eg_gpu_pill\""));
        assert!(index_html.contains("3D SNI 2847 Rebar Cages"));
        assert!(index_html.contains("WEBGPU EARTH"));
        assert!(index_html.contains("3D Vector Earth Engine"));
        assert!(index_html.contains("EIGEN-FUSION"));
        assert!(index_html.contains("/assets/favicon-circle.png?v=5"));
        assert!(index_html.contains("/assets/favicon-48.png?v=5"));
        assert!(index_html.contains("/favicon.ico?v=5"));
        assert!(!index_html.contains("64 * 1024 * 1024"));

        // Verify Ribbon Modeling + SmartPopup zero-overflow across Desktop/Tablet/Mobile
        canvas.rebar_3d_visible = true;
        canvas.concrete_xray_mode = true;
        if let Some(cid) = highlight_col_id {
            spatial.selected_target = Some(SmartSelectionTarget::Column(cid));
            spatial.popup_pinned = true;
            spatial.popup_tab = SmartPopupTab::Properties;
            canvas.highlighted_bim_element = Some((BimElementKind::Column, cid));
        }
        spatial.active_ribbon_tab = RibbonCategoryTab::Modeling;
        let ctx = egui::Context::default();
        let theme = MacTheme::default();
        for (win_w, win_h) in [(1280.0_f32, 840.0_f32), (820.0, 900.0), (390.0, 844.0)] {
            let raw = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, win_h))),
                ..Default::default()
            };
            let mut out = ctx.run_ui(raw, |ui| {
                let mut ribbon_actions = SpatialHudActions::default();
                spatial.render_categorized_ribbon_deck(
                    ui,
                    &theme,
                    &mut canvas,
                    &mut build,
                    &members,
                    false,
                    "",
                    &mut ribbon_actions,
                    win_w - 16.0,
                    win_w < 640.0,
                );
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
                assert!(
                    ui.min_rect().right() <= win_w + 0.5,
                    "Update 8/10 UI overflowed {win_w}px viewport (right={})",
                    ui.min_rect().right()
                );
            });
            out.textures_delta.clear();
        }
    }

    #[test]
    fn test_v0919_rebar_bbs_sheet_s120_and_dynamic_island_right_edge_alignment() {
        use crate::core::{
            build_master_dossier_index_svg, build_rebar_bbs_dossier_svg,
            evaluate_master_dossier_entries, BimCommand, BimElementKind, BimProject, RebarPreset,
        };
        use crate::views::universal_canvas::UniversalCanvasState;

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus =
            crate::core::BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        build.bim_bus.project.rebars.clear();

        let mut ai = crate::views::ai_assistant::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        // Verify /rebar-bbs slash command populates rebars & triggers Sheet S-120 export
        let actions = spatial.execute_spatial_input(
            "/rebar-bbs",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(actions.export_rebar_bbs_s120);
        assert!(!build.bim_bus.project.rebars.is_empty());

        let bbs = build.bim_bus.project.compute_rebar_bbs_report();
        assert!(!bbs.diameter_rows.is_empty());
        assert!(!bbs.member_audits.is_empty());
        assert!(bbs.total_weight_kg > 0.0);
        assert!(bbs.steel_intensity_kg_per_m3 > 0.0);

        let s120 = build_rebar_bbs_dossier_svg(&build.bim_bus.project, Some("v0919bbsseal"));
        assert!(s120.svg_content.starts_with("<svg"));
        assert!(s120.svg_content.contains(r#"viewBox="0 0 1600 1131""#));
        assert!(s120.svg_content.contains("SHEET S-120"));
        assert!(s120.svg_content.contains("SNI 2847"));
        assert!(!s120.svg_content.contains("<image"));
        assert!(!s120.svg_content.contains("data:image"));
        assert_eq!(s120.sha256_seal.len(), 64);

        let master = evaluate_master_dossier_entries(
            &build.bim_bus.project,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        );
        assert_eq!(master.len(), 24);
        let s000 = build_master_dossier_index_svg(
            &build.bim_bus.project.project_name,
            &master,
            Some("v0919index"),
        );
        assert!(s000.svg_content.contains("S-120"));
        assert!(s000.svg_content.contains("S-121"));
        assert!(s000.svg_content.contains("S-122"));
        assert!(s000.svg_content.contains("S-123"));
        assert!(s000.svg_content.contains("S-100 TO S-123"));

        // Ensure ReinforceAllConcrete can also be invoked repeatedly without panic
        let _ = build.bim_bus.execute(BimCommand::ReinforceAllConcrete {
            preset: RebarPreset::default(),
        });

        // Verify right-edge flush alignment & zero-overflow across Desktop, Tablet, and Mobile
        if let Some(col) = build.bim_bus.project.columns.first() {
            spatial.selected_target = Some(SmartSelectionTarget::Column(col.id));
            spatial.popup_pinned = true;
            spatial.popup_tab = SmartPopupTab::Properties;
            canvas.highlighted_bim_element = Some((BimElementKind::Column, col.id));
        }
        spatial.composer_had_focus = true;
        spatial.active_ribbon_tab = RibbonCategoryTab::Modeling;
        let ctx = egui::Context::default();
        let theme = MacTheme::default();
        for (win_w, win_h) in [(1280.0_f32, 840.0_f32), (820.0, 900.0), (390.0, 844.0)] {
            let cap_w = if win_w < 640.0 {
                (win_w - 34.0).clamp(160.0, 402.0)
            } else {
                ((win_w * 0.78).clamp(540.0, 1260.0).min(win_w - 24.0) - 18.0).max(160.0)
            };
            let raw = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, win_h))),
                ..Default::default()
            };
            let mut out = ctx.run_ui(raw, |ui| {
                let mut ribbon_right = 0.0_f32;
                let mut composer_right = 0.0_f32;
                ui.vertical(|ui| {
                    ui.set_width(cap_w);
                    ui.set_max_width(cap_w);
                    let deck_resp = ui.vertical(|ui| {
                        let mut ribbon_actions = SpatialHudActions::default();
                        spatial.render_categorized_ribbon_deck(
                            ui,
                            &theme,
                            &mut canvas,
                            &mut build,
                            &members,
                            false,
                            "",
                            &mut ribbon_actions,
                            cap_w,
                            win_w < 640.0,
                        );
                    });
                    ribbon_right = deck_resp.response.rect.right();

                    let row_w = (cap_w - 14.0).max(160.0);
                    let comp_resp = egui::Frame::new()
                        .stroke(egui::Stroke::new(1.0, egui::Color32::TRANSPARENT))
                        .inner_margin(egui::Margin::same(6))
                        .show(ui, |ui| {
                            ui.set_width(row_w);
                            ui.horizontal(|ui| {
                                ui.set_width(row_w);
                                ui.label("Prompt");
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    let _ = ui.add_sized(egui::Vec2::splat(24.0), egui::Button::new(">"));
                                });
                            });
                        });
                    composer_right = comp_resp.response.rect.right();
                });
                assert!(
                    (ribbon_right - composer_right).abs() <= 0.75,
                    "Ribbon deck right ({ribbon_right:.2}) and Composer right ({composer_right:.2}) misaligned at {win_w}px"
                );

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
                assert!(
                    ui.min_rect().right() <= win_w + 0.5,
                    "Update 9/10 UI overflowed {win_w}px viewport (right={})",
                    ui.min_rect().right()
                );
            });
            out.textures_delta.clear();
        }
    }

    #[test]
    fn test_v0920_milestone_release_view_mode_switcher_and_version_bump() {
        use crate::views::universal_canvas::UniversalCanvasState;

        assert_eq!(env!("CARGO_PKG_VERSION"), "1.0.6");

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        assert_eq!(spatial.active_view_mode, ViewportViewMode::Isometric3D);
        assert!(!spatial.view_mode_menu_open);

        // Verify all Camera Presets and Inspection Modes update camera & canvas state cleanly
        for &mode in ViewportViewMode::CAMERA_PRESETS {
            let mut actions = SpatialHudActions::default();
            spatial.apply_viewport_view_mode(mode, &mut build, &mut canvas, &mut actions);
            assert_eq!(spatial.active_view_mode, mode);
            assert!(!spatial.view_mode_menu_open);
            assert!(canvas.globe_mode);
        }

        let mut xray_actions = SpatialHudActions::default();
        spatial.apply_viewport_view_mode(
            ViewportViewMode::ConcreteXRay,
            &mut build,
            &mut canvas,
            &mut xray_actions,
        );
        assert!(canvas.concrete_xray_mode);
        assert!(canvas.rebar_3d_visible);
        assert!(xray_actions.sync_fem_and_earth);

        let mut sec_actions = SpatialHudActions::default();
        spatial.apply_viewport_view_mode(
            ViewportViewMode::SectionCutView,
            &mut build,
            &mut canvas,
            &mut sec_actions,
        );
        assert!(canvas.section_box.enabled);
        assert!(sec_actions.sync_fem_and_earth);

        // Render Multi-Mode View Switcher popover open across Desktop/Tablet/Mobile without overflow
        spatial.view_mode_menu_open = true;
        spatial.composer_had_focus = true;
        let members = Vec::new();
        let projects = Vec::new();
        let mut ai = crate::views::ai_assistant::AiAssistantView::default();
        let mut db_components = Vec::new();
        let ctx = egui::Context::default();
        let theme = MacTheme::default();
        for (win_w, win_h) in [(1280.0_f32, 840.0_f32), (820.0, 900.0), (390.0, 844.0)] {
            let raw = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, win_h))),
                ..Default::default()
            };
            let mut out = ctx.run_ui(raw, |ui| {
                let mut ribbon_actions = SpatialHudActions::default();
                let cap_w = (win_w - 34.0).min(980.0);
                spatial.render_categorized_ribbon_deck(
                    ui,
                    &theme,
                    &mut canvas,
                    &mut build,
                    &members,
                    false,
                    "",
                    &mut ribbon_actions,
                    cap_w,
                    win_w < 640.0,
                );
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
                assert!(
                    ui.min_rect().right() <= win_w + 0.5,
                    "View Modes popover overflowed {win_w}px viewport (right={})",
                    ui.min_rect().right()
                );
            });
            out.textures_delta.clear();
        }
    }

    #[test]
    fn test_v0922_eigenthink_9b_orchestrator_compositional_tools_self_repair_and_compaction() {
        use crate::core::agent_tools::{
            execute_headless_tool, gemini_function_declarations, registered_tool_names,
            tool_schema_for_names, GeminiToolCall,
        };
        use crate::core::lifecycle_ops::SiteEnvironmentalCoupling;
        use crate::core::web_bridge::{
            parse_webllm_geobim_turn, WebLlmChatReply,
        };
        use crate::core::{BimCommandBus, BimProject};
        use crate::views::universal_canvas::UniversalCanvasState;

        // 1. Registered tools expanded 30 -> 34 with compositional primitives & schema lookup
        let names = registered_tool_names();
        assert_eq!(names.len(), 42);
        assert!(names.contains(&"batch_bim_commands"));
        assert!(names.contains(&"run_what_if_branch"));
        let decls = gemini_function_declarations();
        assert_eq!(decls[0]["functionDeclarations"].as_array().unwrap().len(), 42);
        let filtered = tool_schema_for_names(&["resize_column", "batch_bim_commands"]);
        assert_eq!(filtered.as_array().unwrap().len(), 2);

        // 2. batch_bim_commands executes atomically inside 1 undo snapshot & rolls back on error
        let mut bus = BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        let site = SiteEnvironmentalCoupling::default();
        let initial_walls = bus.project.walls.len();
        let initial_undo = bus.undo_stack.len();

        let bad_batch = execute_headless_tool(
            &GeminiToolCall {
                name: "batch_bim_commands".to_string(),
                args: serde_json::json!({
                    "atomic": true,
                    "operations": [
                        { "tool": "draw_bim_element", "arguments": { "kind": "wall", "start_m": [0, 0], "end_m": [4, 0] } },
                        { "tool": "nonexistent_tool", "arguments": {} }
                    ]
                }),
            },
            &mut bus,
            &site,
            (-6.2088, 106.8456),
            0,
            false,
        );
        assert!(!bad_batch.ok);
        assert_eq!(bus.project.walls.len(), initial_walls, "Atomic batch must roll back on error");
        assert_eq!(bus.undo_stack.len(), initial_undo);

        let good_batch = execute_headless_tool(
            &GeminiToolCall {
                name: "batch_bim_commands".to_string(),
                args: serde_json::json!({
                    "label": "Two walls",
                    "atomic": true,
                    "operations": [
                        { "tool": "draw_bim_element", "arguments": { "kind": "wall", "start_m": [0, 0], "end_m": [5, 0] } },
                        { "tool": "draw_bim_element", "arguments": { "kind": "wall", "start_m": [5, 0], "end_m": [5, 4] } }
                    ]
                }),
            },
            &mut bus,
            &site,
            (-6.2088, 106.8456),
            0,
            false,
        );
        assert!(good_batch.ok, "Batch failed: {}", good_batch.summary);
        assert_eq!(bus.project.walls.len(), initial_walls + 2);
        assert_eq!(bus.undo_stack.len(), initial_undo + 1, "Batch must collapse into 1 Undo snapshot");
        assert!(bus.undo().is_some());
        assert_eq!(bus.project.walls.len(), initial_walls);

        // 3. run_what_if_branch simulates in sandbox without mutating live project unless commit_if_improved
        let col_id = bus.project.columns[0].id;
        let orig_col_w = bus.project.columns[0].width_mm;
        let what_if = execute_headless_tool(
            &GeminiToolCall {
                name: "run_what_if_branch".to_string(),
                args: serde_json::json!({
                    "label": "Test larger column",
                    "commit_if_improved": false,
                    "operations": [
                        { "tool": "resize_column", "arguments": { "column_id": col_id, "width_mm": orig_col_w + 150.0, "depth_mm": orig_col_w + 150.0 } }
                    ]
                }),
            },
            &mut bus,
            &site,
            (-6.2088, 106.8456),
            0,
            false,
        );
        assert!(what_if.ok, "What-if failed: {}", what_if.summary);
        assert!(!what_if.mutated_bim);
        assert_eq!(what_if.result_json["committed"].as_bool(), Some(false));
        assert!((bus.project.columns[0].width_mm - orig_col_w).abs() < 1e-6);

        // 4. Malformed <tool_call> detection, duplicate signature & KV compaction helpers
        let malformed = parse_webllm_geobim_turn("<tool_call>{\"name\": \"resize_column\", bad}</tool_call>");
        assert!(malformed.calls.is_empty());
        assert!(!malformed.parse_errors.is_empty());

        let sig_a = SpatialWorkspaceState::build_webllm_tool_signature(&[GeminiToolCall {
            name: "inspect_model".into(),
            args: serde_json::json!({ "include_elements": true }),
        }]);
        let sig_b = SpatialWorkspaceState::build_webllm_tool_signature(&[GeminiToolCall {
            name: "inspect_model".into(),
            args: serde_json::json!({ "include_elements": true }),
        }]);
        assert_eq!(sig_a, sig_b);

        let mut msgs = vec![
            serde_json::json!({"role":"user","content":"start"}),
            serde_json::json!({"role":"user","content": serde_json::json!({"deterministic_tool_results":[{"name":"inspect_model","summary":"s1","ok":true}]}).to_string()}),
            serde_json::json!({"role":"user","content": serde_json::json!({"deterministic_tool_results":[{"name":"run_structural_audit","summary":"s2","ok":true}]}).to_string()}),
            serde_json::json!({"role":"user","content": serde_json::json!({"deterministic_tool_results":[{"name":"run_what_if_branch","summary":"s3","ok":true}]}).to_string()}),
        ];
        SpatialWorkspaceState::compact_webllm_tool_loop_messages(&mut msgs, 2);
        assert!(msgs[1]["content"].as_str().unwrap().starts_with("[Compacted Tool Obs]:"));
        assert!(msgs[2]["content"].as_str().unwrap().contains("deterministic_tool_results"));
        assert!(msgs[3]["content"].as_str().unwrap().contains("deterministic_tool_results"));

        // 5. handle_webllm_reply handles depth > 4 cleanly (budget 8) & preserves 1-turn atomic Undo
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus = BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        let mut ai = crate::views::ai_assistant::AiAssistantView::default();
        let members = Vec::new();

        spatial.webllm_tool_loop_depth = 5;
        let _ = spatial.handle_webllm_reply(
            WebLlmChatReply {
                request_id: 99,
                model: "Qwen3.5-4B-q4f16_1-MLC".into(),
                ok: true,
                text: "Berdasarkan analisis struktur SRPMK, kekakuan portal dan daktilitas terpenuhi."
                    .into(),
                error: None,
            },
            &mut canvas,
            &mut build,
            &mut ai,
        );
        assert!(ai.chat_history.last().unwrap().message.contains("SRPMK"));

        // 6. Verify Goal-Driven system prompt & index.html WebGPU KV-cache / token settings
        let sys_prompt = spatial.build_webllm_geobim_system_prompt(&canvas, &build.bim_bus.project, &members);
        assert!(sys_prompt.contains("Goal-Driven Multi-Step Loop"));
        assert!(sys_prompt.contains("batch_bim_commands"));
        assert!(sys_prompt.contains("run_what_if_branch"));

        let html = include_str!("../../../index.html");
        assert!(html.contains("context_window_size: 8192"));
        assert!(html.contains(": 2048"));
    }

    #[test]
    fn test_v0923_unified_layer2_view_modes_project_browser_and_contextual_tools() {
        use crate::core::TerrainSculptBrush;
        use crate::views::build::Ground3DAuthorTool;
        use crate::views::universal_canvas::{UniversalCanvasState, UniversalCanvasTool};

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let vault_projects = Vec::new();

        // 1. View Modes opens inside Dynamic Island Layer-2 Focus Mode
        spatial.toggle_exclusive_drawer("view_modes");
        assert!(spatial.view_mode_menu_open);
        assert_eq!(
            spatial.active_focus_layer_info(false),
            Some(("View Modes", AppIcon::Cube3D))
        );

        // 2. Contextual Active Tool detection covers 2D CAD, 3D BIM, and Terraform tools
        canvas.active_tool = UniversalCanvasTool::Line;
        assert_eq!(
            spatial.active_contextual_tool_info(&build, &canvas),
            Some(("Line 2D", UniversalCanvasTool::Line.app_icon()))
        );
        spatial.reset_manual_tools_to_orbit(&mut build, &mut canvas);
        assert!(spatial.active_contextual_tool_info(&build, &canvas).is_none());

        build.ground_author_tool = Ground3DAuthorTool::Column;
        assert_eq!(
            spatial.active_contextual_tool_info(&build, &canvas),
            Some(("Column 3D", AppIcon::Column))
        );
        spatial.reset_manual_tools_to_orbit(&mut build, &mut canvas);
        assert!(spatial.active_contextual_tool_info(&build, &canvas).is_none());

        canvas.terrain_sculpt.active_brush = Some(TerrainSculptBrush::Raise);
        assert_eq!(
            spatial.active_contextual_tool_info(&build, &canvas),
            Some(("Terraform Brush", AppIcon::Mountain))
        );
        spatial.reset_manual_tools_to_orbit(&mut build, &mut canvas);
        assert!(spatial.active_contextual_tool_info(&build, &canvas).is_none());

        // 3. Verify View Modes, Contextual Tool decks, and Project Browser align to cap_w with zero overflow
        let ctx = egui::Context::default();
        let theme = MacTheme::default();
        for (win_w, win_h) in [(1280.0_f32, 840.0_f32), (820.0, 900.0), (390.0, 844.0)] {
            let cap_w = (win_w - 34.0).min(980.0);
            let row_w = (cap_w - 14.0).max(160.0);

            // (a) View Modes Layer-2 deck
            spatial.toggle_exclusive_drawer("view_modes");
            let raw = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, win_h))),
                ..Default::default()
            };
            let mut out = ctx.run_ui(raw, |ui| {
                let mut vm_right = 0.0_f32;
                let mut comp_right = 0.0_f32;
                ui.vertical(|ui| {
                    ui.set_width(cap_w);
                    ui.set_max_width(cap_w);
                    let resp = ui.vertical(|ui| {
                        let mut actions = SpatialHudActions::default();
                        spatial.render_view_modes_layer2_deck(
                            ui,
                            &theme,
                            &mut canvas,
                            &mut build,
                            &mut actions,
                            cap_w,
                        );
                    });
                    vm_right = resp.response.rect.right();
                    let comp = egui::Frame::new()
                        .stroke(egui::Stroke::new(1.0, egui::Color32::TRANSPARENT))
                        .inner_margin(egui::Margin::same(6))
                        .show(ui, |ui| {
                            ui.set_width(row_w);
                            ui.label("Composer");
                        });
                    comp_right = comp.response.rect.right();
                });
                assert!(
                    (vm_right - comp_right).abs() <= 0.75,
                    "View Modes Layer-2 right ({vm_right:.2}) != Composer right ({comp_right:.2}) at {win_w}px"
                );
                assert!(ui.min_rect().right() <= win_w + 0.5);
            });
            out.textures_delta.clear();

            // (b) Contextual Tool decks: Line 2D, Column 3D, Terraform Brush
            for &(case_name, set_line, set_col, set_terr) in &[
                ("Line 2D", true, false, false),
                ("Column 3D", false, true, false),
                ("Terraform Brush", false, false, true),
            ] {
                spatial.reset_manual_tools_to_orbit(&mut build, &mut canvas);
                if set_line {
                    canvas.active_tool = UniversalCanvasTool::Line;
                } else if set_col {
                    build.ground_author_tool = Ground3DAuthorTool::Column;
                } else if set_terr {
                    canvas.terrain_sculpt.active_brush = Some(TerrainSculptBrush::Raise);
                }
                let (tool_title, tool_icon) = spatial
                    .active_contextual_tool_info(&build, &canvas)
                    .expect("contextual tool must be active");
                assert_eq!(tool_title, case_name);

                let raw = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, win_h))),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(raw, |ui| {
                    let mut tool_right = 0.0_f32;
                    let mut comp_right = 0.0_f32;
                    ui.vertical(|ui| {
                        ui.set_width(cap_w);
                        ui.set_max_width(cap_w);
                        let resp = ui.vertical(|ui| {
                            let mut actions = SpatialHudActions::default();
                            spatial.render_contextual_tool_layer2_deck(
                                ui,
                                &theme,
                                &mut canvas,
                                &mut build,
                                &mut actions,
                                cap_w,
                                tool_title,
                                tool_icon,
                            );
                        });
                        tool_right = resp.response.rect.right();
                        let comp = egui::Frame::new()
                            .stroke(egui::Stroke::new(1.0, egui::Color32::TRANSPARENT))
                            .inner_margin(egui::Margin::same(6))
                            .show(ui, |ui| {
                                ui.set_width(row_w);
                                ui.label("Composer");
                            });
                        comp_right = comp.response.rect.right();
                    });
                    assert!(
                        (tool_right - comp_right).abs() <= 0.75,
                        "Contextual Tool '{tool_title}' right ({tool_right:.2}) != Composer right ({comp_right:.2}) at {win_w}px"
                    );
                    assert!(ui.min_rect().right() <= win_w + 0.5);
                });
                out.textures_delta.clear();
            }

            // (c) Project Browser Layer-2 tray alignment
            spatial.reset_manual_tools_to_orbit(&mut build, &mut canvas);
            spatial.toggle_exclusive_drawer("project_browser");
            assert_eq!(
                spatial.active_focus_layer_info(false),
                Some(("Project Browser", AppIcon::Layers))
            );
            let raw = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, win_h))),
                ..Default::default()
            };
            let mut out = ctx.run_ui(raw, |ui| {
                let mut pb_right = 0.0_f32;
                let mut comp_right = 0.0_f32;
                ui.vertical(|ui| {
                    ui.set_width(cap_w);
                    ui.set_max_width(cap_w);
                    let resp = ui.vertical(|ui| {
                        let mut actions = SpatialHudActions::default();
                        spatial.render_project_browser_ribbon_deck(
                            ui,
                            &theme,
                            &mut canvas,
                            &mut build,
                            &vault_projects,
                            &mut actions,
                            cap_w,
                        );
                    });
                    pb_right = resp.response.rect.right();
                    let comp = egui::Frame::new()
                        .stroke(egui::Stroke::new(1.0, egui::Color32::TRANSPARENT))
                        .inner_margin(egui::Margin::same(6))
                        .show(ui, |ui| {
                            ui.set_width(row_w);
                            ui.label("Composer");
                        });
                    comp_right = comp.response.rect.right();
                });
                assert!(
                    (pb_right - comp_right).abs() <= 0.75,
                    "Project Browser Layer-2 right ({pb_right:.2}) != Composer right ({comp_right:.2}) at {win_w}px"
                );
                assert!(ui.min_rect().right() <= win_w + 0.5);
            });
            out.textures_delta.clear();
        }
    }

    #[test]
    fn test_v0924_eigenthink_download_progress_replaces_copilot_and_auto_runs_when_ready() {
        use crate::core::web_bridge::WebLlmEngineSnapshot;
        use crate::views::ai_assistant::AiAssistantView;

        // 1. Legacy "EigenAI Copilot" branding removed from welcome/reset threads
        let mut ai = AiAssistantView::default();
        assert!(!ai.chat_history[0].message.contains("EigenAI Copilot"));
        assert!(ai.chat_history[0].message.contains("EigenThink"));

        let mut spatial = SpatialWorkspaceState::default();
        spatial.start_new_conversation(&mut ai);
        assert!(!ai.chat_history[0].message.contains("EigenAI Copilot"));
        assert!(ai.chat_history[0].message.contains("EigenThink"));

        // 2. Live download snapshot detection transitions & WebGPU error preservation
        let armed_idle = WebLlmEngineSnapshot {
            supported: true,
            status: "idle".to_string(),
            ..Default::default()
        };
        assert!(spatial.apply_eigenthink_auto_lifecycle_snapshot(&armed_idle));
        assert_eq!(spatial.agent_model, AgentModelChoice::WebLlmLocal);
        assert!(spatial.is_eigenthink_downloading_snapshot(&armed_idle));

        let loading_snap = WebLlmEngineSnapshot {
            supported: true,
            status: "loading".to_string(),
            progress: 0.42,
            progress_text: "Fetching param shard 4/12 (Qwen3.5-4B-q4f16_1-MLC)...".to_string(),
            busy: true,
            ready: false,
            ..Default::default()
        };
        assert!(spatial.is_eigenthink_downloading_snapshot(&loading_snap));

        let err_snap = WebLlmEngineSnapshot {
            supported: true,
            status: "error".to_string(),
            last_error: "Network timeout fetching weight shard".to_string(),
            ..Default::default()
        };
        assert!(!spatial.apply_eigenthink_auto_lifecycle_snapshot(&err_snap));
        assert_eq!(spatial.agent_model, AgentModelChoice::WebLlmLocal);

        let ready_snap = WebLlmEngineSnapshot {
            supported: true,
            status: "ready".to_string(),
            progress: 1.0,
            ready: true,
            ..Default::default()
        };
        assert!(!spatial.is_eigenthink_downloading_snapshot(&ready_snap));

        let unsupported_snap = WebLlmEngineSnapshot {
            supported: false,
            status: "unsupported".to_string(),
            ..Default::default()
        };
        assert!(!spatial.is_eigenthink_downloading_snapshot(&unsupported_snap));

        // 3. Render Download Card (loading 42% full/compact + error retry) across Desktop/Tablet/Mobile
        let ctx = egui::Context::default();
        let theme = MacTheme::default();
        for (win_w, win_h) in [(1280.0_f32, 840.0_f32), (820.0, 900.0), (390.0, 844.0)] {
            let cap_w = (win_w - 34.0).min(980.0);
            let row_w = (cap_w - 14.0).max(160.0);
            for &(snap_ref, compact) in &[
                (&loading_snap, false),
                (&loading_snap, true),
                (&err_snap, true),
            ] {
                let raw = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, win_h))),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(raw, |ui| {
                    let mut card_right = 0.0_f32;
                    let mut comp_right = 0.0_f32;
                    ui.vertical(|ui| {
                        ui.set_width(cap_w);
                        ui.set_max_width(cap_w);
                        let card_resp = ui.vertical(|ui| {
                            spatial.render_eigenthink_download_card(
                                ui,
                                &theme,
                                snap_ref,
                                cap_w,
                                compact,
                            );
                        });
                        card_right = card_resp.response.rect.right();
                        let comp = egui::Frame::new()
                            .stroke(egui::Stroke::new(1.0, egui::Color32::TRANSPARENT))
                            .inner_margin(egui::Margin::same(6))
                            .show(ui, |ui| {
                                ui.set_width(row_w);
                                ui.label("Composer");
                            });
                        comp_right = comp.response.rect.right();
                    });
                    assert!(
                        (card_right - comp_right).abs() <= 0.75,
                        "EigenThink download card right ({card_right:.2}) != Composer right ({comp_right:.2}) at {win_w}px (compact={compact})"
                    );
                    assert!(ui.min_rect().right() <= win_w + 0.5);
                });
                out.textures_delta.clear();
            }
        }
    }

    #[test]
    fn test_v0925_enhanced_loading_screen_and_minimize_icon_right_flush_alignment() {
        use crate::views::universal_canvas::UniversalCanvasTool;

        // 1. Verify upgraded splash screen markup, stepper, and updated canvas copy in index.html
        let index_html = include_str!("../../../index.html");
        for req in [
            "eg-boot-steps",
            "eg-boot-step",
            "eg-hero-pills",
            "eg-hero-logo-wrap",
            "EigenThink 4B Local AI",
            "42 deterministic solvers",
            "S-100 to S-123",
        ] {
            assert!(
                index_html.contains(req),
                "index.html splash upgrade missing '{req}'"
            );
        }
        assert!(
            !index_html.contains("Autonomous AI Copilot"),
            "legacy 'Autonomous AI Copilot' copy should be replaced in index.html FEATURES"
        );

        // 2. Ensure right-aligned header buttons no longer indent 7px from right edge
        let ribbon_ui_src = include_str!("ribbon_ui.rs");
        let island_ui_src = include_str!("island_ui.rs");
        assert!(
            !ribbon_ui_src.contains("ui.add_space(7.0);"),
            "ribbon_ui.rs must not indent right-aligned Minimize/Close buttons by 7px"
        );
        assert!(
            !island_ui_src.contains("ui.add_space(7.0);"),
            "island_ui.rs must not indent compact Dynamic Island right utilities by 7px"
        );

        // 3. Verify Row A / Minimize flush right alignment with Toolbox tray & Composer across 1280/820/390px
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let members = Vec::new();
        let ctx = egui::Context::default();
        let theme = MacTheme::default();

        for (win_w, win_h) in [(1280.0_f32, 840.0_f32), (820.0, 900.0), (390.0, 844.0)] {
            let cap_w = if win_w < 640.0 {
                (win_w - 34.0).clamp(160.0, 402.0)
            } else {
                ((win_w * 0.78).clamp(540.0, 1260.0).min(win_w - 24.0) - 18.0).max(160.0)
            };
            let row_w = (cap_w - 14.0).max(160.0);

            // (a) Layer-1 Categorized Ribbon Deck flush with Composer & Toolbox right edge
            spatial.reset_manual_tools_to_orbit(&mut build, &mut canvas);
            let raw = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, win_h))),
                ..Default::default()
            };
            let mut out = ctx.run_ui(raw, |ui| {
                let mut deck_right = 0.0_f32;
                let mut comp_right = 0.0_f32;
                ui.vertical(|ui| {
                    ui.set_width(cap_w);
                    ui.set_max_width(cap_w);
                    let resp = ui.vertical(|ui| {
                        let mut actions = SpatialHudActions::default();
                        spatial.render_categorized_ribbon_deck(
                            ui,
                            &theme,
                            &mut canvas,
                            &mut build,
                            &members,
                            false,
                            "",
                            &mut actions,
                            cap_w,
                            win_w < 640.0,
                        );
                    });
                    deck_right = resp.response.rect.right();
                    let comp = egui::Frame::new()
                        .stroke(egui::Stroke::new(1.0, egui::Color32::TRANSPARENT))
                        .inner_margin(egui::Margin::same(6))
                        .show(ui, |ui| {
                            ui.set_width(row_w);
                            ui.label("Composer");
                        });
                    comp_right = comp.response.rect.right();
                });
                assert!(
                    (deck_right - comp_right).abs() <= 1.0,
                    "Ribbon deck + Minimize right ({deck_right:.2}) != Composer right ({comp_right:.2}) at {win_w}px"
                );
                assert!(ui.min_rect().right() <= win_w + 0.5);
            });
            out.textures_delta.clear();

            // (b) Layer-2 Contextual Tool Deck (Line 2D) flush with Composer & Toolbox right edge
            canvas.active_tool = UniversalCanvasTool::Line;
            let raw_ctx = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, win_h))),
                ..Default::default()
            };
            let mut out_ctx = ctx.run_ui(raw_ctx, |ui| {
                let mut ctx_right = 0.0_f32;
                let mut comp_right = 0.0_f32;
                ui.vertical(|ui| {
                    ui.set_width(cap_w);
                    ui.set_max_width(cap_w);
                    let resp = ui.vertical(|ui| {
                        let mut actions = SpatialHudActions::default();
                        spatial.render_contextual_tool_layer2_deck(
                            ui,
                            &theme,
                            &mut canvas,
                            &mut build,
                            &mut actions,
                            cap_w,
                            "Line 2D",
                            UniversalCanvasTool::Line.app_icon(),
                        );
                    });
                    ctx_right = resp.response.rect.right();
                    let comp = egui::Frame::new()
                        .stroke(egui::Stroke::new(1.0, egui::Color32::TRANSPARENT))
                        .inner_margin(egui::Margin::same(6))
                        .show(ui, |ui| {
                            ui.set_width(row_w);
                            ui.label("Composer");
                        });
                    comp_right = comp.response.rect.right();
                });
                assert!(
                    (ctx_right - comp_right).abs() <= 1.0,
                    "Contextual Tool deck + Minimize right ({ctx_right:.2}) != Composer right ({comp_right:.2}) at {win_w}px"
                );
                assert!(ui.min_rect().right() <= win_w + 0.5);
            });
            out_ctx.textures_delta.clear();
        }
    }

    #[test]
    fn test_v0926_splash_footer_box_sizing_and_icon_digitized_horse() {
        let index_html = include_str!("../../../index.html");
        for req in [
            "box-sizing: border-box",
            "100dvh",
            "safe-area-inset-bottom",
            "height - 178",
            "ICON_GRAPH_NODES",
            "ICON_GRAPH_EDGES",
            "artFront",
            "artHind",
            "#F48120",
            "#FAAD3F",
            "#404041",
        ] {
            assert!(
                index_html.contains(req),
                "index.html Update 7/10 missing '{req}'"
            );
        }
    }

    #[test]
    fn test_v0929_layer2_smart_inspector_properties_and_eigenthink_finetuned_weights() {
        use crate::core::web_bridge::{
            EIGENTHINK_FINETUNED_DEFAULT_HF_URL, EIGENTHINK_FINETUNED_DEFAULT_WASM_URL,
            EIGENTHINK_FINETUNED_MODEL_ID, EIGENTHINK_MODEL_ID, WebLlmChatReply,
            WebLlmConfigPrefs, normalize_eigenthink_https_url,
            resolve_eigenthink_weight_target,
        };
        use crate::core::{BimCommandBus, BimProject};
        use crate::views::universal_canvas::UniversalCanvasState;

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus = BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        let mut ai = crate::views::ai_assistant::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();
        let vault_projects = Vec::new();

        let col_id = build.bim_bus.project.columns[0].id;

        // 1. Layer-2 Frosted Tray Alignment & Zero-Overflow for Smart Inspector, Earth Site, and Properties
        let ctx = egui::Context::default();
        let theme = MacTheme::default();
        for (win_w, win_h) in [(1280.0_f32, 840.0_f32), (820.0, 900.0), (390.0, 844.0)] {
            let cap_w = (win_w - 34.0).min(980.0);
            let row_w = (cap_w - 14.0).max(160.0);
            let is_mobile = win_w < 640.0;

            // (a) Standalone Smart Inspector (Properties Ribbon Deck) for a 3D Column
            spatial.selected_target = Some(SmartSelectionTarget::Column(col_id));
            spatial.properties_ribbon_layer = PropertiesRibbonLayer::Root;
            let raw = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, win_h))),
                ..Default::default()
            };
            let mut out_insp = ctx.run_ui(raw, |ui| {
                let mut insp_right = 0.0_f32;
                let mut comp_right = 0.0_f32;
                ui.vertical(|ui| {
                    ui.set_width(cap_w);
                    ui.set_max_width(cap_w);
                    let resp = ui.vertical(|ui| {
                        let mut actions = SpatialHudActions::default();
                        spatial.render_properties_ribbon_deck(
                            ui,
                            &theme,
                            &mut canvas,
                            &mut build,
                            &mut ai,
                            &members,
                            &projects,
                            &mut db_components,
                            &mut actions,
                            cap_w,
                        );
                    });
                    insp_right = resp.response.rect.right();
                    let comp = egui::Frame::new()
                        .stroke(egui::Stroke::new(1.0, egui::Color32::TRANSPARENT))
                        .inner_margin(egui::Margin::same(6))
                        .show(ui, |ui| {
                            ui.set_width(row_w);
                            ui.label("Composer");
                        });
                    comp_right = comp.response.rect.right();
                });
                assert!(
                    (insp_right - comp_right).abs() <= 2.5,
                    "Smart Inspector Ribbon Deck right ({insp_right:.2}) != Composer right ({comp_right:.2}) at {win_w}px"
                );
                assert!(ui.min_rect().right() <= win_w + 0.5);
            });
            out_insp.textures_delta.clear();

            // (b) Standalone Earth Site Inspector (Properties Ribbon Deck)
            spatial.selected_target = Some(SmartSelectionTarget::EarthSite {
                lat: -6.2088,
                lon: 106.8456,
            });
            spatial.properties_ribbon_layer = PropertiesRibbonLayer::Root;
            let raw_site = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, win_h))),
                ..Default::default()
            };
            let mut out_site = ctx.run_ui(raw_site, |ui| {
                let mut site_right = 0.0_f32;
                let mut comp_right = 0.0_f32;
                ui.vertical(|ui| {
                    ui.set_width(cap_w);
                    ui.set_max_width(cap_w);
                    let resp = ui.vertical(|ui| {
                        let mut actions = SpatialHudActions::default();
                        spatial.render_properties_ribbon_deck(
                            ui,
                            &theme,
                            &mut canvas,
                            &mut build,
                            &mut ai,
                            &members,
                            &projects,
                            &mut db_components,
                            &mut actions,
                            cap_w,
                        );
                    });
                    site_right = resp.response.rect.right();
                    let comp = egui::Frame::new()
                        .stroke(egui::Stroke::new(1.0, egui::Color32::TRANSPARENT))
                        .inner_margin(egui::Margin::same(6))
                        .show(ui, |ui| {
                            ui.set_width(row_w);
                            ui.label("Composer");
                        });
                    comp_right = comp.response.rect.right();
                });
                assert!(
                    (site_right - comp_right).abs() <= 2.5,
                    "Earth Site Ribbon Deck right ({site_right:.2}) != Composer right ({comp_right:.2}) at {win_w}px"
                );
                assert!(ui.min_rect().right() <= win_w + 0.5);
            });
            out_site.textures_delta.clear();

            // (c) Standalone Properties Ribbon Deck (with & without selected Column)
            for selected in [None, Some(SmartSelectionTarget::Column(col_id))] {
                spatial.selected_target = selected;
                spatial.properties_ribbon_layer = PropertiesRibbonLayer::Root;
                let raw_prop = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, win_h))),
                    ..Default::default()
                };
                let mut out_prop = ctx.run_ui(raw_prop, |ui| {
                    let mut prop_right = 0.0_f32;
                    let mut comp_right = 0.0_f32;
                    ui.vertical(|ui| {
                        ui.set_width(cap_w);
                        ui.set_max_width(cap_w);
                        let resp = ui.vertical(|ui| {
                            let mut actions = SpatialHudActions::default();
                            spatial.render_properties_ribbon_deck(
                                ui,
                                &theme,
                                &mut canvas,
                                &mut build,
                                &mut ai,
                                &members,
                                &projects,
                                &mut db_components,
                                &mut actions,
                                cap_w,
                            );
                        });
                        prop_right = resp.response.rect.right();
                        let comp = egui::Frame::new()
                            .stroke(egui::Stroke::new(1.0, egui::Color32::TRANSPARENT))
                            .inner_margin(egui::Margin::same(6))
                            .show(ui, |ui| {
                                ui.set_width(row_w);
                                ui.label("Composer");
                            });
                        comp_right = comp.response.rect.right();
                    });
                    assert!(
                        (prop_right - comp_right).abs() <= 2.5,
                        "Properties Ribbon Deck right ({prop_right:.2}) != Composer right ({comp_right:.2}) at {win_w}px (sel={:?})",
                        selected.is_some()
                    );
                    assert!(ui.min_rect().right() <= win_w + 0.5);
                });
                out_prop.textures_delta.clear();
            }

            // (d) Project Browser Ribbon Deck on Desktop (1280px) with selected Column
            if !is_mobile && win_w >= 1200.0 {
                spatial.selected_target = Some(SmartSelectionTarget::Column(col_id));
                spatial.project_browser_ribbon_layer = ProjectBrowserRibbonLayer::Root;
                let raw_split = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, win_h))),
                    ..Default::default()
                };
                let mut out_split = ctx.run_ui(raw_split, |ui| {
                    let mut actions = SpatialHudActions::default();
                    spatial.render_project_browser_ribbon_deck(
                        ui,
                        &theme,
                        &mut canvas,
                        &mut build,
                        &vault_projects,
                        &mut actions,
                        cap_w,
                    );
                    assert!(ui.min_rect().right() <= win_w + 0.5);
                });
                out_split.textures_delta.clear();
            }
        }
        spatial.selected_target = None;

        // 2. Fine-Tuned EigenThink 9B Weight Resolution, Validation & Slash Commands
        let default_target = resolve_eigenthink_weight_target(&WebLlmConfigPrefs::default());
        assert_eq!(default_target.model_id, EIGENTHINK_MODEL_ID);
        assert!(!default_target.is_finetuned_custom);

        assert!(normalize_eigenthink_https_url("http://example.com/model", true).is_err());
        assert!(normalize_eigenthink_https_url("javascript:alert(1)", true).is_err());
        assert_eq!(
            normalize_eigenthink_https_url("https://models.eigengraph.net/eigenthink-4b", true).unwrap(),
            EIGENTHINK_FINETUNED_DEFAULT_HF_URL
        );
        assert_eq!(
            normalize_eigenthink_https_url(EIGENTHINK_FINETUNED_DEFAULT_WASM_URL, false).unwrap(),
            EIGENTHINK_FINETUNED_DEFAULT_WASM_URL
        );

        let custom_target = resolve_eigenthink_weight_target(&WebLlmConfigPrefs {
            model_id: EIGENTHINK_MODEL_ID.to_string(),
            custom_model_url: "https://models.eigengraph.net/eigenthink-4b".to_string(),
            custom_model_lib_url: EIGENTHINK_FINETUNED_DEFAULT_WASM_URL.to_string(),
            use_json_tool_router: true,
            workspace_profile_key: None,
            launchpad_dismissed: false,
            gpu_quality_tier_key: None,
            title_block_json: None,
        });
        assert!(custom_target.is_finetuned_custom);
        assert_eq!(custom_target.model_id, EIGENTHINK_FINETUNED_MODEL_ID);
        assert_eq!(custom_target.model_url, EIGENTHINK_FINETUNED_DEFAULT_HF_URL);
        assert_eq!(custom_target.model_lib_url, EIGENTHINK_FINETUNED_DEFAULT_WASM_URL);

        let _ = spatial.execute_spatial_input(
            "/eigenthink weights finetuned",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(spatial.webllm_model_id, EIGENTHINK_FINETUNED_MODEL_ID);
        assert_eq!(spatial.webllm_custom_model_url, EIGENTHINK_FINETUNED_DEFAULT_HF_URL);
        assert_eq!(spatial.webllm_custom_model_lib_url, EIGENTHINK_FINETUNED_DEFAULT_WASM_URL);

        let _ = spatial.execute_spatial_input(
            "/eigenthink weights reset",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(spatial.webllm_model_id, EIGENTHINK_MODEL_ID);
        assert!(spatial.webllm_custom_model_url.is_empty());
        assert!(spatial.webllm_custom_model_lib_url.is_empty());

        let html = include_str!("../../../index.html");
        for req in [
            "EIGENTHINK_FINETUNED_MODEL_ID",
            "resolveSavedOrQueryWeights",
            "Custom fine-tuned weights unavailable",
            "vram_required_MB",
        ] {
            assert!(html.contains(req), "index.html missing '{req}'");
        }

        // 3. End-to-End EigenThink Tool Execution of batch_bim_commands & run_what_if_branch
        let initial_walls = build.bim_bus.project.walls.len();
        let initial_undo = build.bim_bus.undo_stack.len();
        spatial.webllm_tool_loop_depth = SpatialWorkspaceState::WEBLLM_MAX_TOOL_LOOP_DEPTH;
        let _ = spatial.handle_webllm_reply(
            WebLlmChatReply {
                request_id: 201,
                model: EIGENTHINK_FINETUNED_MODEL_ID.to_string(),
                ok: true,
                text: "<think>Creating two perimeter walls and auditing the frame.</think><tool_call>{\"name\":\"batch_bim_commands\",\"arguments\":{\"label\":\"Two walls + audit\",\"atomic\":true,\"operations\":[{\"tool\":\"draw_bim_element\",\"arguments\":{\"kind\":\"wall\",\"start_m\":[0,0],\"end_m\":[5,0]}},{\"tool\":\"draw_bim_element\",\"arguments\":{\"kind\":\"wall\",\"start_m\":[5,0],\"end_m\":[5,4]}},{\"tool\":\"run_structural_audit\",\"arguments\":{}}]}}</tool_call>".to_string(),
                error: None,
            },
            &mut canvas,
            &mut build,
            &mut ai,
        );
        assert_eq!(build.bim_bus.project.walls.len(), initial_walls + 2);
        assert_eq!(
            build.bim_bus.undo_stack.len(),
            initial_undo + 1,
            "EigenThink batch_bim_commands turn must collapse into 1 atomic Undo snapshot"
        );
        assert!(
            ai.chat_history.last().unwrap().message.contains("batch_bim_commands"),
            "Expected batch_bim_commands summary in EigenThink chat history"
        );

        let undo_after_batch = build.bim_bus.undo_stack.len();
        spatial.webllm_tool_loop_depth = SpatialWorkspaceState::WEBLLM_MAX_TOOL_LOOP_DEPTH;
        let _ = spatial.handle_webllm_reply(
            WebLlmChatReply {
                request_id: 202,
                model: EIGENTHINK_FINETUNED_MODEL_ID.to_string(),
                ok: true,
                text: "<think>Testing column upsize via what-if branch before committing.</think><tool_call>{\"name\":\"run_what_if_branch\",\"arguments\":{\"label\":\"Upsize Col 1\",\"commit_if_improved\":true,\"operations\":[{\"tool\":\"resize_column\",\"arguments\":{\"column_id\":1,\"width_mm\":600,\"depth_mm\":600}}]}}</tool_call>".to_string(),
                error: None,
            },
            &mut canvas,
            &mut build,
            &mut ai,
        );
        let whatif_msg = &ai.chat_history.last().unwrap().message;
        assert!(
            whatif_msg.contains("run_what_if_branch") && !whatif_msg.contains("FAILED"),
            "Expected successful run_what_if_branch summary in EigenThink reply, got: {whatif_msg}"
        );
        assert!(build.bim_bus.undo_stack.len() >= undo_after_batch);
    }

    #[test]
    fn test_v0930_milestone_release_version_bump_and_capabilities() {
        assert_eq!(env!("CARGO_PKG_VERSION"), "1.0.6");
        assert!(include_str!("../../../index.html").contains("v1.0.6"));
        assert!(include_str!("../../../sw.js").contains("eigengraph-pwa-v1.0.6-cf1"));
        assert!(crate::views::settings::ENGINEERING_MATH_CATALOG
            .iter()
            .any(|s| s.title.contains("Cook-Torrance") || s.capabilities.contains("Cook-Torrance")));
    }

    #[test]
    fn test_v0931_3d_force_diagrams_load_combos_and_slash_commands() {
        use crate::core::{ForceDiagramKind, LoadCombinationPreset};

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus = crate::core::BimCommandBus::from_project(
            BimProject::sample_bimcraft_building(),
        );
        let mut ai = AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        let _ = spatial.execute_spatial_input(
            "/bmd",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(canvas.force_diagram_mode, ForceDiagramKind::BendingMoment);
        let snap = canvas
            .cached_force_diagram_snapshot
            .as_ref()
            .expect("/bmd should solve and cache force diagram snapshot");
        assert!(!snap.members.is_empty());
        assert!(snap.peak_moment_knm > 0.0);

        let _ = spatial.execute_spatial_input(
            "/combo lc4",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(canvas.force_diagram_combo, LoadCombinationPreset::Lc4_12D10E10L);
        assert_eq!(
            canvas
                .cached_force_diagram_snapshot
                .as_ref()
                .unwrap()
                .combination,
            LoadCombinationPreset::Lc4_12D10E10L
        );

        let _ = spatial.execute_spatial_input(
            "/sfd 1.5",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(canvas.force_diagram_mode, ForceDiagramKind::ShearForce);
        assert!((canvas.force_diagram_scale - 1.5).abs() < 1e-4);

        let _ = spatial.execute_spatial_input(
            "/afd",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(canvas.force_diagram_mode, ForceDiagramKind::AxialForce);

        let _ = spatial.execute_spatial_input(
            "/reactions",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(canvas.force_diagram_mode, ForceDiagramKind::SupportReactions);
        assert!(
            !canvas
                .cached_force_diagram_snapshot
                .as_ref()
                .unwrap()
                .reactions
                .is_empty(),
            "/reactions should compute nodal support reaction vectors"
        );

        let _ = spatial.execute_spatial_input(
            "/combo env",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(canvas.force_diagram_combo, LoadCombinationPreset::EnvelopeMax);

        let _ = spatial.execute_spatial_input(
            "/reactions off",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(canvas.force_diagram_mode, ForceDiagramKind::Off);

        // Verify lens synchronization & ribbon responsiveness
        spatial.apply_lens_to_views(SpatialLens::BendingMoment, &mut build, &mut canvas);
        assert_eq!(canvas.force_diagram_mode, ForceDiagramKind::BendingMoment);
        spatial.apply_lens_to_views(SpatialLens::Clean, &mut build, &mut canvas);
        assert_eq!(canvas.force_diagram_mode, ForceDiagramKind::Off);
    }

    #[test]
    fn test_v0932_hardware_shadows_slash_command_and_default_state() {
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let mut ai = AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        assert!(
            canvas.hardware_shadows_enabled,
            "Hardware 2048px PCF depth shadows must default to enabled"
        );
        assert!(canvas.webgpu_earth.hardware_shadows_enabled);

        let _ = spatial.execute_spatial_input(
            "/shadows off",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(!canvas.hardware_shadows_enabled);

        let _ = spatial.execute_spatial_input(
            "/shadows on",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(canvas.hardware_shadows_enabled);

        let _ = spatial.execute_spatial_input(
            "/shadows",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(!canvas.hardware_shadows_enabled);
    }

    #[test]
    fn test_v0933_multi_select_copy_move_array_delete_slash_commands() {
        use crate::core::BimElementKind;

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus = crate::core::BimCommandBus::from_project(
            BimProject::sample_bimcraft_building(),
        );
        let mut ai = AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        let init_cols = build.bim_bus.project.columns.len();
        let col0_id = build.bim_bus.project.columns[0].id;
        let col1_id = build.bim_bus.project.columns[1].id;
        let col0_x = build.bim_bus.project.columns[0].pos.0;

        // 1. Shift+Click toggle behavior
        canvas.set_single_bim_selection(Some((BimElementKind::Column, col0_id)));
        assert_eq!(canvas.selected_bim_elements.len(), 1);
        canvas.toggle_bim_selection((BimElementKind::Column, col1_id));
        assert_eq!(canvas.selected_bim_elements.len(), 2);
        canvas.toggle_bim_selection((BimElementKind::Column, col0_id));
        assert_eq!(canvas.selected_bim_elements, vec![(BimElementKind::Column, col1_id)]);

        // 2. /select columns + /move + /copy + /array + /delete-selected + /select clear
        let _ = spatial.execute_spatial_input(
            "/select columns",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(canvas.selected_bim_elements.len(), init_cols);

        let _ = spatial.execute_spatial_input(
            "/move 500 0",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!((build.bim_bus.project.columns[0].pos.0 - (col0_x + 500.0)).abs() < 1e-6);

        let _ = spatial.execute_spatial_input(
            "/copy 3000 0",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(build.bim_bus.project.columns.len(), init_cols * 2);

        // Select just the first column and create a 2x1 grid + 1 story array -> +3 columns
        canvas.set_single_bim_selection(Some((BimElementKind::Column, col0_id)));
        let _ = spatial.execute_spatial_input(
            "/array 2 4000 1 0 1",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(build.bim_bus.project.columns.len(), init_cols * 2 + 3);

        // Delete selected column
        let before_del = build.bim_bus.project.columns.len();
        let _ = spatial.execute_spatial_input(
            "/delete-selected",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(build.bim_bus.project.columns.len(), before_del - 1);
        assert!(canvas.selected_bim_elements.is_empty());

        // Select all & clear
        let _ = spatial.execute_spatial_input(
            "/select all",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(!canvas.selected_bim_elements.is_empty());
        let _ = spatial.execute_spatial_input(
            "/select clear",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(canvas.selected_bim_elements.is_empty());
    }

    #[test]
    fn test_v0934_section_box_face_drag_and_commands() {
        use crate::views::universal_canvas::SectionBoxFaceHandle;

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus = crate::core::BimCommandBus::from_project(
            BimProject::sample_bimcraft_building(),
        );
        let mut ai = AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        // 1. /section-box on & face centers
        let _ = spatial.execute_spatial_input(
            "/section-box on",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(canvas.section_box.enabled);
        assert!(canvas.section_box.show_wireframe);
        for &face in SectionBoxFaceHandle::ALL_FACES {
            assert!(canvas.section_box.face_center_enu(face).is_some());
        }

        // 2. Face drag snapping + >= 0.75 m minimum span clamp
        let (smin, smax) = canvas.section_box.normalized_bounds();
        canvas
            .section_box
            .apply_face_drag(SectionBoxFaceHandle::MaxX, smin, smax, -2.35, 0.25);
        assert!((canvas.section_box.max_enu_m[0] - (smax[0] - 2.25)).abs() < 1e-4);

        canvas
            .section_box
            .apply_face_drag(SectionBoxFaceHandle::MinX, smin, smax, 500.0, 0.25);
        assert!(
            canvas.section_box.max_enu_m[0] - canvas.section_box.min_enu_m[0] >= 0.74,
            "Section-box face drag must prevent inversion (< 0.75m span)"
        );

        canvas
            .section_box
            .apply_face_drag(SectionBoxFaceHandle::MaxZ, smin, smax, -1.5, 0.25);
        assert!((canvas.section_box.max_enu_m[2] - (smax[2] - 1.5)).abs() < 1e-4);

        // 3. /section-box cage & z & off
        let _ = spatial.execute_spatial_input(
            "/section-box cage",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(!canvas.section_box.show_wireframe);

        let _ = spatial.execute_spatial_input(
            "/section-box z 4.5",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(canvas.section_box.enabled);
        assert!(canvas.section_box.level_cut_mode);
        assert!((canvas.section_box.max_enu_m[2] - 4.5).abs() < 1e-4);

        let _ = spatial.execute_spatial_input(
            "/section-box off",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(!canvas.section_box.enabled);
    }

    #[test]
    fn test_v0935_layer2_studio_drawer_chrome_parity_and_eigenthink_tool_timeline() {
        use crate::core::web_bridge::{
            WebLlmChatReply, WebLlmEngineSnapshot, EIGENTHINK_MODEL_ID,
        };
        use crate::core::{BimCommandBus, BimProject};
        use crate::views::universal_canvas::UniversalCanvasState;

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus = BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        let mut ai = AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        let ctx = egui::Context::default();
        let theme = MacTheme::default();

        // 1. Verify render_layer2_frosted_drawer_tray flush right-edge parity vs Composer across Desktop/Tablet/Mobile
        for (win_w, win_h) in [(1280.0_f32, 840.0_f32), (820.0, 900.0), (390.0, 844.0)] {
            let cap_w = (win_w - 34.0).min(980.0);
            let row_w = (cap_w - 14.0).max(160.0);
            let raw = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, win_h))),
                ..Default::default()
            };
            let mut out = ctx.run_ui(raw, |ui| {
                let mut tray_right = 0.0_f32;
                let mut comp_right = 0.0_f32;
                ui.vertical(|ui| {
                    ui.set_width(cap_w);
                    ui.set_max_width(cap_w);
                    let tray_resp = ui.vertical(|ui| {
                        SpatialWorkspaceState::render_layer2_frosted_drawer_tray(
                            ui,
                            &theme,
                            cap_w,
                            |ui, inner_w| {
                                ui.label(format!("Studio Tray w={inner_w:.1}"));
                            },
                        );
                    });
                    tray_right = tray_resp.response.rect.right();
                    let comp = Frame::new()
                        .stroke(egui::Stroke::new(1.0, Color32::TRANSPARENT))
                        .inner_margin(Margin::same(6))
                        .show(ui, |ui| {
                            ui.set_width(row_w);
                            ui.label("Composer");
                        });
                    comp_right = comp.response.rect.right();
                });
                assert!(
                    (tray_right - comp_right).abs() <= 1.0,
                    "Layer-2 Studio Drawer tray right ({tray_right:.2}) != Composer right ({comp_right:.2}) at {win_w}px"
                );
                assert!(ui.min_rect().right() <= win_w + 0.5);
            });
            out.textures_delta.clear();
        }

        // 2. Full HUD Studio Drawers zero-overflow verification across Desktop/Tablet/Mobile
        spatial.zoning_drawer_open = true;
        spatial.eigenflow_drawer_open = true;
        spatial.ifcx_diff_drawer_open = true;
        spatial.mep_drawer_open = true;
        spatial.vault_drawer_open = true;
        spatial.command_bar_expanded = true;
        for win_w in [1280.0_f32, 820.0, 390.0] {
            let raw = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, 840.0))),
                ..Default::default()
            };
            let mut out = ctx.run_ui(raw, |ui| {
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
            for r in &spatial.hud_rects {
                assert!(
                    r.right() <= win_w + 1.0 && r.left() >= -1.0,
                    "Studio Drawer HUD rect {r:?} overflowed viewport width {win_w}"
                );
            }
        }
        spatial.collapse_dynamic_island();

        // 3. EigenThinkToolTimeline::format_args_preview sanitization & truncation
        let args = serde_json::json!({
            "kind": "column",
            "width_mm": 450,
            "image_url": "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAUA",
            "note": "Corner structural concrete column along grid A1-B2"
        });
        let preview = EigenThinkToolTimeline::format_args_preview(&args);
        assert!(preview.contains("kind=column"));
        assert!(preview.contains("width_mm=450"));
        assert!(!preview.contains("data:image/png"));
        assert!(preview.chars().count() <= 72);

        // 4. Multi-turn handle_webllm_reply timeline instrumentation:
        //    malformed JSON self-repair -> run_structural_audit -> draw_bim_element -> prose synthesis
        spatial.eigenthink_tool_timeline = Some(EigenThinkToolTimeline::begin(
            "Audit model & add concrete column at [2.0, 2.0]",
            "EigenThink 4B",
            false,
            SpatialWorkspaceState::WEBLLM_MAX_TOOL_LOOP_DEPTH,
        ));
        spatial.eigenthink_timeline_card_visible = true;

        let initial_elems = build.bim_bus.project.element_count();
        let _ = spatial.handle_webllm_reply(
            WebLlmChatReply {
                request_id: 1,
                ok: true,
                model: EIGENTHINK_MODEL_ID.to_string(),
                text: "<tool_call>{\"name\":\"run_structural_audit\",broken_json</tool_call>".to_string(),
                error: None,
            },
            &mut canvas,
            &mut build,
            &mut ai,
        );
        let _ = spatial.handle_webllm_reply(
            WebLlmChatReply {
                request_id: 2,
                ok: true,
                model: EIGENTHINK_MODEL_ID.to_string(),
                text: "<tool_call>{\"name\":\"run_structural_audit\",\"arguments\":{}}</tool_call>\n<tool_call>{\"name\":\"draw_bim_element\",\"arguments\":{\"kind\":\"column\",\"pos_m\":[2.0,2.0],\"width_mm\":400,\"depth_mm\":400}}</tool_call>".to_string(),
                error: None,
            },
            &mut canvas,
            &mut build,
            &mut ai,
        );
        let _ = spatial.handle_webllm_reply(
            WebLlmChatReply {
                request_id: 3,
                ok: true,
                model: EIGENTHINK_MODEL_ID.to_string(),
                text: "Added 400x400 mm column at (2.0, 2.0) m and verified structural equilibrium."
                    .to_string(),
                error: None,
            },
            &mut canvas,
            &mut build,
            &mut ai,
        );

        assert!(build.bim_bus.project.element_count() > initial_elems);
        let tl = spatial
            .eigenthink_tool_timeline
            .as_ref()
            .expect("EigenThink timeline should be populated");
        assert_eq!(tl.status, EigenThinkTimelineRunStatus::Completed);
        assert_eq!(tl.self_repair_count, 1);
        assert!(tl.any_bim_mutated);
        assert_eq!(tl.last_model_elements, Some(build.bim_bus.project.element_count()));
        assert_eq!(tl.steps.len(), 3);
        assert_eq!(tl.steps[0].status, EigenThinkToolStepStatus::SelfRepaired);
        assert_eq!(tl.steps[1].tool_name, "run_structural_audit");
        assert_eq!(tl.steps[2].tool_name, "draw_bim_element");
        assert!(tl.steps[2].mutated_bim);
        let last_meta = spatial
            .turn_metadata
            .last()
            .expect("Final reply should record turn metadata");
        assert!(last_meta.trace_steps.iter().any(|s| s.contains("self_repair_json")));
        assert!(last_meta.trace_steps.iter().any(|s| s.contains("draw_bim_element")));

        // 5. Render render_eigenthink_tool_timeline_card in full & compact modes at 1280px/820px/390px
        let snap = WebLlmEngineSnapshot {
            supported: true,
            status: "ready".to_string(),
            ready: true,
            ..Default::default()
        };
        for compact in [false, true] {
            for (win_w, win_h) in [(1280.0_f32, 840.0_f32), (820.0, 900.0), (390.0, 844.0)] {
                let cap_w = (win_w - 34.0).min(980.0);
                let row_w = (cap_w - 14.0).max(160.0);
                let raw = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, win_h))),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(raw, |ui| {
                    let mut card_right = 0.0_f32;
                    let mut comp_right = 0.0_f32;
                    ui.vertical(|ui| {
                        ui.set_width(cap_w);
                        ui.set_max_width(cap_w);
                        let resp = ui.vertical(|ui| {
                            spatial.render_eigenthink_tool_timeline_card(
                                ui,
                                &theme,
                                &snap,
                                &mut build,
                                cap_w,
                                compact,
                            );
                        });
                        card_right = resp.response.rect.right();
                        let comp = Frame::new()
                            .stroke(egui::Stroke::new(1.0, Color32::TRANSPARENT))
                            .inner_margin(Margin::same(6))
                            .show(ui, |ui| {
                                ui.set_width(row_w);
                                ui.label("Composer");
                            });
                        comp_right = comp.response.rect.right();
                    });
                    assert!(
                        (card_right - comp_right).abs() <= 1.0,
                        "EigenThink timeline card (compact={compact}) right ({card_right:.2}) != Composer right ({comp_right:.2}) at {win_w}px"
                    );
                    assert!(ui.min_rect().right() <= win_w + 0.5);
                });
                out.textures_delta.clear();
            }
        }

        // 6. Slash commands (/eigenthink timeline hide/show/clear) & start_new_conversation reset
        let _ = spatial.execute_spatial_input(
            "/eigenthink timeline hide",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(!spatial.eigenthink_timeline_card_visible);

        let _ = spatial.execute_spatial_input(
            "/eigenthink timeline show",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(spatial.eigenthink_timeline_card_visible);

        let _ = spatial.execute_spatial_input(
            "/eigenthink timeline clear",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(spatial.eigenthink_tool_timeline.is_none());
        assert!(!spatial.eigenthink_timeline_card_visible);

        spatial.eigenthink_tool_timeline = Some(EigenThinkToolTimeline::begin(
            "Reset check",
            "EigenThink 4B",
            false,
            8,
        ));
        spatial.eigenthink_timeline_card_visible = true;
        spatial.start_new_conversation(&mut ai);
        assert!(spatial.eigenthink_tool_timeline.is_none());
        assert!(!spatial.eigenthink_timeline_card_visible);
    }

    #[test]
    fn test_v0936_measure_3d_math_bim_snap_and_slash_commands() {
        use crate::core::{BimCommandBus, BimProject};
        use crate::views::universal_canvas::{
            SpatialMeasure3DState, SpatialMeasureMode, SpatialMeasurementAnnotation,
            UniversalCanvasState,
        };

        // 1. Verify 3D Distance, Clear-Height, and 3D Newell Polygon Area geometry
        let d_ann = SpatialMeasurementAnnotation {
            id: 1,
            mode: SpatialMeasureMode::Distance3D,
            points_enu_m: vec![[0.0, 0.0, 0.0], [3.0, 4.0, 0.0]],
            label: String::new(),
            note: String::new(),
        };
        assert!((d_ann.distance_3d_m() - 5.0).abs() < 1e-4);
        assert!((d_ann.horizontal_distance_m() - 5.0).abs() < 1e-4);
        assert!((d_ann.delta_z_m()).abs() < 1e-4);

        let h_ann = SpatialMeasurementAnnotation {
            id: 2,
            mode: SpatialMeasureMode::ClearHeight,
            points_enu_m: vec![[1.0, 1.0, 0.5], [1.5, 1.0, 4.0]],
            label: String::new(),
            note: String::new(),
        };
        assert!((h_ann.delta_z_m() - 3.5).abs() < 1e-4);
        assert!(h_ann.format_summary().contains("Clear H 3.50 m"));

        let a_ann = SpatialMeasurementAnnotation {
            id: 3,
            mode: SpatialMeasureMode::PolygonArea,
            points_enu_m: vec![
                [0.0, 0.0, 3.5],
                [6.0, 0.0, 3.5],
                [6.0, 8.0, 3.5],
                [0.0, 8.0, 3.5],
            ],
            label: String::new(),
            note: String::new(),
        };
        assert!((a_ann.polygon_area_m2() - 48.0).abs() < 1e-3);
        assert!((a_ann.polygon_perimeter_m() - 28.0).abs() < 1e-3);

        // 2. Verify point state machine + BIM snap candidate extraction
        let mut ms = SpatialMeasure3DState::default();
        ms.mode = SpatialMeasureMode::PolygonArea;
        assert!(ms.push_point([0.0, 0.0, 0.0]).is_none());
        assert!(ms.push_point([6.0, 0.0, 0.0]).is_none());
        assert!(ms.push_point([6.0, 8.0, 0.0]).is_none());
        assert!(ms.push_point([0.0, 8.0, 0.0]).is_none());
        // Closing back near vertex 0 finishes polygon pin automatically
        let pin_id = ms
            .push_point([0.1, 0.1, 0.0])
            .expect("Closing near start vertex should commit polygon pin");
        assert_eq!(pin_id, 1);
        assert_eq!(ms.pinned.len(), 1);
        assert!(ms.content_hash() != 0);

        let proj = BimProject::sample_bimcraft_building();
        let snaps = UniversalCanvasState::collect_bim_snap_points_enu_m(&proj);
        assert!(
            snaps.len() >= 10,
            "Sample BIM building should expose >=10 3D snap vertices"
        );

        // 3. Slash command routing & Contextual Measure Deck responsive zero-overflow
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus = BimCommandBus::from_project(proj);
        let mut ai = AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        for (cmd, expected_mode) in [
            ("/measure dist", SpatialMeasureMode::Distance3D),
            ("/measure height", SpatialMeasureMode::ClearHeight),
            ("/measure area", SpatialMeasureMode::PolygonArea),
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
            assert!(canvas.measure_3d.active);
            assert!(canvas.measure_active);
            assert_eq!(canvas.measure_3d.mode, expected_mode);
        }

        let _ = spatial.execute_spatial_input(
            "/measure p2p 0 0 0 3 4 0",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(canvas.measure_3d.pinned.len(), 1);
        assert!((canvas.measure_3d.pinned[0].distance_3d_m() - 5.0).abs() < 1e-4);

        let _ = spatial.execute_spatial_input(
            "/measure note Beam Span",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(canvas.measure_3d.pinned[0].label.starts_with("Beam Span:"));

        let _ = spatial.execute_spatial_input(
            "/measure hide",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(!canvas.measure_3d.show_annotations);

        let _ = spatial.execute_spatial_input(
            "/measure show",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(canvas.measure_3d.show_annotations);

        // Render Contextual Tool Deck in 3D Measure mode across 1280/820/390px with zero overflow
        let ctx = egui::Context::default();
        let theme = MacTheme::default();
        for win_w in [1280.0_f32, 820.0, 390.0] {
            let raw = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(win_w, 840.0))),
                ..Default::default()
            };
            let mut out = ctx.run_ui(raw, |ui| {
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
            for r in &spatial.hud_rects {
                assert!(
                    r.right() <= win_w + 1.0 && r.left() >= -1.0,
                    "3D Measure Contextual HUD rect {r:?} overflowed viewport width {win_w}"
                );
            }
        }

        let _ = spatial.execute_spatial_input(
            "/measure undo",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(canvas.measure_3d.pinned.is_empty());

        let _ = spatial.execute_spatial_input(
            "/measure p2p 0 0 0 1 0 0",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        let _ = spatial.execute_spatial_input(
            "/measure clear",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(canvas.measure_3d.pinned.is_empty());

        let _ = spatial.execute_spatial_input(
            "/measure geodesic",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(!canvas.measure_3d.active);
        assert!(canvas.measure_active);

        let _ = spatial.execute_spatial_input(
            "/measure off",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(!canvas.measure_3d.active);
        assert!(!canvas.measure_active);
    }

    #[test]
    fn test_v0937_force_diagrams_sheet_s121_and_measurements_ifcx_roundtrip() {
        use crate::core::ifcx::ns;
        use crate::core::{
            build_force_diagrams_dossier_svg, build_master_dossier_index_svg,
            evaluate_master_dossier_entries, BimCommandBus, BimProject, FemSolver, IfcxDocument,
            IfcxStage, LoadCombinationPreset,
        };
        use crate::views::universal_canvas::{SpatialMeasureMode, UniversalCanvasState};

        let proj = BimProject::sample_bimcraft_building();
        let fem = proj.to_structural_model();
        let snap = FemSolver::solve_force_diagrams_for_combination(
            &fem,
            LoadCombinationPreset::EnvelopeMax,
        )
        .expect("Force diagram snapshot should solve on sample BIM");

        // 1. Sheet S-121 Pure-Vector SVG verification
        let s121 = build_force_diagrams_dossier_svg(&proj, &snap, Some("v0937forces"));
        assert!(s121.svg_content.starts_with("<svg"));
        assert!(s121.svg_content.contains(r#"viewBox="0 0 1600 1131""#));
        assert!(s121.svg_content.contains("SHEET S-121"));
        assert!(s121.svg_content.contains("BMD"));
        assert!(s121.svg_content.contains("SFD"));
        assert!(s121.svg_content.contains("AFD"));
        assert!(!s121.svg_content.contains("<image"));
        assert!(!s121.svg_content.contains("data:image"));
        assert_eq!(s121.sha256_seal.len(), 64);

        // 2. Master Register S-000 updated to 22 sheets (S-100..S-121)
        let master = evaluate_master_dossier_entries(
            &proj, None, None, None, None, None, None, None, None, None, None, None, None, None,
            None, None, None, None,
        );
        assert_eq!(master.len(), 24);
        assert!(master.iter().any(|e| e.sheet_code == "S-121"));
        let s000 = build_master_dossier_index_svg(&proj.project_name, &master, Some("v0937idx"));
        assert!(s000.svg_content.contains("S-121"));
        assert!(s000.svg_content.contains("S-122"));
        assert!(s000.svg_content.contains("S-123"));
        assert!(s000.svg_content.contains("S-100 TO S-123"));

        // 3. Slash commands /forces-s121, /s121, /measure-ifcx, and /measure export
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus = BimCommandBus::from_project(proj);
        let mut ai = AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        let act_s121 = spatial.execute_spatial_input(
            "/forces-s121",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_s121.export_force_diagrams_s121);

        let act_s121_alias = spatial.execute_spatial_input(
            "/s121",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_s121_alias.export_force_diagrams_s121);

        let act_meas_ifcx = spatial.execute_spatial_input(
            "/measure-ifcx",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_meas_ifcx.export_measurements_3d_ifcx);

        let act_meas_sub = spatial.execute_spatial_input(
            "/measure export",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_meas_sub.export_measurements_3d_ifcx);

        // 4. Native IFCX 3D Measurement Annotation Overlay round-trip
        canvas.measure_3d.add_pinned_annotation(
            SpatialMeasureMode::Distance3D,
            vec![[0.0, 0.0, 0.0], [3.0, 4.0, 0.0]],
            "Grid A1-B1".to_string(),
        );
        canvas.measure_3d.add_pinned_annotation(
            SpatialMeasureMode::ClearHeight,
            vec![[1.0, 1.0, 0.0], [1.0, 1.0, 3.5]],
            "Ground Floor Clear".to_string(),
        );
        canvas.measure_3d.add_pinned_annotation(
            SpatialMeasureMode::PolygonArea,
            vec![
                [0.0, 0.0, 3.5],
                [6.0, 0.0, 3.5],
                [6.0, 8.0, 3.5],
                [0.0, 8.0, 3.5],
            ],
            "Slab Zone 1".to_string(),
        );
        let overlay = canvas.export_measurements_3d_ifcx_overlay();
        assert_eq!(overlay.annotations.len(), 3);

        let base_doc = IfcxDocument::new("measure_roundtrip");
        let composed = IfcxStage::compose_with_measurements_3d_overlay(&base_doc, &overlay);
        assert!(composed
            .data
            .iter()
            .any(|n| n.path == "/earth/annotations/measurements_3d"));
        let pin1 = composed
            .data
            .iter()
            .find(|n| n.path == "/earth/annotations/measurements_3d/pin_1")
            .expect("Expected IFCX child node for measurement pin #1");
        assert_eq!(
            pin1.attributes
                .get(ns::BSI_CLASS)
                .and_then(|v| v.get("code"))
                .and_then(|v| v.as_str()),
            Some("IfcAnnotation")
        );

        let reparsed = IfcxDocument::parse(&composed.to_json_pretty())
            .expect("Composed IFCX measurement document must parse cleanly");
        let extracted = reparsed
            .extract_measurements_3d_overlay()
            .expect("Should extract embedded eigengraph::annotation::measurements_3d overlay");
        let mut restored = UniversalCanvasState::default();
        let imported_n = restored.import_measurements_3d_ifcx_overlay(&extracted);
        assert_eq!(imported_n, 3);
        assert_eq!(restored.measure_3d.pinned.len(), 3);
        assert_eq!(restored.measure_3d.pinned[0].mode, SpatialMeasureMode::Distance3D);
        assert!((restored.measure_3d.pinned[0].distance_3d_m() - 5.0).abs() < 1e-4);
        assert_eq!(restored.measure_3d.pinned[1].mode, SpatialMeasureMode::ClearHeight);
        assert!((restored.measure_3d.pinned[1].delta_z_m() - 3.5).abs() < 1e-4);
        assert_eq!(restored.measure_3d.pinned[2].mode, SpatialMeasureMode::PolygonArea);
        assert!((restored.measure_3d.pinned[2].polygon_area_m2() - 48.0).abs() < 1e-3);
    }

    #[test]
    fn test_v0938_eigenthink_34_tool_parity_force_diagrams_and_measurements() {
        use crate::core::web_bridge::{WebLlmChatReply, EIGENTHINK_MODEL_ID};
        use crate::core::{
            registered_tool_names, tool_schema_for_names, BimCommandBus, BimProject,
            ForceDiagramKind, LoadCombinationPreset,
        };
        use crate::views::universal_canvas::{SpatialMeasureMode, UniversalCanvasState};

        // 1. Verify 34-tool registry & targeted schema disclosure
        let names = registered_tool_names();
        assert_eq!(names.len(), 42);
        assert!(names.contains(&"query_force_diagrams"));
        assert!(names.contains(&"manage_3d_measurements"));
        let sub_schemas =
            tool_schema_for_names(&["query_force_diagrams", "manage_3d_measurements"]);
        let arr = sub_schemas.as_array().expect("schema array");
        assert_eq!(arr.len(), 2);

        // 2. End-to-end execution through EigenThink handle_webllm_reply & Timeline
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus = BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        let mut ai = AiAssistantView::default();

        let prompt = spatial.build_webllm_geobim_system_prompt(
            &canvas,
            &build.bim_bus.project,
            &[],
        );
        assert!(prompt.contains("query_force_diagrams"));
        assert!(prompt.contains("manage_3d_measurements"));

        spatial.eigenthink_tool_timeline = Some(EigenThinkToolTimeline::begin(
            "Inspect 1.2D+1.6L BMD, export S-121 & pin 3D slab area",
            "EigenThink 4B",
            false,
            SpatialWorkspaceState::WEBLLM_MAX_TOOL_LOOP_DEPTH,
        ));
        spatial.eigenthink_timeline_card_visible = true;

        let out1 = spatial.handle_webllm_reply(
            WebLlmChatReply {
                request_id: 101,
                ok: true,
                model: EIGENTHINK_MODEL_ID.to_string(),
                text: r#"<tool_call>{"name":"query_force_diagrams","arguments":{"combination":"1.2d+1.6l","diagram_kind":"bmd","export_sheet_s121":true}}</tool_call>"#.to_string(),
                error: None,
            },
            &mut canvas,
            &mut build,
            &mut ai,
        );
        assert_eq!(canvas.force_diagram_combo, LoadCombinationPreset::Lc2_12D16L);
        assert_eq!(canvas.force_diagram_mode, ForceDiagramKind::BendingMoment);
        assert!(out1.export_force_diagrams_s121);
        assert!(canvas.cached_force_diagram_snapshot.is_some());

        let out2 = spatial.handle_webllm_reply(
            WebLlmChatReply {
                request_id: 102,
                ok: true,
                model: EIGENTHINK_MODEL_ID.to_string(),
                text: r#"<tool_call>{"name":"manage_3d_measurements","arguments":{"action":"pin_polygon_area","points_enu_m":[[0,0,3.5],[6,0,3.5],[6,8,3.5],[0,8,3.5]],"note":"Slab Zone"}}</tool_call>
<tool_call>{"name":"manage_3d_measurements","arguments":{"action":"export_ifcx"}}</tool_call>"#.to_string(),
                error: None,
            },
            &mut canvas,
            &mut build,
            &mut ai,
        );
        assert_eq!(canvas.measure_3d.pinned.len(), 1);
        assert_eq!(canvas.measure_3d.pinned[0].mode, SpatialMeasureMode::PolygonArea);
        assert!((canvas.measure_3d.pinned[0].polygon_area_m2() - 48.0).abs() < 1e-3);
        assert!(out2.export_measurements_3d_ifcx);

        let _ = spatial.handle_webllm_reply(
            WebLlmChatReply {
                request_id: 103,
                ok: true,
                model: EIGENTHINK_MODEL_ID.to_string(),
                text: "Solved 1.2D+1.6L BMD, queued Sheet S-121, pinned 48.0 m² Slab Zone, and exported IFCX measurements.".to_string(),
                error: None,
            },
            &mut canvas,
            &mut build,
            &mut ai,
        );
        let tl = spatial
            .eigenthink_tool_timeline
            .as_ref()
            .expect("timeline populated");
        assert_eq!(tl.status, EigenThinkTimelineRunStatus::Completed);
        assert_eq!(tl.steps.len(), 3);
        assert!(tl.steps.iter().all(|s| s.status == EigenThinkToolStepStatus::Succeeded));
    }

    #[test]
    fn test_v0939_sun_glaze_slash_commands_and_saved_camera_presets_sync() {
        use crate::core::gis::GlobeCamera;
        use crate::core::{BimCommandBus, BimProject};
        use crate::views::universal_canvas::{SavedCameraPreset, UniversalCanvasState};

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus = BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        let mut ai = AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        // 1. Slash command registration & sun/glaze controls
        for req in ["/sun", "/glaze", "/cam"] {
            assert!(
                SLASH_COMMANDS.iter().any(|s| s.cmd == req),
                "SLASH_COMMANDS missing {req}"
            );
        }

        let _ = spatial.execute_spatial_input(
            "/sun 225 18",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(canvas.earth_world.camera.sun_manual_override);
        assert!((canvas.earth_world.camera.sun_azimuth_deg - 225.0).abs() < 1e-3);
        assert!((canvas.earth_world.camera.sun_altitude_deg - 18.0).abs() < 1e-3);

        let _ = spatial.execute_spatial_input(
            "/glaze 1.65 1.30",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!((canvas.earth_world.camera.glazing_reflectivity - 1.65).abs() < 1e-3);
        assert!((canvas.earth_world.camera.sky_dome_intensity - 1.30).abs() < 1e-3);

        // 2. Save Hero Facade camera preset with section box enabled
        canvas.world_map.center_lat_lon = (-6.214, 106.842);
        canvas.world_map.zoom_level = 18.4;
        canvas.earth_world.camera.tilt_deg = 58.0;
        canvas.earth_world.camera.heading_deg = 42.0;
        canvas.section_box.enabled = true;
        let _ = spatial.execute_spatial_input(
            "/cam save Hero Facade",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(canvas.saved_camera_presets.len(), 1);
        let hero_id = canvas.saved_camera_presets[0].id;
        assert_eq!(canvas.active_saved_camera_id, Some(hero_id));

        // 3. Mutate state and save a Night View preset
        let _ = spatial.execute_spatial_input(
            "/sun auto",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(!canvas.earth_world.camera.sun_manual_override);
        let _ = spatial.execute_spatial_input(
            "/glaze reset",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!((canvas.earth_world.camera.glazing_reflectivity - 1.0).abs() < 1e-3);
        canvas.earth_world.camera.tilt_deg = 12.0;
        canvas.earth_world.camera.heading_deg = 190.0;
        canvas.section_box.enabled = false;
        let _ = spatial.execute_spatial_input(
            "/cam save Night View",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(canvas.saved_camera_presets.len(), 2);

        // 4. Load Hero Facade and confirm Earth 3D + BuildView + Sun + Glazing + Section Box sync
        let _ = spatial.execute_spatial_input(
            "/cam load Hero Facade",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(canvas.active_saved_camera_id, Some(hero_id));
        assert!((canvas.earth_world.camera.tilt_deg - 58.0).abs() < 1e-3);
        assert!((canvas.earth_world.camera.heading_deg - 42.0).abs() < 1e-3);
        assert!(canvas.earth_world.camera.sun_manual_override);
        assert!((canvas.earth_world.camera.sun_azimuth_deg - 225.0).abs() < 1e-3);
        assert!((canvas.earth_world.camera.sun_altitude_deg - 18.0).abs() < 1e-3);
        assert!((canvas.earth_world.camera.glazing_reflectivity - 1.65).abs() < 1e-3);
        assert!((canvas.earth_world.camera.sky_dome_intensity - 1.30).abs() < 1e-3);
        assert!(canvas.section_box.enabled);
        assert!((build.cam_yaw - 42.0_f32.to_radians()).abs() < 1e-4);
        assert!(build.perspective);
        let fly = canvas
            .earth_world
            .camera
            .fly_to
            .as_ref()
            .expect("fly_to started");
        assert!((fly.end_lat_lon.0 - (-6.214)).abs() < 1e-5);
        assert!((fly.end_zoom - 18.4).abs() < 1e-3);

        // 5. List & delete preset + serde backwards compatibility
        let _ = spatial.execute_spatial_input(
            "/cam list",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(spatial
            .recent_trace_chips
            .last()
            .is_some_and(|c| c.label.contains("Hero Facade") && c.label.contains("Night View")));

        let _ = spatial.execute_spatial_input(
            "/cam delete Night View",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(canvas.saved_camera_presets.len(), 1);

        let preset_json = serde_json::to_string(&canvas.saved_camera_presets[0]).unwrap();
        let preset_back: SavedCameraPreset = serde_json::from_str(&preset_json).unwrap();
        assert_eq!(preset_back, canvas.saved_camera_presets[0]);

        let legacy_cam_json = r#"{
            "tilt_deg": 25.0,
            "heading_deg": 10.0,
            "auto_spin": false,
            "spin_deg_per_sec": 4.5,
            "angular_vel_lat": 0.0,
            "angular_vel_lon": 0.0,
            "day_night_lighting": true,
            "sun_lon_deg": 115.0,
            "sun_time_of_day": 13.0
        }"#;
        let restored_cam: GlobeCamera = serde_json::from_str(legacy_cam_json).unwrap();
        assert!(!restored_cam.sun_manual_override);
        assert!((restored_cam.glazing_reflectivity - 1.0).abs() < 1e-5);
        assert!((restored_cam.sky_dome_intensity - 1.0).abs() < 1e-5);
    }

    #[test]
    fn test_v0940_milestone_release_version_bump_and_capabilities() {
        assert_eq!(env!("CARGO_PKG_VERSION"), "1.0.6");
        let index_html = include_str!("../../../index.html");
        assert!(index_html.contains("v1.0.6"));
        assert!(index_html.contains("42 deterministic solvers"));
        assert!(index_html.contains("S-100 to S-123"));
        assert!(include_str!("../../../sw.js").contains("eigengraph-pwa-v1.0.6-cf1"));
        assert!(crate::views::settings::ENGINEERING_MATH_CATALOG
            .iter()
            .any(|s| s.category_badge == "v0.9.4 Release" && s.title.contains("34 Tools")));
        assert_eq!(crate::core::registered_tool_names().len(), 42);
    }

    #[test]
    fn test_v0941_loads_and_station_slash_commands() {
        for cmd in ["/loads", "/station"] {
            assert!(
                SLASH_COMMANDS.iter().any(|s| s.cmd == cmd),
                "SLASH_COMMANDS missing {cmd}"
            );
        }

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus = crate::core::BimCommandBus::from_project(
            crate::core::BimProject::sample_bimcraft_building(),
        );
        let mut ai = crate::views::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        // 1. Toggle /loads on
        let _ = spatial.execute_spatial_input(
            "/loads on",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(canvas.show_load_arrows);
        assert!(canvas.cached_force_diagram_snapshot.is_some());

        // 2. Add line, point, and area custom loads
        let act_line = spatial.execute_spatial_input(
            "/loads add line -15",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_line.sync_fem_and_earth);
        assert_eq!(build.bim_bus.project.custom_loads.len(), 1);

        let _ = spatial.execute_spatial_input(
            "/loads add point -100",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        let _ = spatial.execute_spatial_input(
            "/loads add area -4.5",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(build.bim_bus.project.custom_loads.len(), 3);

        // 3. /station 25 and /station peak
        let _ = spatial.execute_spatial_input(
            "/station 25",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!((canvas.force_station_ratio - 0.25).abs() < 1e-4);
        assert!(spatial
            .recent_trace_chips
            .last()
            .is_some_and(|c| c.label.contains("25%") && c.label.contains("M =")));

        let _ = spatial.execute_spatial_input(
            "/station peak",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!((0.0..=1.0).contains(&canvas.force_station_ratio));

        // 4. /loads clear
        let act_clear = spatial.execute_spatial_input(
            "/loads clear",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_clear.sync_fem_and_earth);
        assert!(build.bim_bus.project.custom_loads.is_empty());
    }

    #[test]
    fn test_v0942_drift_slash_command_and_drawer_zero_overflow() {
        assert!(
            SLASH_COMMANDS.iter().any(|s| s.cmd == "/drift"),
            "SLASH_COMMANDS missing /drift"
        );

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus = crate::core::BimCommandBus::from_project(
            crate::core::BimProject::sample_bimcraft_building(),
        );
        let mut ai = crate::views::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();
        let theme = crate::theme::MacTheme::default();

        // 1. /drift opens drawer + 3D overlay + populates cached report
        let _ = spatial.execute_spatial_input(
            "/drift",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(spatial.story_drift_drawer_open);
        assert!(canvas.show_story_drift_overlay);
        assert!(canvas.cached_story_drift_report.is_some());

        // 2. /drift cat4 and /drift cd 4.5
        let _ = spatial.execute_spatial_input(
            "/drift cat4",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(
            canvas.story_drift_config.risk_category,
            crate::core::DriftRiskCategory::CatIV
        );

        let _ = spatial.execute_spatial_input(
            "/drift cd 4.5",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!((canvas.story_drift_config.cd_factor - 4.5).abs() < 1e-6);

        // 3. Render open Story Drift Drawer inside Dynamic Island across Desktop, Tablet, and Mobile
        for win_w in [1280.0_f32, 768.0, 390.0] {
            let ctx = egui::Context::default();
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        egui::Pos2::ZERO,
                        Vec2::new(win_w, 844.0),
                    )),
                    ..Default::default()
                },
                |ui| {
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
                },
            );
            out.textures_delta.clear();
            assert_eq!(spatial.hud_rects.len(), 1);
            let r = spatial.hud_rects[0];
            assert!(
                r.right() <= win_w + 1.0 && r.left() >= -1.0,
                "Story Drift Dynamic Island overflowed viewport {win_w}: {r:?}"
            );
        }

        // 4. /drift off closes drawer & overlay
        let _ = spatial.execute_spatial_input(
            "/drift off",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(!spatial.story_drift_drawer_open);
        assert!(!canvas.show_story_drift_overlay);
    }

    #[test]
    fn test_v0943_datum_commands_drawer_and_settings_glass_zero_overflow() {
        for cmd in ["/datum", "/level"] {
            assert!(
                SLASH_COMMANDS.iter().any(|s| s.cmd == cmd),
                "SLASH_COMMANDS missing {cmd}"
            );
        }

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus = crate::core::BimCommandBus::from_project(
            crate::core::BimProject::sample_bimcraft_building(),
        );
        let mut ai = crate::views::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();
        let theme = crate::theme::MacTheme::default();

        // 1. /datum opens drawer + 3D datum overlay
        let _ = spatial.execute_spatial_input(
            "/datum",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(spatial.datum_drawer_open);
        assert!(canvas.show_3d_datum_overlay);

        let init_grids = build.bim_bus.project.grids.len();
        let act_add = spatial.execute_spatial_input(
            "/datum add-x 18",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_add.sync_fem_and_earth);
        assert_eq!(build.bim_bus.project.grids.len(), init_grids + 1);

        let g1_x0 = build.bim_bus.project.grids[0].start.0;
        let act_mv = spatial.execute_spatial_input(
            "/datum move 1 0.5",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_mv.sync_fem_and_earth);
        assert!((build.bim_bus.project.grids[0].start.0 - (g1_x0 + 500.0)).abs() < 1e-6);

        let l2_old = build.bim_bus.project.levels[1].elevation_mm;
        let act_lvl = spatial.execute_spatial_input(
            "/level shift 2 0.25",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_lvl.sync_fem_and_earth);
        assert!((build.bim_bus.project.levels[1].elevation_mm - (l2_old + 250.0)).abs() < 1e-6);

        // 2. Render open Datum Drawer inside Dynamic Island across Desktop, Tablet, and Mobile
        for win_w in [1280.0_f32, 768.0, 390.0] {
            let ctx = egui::Context::default();
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        egui::Pos2::ZERO,
                        Vec2::new(win_w, 844.0),
                    )),
                    ..Default::default()
                },
                |ui| {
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
                },
            );
            out.textures_delta.clear();
            assert_eq!(spatial.hud_rects.len(), 1);
            let r = spatial.hud_rects[0];
            assert!(
                r.right() <= win_w + 1.0 && r.left() >= -1.0,
                "Datum Dynamic Island overflowed viewport {win_w}: {r:?}"
            );
        }

        // 3. /datum off closes drawer & overlay
        let _ = spatial.execute_spatial_input(
            "/datum off",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(!spatial.datum_drawer_open);
        assert!(!canvas.show_3d_datum_overlay);

        // 4. Unified Dynamic Island Settings UI renders cleanly in both ProDark & EngineeringLight across Desktop & Mobile
        let mut settings = crate::views::SettingsView::default();
        let vars = Vec::new();
        let mut reg = crate::features::FeatureRegistry::default();
        let mut pillar = crate::models::NavigationPillar::MyLibrary;
        let mut ai_vis = false;
        for mode in [
            crate::theme::ThemeMode::ProDark,
            crate::theme::ThemeMode::EngineeringLight,
        ] {
            let mut st_theme = crate::theme::MacTheme::for_mode(mode);
            for subtab in [
                crate::views::settings::SettingsSubTab::WorkspaceSettings,
                crate::views::settings::SettingsSubTab::About,
            ] {
                settings.active_subtab = subtab;
                for win_w in [1280.0_f32, 390.0] {
                    let ctx = egui::Context::default();
                    let mut out = ctx.run_ui(
                        egui::RawInput {
                            screen_rect: Some(Rect::from_min_size(
                                egui::Pos2::ZERO,
                                Vec2::new(win_w, 844.0),
                            )),
                            ..Default::default()
                        },
                        |ui| {
                            let _ = settings.show_with_scroll(
                                ui,
                                &mut st_theme,
                                &mut canvas,
                                &mut ai_vis,
                                &build.bim_bus.project,
                                &members,
                                &vars,
                                &mut reg,
                                &mut pillar,
                                false,
                            );
                        },
                    );
                    out.textures_delta.clear();
                }
            }
        }
    }

    #[test]
    fn test_v0944_advanced_bim_commands_and_cloudflare_splash_palette() {
        for cmd in ["/rotate", "/mirror", "/split", "/brace"] {
            assert!(
                SLASH_COMMANDS.iter().any(|s| s.cmd == cmd),
                "SLASH_COMMANDS missing {cmd}"
            );
        }

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus = crate::core::BimCommandBus::from_project(
            crate::core::BimProject::sample_bimcraft_building(),
        );
        let mut ai = crate::views::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        // 1. /rotate on selected column
        let cid = build.bim_bus.project.columns[0].id;
        let orig_rot = build.bim_bus.project.columns[0].rotation_deg;
        canvas.set_single_bim_selection(Some((BimElementKind::Column, cid)));
        let _ = spatial.execute_spatial_input(
            "/rotate 30",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(
            (build.bim_bus.project.columns[0].rotation_deg - ((orig_rot + 30.0).rem_euclid(360.0)))
                .abs()
                < 1e-6
        );

        // 2. /mirror x copy
        let cols_before = build.bim_bus.project.columns.len();
        let _ = spatial.execute_spatial_input(
            "/mirror x copy",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(build.bim_bus.project.columns.len(), cols_before + 1);

        // 3. /split 0.5 on selected beam & /brace x
        let rid = build.bim_bus.project.runs[0].id;
        spatial.selected_target = Some(SmartSelectionTarget::Beam(rid));
        let runs_before = build.bim_bus.project.runs.len();
        let _ = spatial.execute_spatial_input(
            "/split 0.5",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(build.bim_bus.project.runs.len(), runs_before + 1);

        let _ = spatial.execute_spatial_input(
            "/brace x 0",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(
            build
                .bim_bus
                .project
                .runs
                .iter()
                .filter(|r| r.category == crate::core::RunCategory::StructuralBrace)
                .count()
                >= 2
        );

        // 4. Cloudflare Color Palette in index.html splash
        let html = include_str!("../../../index.html");
        for c in ["#F48120", "#FAAD3F", "#404041"] {
            assert!(html.contains(c), "index.html missing Cloudflare palette hex {c}");
        }
        for legacy in ["#ff2414", "#d9143f", "#511260", "#c084fc"] {
            assert!(
                !html.contains(legacy),
                "index.html should no longer contain legacy splash color {legacy}"
            );
        }
    }

    #[test]
    fn test_v0945_slab_audit_slash_command_and_responsive_drawer() {
        assert!(
            SLASH_COMMANDS.iter().any(|s| s.cmd == "/slab-audit"),
            "SLASH_COMMANDS missing /slab-audit"
        );

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus = crate::core::BimCommandBus::from_project(
            crate::core::BimProject::sample_bimcraft_building(),
        );
        let mut ai = crate::views::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        for (cmd, metric, limit, fc) in [
            ("/slab-audit on", crate::core::SlabContourMetric::Deflection, 240.0, 30.0),
            ("/slab-audit crack", crate::core::SlabContourMetric::CrackWidth, 240.0, 30.0),
            ("/slab-audit punching", crate::core::SlabContourMetric::PunchingShear, 240.0, 30.0),
            ("/slab-audit l360", crate::core::SlabContourMetric::PunchingShear, 360.0, 30.0),
            ("/slab-audit fc 35", crate::core::SlabContourMetric::PunchingShear, 360.0, 35.0),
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
            assert!(canvas.show_slab_audit_overlay);
            assert!(spatial.slab_audit_drawer_open);
            assert_eq!(canvas.slab_audit_config.metric, metric);
            assert!((canvas.slab_audit_config.deflection_limit_ratio - limit).abs() < 1e-6);
            assert!((canvas.slab_audit_config.fc_mpa - fc).abs() < 1e-6);
        }

        // Responsive check across Desktop (1280px), Tablet (768px), Mobile (390px)
        let theme = MacTheme::default();
        for win_w in [1280.0_f32, 768.0, 390.0] {
            let tray_w = if win_w < 640.0 { win_w - 32.0 } else { (win_w * 0.72).min(900.0) };
            let ctx = egui::Context::default();
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        egui::Pos2::ZERO,
                        Vec2::new(win_w, 844.0),
                    )),
                    ..Default::default()
                },
                |ui| {
                    ui.set_max_width(tray_w);
                    let mut actions = SpatialHudActions::default();
                    spatial.render_slab_audit_ribbon_deck(
                        ui,
                        &theme,
                        &mut canvas,
                        &build,
                        &mut actions,
                        tray_w,
                    );
                    assert!(
                        ui.min_rect().right() <= win_w + 0.5,
                        "Slab audit drawer overflowed {win_w}px viewport (right={})",
                        ui.min_rect().right()
                    );
                },
            );
            out.textures_delta.clear();
        }

        let _ = spatial.execute_spatial_input(
            "/slab-audit off",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(!canvas.show_slab_audit_overlay);
        assert!(!spatial.slab_audit_drawer_open);
    }

    #[test]
    fn test_v0946_timelapse_tour_and_polish_slash_commands() {
        for cmd in ["/outlines", "/timelapse", "/tour"] {
            assert!(
                SLASH_COMMANDS.iter().any(|s| s.cmd == cmd),
                "SLASH_COMMANDS missing {cmd}"
            );
        }

        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        let mut ai = crate::views::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        // 1. /outlines 0.8 -> off
        let _ = spatial.execute_spatial_input(
            "/outlines 0.8",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!((canvas.earth_world.camera.edge_outline_strength - 0.8).abs() < 1e-5);
        let _ = spatial.execute_spatial_input(
            "/outlines off",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(canvas.earth_world.camera.edge_outline_strength.abs() < 1e-5);

        // 2. /timelapse speed 3.0 sweeps daylight hours smoothly & wraps
        let _ = spatial.execute_spatial_input(
            "/timelapse speed 3.0",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(canvas.earth_world.camera.sun_timelapse_playing);
        let h0 = canvas.earth_world.camera.sun_time_of_day;
        assert!(canvas.earth_world.camera.step_sun_timelapse(0.2, 106.84));
        assert!(canvas.earth_world.camera.sun_time_of_day != h0);

        // 3. /tour auto-seeds presets and smoothly interpolates viewpoints
        let _ = spatial.execute_spatial_input(
            "/tour start",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(canvas.camera_tour_playing);
        assert!(canvas.saved_camera_presets.len() >= 2);
        assert!(canvas.tick_camera_tour(0.1));

        // 4. Layer-2 View Modes deck zero-overflow across Desktop, Tablet, Mobile
        let theme = MacTheme::default();
        for win_w in [1280.0_f32, 768.0, 390.0] {
            let deck_w = if win_w < 640.0 { win_w - 32.0 } else { (win_w * 0.72).min(900.0) };
            let ctx = egui::Context::default();
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        egui::Pos2::ZERO,
                        Vec2::new(win_w, 844.0),
                    )),
                    ..Default::default()
                },
                |ui| {
                    ui.set_max_width(deck_w);
                    let mut actions = SpatialHudActions::default();
                    spatial.render_view_modes_layer2_deck(
                        ui,
                        &theme,
                        &mut canvas,
                        &mut build,
                        &mut actions,
                        deck_w,
                    );
                    assert!(
                        ui.min_rect().right() <= win_w + 0.5,
                        "View Modes deck overflowed {win_w}px viewport (right={})",
                        ui.min_rect().right()
                    );
                },
            );
            out.textures_delta.clear();
        }
    }

    #[test]
    fn test_v0947_sheet_s122_review_pins_bcf_and_qwen35_4b_r2() {
        use crate::core::web_bridge::{
            EIGENTHINK_FALLBACK_F32_MODEL_ID, EIGENTHINK_FINETUNED_DEFAULT_R2_URL,
            EIGENTHINK_FINETUNED_DEFAULT_WASM_URL, EIGENTHINK_FINETUNED_MODEL_ID,
            EIGENTHINK_MODEL_ID, EIGENTHINK_R2_BUCKET_NAME,
        };
        use crate::core::{
            build_drift_and_slab_audit_dossier_svg, build_master_dossier_index_svg,
            evaluate_master_dossier_entries, evaluate_slab_audit,
            evaluate_story_drift_and_irregularity, BimProject, IfcxDocument, IfcxStage,
            SlabAuditConfig, StoryDriftConfig,
        };
        use crate::core::lifecycle_ops::SiteEnvironmentalCoupling;

        // 1. Qwen 3.5 4B + Cloudflare R2 static model weight constants & index.html
        assert_eq!(EIGENTHINK_MODEL_ID, "Qwen3.5-4B-q4f16_1-MLC");
        assert_eq!(EIGENTHINK_FALLBACK_F32_MODEL_ID, "Qwen3.5-4B-q4f32_1-MLC");
        assert_eq!(
            EIGENTHINK_FINETUNED_MODEL_ID,
            "EigenThink-Qwen3.5-4B-q4f16_1-MLC"
        );
        assert_eq!(EIGENTHINK_R2_BUCKET_NAME, "eigengraph-models");
        assert!(EIGENTHINK_FINETUNED_DEFAULT_R2_URL.starts_with("https://models.eigengraph.net/"));
        assert!(EIGENTHINK_FINETUNED_DEFAULT_WASM_URL.ends_with(".wasm"));
        let html = include_str!("../../../index.html");
        assert!(html.contains("Qwen3.5-4B-q4f16_1-MLC"));
        assert!(html.contains("models.eigengraph.net/eigenthink-4b"));
        assert!(
            !html.contains("huggingface.co"),
            "index.html should host EigenThink weights via Cloudflare R2 without huggingface.co"
        );

        // 2. Pure-Vector Sheet S-122 + Master Register S-000 (S-100..S-122)
        let proj = BimProject::sample_bimcraft_building();
        let fem = proj.to_structural_model();
        let drift =
            evaluate_story_drift_and_irregularity(&fem, Some(&proj), StoryDriftConfig::default())
                .unwrap_or_default();
        let slab = evaluate_slab_audit(&proj, SlabAuditConfig::default());
        let s122 = build_drift_and_slab_audit_dossier_svg(&proj, &drift, &slab, Some("v0947seal"));
        assert!(s122.svg_content.contains("SHEET S-122"));
        assert!(!s122.svg_content.contains("<image"));
        assert_eq!(s122.sha256_seal.len(), 64);

        let site_cov = SiteEnvironmentalCoupling::default();
        let entries = evaluate_master_dossier_entries(
            &proj,
            Some(&site_cov),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        );
        assert!(entries.iter().any(|e| e.sheet_code == "S-122"));
        let s000 = build_master_dossier_index_svg(&proj.project_name, &entries, Some("v0947seal"));
        assert!(s000.svg_content.contains("S-122"));

        // 3. 3D Review Pins (BCF) + IFCX non-destructive compose/extract round-trip + /s122 & /pin
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus = crate::core::BimCommandBus::from_project(proj);
        let mut ai = crate::views::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        for cmd in ["/s122", "/pin"] {
            assert!(
                SLASH_COMMANDS.iter().any(|s| s.cmd == cmd),
                "SLASH_COMMANDS missing {cmd}"
            );
        }

        let act_s122 = spatial.execute_spatial_input(
            "/s122",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_s122.export_sheet_s122_drift_slab);

        let _ = spatial.execute_spatial_input(
            "/pin critical Check b0 punching perimeter at C1",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert_eq!(canvas.review_pins_bcf.len(), 1);
        assert_eq!(
            canvas.review_pins_bcf[0].severity,
            crate::core::IfcxReviewPinSeverity::Critical
        );

        let _ = spatial.execute_spatial_input(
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

        let act_pin_ifcx = spatial.execute_spatial_input(
            "/pin ifcx",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act_pin_ifcx.export_review_pins_ifcx);

        let base_doc = IfcxDocument::new("v0947_bcf_test");
        let overlay = canvas.export_review_pins_ifcx_overlay();
        let composed = IfcxStage::compose_with_review_pins_overlay(&base_doc, &overlay);
        let extracted = composed
            .extract_review_pins_overlay()
            .expect("Must extract BCF review pins overlay");
        assert_eq!(extracted.pins.len(), 1);
        assert_eq!(
            extracted.pins[0].title,
            "Check b0 punching perimeter at C1"
        );
    }

    #[test]
    fn test_v0948_eigenthink_37_tools_and_ml_pipeline_sync() {
        use crate::core::agent_tools::{
            gemini_function_declarations, registered_tool_names, tool_schema_for_names,
        };
        use crate::core::web_bridge::WebLlmChatReply;

        // 1. Verify 37-tool registry, Gemini functionDeclarations & progressive schema disclosure
        let names = registered_tool_names();
        assert_eq!(names.len(), 42);
        for req in [
            "query_story_drift_irregularity",
            "manage_loads_and_grids",
            "control_camera_and_sun",
        ] {
            assert!(names.contains(&req), "Registry missing {req}");
        }
        let decls = gemini_function_declarations();
        assert_eq!(decls[0]["functionDeclarations"].as_array().unwrap().len(), 42);
        let targeted = tool_schema_for_names(&[
            "query_story_drift_irregularity",
            "manage_loads_and_grids",
            "control_camera_and_sun",
        ]);
        assert_eq!(targeted.as_array().unwrap().len(), 3);

        // 2. Verify live execution across SpatialWorkspaceState::handle_webllm_reply
        let mut spatial = SpatialWorkspaceState::default();
        spatial.webllm_json_tools_enabled = true;
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus = crate::core::BimCommandBus::from_project(
            crate::core::BimProject::sample_bimcraft_building(),
        );
        let mut ai = crate::views::AiAssistantView::default();

        let prompt = spatial.build_webllm_geobim_system_prompt(
            &canvas,
            &build.bim_bus.project,
            &Vec::new(),
        );
        assert!(prompt.contains("query_story_drift_irregularity"));
        assert!(prompt.contains("manage_loads_and_grids"));
        assert!(prompt.contains("control_camera_and_sun"));

        // 2a. query_story_drift_irregularity with slab audit + Sheet S-122 export
        let act_drift = spatial.handle_webllm_reply(
            WebLlmChatReply {
                request_id: 9481,
                ok: true,
                text: r#"<tool_call>{"name":"query_story_drift_irregularity","arguments":{"risk_category":"cat3","include_slab_audit":true,"slab_metric":"punching","export_sheet_s122":true}}</tool_call>"#.to_string(),
                error: None,
                model: "EigenThink-Qwen3.5-4B-q4f16_1-MLC".to_string(),
            },
            &mut canvas,
            &mut build,
            &mut ai,
        );
        assert!(act_drift.export_sheet_s122_drift_slab);
        assert!(canvas.show_story_drift_overlay);
        assert!(canvas.show_slab_audit_overlay);
        assert!(canvas.cached_story_drift_report.is_some());
        assert!(canvas.cached_slab_audit_report.is_some());

        // 2b. manage_loads_and_grids (custom point load + grid X + X-brace + BCF pin + IFCX export)
        let init_loads = build.bim_bus.project.custom_loads.len();
        let init_grids = build.bim_bus.project.grids.len();
        let init_runs = build.bim_bus.project.runs.len();
        let act_lg = spatial.handle_webllm_reply(
            WebLlmChatReply {
                request_id: 9482,
                ok: true,
                text: concat!(
                    r#"<tool_call>{"name":"manage_loads_and_grids","arguments":{"action":"add_point_load","fy_kn":-42.0,"note":"Rooftop Chiller"}}</tool_call>"#,
                    r#"<tool_call>{"name":"manage_loads_and_grids","arguments":{"action":"add_grid_x","coord_m":14.0,"grid_label":"5"}}</tool_call>"#,
                    r#"<tool_call>{"name":"manage_loads_and_grids","arguments":{"action":"add_brace","x_brace":true}}</tool_call>"#,
                    r#"<tool_call>{"name":"manage_loads_and_grids","arguments":{"action":"add_review_pin","title":"Audit Joint","severity":"critical","pos_m":[3.0,2.0,3.5]}}</tool_call>"#,
                    r#"<tool_call>{"name":"manage_loads_and_grids","arguments":{"action":"export_review_pins_ifcx"}}</tool_call>"#,
                )
                .to_string(),
                error: None,
                model: "EigenThink-Qwen3.5-4B-q4f16_1-MLC".to_string(),
            },
            &mut canvas,
            &mut build,
            &mut ai,
        );
        assert_eq!(build.bim_bus.project.custom_loads.len(), init_loads + 1);
        assert_eq!(build.bim_bus.project.grids.len(), init_grids + 1);
        assert!(build.bim_bus.project.runs.len() >= init_runs + 2);
        assert_eq!(canvas.review_pins_bcf.len(), 1);
        assert_eq!(canvas.review_pins_bcf[0].title, "Audit Joint");
        assert!(act_lg.export_review_pins_ifcx);

        // 2c. control_camera_and_sun (sun preset + outlines + glazing + timelapse + save preset)
        let _ = spatial.handle_webllm_reply(
            WebLlmChatReply {
                request_id: 9483,
                ok: true,
                text: r#"<tool_call>{"name":"control_camera_and_sun","arguments":{"sun_preset":"dusk","edge_outline_strength":0.65,"glazing_reflectivity":1.4,"timelapse":true,"camera_action":"save","preset_name":"Hero Dusk"}}</tool_call>"#.to_string(),
                error: None,
                model: "EigenThink-Qwen3.5-4B-q4f16_1-MLC".to_string(),
            },
            &mut canvas,
            &mut build,
            &mut ai,
        );
        assert!((canvas.earth_world.camera.edge_outline_strength - 0.65).abs() < 1e-4);
        assert!((canvas.earth_world.camera.glazing_reflectivity - 1.4).abs() < 1e-4);
        assert!(canvas.earth_world.camera.sun_timelapse_playing);
        assert!(canvas
            .saved_camera_presets
            .iter()
            .any(|p| p.name == "Hero Dusk"));

        // 3. Verify ml/eigenthink scripts & README are synced to 37 tools + Qwen/Qwen3.5-4B
        let gen_py = include_str!("../../../ml/eigenthink/generate_dataset.py");
        let eval_py = include_str!("../../../ml/eigenthink/eval_eigenthink.py");
        let train_py = include_str!("../../../ml/eigenthink/train_eigenthink_4b_qlora.py");
        let ml_readme = include_str!("../../../ml/eigenthink/README.md");
        for tool in [
            "query_story_drift_irregularity",
            "manage_loads_and_grids",
            "control_camera_and_sun",
        ] {
            assert!(gen_py.contains(tool), "generate_dataset.py missing {tool}");
            assert!(eval_py.contains(tool), "eval_eigenthink.py missing {tool}");
            assert!(ml_readme.contains(tool), "ml README missing {tool}");
        }
        assert!(eval_py.contains("len(REGISTERED_TOOLS) == 42"));
        assert!(train_py.contains("Qwen/Qwen3.5-4B"));
    }

    #[test]
    fn test_v0949_unified_dossier_binder_and_readme_sync() {
        use crate::core::{
            build_drift_and_slab_audit_dossier_svg, build_force_diagrams_dossier_svg,
            build_master_dossier_index_svg, build_pure_vector_engineering_dossier_svg,
            build_rebar_bbs_dossier_svg, build_unified_dossier_binder_html,
            evaluate_master_dossier_entries, evaluate_slab_audit,
            evaluate_story_drift_and_irregularity, BimProject, DossierBinderSheet, FemSolver,
            LoadCombinationPreset, SiteEnvironmentalCoupling, SlabAuditConfig, StoryDriftConfig,
            VectorDossierInput,
        };

        // 1. /binder slash command registration & HUD action trigger
        assert!(
            SLASH_COMMANDS.iter().any(|s| s.cmd == "/binder"),
            "SLASH_COMMANDS missing /binder"
        );
        let proj = BimProject::sample_bimcraft_building();
        let mut spatial = SpatialWorkspaceState::default();
        let mut canvas = UniversalCanvasState::default();
        let mut build = BuildView::default();
        build.bim_bus = crate::core::BimCommandBus::from_project(proj.clone());
        let mut ai = crate::views::AiAssistantView::default();
        let members = Vec::new();
        let projects = Vec::new();
        let mut db_components = Vec::new();

        let act = spatial.execute_spatial_input(
            "/binder",
            &mut canvas,
            &mut build,
            &mut ai,
            &members,
            &projects,
            &mut db_components,
        );
        assert!(act.export_unified_dossier_binder);

        // 2. Unified Multi-Sheet Dossier Binder (S-000, S-100, S-120, S-121, S-122)
        let site = SiteEnvironmentalCoupling::default();
        let entries = evaluate_master_dossier_entries(
            &proj,
            Some(&site),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        );
        let s000 = build_master_dossier_index_svg(&proj.project_name, &entries, Some("seal949"));
        let s100 = build_pure_vector_engineering_dossier_svg(&VectorDossierInput {
            project: &proj,
            members: &members,
            site: &site,
            lat_lon: (-6.2088, 106.8456),
            retrofit_report: None,
            crc_report: None,
            ssi_report: None,
            hazard_report: None,
            diff_report: None,
            portfolio_report: None,
            replay_report: None,
            shm_report: None,
            evacuation_report: None,
            watchdog_state: None,
            monte_carlo_report: None,
            collab_state: None,
            sheet_code: "S-100",
            revision: "REV 01",
        });
        let s120 = build_rebar_bbs_dossier_svg(&proj, Some("seal949"));
        let fem = proj.to_structural_model();
        let snap =
            FemSolver::solve_force_diagrams_for_combination(&fem, LoadCombinationPreset::EnvelopeMax)
                .expect("force snapshot");
        let s121 = build_force_diagrams_dossier_svg(&proj, &snap, Some("seal949"));
        let drift = evaluate_story_drift_and_irregularity(
            &fem,
            Some(&proj),
            StoryDriftConfig::default(),
        )
        .expect("drift");
        let slab = evaluate_slab_audit(&proj, SlabAuditConfig::default());
        let s122 = build_drift_and_slab_audit_dossier_svg(&proj, &drift, &slab, Some("seal949"));

        let sheets = vec![
            DossierBinderSheet::from_export("S-000", "Master Index", "Index", s000),
            DossierBinderSheet::from_export("S-100", "General Calc", "Analysis", s100),
            DossierBinderSheet::from_export("S-120", "Rebar BBS", "Detailing", s120),
            DossierBinderSheet::from_export("S-121", "Force Diagrams", "FEM", s121),
            DossierBinderSheet::from_export("S-122", "Drift & Slab Audit", "Audit", s122),
        ];
        let binder =
            build_unified_dossier_binder_html(&proj.project_name, &sheets, Some("seal949"));
        assert_eq!(binder.sheet_count, 5);
        assert_eq!(binder.binder_sha256.len(), 64);
        assert!(binder.html_content.contains("@page { size: A3 landscape"));
        assert!(!binder.html_content.contains("<image"));
        for code in ["S-000", "S-100", "S-120", "S-121", "S-122"] {
            assert!(binder.html_content.contains(code), "Binder missing {code}");
        }

        // 3. Verify root README.md synced with current capabilities
        let readme = include_str!("../../../README.md");
        assert!(!readme.contains("v0.8.8"), "README still references stale v0.8.8");
        for req in [
            "EigenThink",
            "Qwen 3.5 4B",
            "42",
            "S-123",
            "Unified Multi-Sheet Dossier Binder",
        ] {
            assert!(readme.contains(req), "README.md missing '{req}'");
        }
    }

    #[test]
    fn test_v0950_milestone_release_version_bump_and_capabilities() {
        assert_eq!(env!("CARGO_PKG_VERSION"), "1.0.6");
        let index_html = include_str!("../../../index.html");
        assert!(index_html.contains("v1.0.6"));
        assert!(index_html.contains("EigenThink 4B Local AI"));
        assert!(index_html.contains("42 deterministic solvers"));
        assert!(index_html.contains("S-100 to S-123"));
        assert!(!index_html.contains("huggingface.co"));
        assert!(include_str!("../../../sw.js").contains("eigengraph-pwa-v1.0.6-cf1"));
        assert!(crate::views::settings::ENGINEERING_MATH_CATALOG
            .iter()
            .any(|s| s.category_badge == "v0.9.5 Release" && s.title.contains("37 Tools")));
        assert_eq!(crate::core::registered_tool_names().len(), 42);
        assert!(include_str!("../../../README.md").contains("v1.0.6"));
        assert!(include_str!("../../../docs/CHANGELOG.md").contains("v1.0.6"));
    }

    #[test]
    fn test_v0951_settings_multilayer_ribbon_deck_parity_with_dynamic_island() {
        use crate::views::settings::{SettingsRibbonLayer, SettingsView};

        // 1. Verify hierarchical Layer 2 -> Layer 5 parent chain
        let d5 = SettingsRibbonLayer::AboutFeatureDetail {
            category_idx: 2,
            entry_idx: 3,
        };
        let d4 = d5.parent().expect("L5 -> L4");
        assert_eq!(d4, SettingsRibbonLayer::AboutCategoryItems { category_idx: 2 });
        let d3 = d4.parent().expect("L4 -> L3");
        assert_eq!(d3, SettingsRibbonLayer::AboutCategories);
        let d2 = d3.parent().expect("L3 -> L2");
        assert_eq!(d2, SettingsRibbonLayer::Root);
        assert!(d2.parent().is_none());

        assert_eq!(
            SettingsRibbonLayer::VaultCreate.parent(),
            Some(SettingsRibbonLayer::Vault)
        );
        assert_eq!(
            SettingsRibbonLayer::Vault.parent(),
            Some(SettingsRibbonLayer::Root)
        );

        // 2. Render every Settings Ribbon Layer inside Dynamic Island (with embedded_uses_ribbon_deck = true)
        struct TestSettingsIslandHost {
            theme: MacTheme,
            canvas: UniversalCanvasState,
            build: BuildView,
            ai: AiAssistantView,
            members: Vec<StructuralMember>,
            projects: Vec<crate::models::ProjectItem>,
            db_components: Vec<crate::models::DatabaseComponent>,
            vault_projects: Vec<crate::core::vault::PersonalVaultProjectEntry>,
            settings: SettingsView,
            ai_copilot_visible: bool,
            variables: Vec<crate::models::ParametricVariable>,
        }

        impl crate::views::spatial_workspace::SpatialIslandHost for TestSettingsIslandHost {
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
                &[crate::models::ProjectItem],
                &mut Vec<crate::models::DatabaseComponent>,
                &[crate::core::vault::PersonalVaultProjectEntry],
            ) {
                (
                    &self.theme,
                    &mut self.canvas,
                    &mut self.build,
                    &mut self.ai,
                    &self.members,
                    &self.projects,
                    &mut self.db_components,
                    &self.vault_projects,
                )
            }
        }

        let layers = [
            SettingsRibbonLayer::Root,
            SettingsRibbonLayer::Appearance,
            SettingsRibbonLayer::UnitsAndStandards,
            SettingsRibbonLayer::CanvasAndGrid,
            SettingsRibbonLayer::Solver,
            SettingsRibbonLayer::Vault,
            SettingsRibbonLayer::VaultCreate,
            SettingsRibbonLayer::Archive,
            SettingsRibbonLayer::AboutCategories,
            SettingsRibbonLayer::AboutCategoryItems { category_idx: 0 },
            SettingsRibbonLayer::AboutFeatureDetail {
                category_idx: 0,
                entry_idx: 0,
            },
        ];

        let ctx = egui::Context::default();
        let mut spatial = SpatialWorkspaceState::default();
        spatial.embedded_uses_ribbon_deck = true;
        let mut host = TestSettingsIslandHost {
            theme: MacTheme::for_mode(crate::theme::ThemeMode::ProDark),
            canvas: UniversalCanvasState::default(),
            build: BuildView::default(),
            ai: AiAssistantView::default(),
            members: Vec::new(),
            projects: Vec::new(),
            db_components: Vec::new(),
            vault_projects: Vec::new(),
            settings: SettingsView::default(),
            ai_copilot_visible: true,
            variables: Vec::new(),
        };

        for layer in layers {
            host.settings.ribbon_layer = layer.clone();
            let title = layer.breadcrumb_title();
            let icon = layer.header_icon();
            for (vp_w, vp_h) in [(1280.0_f32, 800.0_f32), (768.0, 900.0), (390.0, 844.0)] {
                let raw = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::Vec2::new(vp_w, vp_h),
                    )),
                    ..Default::default()
                };
                let mut close_flag = false;
                let mut out = ctx.run_ui(raw, |_ui| {
                    let _ = spatial.render_hud_overlays_with_host(
                        &ctx,
                        &mut host,
                        Some((title.as_str(), icon, &mut close_flag)),
                        |ui, h| {
                            let avail_w = ui.available_width();
                            let _ = h.settings.render_dynamic_island_ribbon_deck(
                                ui,
                                &mut h.theme,
                                &mut h.canvas,
                                &mut h.ai_copilot_visible,
                                &h.build.bim_bus.project,
                                &h.members,
                                &h.variables,
                                avail_w,
                            );
                        },
                    );
                });
                out.textures_delta.clear();
                let r = spatial.dynamic_island_rect;
                assert!(
                    r.max.x <= vp_w + 1.0 && r.min.x >= -1.0,
                    "Settings ribbon layer {:?} overflowed viewport {}px: {:?}",
                    layer,
                    vp_w,
                    r
                );
                if vp_w >= 1200.0 {
                    assert!(
                        r.height() <= 230.0,
                        "Settings ribbon layer {:?} height {} exceeded compact Layer-2 ribbon limit",
                        layer,
                        r.height()
                    );
                }
            }
        }
    }

    #[test]
    fn test_v0952_all_core_menus_multilayer_ribbon_deck_parity() {
        // 1. Verify parent chains across all multi-layer Ribbon Deck enums
        let pb_l5 = ProjectBrowserRibbonLayer::VgCadLayerDetail("0-Sketch".to_string());
        assert_eq!(pb_l5.parent(), Some(ProjectBrowserRibbonLayer::VgCadLayers));
        assert_eq!(
            ProjectBrowserRibbonLayer::VgCadLayers.parent(),
            Some(ProjectBrowserRibbonLayer::VisibilityGraphicsRoot)
        );
        assert_eq!(
            ProjectBrowserRibbonLayer::VisibilityGraphicsRoot.parent(),
            Some(ProjectBrowserRibbonLayer::Root)
        );
        assert_eq!(ProjectBrowserRibbonLayer::Root.parent(), None);

        let ifcx_l5 = ProjectBrowserRibbonLayer::IfcxLayerDetail("base_bim".to_string());
        assert_eq!(ifcx_l5.parent(), Some(ProjectBrowserRibbonLayer::IfcxLayerStack));
        assert_eq!(
            ProjectBrowserRibbonLayer::IfcxLayerStack.parent(),
            Some(ProjectBrowserRibbonLayer::IfcxStackRoot)
        );

        assert_eq!(
            PropertiesRibbonLayer::ElementCalculations.parent(),
            Some(PropertiesRibbonLayer::Root)
        );
        assert_eq!(
            VaultRibbonLayer::CreateNew.parent(),
            Some(VaultRibbonLayer::PathConfig)
        );
        assert_eq!(VaultRibbonLayer::PathConfig.parent(), Some(VaultRibbonLayer::Root));
        assert_eq!(ApiKeyRibbonLayer::CustomModel.parent(), Some(ApiKeyRibbonLayer::Root));
        assert_eq!(ShortcutsRibbonLayer::CliSyntax.parent(), Some(ShortcutsRibbonLayer::Root));

        struct DummyRibbonHost {
            theme: MacTheme,
            canvas: UniversalCanvasState,
            build: BuildView,
            ai: AiAssistantView,
            members: Vec<StructuralMember>,
            projects: Vec<crate::models::ProjectItem>,
            db_components: Vec<crate::models::DatabaseComponent>,
            vault_projects: Vec<crate::core::vault::PersonalVaultProjectEntry>,
        }

        impl SpatialIslandHost for DummyRibbonHost {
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
                &[crate::models::ProjectItem],
                &mut Vec<crate::models::DatabaseComponent>,
                &[crate::core::vault::PersonalVaultProjectEntry],
            ) {
                (
                    &self.theme,
                    &mut self.canvas,
                    &mut self.build,
                    &mut self.ai,
                    &self.members,
                    &self.projects,
                    &mut self.db_components,
                    &self.vault_projects,
                )
            }
        }

        let mut build = BuildView::default();
        let _ = build.bim_bus.execute_natural_language("portal 2x2 @6m 2floors");
        let col_id = build.bim_bus.project.columns.first().map(|c| c.id).unwrap_or(1);
        let beam_id = build.bim_bus.project.runs.first().map(|r| r.id).unwrap_or(1);

        let mut canvas = UniversalCanvasState::default();
        canvas.sync_ifcx_base_layer(&build.bim_bus.project);

        let mut host = DummyRibbonHost {
            theme: MacTheme::for_mode(crate::theme::ThemeMode::ProDark),
            canvas,
            build,
            ai: AiAssistantView::default(),
            members: Vec::new(),
            projects: Vec::new(),
            db_components: Vec::new(),
            vault_projects: Vec::new(),
        };

        let ctx = egui::Context::default();
        let mut run_and_check = |tag: &str, spatial: &mut SpatialWorkspaceState| {
            assert!(
                spatial.is_active_focus_ribbon_deck(false),
                "{tag} must activate Ribbon Deck fast-path"
            );
            for (vp_w, vp_h) in [(1280.0_f32, 800.0_f32), (768.0, 900.0), (390.0, 844.0)] {
                let raw = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::Vec2::new(vp_w, vp_h),
                    )),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(raw, |_ui| {
                    let _ = spatial.render_hud_overlays_with_host(
                        &ctx,
                        &mut host,
                        None,
                        |_ui, _h| {},
                    );
                });
                out.textures_delta.clear();
                let r = spatial.dynamic_island_rect;
                assert!(
                    r.max.x <= vp_w + 1.0 && r.min.x >= -1.0,
                    "{tag} overflowed viewport {vp_w}px: {r:?}"
                );
                if vp_w >= 1200.0 {
                    assert!(
                        r.height() <= 235.0,
                        "{tag} height {} exceeded compact Ribbon Deck limit (235px)",
                        r.height()
                    );
                }
            }
        };

        // 2. Project Browser across Layer 2 -> Layer 5
        let pb_layers = [
            ProjectBrowserRibbonLayer::Root,
            ProjectBrowserRibbonLayer::LevelsAndViews,
            ProjectBrowserRibbonLayer::BimElementsRoot,
            ProjectBrowserRibbonLayer::BimCategory(BimBrowserCategory::Columns),
            ProjectBrowserRibbonLayer::BimCategory(BimBrowserCategory::Beams),
            ProjectBrowserRibbonLayer::CityAndCad,
            ProjectBrowserRibbonLayer::DossierSheets,
            ProjectBrowserRibbonLayer::VisibilityGraphicsRoot,
            ProjectBrowserRibbonLayer::VgBim,
            ProjectBrowserRibbonLayer::VgOverlays,
            ProjectBrowserRibbonLayer::VgCadLayers,
            ProjectBrowserRibbonLayer::VgCadLayerDetail("0-Sketch".to_string()),
            ProjectBrowserRibbonLayer::IfcxStackRoot,
            ProjectBrowserRibbonLayer::IfcxLayerStack,
            ProjectBrowserRibbonLayer::IfcxLayerDetail("base_bim".to_string()),
            ProjectBrowserRibbonLayer::IfcxVariants,
            ProjectBrowserRibbonLayer::IfcxSweep,
            ProjectBrowserRibbonLayer::IfcxQuery,
            ProjectBrowserRibbonLayer::Vault,
        ];
        for pb_layer in pb_layers {
            let mut spatial = SpatialWorkspaceState::default();
            spatial.open_project_browser_drawer(0);
            spatial.project_browser_ribbon_layer = pb_layer.clone();
            run_and_check(&format!("PB::{pb_layer:?}"), &mut spatial);
        }

        // 3. Properties (empty + selected Column/Beam/EarthSite + sublayers)
        for prop_layer in [
            PropertiesRibbonLayer::Root,
            PropertiesRibbonLayer::VisualLens,
            PropertiesRibbonLayer::SectionAndView,
            PropertiesRibbonLayer::ActiveStory,
            PropertiesRibbonLayer::SiteOrigin,
        ] {
            let mut spatial = SpatialWorkspaceState::default();
            spatial.open_properties_drawer();
            spatial.properties_ribbon_layer = prop_layer.clone();
            run_and_check(&format!("PropsProject::{prop_layer:?}"), &mut spatial);
        }
        for elem_target in [
            SmartSelectionTarget::Column(col_id),
            SmartSelectionTarget::Beam(beam_id),
            SmartSelectionTarget::EarthSite {
                lat: -6.9175,
                lon: 107.6191,
            },
            SmartSelectionTarget::SketchEntity(1),
        ] {
            for prop_layer in [
                PropertiesRibbonLayer::Root,
                PropertiesRibbonLayer::ElementGeometry,
                PropertiesRibbonLayer::ElementCalculations,
                PropertiesRibbonLayer::ElementLifecycle,
                PropertiesRibbonLayer::ElementAskAi,
            ] {
                let mut spatial = SpatialWorkspaceState::default();
                spatial.selected_target = Some(elem_target);
                spatial.properties_ribbon_layer = prop_layer.clone();
                run_and_check(&format!("PropsElem::{elem_target:?}::{prop_layer:?}"), &mut spatial);
            }
        }

        // 4. View Modes, Vault, Attach @Context, History, Gemini API Key
        {
            let mut spatial = SpatialWorkspaceState::default();
            spatial.toggle_exclusive_drawer("view_modes");
            run_and_check("ViewModes", &mut spatial);
        }
        for vlayer in [
            VaultRibbonLayer::Root,
            VaultRibbonLayer::Files,
            VaultRibbonLayer::PathConfig,
            VaultRibbonLayer::CreateNew,
        ] {
            let mut spatial = SpatialWorkspaceState::default();
            spatial.toggle_exclusive_drawer("vault");
            spatial.vault_ribbon_layer = vlayer.clone();
            run_and_check(&format!("Vault::{vlayer:?}"), &mut spatial);
        }
        {
            let mut spatial = SpatialWorkspaceState::default();
            spatial.toggle_exclusive_drawer("context");
            run_and_check("ContextPicker", &mut spatial);
        }
        {
            let mut spatial = SpatialWorkspaceState::default();
            spatial.toggle_exclusive_drawer("history");
            run_and_check("History", &mut spatial);
        }
        for klayer in [ApiKeyRibbonLayer::Root, ApiKeyRibbonLayer::CustomModel] {
            let mut spatial = SpatialWorkspaceState::default();
            spatial.toggle_exclusive_drawer("api_key");
            spatial.api_key_ribbon_layer = klayer.clone();
            run_and_check(&format!("ApiKey::{klayer:?}"), &mut spatial);
        }
    }

    #[test]
    fn test_v0954_core_structural_studio_ribbon_decks_parity() {
        // 1. Verify parent() unwind chains across all 5 Core Structural Studio Ribbon Deck enums
        assert_eq!(
            StoryDriftRibbonLayer::DriftProfile.parent(),
            Some(StoryDriftRibbonLayer::Root)
        );
        assert_eq!(
            StoryDriftRibbonLayer::StoryTable.parent(),
            Some(StoryDriftRibbonLayer::Root)
        );
        assert_eq!(StoryDriftRibbonLayer::Root.parent(), None);

        assert_eq!(
            SlabAuditRibbonLayer::Panels.parent(),
            Some(SlabAuditRibbonLayer::Root)
        );
        assert_eq!(
            SlabAuditRibbonLayer::PunchingZones.parent(),
            Some(SlabAuditRibbonLayer::Root)
        );
        assert_eq!(SlabAuditRibbonLayer::Root.parent(), None);

        assert_eq!(
            DatumRibbonLayer::GridDetail(1).parent(),
            Some(DatumRibbonLayer::Grids)
        );
        assert_eq!(DatumRibbonLayer::Grids.parent(), Some(DatumRibbonLayer::Root));
        assert_eq!(
            DatumRibbonLayer::LevelDetail(1).parent(),
            Some(DatumRibbonLayer::Levels)
        );
        assert_eq!(DatumRibbonLayer::Levels.parent(), Some(DatumRibbonLayer::Root));
        assert_eq!(DatumRibbonLayer::Root.parent(), None);

        assert_eq!(
            ShearWallRibbonLayer::GeometrySliders.parent(),
            Some(ShearWallRibbonLayer::Root)
        );
        assert_eq!(
            ShearWallRibbonLayer::PierAndSbe.parent(),
            Some(ShearWallRibbonLayer::Root)
        );
        assert_eq!(
            ShearWallRibbonLayer::CouplingAndAudit.parent(),
            Some(ShearWallRibbonLayer::Root)
        );
        assert_eq!(ShearWallRibbonLayer::Root.parent(), None);

        assert_eq!(
            FoundationRibbonLayer::SizingAndLoads.parent(),
            Some(FoundationRibbonLayer::Root)
        );
        assert_eq!(
            FoundationRibbonLayer::PileGroup.parent(),
            Some(FoundationRibbonLayer::Root)
        );
        assert_eq!(
            FoundationRibbonLayer::WinklerAndPunching.parent(),
            Some(FoundationRibbonLayer::Root)
        );
        assert_eq!(FoundationRibbonLayer::Root.parent(), None);

        struct DummyStudioRibbonHost {
            theme: MacTheme,
            canvas: UniversalCanvasState,
            build: BuildView,
            ai: AiAssistantView,
            members: Vec<StructuralMember>,
            projects: Vec<crate::models::ProjectItem>,
            db_components: Vec<crate::models::DatabaseComponent>,
            vault_projects: Vec<crate::core::vault::PersonalVaultProjectEntry>,
        }

        impl SpatialIslandHost for DummyStudioRibbonHost {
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
                &[crate::models::ProjectItem],
                &mut Vec<crate::models::DatabaseComponent>,
                &[crate::core::vault::PersonalVaultProjectEntry],
            ) {
                (
                    &self.theme,
                    &mut self.canvas,
                    &mut self.build,
                    &mut self.ai,
                    &self.members,
                    &self.projects,
                    &mut self.db_components,
                    &self.vault_projects,
                )
            }
        }

        let mut build = BuildView::default();
        let _ = build.bim_bus.execute_natural_language("portal 2x2 @6m 2floors");
        let col_id = build.bim_bus.project.columns.first().map(|c| c.id).unwrap_or(1);
        let grid_id = build.bim_bus.project.grids.first().map(|g| g.id).unwrap_or(1);
        let level_id = build.bim_bus.project.levels.first().map(|l| l.id).unwrap_or(1);

        let mut canvas = UniversalCanvasState::default();
        canvas.sync_ifcx_base_layer(&build.bim_bus.project);
        let _ = canvas.run_shear_wall_studio(&build.bim_bus.project);
        let _ = canvas.run_foundation_studio(&build.bim_bus.project);

        let mut host = DummyStudioRibbonHost {
            theme: MacTheme::for_mode(crate::theme::ThemeMode::ProDark),
            canvas,
            build,
            ai: AiAssistantView::default(),
            members: Vec::new(),
            projects: Vec::new(),
            db_components: Vec::new(),
            vault_projects: Vec::new(),
        };

        let ctx = egui::Context::default();
        let mut run_and_check = |tag: &str, spatial: &mut SpatialWorkspaceState| {
            assert!(
                spatial.is_active_focus_ribbon_deck(false),
                "{tag} must activate Ribbon Deck fast-path"
            );
            for (vp_w, vp_h) in [(1280.0_f32, 800.0_f32), (768.0, 900.0), (390.0, 844.0)] {
                let raw = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::Vec2::new(vp_w, vp_h),
                    )),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(raw, |_ui| {
                    let _ = spatial.render_hud_overlays_with_host(
                        &ctx,
                        &mut host,
                        None,
                        |_ui, _h| {},
                    );
                });
                out.textures_delta.clear();
                let r = spatial.dynamic_island_rect;
                assert!(
                    r.max.x <= vp_w + 1.0 && r.min.x >= -1.0,
                    "{tag} overflowed viewport {vp_w}px: {r:?}"
                );
                if vp_w >= 1200.0 {
                    assert!(
                        r.height() <= 235.0,
                        "{tag} height {} exceeded compact Ribbon Deck limit (235px)",
                        r.height()
                    );
                }
            }
        };

        // 2. Story Drift Ribbon Deck (Layer 2 -> Layer 3)
        for layer in [
            StoryDriftRibbonLayer::Root,
            StoryDriftRibbonLayer::DriftProfile,
            StoryDriftRibbonLayer::StoryTable,
        ] {
            let mut spatial = SpatialWorkspaceState::default();
            spatial.selected_target = Some(SmartSelectionTarget::Column(col_id));
            spatial.open_story_drift_drawer();
            spatial.story_drift_ribbon_layer = layer.clone();
            run_and_check(&format!("StoryDrift::{layer:?}"), &mut spatial);
        }

        // 3. Slab Audit Ribbon Deck (Layer 2 -> Layer 3)
        for layer in [
            SlabAuditRibbonLayer::Root,
            SlabAuditRibbonLayer::Panels,
            SlabAuditRibbonLayer::PunchingZones,
        ] {
            let mut spatial = SpatialWorkspaceState::default();
            spatial.selected_target = Some(SmartSelectionTarget::Column(col_id));
            spatial.open_slab_audit_drawer();
            spatial.slab_audit_ribbon_layer = layer.clone();
            run_and_check(&format!("SlabAudit::{layer:?}"), &mut spatial);
        }

        // 4. 3D Grids & Levels Datum Ribbon Deck (Layer 2 -> Layer 4)
        for layer in [
            DatumRibbonLayer::Root,
            DatumRibbonLayer::Grids,
            DatumRibbonLayer::GridDetail(grid_id),
            DatumRibbonLayer::Levels,
            DatumRibbonLayer::LevelDetail(level_id),
        ] {
            let mut spatial = SpatialWorkspaceState::default();
            spatial.selected_target = Some(SmartSelectionTarget::Column(col_id));
            spatial.open_datum_drawer();
            spatial.datum_ribbon_layer = layer.clone();
            run_and_check(&format!("Datum::{layer:?}"), &mut spatial);
        }

        // 5. RC Shear Wall & SBE Ribbon Deck (Layer 2 -> Layer 3)
        for layer in [
            ShearWallRibbonLayer::Root,
            ShearWallRibbonLayer::GeometrySliders,
            ShearWallRibbonLayer::PierAndSbe,
            ShearWallRibbonLayer::CouplingAndAudit,
        ] {
            let mut spatial = SpatialWorkspaceState::default();
            spatial.selected_target = Some(SmartSelectionTarget::Column(col_id));
            spatial.open_shear_wall_drawer(0);
            spatial.shear_wall_ribbon_layer = layer.clone();
            run_and_check(&format!("ShearWall::{layer:?}"), &mut spatial);
        }

        // 6. Deep Foundation & Winkler Ribbon Deck (Layer 2 -> Layer 3)
        for layer in [
            FoundationRibbonLayer::Root,
            FoundationRibbonLayer::SizingAndLoads,
            FoundationRibbonLayer::PileGroup,
            FoundationRibbonLayer::WinklerAndPunching,
        ] {
            let mut spatial = SpatialWorkspaceState::default();
            spatial.selected_target = Some(SmartSelectionTarget::Column(col_id));
            spatial.open_foundation_drawer(0);
            spatial.foundation_ribbon_layer = layer.clone();
            run_and_check(&format!("Foundation::{layer:?}"), &mut spatial);
        }
    }

    #[test]
    fn test_v0955_remaining_structural_studios_ribbon_decks_parity() {
        // 1. Verify parent() unwind chains across all 6 remaining structural studio Ribbon Deck enums
        assert_eq!(
            ConnectionRibbonLayer::SizingParams.parent(),
            Some(ConnectionRibbonLayer::Root)
        );
        assert_eq!(
            ConnectionRibbonLayer::BoltPattern.parent(),
            Some(ConnectionRibbonLayer::Root)
        );
        assert_eq!(
            ConnectionRibbonLayer::LimitStatesAndPanelZone.parent(),
            Some(ConnectionRibbonLayer::Root)
        );
        assert_eq!(ConnectionRibbonLayer::Root.parent(), None);

        assert_eq!(
            PrestressRibbonLayer::TendonParams.parent(),
            Some(PrestressRibbonLayer::Root)
        );
        assert_eq!(
            PrestressRibbonLayer::ProfileAndLosses.parent(),
            Some(PrestressRibbonLayer::Root)
        );
        assert_eq!(
            PrestressRibbonLayer::StressAndCamber.parent(),
            Some(PrestressRibbonLayer::Root)
        );
        assert_eq!(PrestressRibbonLayer::Root.parent(), None);

        assert_eq!(
            CompositeRibbonLayer::DeckParams.parent(),
            Some(CompositeRibbonLayer::Root)
        );
        assert_eq!(
            CompositeRibbonLayer::SectionAndStuds.parent(),
            Some(CompositeRibbonLayer::Root)
        );
        assert_eq!(
            CompositeRibbonLayer::VibrationAndDeflection.parent(),
            Some(CompositeRibbonLayer::Root)
        );
        assert_eq!(CompositeRibbonLayer::Root.parent(), None);

        assert_eq!(
            ReliabilityRibbonLayer::RandomVariables.parent(),
            Some(ReliabilityRibbonLayer::Root)
        );
        assert_eq!(
            ReliabilityRibbonLayer::SensitivityAudit.parent(),
            Some(ReliabilityRibbonLayer::Root)
        );
        assert_eq!(
            ReliabilityRibbonLayer::FragilityAndHotspots.parent(),
            Some(ReliabilityRibbonLayer::Root)
        );
        assert_eq!(ReliabilityRibbonLayer::Root.parent(), None);

        assert_eq!(
            IsolationRibbonLayer::SizingAndMoat.parent(),
            Some(IsolationRibbonLayer::Root)
        );
        assert_eq!(
            IsolationRibbonLayer::HysteresisAndAudit.parent(),
            Some(IsolationRibbonLayer::Root)
        );
        assert_eq!(IsolationRibbonLayer::Root.parent(), None);

        assert_eq!(WindRibbonLayer::WindParams.parent(), Some(WindRibbonLayer::Root));
        assert_eq!(
            WindRibbonLayer::ProfileAndCladding.parent(),
            Some(WindRibbonLayer::Root)
        );
        assert_eq!(
            WindRibbonLayer::ComfortAndEnvelope.parent(),
            Some(WindRibbonLayer::Root)
        );
        assert_eq!(WindRibbonLayer::Root.parent(), None);

        struct DummyRemainingRibbonHost {
            theme: MacTheme,
            canvas: UniversalCanvasState,
            build: BuildView,
            ai: AiAssistantView,
            members: Vec<StructuralMember>,
            projects: Vec<crate::models::ProjectItem>,
            db_components: Vec<crate::models::DatabaseComponent>,
            vault_projects: Vec<crate::core::vault::PersonalVaultProjectEntry>,
        }

        impl SpatialIslandHost for DummyRemainingRibbonHost {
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
                &[crate::models::ProjectItem],
                &mut Vec<crate::models::DatabaseComponent>,
                &[crate::core::vault::PersonalVaultProjectEntry],
            ) {
                (
                    &self.theme,
                    &mut self.canvas,
                    &mut self.build,
                    &mut self.ai,
                    &self.members,
                    &self.projects,
                    &mut self.db_components,
                    &self.vault_projects,
                )
            }
        }

        let mut build = BuildView::default();
        let _ = build.bim_bus.execute_natural_language("portal 2x2 @6m 2floors");
        let col_id = build.bim_bus.project.columns.first().map(|c| c.id).unwrap_or(1);

        let mut canvas = UniversalCanvasState::default();
        canvas.sync_ifcx_base_layer(&build.bim_bus.project);
        let _ = canvas.run_connection_studio(&build.bim_bus.project);
        let _ = canvas.run_prestress_studio(&build.bim_bus.project);
        let _ = canvas.run_composite_studio(&build.bim_bus.project);
        let _ = canvas.run_reliability_studio(&build.bim_bus.project);
        let _ = canvas.run_isolation_studio(&build.bim_bus.project);
        let _ = canvas.run_wind_studio(&build.bim_bus.project);

        let mut host = DummyRemainingRibbonHost {
            theme: MacTheme::for_mode(crate::theme::ThemeMode::ProDark),
            canvas,
            build,
            ai: AiAssistantView::default(),
            members: Vec::new(),
            projects: Vec::new(),
            db_components: Vec::new(),
            vault_projects: Vec::new(),
        };

        let ctx = egui::Context::default();
        let mut run_and_check = |tag: &str, spatial: &mut SpatialWorkspaceState| {
            assert!(
                spatial.is_active_focus_ribbon_deck(false),
                "{tag} must activate Ribbon Deck fast-path"
            );
            for (vp_w, vp_h) in [(1280.0_f32, 800.0_f32), (768.0, 900.0), (390.0, 844.0)] {
                let raw = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::Vec2::new(vp_w, vp_h),
                    )),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(raw, |_ui| {
                    let _ = spatial.render_hud_overlays_with_host(
                        &ctx,
                        &mut host,
                        None,
                        |_ui, _h| {},
                    );
                });
                out.textures_delta.clear();
                let r = spatial.dynamic_island_rect;
                assert!(
                    r.max.x <= vp_w + 1.0 && r.min.x >= -1.0,
                    "{tag} overflowed viewport {vp_w}px: {r:?}"
                );
                if vp_w >= 1200.0 {
                    assert!(
                        r.height() <= 235.0,
                        "{tag} height {} exceeded compact Ribbon Deck limit (235px)",
                        r.height()
                    );
                }
            }
        };

        // 2. Steel Connection & Panel-Zone Ribbon Deck
        for layer in [
            ConnectionRibbonLayer::Root,
            ConnectionRibbonLayer::SizingParams,
            ConnectionRibbonLayer::BoltPattern,
            ConnectionRibbonLayer::LimitStatesAndPanelZone,
        ] {
            let mut spatial = SpatialWorkspaceState::default();
            spatial.selected_target = Some(SmartSelectionTarget::Column(col_id));
            spatial.open_connection_drawer(0);
            spatial.connection_ribbon_layer = layer.clone();
            run_and_check(&format!("Connection::{layer:?}"), &mut spatial);
        }

        // 3. PT & Prestressed Tendon Ribbon Deck
        for layer in [
            PrestressRibbonLayer::Root,
            PrestressRibbonLayer::TendonParams,
            PrestressRibbonLayer::ProfileAndLosses,
            PrestressRibbonLayer::StressAndCamber,
        ] {
            let mut spatial = SpatialWorkspaceState::default();
            spatial.selected_target = Some(SmartSelectionTarget::Column(col_id));
            spatial.open_prestress_drawer(0);
            spatial.prestress_ribbon_layer = layer.clone();
            run_and_check(&format!("Prestress::{layer:?}"), &mut spatial);
        }

        // 4. Composite Deck & AISC DG11 Ribbon Deck
        for layer in [
            CompositeRibbonLayer::Root,
            CompositeRibbonLayer::DeckParams,
            CompositeRibbonLayer::SectionAndStuds,
            CompositeRibbonLayer::VibrationAndDeflection,
        ] {
            let mut spatial = SpatialWorkspaceState::default();
            spatial.selected_target = Some(SmartSelectionTarget::Column(col_id));
            spatial.open_composite_drawer(0);
            spatial.composite_ribbon_layer = layer.clone();
            run_and_check(&format!("Composite::{layer:?}"), &mut spatial);
        }

        // 5. Structural Reliability FORM/SORM Ribbon Deck
        for layer in [
            ReliabilityRibbonLayer::Root,
            ReliabilityRibbonLayer::RandomVariables,
            ReliabilityRibbonLayer::SensitivityAudit,
            ReliabilityRibbonLayer::FragilityAndHotspots,
        ] {
            let mut spatial = SpatialWorkspaceState::default();
            spatial.selected_target = Some(SmartSelectionTarget::Column(col_id));
            spatial.open_reliability_drawer(0);
            spatial.reliability_ribbon_layer = layer.clone();
            run_and_check(&format!("Reliability::{layer:?}"), &mut spatial);
        }

        // 6. Seismic Base Isolation & Damper Ribbon Deck
        for layer in [
            IsolationRibbonLayer::Root,
            IsolationRibbonLayer::SizingAndMoat,
            IsolationRibbonLayer::HysteresisAndAudit,
        ] {
            let mut spatial = SpatialWorkspaceState::default();
            spatial.selected_target = Some(SmartSelectionTarget::Column(col_id));
            spatial.open_isolation_drawer(0);
            spatial.isolation_ribbon_layer = layer.clone();
            run_and_check(&format!("Isolation::{layer:?}"), &mut spatial);
        }

        // 7. Wind Aeroelasticity & Comfort Ribbon Deck
        for layer in [
            WindRibbonLayer::Root,
            WindRibbonLayer::WindParams,
            WindRibbonLayer::ProfileAndCladding,
            WindRibbonLayer::ComfortAndEnvelope,
        ] {
            let mut spatial = SpatialWorkspaceState::default();
            spatial.selected_target = Some(SmartSelectionTarget::Column(col_id));
            spatial.open_wind_drawer(0);
            spatial.wind_ribbon_layer = layer.clone();
            run_and_check(&format!("Wind::{layer:?}"), &mut spatial);
        }
    }

    #[test]
    fn test_v0956_hazard_twin_nonlinear_ribbon_decks_parity() {
        // 1. Verify parent() unwind chains across all 7 hazard/digital-twin/nonlinear Ribbon Deck enums
        assert_eq!(
            IfcxDiffRibbonLayer::Entries.parent(),
            Some(IfcxDiffRibbonLayer::Root)
        );
        assert_eq!(IfcxDiffRibbonLayer::Root.parent(), None);

        assert_eq!(
            PortfolioRibbonLayer::ParetoFrontier.parent(),
            Some(PortfolioRibbonLayer::Root)
        );
        assert_eq!(
            PortfolioRibbonLayer::BuildingDecisions.parent(),
            Some(PortfolioRibbonLayer::Root)
        );
        assert_eq!(PortfolioRibbonLayer::Root.parent(), None);

        assert_eq!(
            GroundMotionRibbonLayer::TimeHistory.parent(),
            Some(GroundMotionRibbonLayer::Root)
        );
        assert_eq!(
            GroundMotionRibbonLayer::SpectrumAndFragility.parent(),
            Some(GroundMotionRibbonLayer::Root)
        );
        assert_eq!(
            GroundMotionRibbonLayer::GpuMonteCarlo.parent(),
            Some(GroundMotionRibbonLayer::Root)
        );
        assert_eq!(GroundMotionRibbonLayer::Root.parent(), None);

        assert_eq!(
            ShmRibbonLayer::SensorsAndPsd.parent(),
            Some(ShmRibbonLayer::Root)
        );
        assert_eq!(
            ShmRibbonLayer::Atc20Triage.parent(),
            Some(ShmRibbonLayer::Root)
        );
        assert_eq!(
            ShmRibbonLayer::WatchdogStream.parent(),
            Some(ShmRibbonLayer::Root)
        );
        assert_eq!(ShmRibbonLayer::Root.parent(), None);

        assert_eq!(
            EvacuationRibbonLayer::NetworkMap.parent(),
            Some(EvacuationRibbonLayer::Root)
        );
        assert_eq!(
            EvacuationRibbonLayer::RoutesList.parent(),
            Some(EvacuationRibbonLayer::Root)
        );
        assert_eq!(EvacuationRibbonLayer::Root.parent(), None);

        assert_eq!(
            EigenFlowRibbonLayer::WoodburyP1P2.parent(),
            Some(EigenFlowRibbonLayer::Root)
        );
        assert_eq!(
            EigenFlowRibbonLayer::PushoverAdrs.parent(),
            Some(EigenFlowRibbonLayer::Root)
        );
        assert_eq!(
            EigenFlowRibbonLayer::CascadeRetrofit.parent(),
            Some(EigenFlowRibbonLayer::Root)
        );
        assert_eq!(
            EigenFlowRibbonLayer::EigenFusion.parent(),
            Some(EigenFlowRibbonLayer::Root)
        );
        assert_eq!(EigenFlowRibbonLayer::Root.parent(), None);

        assert_eq!(
            ExtremeEventsRibbonLayer::BlastWave.parent(),
            Some(ExtremeEventsRibbonLayer::Root)
        );
        assert_eq!(
            ExtremeEventsRibbonLayer::StructuralFire.parent(),
            Some(ExtremeEventsRibbonLayer::Root)
        );
        assert_eq!(ExtremeEventsRibbonLayer::Root.parent(), None);

        struct DummyHazardRibbonHost {
            theme: MacTheme,
            canvas: UniversalCanvasState,
            build: BuildView,
            ai: AiAssistantView,
            members: Vec<StructuralMember>,
            projects: Vec<crate::models::ProjectItem>,
            db_components: Vec<crate::models::DatabaseComponent>,
            vault_projects: Vec<crate::core::vault::PersonalVaultProjectEntry>,
        }

        impl SpatialIslandHost for DummyHazardRibbonHost {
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
                &[crate::models::ProjectItem],
                &mut Vec<crate::models::DatabaseComponent>,
                &[crate::core::vault::PersonalVaultProjectEntry],
            ) {
                (
                    &self.theme,
                    &mut self.canvas,
                    &mut self.build,
                    &mut self.ai,
                    &self.members,
                    &self.projects,
                    &mut self.db_components,
                    &self.vault_projects,
                )
            }
        }

        let mut build = BuildView::default();
        let _ = build.bim_bus.execute_natural_language("portal 2x2 @6m 2floors");
        let col_id = build.bim_bus.project.columns.first().map(|c| c.id).unwrap_or(1);
        let members = Vec::new();

        let mut canvas = UniversalCanvasState::default();
        canvas.sync_ifcx_base_layer(&build.bim_bus.project);
        canvas.capture_ifcx_baseline(&build.bim_bus.project, &members, "Initial");
        canvas.subsurface_ssi.ssi_coupling_enabled = true;
        canvas.refresh_subsurface_ssi(&build.bim_bus.project);
        canvas.refresh_ifcx_visual_diff(&build.bim_bus.project, &members);
        canvas.refresh_portfolio_retrofit(&build.bim_bus.project, &members);
        let site = canvas.active_site_coupling();
        canvas.last_ground_motion_replay_report = Some(
            crate::core::ground_motion_replay::run_ground_motion_replay_for_bim(
                &build.bim_bus.project,
                &site,
                None,
                &canvas.ground_motion_replay_config,
                "UiRibbonTest",
                None,
            )
            .expect("Ground-motion replay report"),
        );
        let _ = canvas.run_monte_carlo_fragility_assessment(&build.bim_bus.project);
        let _ = canvas.run_shm_digital_twin(&build.bim_bus.project);
        let _ = canvas.run_evacuation_lifeline_routing(&build.bim_bus.project);
        let _ = canvas.run_eigenflow_studio(&build.bim_bus.project);
        let fusion_cfg = crate::core::eigen_fusion::EigenFusionConfig::default();
        let _ = canvas.run_eigen_fusion_studio(&mut build.bim_bus, &fusion_cfg);
        let _ = canvas.run_extreme_events_audit(&build.bim_bus.project);

        let mut host = DummyHazardRibbonHost {
            theme: MacTheme::for_mode(crate::theme::ThemeMode::ProDark),
            canvas,
            build,
            ai: AiAssistantView::default(),
            members,
            projects: Vec::new(),
            db_components: Vec::new(),
            vault_projects: Vec::new(),
        };

        let ctx = egui::Context::default();
        let mut run_and_check = |tag: &str, spatial: &mut SpatialWorkspaceState| {
            assert!(
                spatial.is_active_focus_ribbon_deck(false),
                "{tag} must activate Ribbon Deck fast-path"
            );
            for (vp_w, vp_h) in [(1280.0_f32, 800.0_f32), (768.0, 900.0), (390.0, 844.0)] {
                let raw = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::Vec2::new(vp_w, vp_h),
                    )),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(raw, |_ui| {
                    let _ = spatial.render_hud_overlays_with_host(
                        &ctx,
                        &mut host,
                        None,
                        |_ui, _h| {},
                    );
                });
                out.textures_delta.clear();
                let r = spatial.dynamic_island_rect;
                assert!(
                    r.max.x <= vp_w + 1.0 && r.min.x >= -1.0,
                    "{tag} overflowed viewport {vp_w}px: {r:?}"
                );
                if vp_w >= 1200.0 {
                    assert!(
                        r.height() <= 235.0,
                        "{tag} height {} exceeded compact Ribbon Deck limit (235px)",
                        r.height()
                    );
                }
            }
        };

        // 2. Multi-Layer IFCX Visual Diff Ribbon Deck
        for layer in [IfcxDiffRibbonLayer::Root, IfcxDiffRibbonLayer::Entries] {
            let mut spatial = SpatialWorkspaceState::default();
            spatial.selected_target = Some(SmartSelectionTarget::Column(col_id));
            spatial.toggle_exclusive_drawer("ifcx_diff");
            spatial.ifcx_diff_ribbon_layer = layer.clone();
            run_and_check(&format!("IfcxDiff::{layer:?}"), &mut spatial);
        }

        // 3. District Portfolio Pareto Optimizer Ribbon Deck
        for layer in [
            PortfolioRibbonLayer::Root,
            PortfolioRibbonLayer::ParetoFrontier,
            PortfolioRibbonLayer::BuildingDecisions,
        ] {
            let mut spatial = SpatialWorkspaceState::default();
            spatial.selected_target = Some(SmartSelectionTarget::Column(col_id));
            spatial.toggle_exclusive_drawer("portfolio");
            spatial.portfolio_ribbon_layer = layer.clone();
            run_and_check(&format!("Portfolio::{layer:?}"), &mut spatial);
        }

        // 4. Ground-Motion Replay & GPU Monte Carlo Ribbon Deck
        for layer in [
            GroundMotionRibbonLayer::Root,
            GroundMotionRibbonLayer::TimeHistory,
            GroundMotionRibbonLayer::SpectrumAndFragility,
            GroundMotionRibbonLayer::GpuMonteCarlo,
        ] {
            let mut spatial = SpatialWorkspaceState::default();
            spatial.selected_target = Some(SmartSelectionTarget::Column(col_id));
            spatial.open_ground_motion_drawer();
            spatial.ground_motion_ribbon_layer = layer.clone();
            run_and_check(&format!("GroundMotion::{layer:?}"), &mut spatial);
        }

        // 5. SHM Digital Twin & ATC-20 Watchdog Ribbon Deck
        for layer in [
            ShmRibbonLayer::Root,
            ShmRibbonLayer::SensorsAndPsd,
            ShmRibbonLayer::Atc20Triage,
            ShmRibbonLayer::WatchdogStream,
        ] {
            let mut spatial = SpatialWorkspaceState::default();
            spatial.selected_target = Some(SmartSelectionTarget::Column(col_id));
            spatial.open_shm_drawer();
            spatial.shm_ribbon_layer = layer.clone();
            run_and_check(&format!("Shm::{layer:?}"), &mut spatial);
        }

        // 6. Evacuation & Emergency Lifelines Ribbon Deck
        for layer in [
            EvacuationRibbonLayer::Root,
            EvacuationRibbonLayer::NetworkMap,
            EvacuationRibbonLayer::RoutesList,
        ] {
            let mut spatial = SpatialWorkspaceState::default();
            spatial.selected_target = Some(SmartSelectionTarget::Column(col_id));
            spatial.open_evacuation_drawer();
            spatial.evacuation_ribbon_layer = layer.clone();
            run_and_check(&format!("Evacuation::{layer:?}"), &mut spatial);
        }

        // 7. EigenFlow Non-Linear & 4-Pillar Fusion Ribbon Deck
        for layer in [
            EigenFlowRibbonLayer::Root,
            EigenFlowRibbonLayer::WoodburyP1P2,
            EigenFlowRibbonLayer::PushoverAdrs,
            EigenFlowRibbonLayer::CascadeRetrofit,
            EigenFlowRibbonLayer::EigenFusion,
        ] {
            let mut spatial = SpatialWorkspaceState::default();
            spatial.selected_target = Some(SmartSelectionTarget::Column(col_id));
            spatial.open_eigenflow_drawer(0);
            spatial.eigenflow_ribbon_layer = layer.clone();
            run_and_check(&format!("EigenFlow::{layer:?}"), &mut spatial);
        }

        // 8. Extreme Events (Blast & Fire) Ribbon Deck
        for layer in [
            ExtremeEventsRibbonLayer::Root,
            ExtremeEventsRibbonLayer::BlastWave,
            ExtremeEventsRibbonLayer::StructuralFire,
        ] {
            let mut spatial = SpatialWorkspaceState::default();
            spatial.selected_target = Some(SmartSelectionTarget::Column(col_id));
            spatial.open_extreme_events_drawer(0);
            spatial.extreme_events_ribbon_layer = layer.clone();
            run_and_check(&format!("ExtremeEvents::{layer:?}"), &mut spatial);
        }
    }

    #[test]
    fn test_v0957_arch_massing_env_ribbon_decks_parity() {
        assert_eq!(ZoningRibbonLayer::Root.parent(), None);
        assert_eq!(
            ZoningRibbonLayer::LotAndSetbacks.parent(),
            Some(ZoningRibbonLayer::Root)
        );
        assert_eq!(
            ZoningRibbonLayer::SolarPathAndAudit.parent(),
            Some(ZoningRibbonLayer::Root)
        );

        assert_eq!(ProgramRibbonLayer::Root.parent(), None);
        assert_eq!(
            ProgramRibbonLayer::SpaceSchedule.parent(),
            Some(ProgramRibbonLayer::Root)
        );
        assert_eq!(
            ProgramRibbonLayer::StackingAndFilter.parent(),
            Some(ProgramRibbonLayer::Root)
        );
        assert_eq!(
            ProgramRibbonLayer::FloorPlateAndAdjacency.parent(),
            Some(ProgramRibbonLayer::Root)
        );

        assert_eq!(MassingRibbonLayer::Root.parent(), None);
        assert_eq!(
            MassingRibbonLayer::OptionsMatrix.parent(),
            Some(MassingRibbonLayer::Root)
        );
        assert_eq!(
            MassingRibbonLayer::FramingGrid.parent(),
            Some(MassingRibbonLayer::Root)
        );
        assert_eq!(
            MassingRibbonLayer::TradeOffChart.parent(),
            Some(MassingRibbonLayer::Root)
        );

        assert_eq!(DesignAgentRibbonLayer::Root.parent(), None);
        assert_eq!(
            DesignAgentRibbonLayer::BriefEditor.parent(),
            Some(DesignAgentRibbonLayer::Root)
        );
        assert_eq!(
            DesignAgentRibbonLayer::PipelineTrace.parent(),
            Some(DesignAgentRibbonLayer::Root)
        );

        assert_eq!(SolarRibbonLayer::Root.parent(), None);
        assert_eq!(
            SolarRibbonLayer::ShadingAndTuners.parent(),
            Some(SolarRibbonLayer::Root)
        );
        assert_eq!(
            SolarRibbonLayer::OrientationChart.parent(),
            Some(SolarRibbonLayer::Root)
        );

        assert_eq!(DaylightRibbonLayer::Root.parent(), None);
        assert_eq!(
            DaylightRibbonLayer::OpticalAndPlane.parent(),
            Some(DaylightRibbonLayer::Root)
        );
        assert_eq!(
            DaylightRibbonLayer::LuxGridAndRooms.parent(),
            Some(DaylightRibbonLayer::Root)
        );

        struct DummyArchEnvRibbonHost {
            theme: MacTheme,
            canvas: UniversalCanvasState,
            build: BuildView,
            ai: AiAssistantView,
            members: Vec<StructuralMember>,
            projects: Vec<crate::models::ProjectItem>,
            db_components: Vec<crate::models::DatabaseComponent>,
            vault_projects: Vec<crate::core::vault::PersonalVaultProjectEntry>,
        }

        impl SpatialIslandHost for DummyArchEnvRibbonHost {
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
                &[crate::models::ProjectItem],
                &mut Vec<crate::models::DatabaseComponent>,
                &[crate::core::vault::PersonalVaultProjectEntry],
            ) {
                (
                    &self.theme,
                    &mut self.canvas,
                    &mut self.build,
                    &mut self.ai,
                    &self.members,
                    &self.projects,
                    &mut self.db_components,
                    &self.vault_projects,
                )
            }
        }

        let mut build = BuildView::default();
        let _ = build.bim_bus.execute_natural_language("portal 2x2 @6m 2floors");
        let col_id = build.bim_bus.project.columns.first().map(|c| c.id).unwrap_or(1);

        let mut canvas = UniversalCanvasState::default();
        let _ = canvas.run_zoning_agent(&build.bim_bus.project);
        let _ = canvas.run_spatial_program(&build.bim_bus.project);
        let _ = canvas.run_massing_study(&build.bim_bus.project);
        let _ = canvas.run_design_pipeline(
            "12-story CBD mixed-use tower with podium",
            &build.bim_bus.project,
        );
        let _ = canvas.run_solar_envelope(&build.bim_bus.project);
        let _ = canvas.run_daylight_interior(&build.bim_bus.project);

        let mut host = DummyArchEnvRibbonHost {
            theme: MacTheme::for_mode(crate::theme::ThemeMode::ProDark),
            canvas,
            build,
            ai: AiAssistantView::default(),
            members: Vec::new(),
            projects: Vec::new(),
            db_components: Vec::new(),
            vault_projects: Vec::new(),
        };

        let ctx = egui::Context::default();
        let mut run_and_check = |tag: &str, spatial: &mut SpatialWorkspaceState| {
            assert!(
                spatial.is_active_focus_ribbon_deck(false),
                "{tag} must activate Ribbon Deck fast-path"
            );
            for (vp_w, vp_h) in [(1280.0_f32, 800.0_f32), (768.0, 900.0), (390.0, 844.0)] {
                let raw = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::Vec2::new(vp_w, vp_h),
                    )),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(raw, |_ui| {
                    let _ = spatial.render_hud_overlays_with_host(
                        &ctx,
                        &mut host,
                        None,
                        |_ui, _h| {},
                    );
                });
                out.textures_delta.clear();
                let r = spatial.dynamic_island_rect;
                assert!(
                    r.max.x <= vp_w + 1.0 && r.min.x >= -1.0,
                    "{tag} overflowed viewport {vp_w}px: {r:?}"
                );
                if vp_w >= 1200.0 {
                    assert!(
                        r.height() <= 235.0,
                        "{tag} height {} exceeded compact Ribbon Deck limit (235px)",
                        r.height()
                    );
                }
            }
        };

        // Verify Tab-1 sub-layer mappings for the 5 tabbed studios
        {
            let mut s = SpatialWorkspaceState::default();
            s.open_zoning_drawer(1);
            assert_eq!(s.zoning_ribbon_layer, ZoningRibbonLayer::SolarPathAndAudit);
            s.open_program_drawer(1);
            assert_eq!(s.program_ribbon_layer, ProgramRibbonLayer::FloorPlateAndAdjacency);
            s.open_massing_drawer(1);
            assert_eq!(s.massing_ribbon_layer, MassingRibbonLayer::FramingGrid);
            s.open_solar_drawer(1);
            assert_eq!(s.solar_ribbon_layer, SolarRibbonLayer::OrientationChart);
            s.open_daylight_drawer(1);
            assert_eq!(s.daylight_ribbon_layer, DaylightRibbonLayer::LuxGridAndRooms);
        }

        // 1. Site Zoning & 3D Envelope Ribbon Deck
        for layer in [
            ZoningRibbonLayer::Root,
            ZoningRibbonLayer::LotAndSetbacks,
            ZoningRibbonLayer::SolarPathAndAudit,
        ] {
            let mut spatial = SpatialWorkspaceState::default();
            spatial.selected_target = Some(SmartSelectionTarget::Column(col_id));
            spatial.open_zoning_drawer(0);
            spatial.zoning_ribbon_layer = layer.clone();
            run_and_check(&format!("Zoning::{layer:?}"), &mut spatial);
        }

        // 2. Spatial Program & 3D Stack/Pack Ribbon Deck
        for layer in [
            ProgramRibbonLayer::Root,
            ProgramRibbonLayer::SpaceSchedule,
            ProgramRibbonLayer::StackingAndFilter,
            ProgramRibbonLayer::FloorPlateAndAdjacency,
        ] {
            let mut spatial = SpatialWorkspaceState::default();
            spatial.selected_target = Some(SmartSelectionTarget::Column(col_id));
            spatial.open_program_drawer(0);
            spatial.program_ribbon_layer = layer.clone();
            run_and_check(&format!("Program::{layer:?}"), &mut spatial);
        }

        // 3. Multi-Option Massing Explorer Ribbon Deck
        for layer in [
            MassingRibbonLayer::Root,
            MassingRibbonLayer::OptionsMatrix,
            MassingRibbonLayer::FramingGrid,
            MassingRibbonLayer::TradeOffChart,
        ] {
            let mut spatial = SpatialWorkspaceState::default();
            spatial.selected_target = Some(SmartSelectionTarget::Column(col_id));
            spatial.open_massing_drawer(0);
            spatial.massing_ribbon_layer = layer.clone();
            run_and_check(&format!("Massing::{layer:?}"), &mut spatial);
        }

        // 4. AI Building Design Agent Ribbon Deck
        for layer in [
            DesignAgentRibbonLayer::Root,
            DesignAgentRibbonLayer::BriefEditor,
            DesignAgentRibbonLayer::PipelineTrace,
        ] {
            let mut spatial = SpatialWorkspaceState::default();
            spatial.selected_target = Some(SmartSelectionTarget::Column(col_id));
            spatial.open_design_agent_drawer();
            spatial.design_agent_ribbon_layer = layer.clone();
            run_and_check(&format!("DesignAgent::{layer:?}"), &mut spatial);
        }

        // 5. Solar Irradiation & SNI 6389 OTTV Ribbon Deck
        for layer in [
            SolarRibbonLayer::Root,
            SolarRibbonLayer::ShadingAndTuners,
            SolarRibbonLayer::OrientationChart,
        ] {
            let mut spatial = SpatialWorkspaceState::default();
            spatial.selected_target = Some(SmartSelectionTarget::Column(col_id));
            spatial.open_solar_drawer(0);
            spatial.solar_ribbon_layer = layer.clone();
            run_and_check(&format!("Solar::{layer:?}"), &mut spatial);
        }

        // 6. Interior Daylight, Glare & Finishes Ribbon Deck
        for layer in [
            DaylightRibbonLayer::Root,
            DaylightRibbonLayer::OpticalAndPlane,
            DaylightRibbonLayer::LuxGridAndRooms,
        ] {
            let mut spatial = SpatialWorkspaceState::default();
            spatial.selected_target = Some(SmartSelectionTarget::Column(col_id));
            spatial.open_daylight_drawer(0);
            spatial.daylight_ribbon_layer = layer.clone();
            run_and_check(&format!("Daylight::{layer:?}"), &mut spatial);
        }
    }

    #[test]
    fn test_v0958_mep_urban_construction_collab_ribbon_decks_parity() {
        assert_eq!(MepRibbonLayer::Root.parent(), None);
        assert_eq!(MepRibbonLayer::DesignParams.parent(), Some(MepRibbonLayer::Root));
        assert_eq!(MepRibbonLayer::FireAndRisers.parent(), Some(MepRibbonLayer::Root));

        assert_eq!(ClashRibbonLayer::Root.parent(), None);
        assert_eq!(
            ClashRibbonLayer::RulesAndTolerance.parent(),
            Some(ClashRibbonLayer::Root)
        );
        assert_eq!(ClashRibbonLayer::BcfIssueLedger.parent(), Some(ClashRibbonLayer::Root));

        assert_eq!(UtilitiesRibbonLayer::Root.parent(), None);
        assert_eq!(
            UtilitiesRibbonLayer::CapacitiesAndLayers.parent(),
            Some(UtilitiesRibbonLayer::Root)
        );
        assert_eq!(
            UtilitiesRibbonLayer::PipesAndPlants.parent(),
            Some(UtilitiesRibbonLayer::Root)
        );

        assert_eq!(CityHubRibbonLayer::Root.parent(), None);
        assert_eq!(
            CityHubRibbonLayer::PromoteParcels.parent(),
            Some(CityHubRibbonLayer::Root)
        );
        assert_eq!(
            CityHubRibbonLayer::Intersections.parent(),
            Some(CityHubRibbonLayer::Root)
        );
        assert_eq!(
            CityHubRibbonLayer::RealWorldEarth.parent(),
            Some(CityHubRibbonLayer::Root)
        );

        assert_eq!(ConstructionLcaRibbonLayer::Root.parent(), None);
        assert_eq!(
            ConstructionLcaRibbonLayer::SequenceAndCrews.parent(),
            Some(ConstructionLcaRibbonLayer::Root)
        );
        assert_eq!(
            ConstructionLcaRibbonLayer::CarbonLcaAndQto.parent(),
            Some(ConstructionLcaRibbonLayer::Root)
        );

        assert_eq!(FieldQaqcRibbonLayer::Root.parent(), None);
        assert_eq!(
            FieldQaqcRibbonLayer::CutPatternsAndBbs.parent(),
            Some(FieldQaqcRibbonLayer::Root)
        );
        assert_eq!(
            FieldQaqcRibbonLayer::WaypointsAndItp.parent(),
            Some(FieldQaqcRibbonLayer::Root)
        );

        assert_eq!(CollabRibbonLayer::Root.parent(), None);
        assert_eq!(
            CollabRibbonLayer::PeerRelayAndMerge.parent(),
            Some(CollabRibbonLayer::Root)
        );
        assert_eq!(
            CollabRibbonLayer::DistrictRiskField.parent(),
            Some(CollabRibbonLayer::Root)
        );
        assert_eq!(
            CollabRibbonLayer::TradeStudyAndPermit.parent(),
            Some(CollabRibbonLayer::Root)
        );

        struct DummyInfraOpsRibbonHost {
            theme: MacTheme,
            canvas: UniversalCanvasState,
            build: BuildView,
            ai: AiAssistantView,
            members: Vec<StructuralMember>,
            projects: Vec<crate::models::ProjectItem>,
            db_components: Vec<crate::models::DatabaseComponent>,
            vault_projects: Vec<crate::core::vault::PersonalVaultProjectEntry>,
        }

        impl SpatialIslandHost for DummyInfraOpsRibbonHost {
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
                &[crate::models::ProjectItem],
                &mut Vec<crate::models::DatabaseComponent>,
                &[crate::core::vault::PersonalVaultProjectEntry],
            ) {
                (
                    &self.theme,
                    &mut self.canvas,
                    &mut self.build,
                    &mut self.ai,
                    &self.members,
                    &self.projects,
                    &mut self.db_components,
                    &self.vault_projects,
                )
            }
        }

        let mut build = BuildView::default();
        let _ = build.bim_bus.execute_natural_language("portal 2x2 @6m 2floors");
        let col_id = build.bim_bus.project.columns.first().map(|c| c.id).unwrap_or(1);
        let members = Vec::new();

        let mut canvas = UniversalCanvasState::default();
        canvas.synthesize_demo_coastal_highway();
        canvas.auto_populate_road_parcels();
        let _ = canvas.run_mep_systems(&build.bim_bus.project);
        let _ = canvas.run_clash_guardrail(&build.bim_bus.project);
        let _ = canvas.run_urban_utilities(&build.bim_bus.project);
        let _ = canvas.run_road_intersections();
        let _ = canvas.run_construction_lca_studio(&build.bim_bus.project);
        let _ = canvas.run_field_fabrication_audit(&build.bim_bus.project);
        let _ = canvas.create_signed_ifcx_checkpoint(&build.bim_bus.project, &members, "Initial");
        let _ = canvas.run_peer_three_way_ifcx_merge(&build.bim_bus.project, &members);
        let _ = canvas.refresh_district_risk_field(&build.bim_bus.project, &members);
        let _ = canvas.run_trade_study_analysis(&build.bim_bus.project, &members);
        let _ = canvas.refresh_permit_compliance(&build.bim_bus.project, &members);

        let mut host = DummyInfraOpsRibbonHost {
            theme: MacTheme::for_mode(crate::theme::ThemeMode::ProDark),
            canvas,
            build,
            ai: AiAssistantView::default(),
            members,
            projects: Vec::new(),
            db_components: Vec::new(),
            vault_projects: Vec::new(),
        };

        let ctx = egui::Context::default();
        let mut run_and_check = |tag: &str, spatial: &mut SpatialWorkspaceState| {
            assert!(
                spatial.is_active_focus_ribbon_deck(false),
                "{tag} must activate Ribbon Deck fast-path"
            );
            for (vp_w, vp_h) in [(1280.0_f32, 800.0_f32), (768.0, 900.0), (390.0, 844.0)] {
                let raw = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::Vec2::new(vp_w, vp_h),
                    )),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(raw, |_ui| {
                    let _ = spatial.render_hud_overlays_with_host(
                        &ctx,
                        &mut host,
                        None,
                        |_ui, _h| {},
                    );
                });
                out.textures_delta.clear();
                let r = spatial.dynamic_island_rect;
                assert!(
                    r.max.x <= vp_w + 1.0 && r.min.x >= -1.0,
                    "{tag} overflowed viewport {vp_w}px: {r:?}"
                );
                if vp_w >= 1200.0 {
                    assert!(
                        r.height() <= 235.0,
                        "{tag} height {} exceeded compact Ribbon Deck limit (235px)",
                        r.height()
                    );
                }
            }
        };

        // Verify Tab-1 / Tab-2 sub-layer mappings
        {
            let mut s = SpatialWorkspaceState::default();
            s.open_mep_drawer(1);
            assert_eq!(s.mep_ribbon_layer, MepRibbonLayer::FireAndRisers);
            s.open_clash_drawer(1);
            assert_eq!(s.clash_ribbon_layer, ClashRibbonLayer::BcfIssueLedger);
            s.open_utilities_drawer(1);
            assert_eq!(s.utilities_ribbon_layer, UtilitiesRibbonLayer::PipesAndPlants);
            s.open_city_hub_drawer(1);
            assert_eq!(s.city_hub_ribbon_layer, CityHubRibbonLayer::Intersections);
            s.open_city_hub_drawer(2);
            assert_eq!(s.city_hub_ribbon_layer, CityHubRibbonLayer::RealWorldEarth);
            s.open_construction_lca_drawer(1);
            assert_eq!(
                s.construction_lca_ribbon_layer,
                ConstructionLcaRibbonLayer::CarbonLcaAndQto
            );
            s.open_field_qaqc_drawer(1);
            assert_eq!(s.field_qaqc_ribbon_layer, FieldQaqcRibbonLayer::WaypointsAndItp);
            s.open_collab_drawer(1);
            assert_eq!(s.collab_ribbon_layer, CollabRibbonLayer::DistrictRiskField);
            s.open_collab_drawer(2);
            assert_eq!(s.collab_ribbon_layer, CollabRibbonLayer::TradeStudyAndPermit);
        }

        // 1. Building MEP Systems Ribbon Deck
        for layer in [
            MepRibbonLayer::Root,
            MepRibbonLayer::DesignParams,
            MepRibbonLayer::FireAndRisers,
        ] {
            let mut spatial = SpatialWorkspaceState::default();
            spatial.selected_target = Some(SmartSelectionTarget::Column(col_id));
            spatial.open_mep_drawer(0);
            spatial.mep_ribbon_layer = layer.clone();
            run_and_check(&format!("Mep::{layer:?}"), &mut spatial);
        }

        // 2. 3D Clash & BCF 2.1 Guardrail Ribbon Deck
        for layer in [
            ClashRibbonLayer::Root,
            ClashRibbonLayer::RulesAndTolerance,
            ClashRibbonLayer::BcfIssueLedger,
        ] {
            let mut spatial = SpatialWorkspaceState::default();
            spatial.selected_target = Some(SmartSelectionTarget::Column(col_id));
            spatial.open_clash_drawer(0);
            spatial.clash_ribbon_layer = layer.clone();
            run_and_check(&format!("Clash::{layer:?}"), &mut spatial);
        }

        // 3. Subsurface Urban Utilities & X-Ray Ribbon Deck
        for layer in [
            UtilitiesRibbonLayer::Root,
            UtilitiesRibbonLayer::CapacitiesAndLayers,
            UtilitiesRibbonLayer::PipesAndPlants,
        ] {
            let mut spatial = SpatialWorkspaceState::default();
            spatial.selected_target = Some(SmartSelectionTarget::Column(col_id));
            spatial.open_utilities_drawer(0);
            spatial.utilities_ribbon_layer = layer.clone();
            run_and_check(&format!("Utilities::{layer:?}"), &mut spatial);
        }

        // 4. City-to-BIM Hub & Smart Intersections Ribbon Deck
        for layer in [
            CityHubRibbonLayer::Root,
            CityHubRibbonLayer::PromoteParcels,
            CityHubRibbonLayer::Intersections,
            CityHubRibbonLayer::RealWorldEarth,
        ] {
            let mut spatial = SpatialWorkspaceState::default();
            spatial.selected_target = Some(SmartSelectionTarget::Column(col_id));
            spatial.open_city_hub_drawer(0);
            spatial.city_hub_ribbon_layer = layer.clone();
            run_and_check(&format!("CityHub::{layer:?}"), &mut spatial);
        }

        // 5. 4D/5D/6D Construction Sequence & Carbon LCA Ribbon Deck
        for layer in [
            ConstructionLcaRibbonLayer::Root,
            ConstructionLcaRibbonLayer::SequenceAndCrews,
            ConstructionLcaRibbonLayer::CarbonLcaAndQto,
        ] {
            let mut spatial = SpatialWorkspaceState::default();
            spatial.selected_target = Some(SmartSelectionTarget::Column(col_id));
            spatial.open_construction_lca_drawer(0);
            spatial.construction_lca_ribbon_layer = layer.clone();
            run_and_check(&format!("ConstructionLca::{layer:?}"), &mut spatial);
        }

        // 6. Field QA/QC & Rebar BBS Ribbon Deck
        for layer in [
            FieldQaqcRibbonLayer::Root,
            FieldQaqcRibbonLayer::CutPatternsAndBbs,
            FieldQaqcRibbonLayer::WaypointsAndItp,
        ] {
            let mut spatial = SpatialWorkspaceState::default();
            spatial.selected_target = Some(SmartSelectionTarget::Column(col_id));
            spatial.open_field_qaqc_drawer(0);
            spatial.field_qaqc_ribbon_layer = layer.clone();
            run_and_check(&format!("FieldQaqc::{layer:?}"), &mut spatial);
        }

        // 7. IFCX Governance, District Risk Field & Permit Compliance Ribbon Deck
        for layer in [
            CollabRibbonLayer::Root,
            CollabRibbonLayer::PeerRelayAndMerge,
            CollabRibbonLayer::DistrictRiskField,
            CollabRibbonLayer::TradeStudyAndPermit,
        ] {
            let mut spatial = SpatialWorkspaceState::default();
            spatial.selected_target = Some(SmartSelectionTarget::Column(col_id));
            spatial.open_collab_drawer(0);
            spatial.collab_ribbon_layer = layer.clone();
            run_and_check(&format!("Collab::{layer:?}"), &mut spatial);
        }
    }

    #[test]
    fn test_v0959_all_studios_esc_unwind_slash_isolation_and_mobile_ux() {
        struct DummyCleanupHost {
            theme: MacTheme,
            canvas: UniversalCanvasState,
            build: BuildView,
            ai: AiAssistantView,
            members: Vec<StructuralMember>,
            projects: Vec<crate::models::ProjectItem>,
            db_components: Vec<crate::models::DatabaseComponent>,
            vault_projects: Vec<crate::core::vault::PersonalVaultProjectEntry>,
        }

        impl SpatialIslandHost for DummyCleanupHost {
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
                &[crate::models::ProjectItem],
                &mut Vec<crate::models::DatabaseComponent>,
                &[crate::core::vault::PersonalVaultProjectEntry],
            ) {
                (
                    &self.theme,
                    &mut self.canvas,
                    &mut self.build,
                    &mut self.ai,
                    &self.members,
                    &self.projects,
                    &mut self.db_components,
                    &self.vault_projects,
                )
            }
        }

        let mut build = BuildView::default();
        let _ = build.bim_bus.execute_natural_language("portal 2x2 @6m 2floors");
        let col_id = build.bim_bus.project.columns.first().map(|c| c.id).unwrap_or(1);

        let mut host = DummyCleanupHost {
            theme: MacTheme::for_mode(crate::theme::ThemeMode::ProDark),
            canvas: UniversalCanvasState::default(),
            build,
            ai: AiAssistantView::default(),
            members: Vec::new(),
            projects: Vec::new(),
            db_components: Vec::new(),
            vault_projects: Vec::new(),
        };

        // 1. Focus-Layer & Slash Precedence alignment (studio never shadowed by selected_target; slash wins all)
        let mut spatial = SpatialWorkspaceState::default();
        spatial.selected_target = Some(SmartSelectionTarget::Column(col_id));
        spatial.open_mep_drawer(0);
        assert_eq!(
            spatial.active_focus_layer_info(false),
            Some(("Building MEP Systems Studio", AppIcon::Wrench))
        );
        assert!(spatial.is_active_focus_ribbon_deck(false));
        assert_eq!(
            spatial.active_focus_layer_info(true),
            Some(("Slash Commands", AppIcon::Search))
        );
        assert!(!spatial.is_active_focus_ribbon_deck(true));

        spatial.open_zoning_drawer(0);
        assert_eq!(
            spatial.active_focus_layer_info(false),
            Some(("Site Zoning & Envelope", AppIcon::Compass))
        );
        spatial.open_collab_drawer(0);
        assert_eq!(
            spatial.active_focus_layer_info(false),
            Some(("Collab & Risk Governance", AppIcon::Layers))
        );

        // 2. Multi-step Key::Escape unwind across Studio Layer 3 -> Layer 2 -> Layer 1, Slash & AI Chat
        let ctx = egui::Context::default();
        let esc_event = || egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        let mut step_frame = |sp: &mut SpatialWorkspaceState, with_esc: bool, vp_w: f32, vp_h: f32| {
            let mut raw = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::Vec2::new(vp_w, vp_h),
                )),
                ..Default::default()
            };
            if with_esc {
                raw.events.push(esc_event());
            }
            let mut out = ctx.run_ui(raw, |_ui| {
                let _ = sp.render_hud_overlays_with_host(&ctx, &mut host, None, |_ui, _h| {});
            });
            out.textures_delta.clear();
        };

        let mut esc_spatial = SpatialWorkspaceState::default();
        esc_spatial.open_mep_drawer(1);
        assert!(esc_spatial.mep_drawer_open);
        assert_eq!(esc_spatial.mep_ribbon_layer, MepRibbonLayer::FireAndRisers);

        step_frame(&mut esc_spatial, true, 1280.0, 800.0);
        assert!(esc_spatial.mep_drawer_open, "1st Esc should unwind Layer 3 -> Layer 2");
        assert_eq!(esc_spatial.mep_ribbon_layer, MepRibbonLayer::Root);

        step_frame(&mut esc_spatial, true, 1280.0, 800.0);
        assert!(!esc_spatial.mep_drawer_open, "2nd Esc should close Layer 2 -> Layer 1 Ribbon");
        assert_eq!(esc_spatial.mep_ribbon_layer, MepRibbonLayer::Root);

        esc_spatial.command_input = "/mep".to_string();
        step_frame(&mut esc_spatial, true, 1280.0, 800.0);
        assert!(esc_spatial.command_input.is_empty(), "Esc must clear Slash Commands input");
        assert_eq!(esc_spatial.active_focus_layer_info(false), None);

        esc_spatial.command_bar_expanded = true;
        step_frame(&mut esc_spatial, true, 1280.0, 800.0);
        assert!(!esc_spatial.command_bar_expanded, "Esc must close AI Chat Drawer");

        // 3. Slash isolation & Mobile/Tablet/Desktop zero overflow without stacked legacy drawers
        let mut slash_spatial = SpatialWorkspaceState::default();
        slash_spatial.project_browser_drawer_open = true;
        slash_spatial.selected_target = Some(SmartSelectionTarget::Column(col_id));
        slash_spatial.command_input = "/zoning".to_string();
        for (vp_w, vp_h) in [(1280.0_f32, 800.0_f32), (768.0, 900.0), (390.0, 844.0)] {
            step_frame(&mut slash_spatial, false, vp_w, vp_h);
            let r = slash_spatial.dynamic_island_rect;
            assert!(
                r.max.x <= vp_w + 1.0 && r.min.x >= -1.0,
                "Slash isolation overflowed {vp_w}px: {r:?}"
            );
            if vp_w >= 1200.0 {
                assert!(
                    r.height() <= 360.0,
                    "Slash height {} exceeded isolated palette bounds (no stacked legacy drawers)",
                    r.height()
                );
            }
        }
    }

    #[test]
    fn test_v0960_milestone_release_version_bump_and_capabilities() {
        assert_eq!(env!("CARGO_PKG_VERSION"), "1.0.6");
        let index_html = include_str!("../../../index.html");
        assert!(index_html.contains("v1.0.6"));
        assert!(include_str!("../../../sw.js").contains("eigengraph-pwa-v1.0.6-cf1"));
        assert!(crate::views::settings::ENGINEERING_MATH_CATALOG
            .iter()
            .any(|s| s.category_badge == "v0.9.6 Release" && s.title.contains("25 Engineering Studios")));
        assert!(include_str!("../../../README.md").contains("v1.0.6"));
        let ifcx_earth = include_str!("../../../docs/CHANGELOG.md");
        assert!(ifcx_earth.contains("v1.0.6"));
        assert!(ifcx_earth.contains("Phase 96"));
    }

    #[test]
    fn test_v0970_milestone_release_version_bump_and_capabilities() {
        assert_eq!(env!("CARGO_PKG_VERSION"), "1.0.6");
        assert!(include_str!("../../../index.html").contains("v1.0.6"));
        assert!(include_str!("../../../sw.js").contains("eigengraph-pwa-v1.0.6-cf1"));
        assert!(crate::views::settings::ENGINEERING_MATH_CATALOG
            .iter()
            .any(|s| s.category_badge == "v0.9.7 Release"
                && s.title.contains("Dead-Code Retirement")));
        assert!(include_str!("../../../README.md").contains("v1.0.6"));
        assert!(include_str!("../../../docs/USER_GUIDE.md").contains("EigenGraph User Guide"));
        assert!(include_str!("../../../docs/UI_ARCHITECTURE.md").contains("All 31 Engineering Studio Ribbon Decks"));
        let ifcx_earth = include_str!("../../../docs/CHANGELOG.md");
        assert!(ifcx_earth.contains("v1.0.6"));
        assert!(ifcx_earth.contains("Phase 97"));
    }

    #[test]
    fn test_v0980_milestone_release_version_bump_and_capabilities() {
        assert_eq!(env!("CARGO_PKG_VERSION"), "1.0.6");
        assert!(include_str!("../../../index.html").contains("v1.0.6"));
        assert!(include_str!("../../../sw.js").contains("eigengraph-pwa-v1.0.6-cf1"));
        assert!(crate::views::settings::ENGINEERING_MATH_CATALOG
            .iter()
            .any(|s| s.category_badge == "v0.9.8 Release"
                && s.title.contains("CSR Sparse FEM")));
        assert!(include_str!("../../../README.md").contains("v1.0.6"));
        assert!(SLASH_COMMANDS.iter().any(|s| s.cmd == "/solver-bench"));
        let ifcx_earth = include_str!("../../../docs/CHANGELOG.md");
        assert!(ifcx_earth.contains("v1.0.6"));
        assert!(ifcx_earth.contains("Phase 98"));
    }

    #[test]
    fn test_v0990_milestone_release_version_bump_and_capabilities() {
        assert_eq!(env!("CARGO_PKG_VERSION"), "1.0.6");
        assert!(include_str!("../../../index.html").contains("v1.0.6"));
        assert!(include_str!("../../../sw.js").contains("eigengraph-pwa-v1.0.6-cf1"));
        assert!(crate::views::settings::ENGINEERING_MATH_CATALOG
            .iter()
            .any(|s| s.category_badge == "v0.9.9 Release"
                && s.title.contains("Auto DED 2D")));
        assert!(include_str!("../../../README.md").contains("v1.0.6"));
        assert!(SLASH_COMMANDS.iter().any(|s| s.cmd == "/ded"));
        assert!(SLASH_COMMANDS.iter().any(|s| s.cmd == "/vv-cert"));
        let ifcx_earth = include_str!("../../../docs/CHANGELOG.md");
        assert!(ifcx_earth.contains("v1.0.6"));
        assert!(ifcx_earth.contains("Phase 99"));
    }

    #[test]
    fn test_v1000_milestone_release_version_bump_and_capabilities() {
        assert_eq!(env!("CARGO_PKG_VERSION"), "1.0.6");
        assert!(include_str!("../../../index.html").contains("v1.0.6"));
        assert!(include_str!("../../../sw.js").contains("eigengraph-pwa-v1.0.6-cf1"));
        assert!(crate::views::settings::ENGINEERING_MATH_CATALOG
            .iter()
            .any(|s| s.category_badge == "v1.0.0 Release"
                && s.title.contains("Fluid BIM Stage 1")));
        assert!(include_str!("../../../README.md").contains("v1.0.6"));
        let ifcx_earth = include_str!("../../../docs/CHANGELOG.md");
        assert!(ifcx_earth.contains("v1.0.6"));
        assert!(ifcx_earth.contains("Phase 100"));
        assert!(ifcx_earth.contains("Fluid BIM"));
    }

    #[test]
    fn test_v1010_milestone_release_version_bump_and_capabilities() {
        assert_eq!(env!("CARGO_PKG_VERSION"), "1.0.6");
        assert!(include_str!("../../../index.html").contains("v1.0.6"));
        assert!(include_str!("../../../sw.js").contains("eigengraph-pwa-v1.0.6-cf1"));
        assert!(crate::views::settings::ENGINEERING_MATH_CATALOG
            .iter()
            .any(|s| s.category_badge == "v1.0.1 Release"
                && s.title.contains("Fluid BIM Stage 2")));
        assert!(include_str!("../../../README.md").contains("v1.0.6"));
        let ifcx_earth = include_str!("../../../docs/CHANGELOG.md");
        assert!(ifcx_earth.contains("v1.0.6"));
        assert!(ifcx_earth.contains("Phase 101"));
    }

    #[test]
    fn test_v1020_milestone_release_version_bump_and_capabilities() {
        assert_eq!(env!("CARGO_PKG_VERSION"), "1.0.6");
        assert!(include_str!("../../../index.html").contains("v1.0.6"));
        assert!(include_str!("../../../sw.js").contains("eigengraph-pwa-v1.0.6-cf1"));
        assert!(crate::views::settings::ENGINEERING_MATH_CATALOG
            .iter()
            .any(|s| s.category_badge == "v1.0.2 Release"
                && s.title.contains("Fluid BIM Stage 3")));
        assert!(include_str!("../../../README.md").contains("v1.0.6"));
        let ifcx_earth = include_str!("../../../docs/CHANGELOG.md");
        assert!(ifcx_earth.contains("v1.0.6"));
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
        let html = include_str!("../../../index.html");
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
        assert_eq!(env!("CARGO_PKG_VERSION"), "1.0.6");
        assert!(include_str!("../../../index.html").contains("v1.0.6"));
        assert!(include_str!("../../../sw.js").contains("eigengraph-pwa-v1.0.6-cf1"));
        assert!(crate::views::settings::ENGINEERING_MATH_CATALOG
            .iter()
            .any(|s| s.category_badge == "v1.0.3 Release"
                && s.title.contains("A3 Previewer")));
        assert!(include_str!("../../../README.md").contains("v1.0.6"));
        let ifcx_earth = include_str!("../../../docs/CHANGELOG.md");
        assert!(ifcx_earth.contains("v1.0.6"));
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
        let ribbon_src = include_str!("ribbon_ui.rs");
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
            ("launchpad_ui.rs", include_str!("launchpad_ui.rs")),
            ("sheet_preview_ui.rs", include_str!("sheet_preview_ui.rs")),
            ("ribbon_ui.rs", include_str!("ribbon_ui.rs")),
        ] {
            assert!(
                !src.contains("egui::Area::new"),
                "{name} must not render a detached egui::Area pop-up"
            );
        }
        assert!(
            !include_str!("launchpad_ui.rs").contains("eigengraph_crash_recovery_banner")
        );
        assert!(
            !include_str!("sheet_preview_ui.rs").contains("eigengraph_a3_sheet_previewer")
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
        let llms = include_str!("../../../llms.txt");
        let caps_raw = include_str!("../../../api/capabilities.json");
        let robots = include_str!("../../../robots.txt");
        let sitemap = include_str!("../../../sitemap.xml");
        let html = include_str!("../../../index.html");
        let schema_rs = include_str!("../../core/agent_tools/schema.rs");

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

        // Exact 42 AI tool parity against src/core/agent_tools/schema.rs
        let tools: Vec<&str> = caps["ai_agent"]["tools"]
            .as_array()
            .expect("ai_agent.tools array")
            .iter()
            .map(|v| v.as_str().expect("tool string"))
            .collect();
        assert_eq!(tools.len(), 42);
        assert_eq!(caps["ai_agent"]["tool_count"].as_u64(), Some(42));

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
        assert_eq!(schema_tool_count, 42, "Expected 42 tools in schema.rs");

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
        assert_eq!(env!("CARGO_PKG_VERSION"), "1.0.6");
        assert!(include_str!("../../../sw.js").contains("eigengraph-pwa-v1.0.6-cf1"));
        assert!(include_str!("../../../index.html").contains("v1.0.6"));
        assert!(include_str!("../../../index.html").contains("href=\"_headers\""));
        assert!(include_str!("../../../README.md").contains("v1.0.6"));
        assert!(include_str!("../../../llms.txt").contains("v1.0.6"));
        let caps: serde_json::Value =
            serde_json::from_str(include_str!("../../../api/capabilities.json"))
                .expect("valid capabilities.json");
        assert_eq!(caps["version"].as_str(), Some("1.0.6"));
        assert_eq!(caps["architecture"]["hybrid_real_earth_tiles"].as_bool(), Some(true));
        assert!(include_str!("../../../docs/CHANGELOG.md").contains("[v1.0.5]"));
        assert!(include_str!("../../../docs/CHANGELOG.md").contains("Phase 105"));
        let wrangler = include_str!("../../../wrangler.jsonc");
        assert!(wrangler.contains("\"traces\""));
        assert!(wrangler.contains("\"html_handling\""));
        let headers = include_str!("../../../_headers");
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
        assert!(include_str!("../../../README.md").contains("assets/eigengraph-logo.png"));
        assert_eq!(
            png_size(include_bytes!("../../../assets/eigengraph-logo.png")),
            (1024, 571)
        );
        assert_eq!(png_size(include_bytes!("../../../assets/logo.png")), (1024, 571));
        assert_eq!(
            png_size(include_bytes!("../../../assets/eigengate-logo.png")),
            (1024, 571)
        );
        assert_eq!(
            png_size(include_bytes!("../../../assets/eigenflow-logo.png")),
            (1024, 571)
        );

        // 3. Icon-only WorkspaceProfile switcher (no "CORE" text pill in Row A)
        let icons: std::collections::HashSet<_> =
            WorkspaceProfile::ALL.iter().map(|p| p.icon()).collect();
        assert_eq!(icons.len(), 4);
        assert!(!include_str!("ribbon_ui.rs").contains("self.workspace_profile.short_badge()"));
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
        let html = include_str!("../../../index.html");
        for tok in [
            "v1.0.6",
            "ICON_GRAPH_NODES",
            "ICON_GRAPH_EDGES",
            "artFront",
            "artHind",
            "#F48120",
            "#FAAD3F",
            "#404041",
            "EigenThink 4B Local AI",
            "42 deterministic solvers",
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
        let lp_src = include_str!("launchpad_ui.rs");
        let app_src = include_str!("../../app.rs");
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

        // 2. 42-tool parity across Rust registry, capabilities.json, llms.txt, and ml/eigenthink
        let names = registered_tool_names();
        assert_eq!(names.len(), 42);
        let caps: serde_json::Value =
            serde_json::from_str(include_str!("../../../api/capabilities.json"))
                .expect("valid capabilities.json");
        assert_eq!(caps["metrics"]["ai_tool_count"], 42);
        assert_eq!(caps["ai_agent"]["tool_count"], 42);
        assert_eq!(caps["metrics"]["sheet_count"], 32);
        let llms = include_str!("../../../llms.txt");
        assert!(llms.contains("42 Deterministic Rust AI Tools"));
        assert!(llms.contains("S-123"));
        let gen_py = include_str!("../../../ml/eigenthink/generate_dataset.py");
        let eval_py = include_str!("../../../ml/eigenthink/eval_eigenthink.py");
        assert!(eval_py.contains("len(REGISTERED_TOOLS) == 42"));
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
        assert_eq!(env!("CARGO_PKG_VERSION"), "1.0.6");
        let index_html = include_str!("../../../index.html");
        assert!(index_html.contains("v1.0.6"));
        assert!(index_html.contains("\"softwareVersion\": \"1.0.6\""));
        assert!(index_html.contains("42 deterministic solvers"));
        assert!(index_html.contains("S-100 to S-123"));
        for forbidden in ["#ff2414", "#d9143f", "#511260", "#c084fc", "huggingface.co"] {
            assert!(!index_html.contains(forbidden), "index.html must not contain {forbidden}");
        }
        assert!(include_str!("../../../sw.js").contains("eigengraph-pwa-v1.0.6-cf1"));
        assert!(include_str!("../../../README.md").contains("v1.0.6"));
        assert!(include_str!("../../../llms.txt").contains("v1.0.6"));
        assert!(include_str!("../../../docs/README.md").contains("v1.0.6"));
        let changelog = include_str!("../../../docs/CHANGELOG.md");
        assert!(changelog.contains("[v1.0.6]"));
        assert!(changelog.contains("Phase 106"));

        let caps: serde_json::Value =
            serde_json::from_str(include_str!("../../../api/capabilities.json"))
                .expect("valid api/capabilities.json");
        assert_eq!(caps["version"].as_str(), Some("1.0.6"));
        assert_eq!(caps["metrics"]["engineering_milestones"], 36);
        assert_eq!(caps["metrics"]["ai_tool_count"], 42);
        assert_eq!(caps["metrics"]["sheet_count"], 32);

        assert_eq!(crate::views::settings::ENGINEERING_MATH_CATALOG.len(), 36);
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
        let html = include_str!("../../../index.html");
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
