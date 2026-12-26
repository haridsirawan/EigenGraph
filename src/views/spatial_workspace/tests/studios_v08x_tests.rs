use super::*;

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
        let ribbon_src = include_str!("../ribbon_ui.rs");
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
        let ribbon_src = include_str!("../ribbon_ui.rs");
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

