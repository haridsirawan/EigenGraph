use super::*;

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
        assert_eq!(names.len(), 46);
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
        assert_eq!(decls[0]["functionDeclarations"].as_array().unwrap().len(), 46);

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
        assert_eq!(names.len(), 46);
        assert!(names.contains(&"run_eigen_fusion_loop"));
        let decls = gemini_function_declarations();
        assert_eq!(decls[0]["functionDeclarations"].as_array().unwrap().len(), 46);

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
        assert_eq!(names.len(), 46);
        assert!(names.contains(&"design_detailed_building"));
        let decls = gemini_function_declarations();
        assert_eq!(decls[0]["functionDeclarations"].as_array().unwrap().len(), 46);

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
        assert_eq!(env!("CARGO_PKG_VERSION"), "1.0.7");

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
        let mark_bytes = include_bytes!("../../../../assets/eigengraph-mark.png");
        let icon_bytes = include_bytes!("../../../../assets/icon.png");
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
        let fav_circle = include_bytes!("../../../../assets/favicon-circle.png");
        let fav_48 = include_bytes!("../../../../assets/favicon-48.png");
        let fav_ico = include_bytes!("../../../../favicon.ico");
        assert_eq!(parse_image_dimensions_from_bytes(fav_circle), Some((384, 384, "image/png")));
        assert_eq!(parse_image_dimensions_from_bytes(fav_48), Some((48, 48, "image/png")));
        assert!(!fav_ico.is_empty());
        let index_html = include_str!("../../../../index.html");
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
        assert_eq!(names.len(), 46);
        assert!(names.contains(&"run_autonomous_engineering_pipeline"));
        let decls = gemini_function_declarations();
        assert_eq!(decls[0]["functionDeclarations"].as_array().unwrap().len(), 46);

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
        let index_html = include_str!("../../../../index.html");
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

        assert_eq!(env!("CARGO_PKG_VERSION"), "1.0.7");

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
        assert_eq!(names.len(), 46);
        assert!(names.contains(&"batch_bim_commands"));
        assert!(names.contains(&"run_what_if_branch"));
        let decls = gemini_function_declarations();
        assert_eq!(decls[0]["functionDeclarations"].as_array().unwrap().len(), 46);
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

        let worker_js = include_str!("../../../../js/worker_webllm_bridge.js");
        assert!(worker_js.contains("context_window_size: 8192"));
        assert!(worker_js.contains(": 2048"));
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
        let index_html = include_str!("../../../../index.html");
        for req in [
            "eg-boot-steps",
            "eg-boot-step",
            "eg-hero-pills",
            "eg-hero-logo-wrap",
            "EigenThink 4B Local AI",
            "46 deterministic solvers",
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
        let ribbon_ui_src = include_str!("../ribbon_ui.rs");
        let island_ui_src = include_str!("../island_ui.rs");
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
        let index_html = include_str!("../../../../index.html");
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

        let worker_js = include_str!("../../../../js/worker_webllm_bridge.js");
        for req in [
            "EIGENTHINK_FINETUNED_MODEL_ID",
            "resolveSavedOrQueryWeights",
            "Custom fine-tuned weights unavailable",
            "vram_required_MB",
        ] {
            assert!(worker_js.contains(req), "js/worker_webllm_bridge.js missing '{req}'");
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
        assert_eq!(env!("CARGO_PKG_VERSION"), "1.0.7");
        assert!(include_str!("../../../../index.html").contains("v1.0.7"));
        assert!(include_str!("../../../../sw.js").contains("eigengraph-pwa-v1.0.7-cf1"));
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
        assert_eq!(names.len(), 46);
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
        assert_eq!(env!("CARGO_PKG_VERSION"), "1.0.7");
        let index_html = include_str!("../../../../index.html");
        assert!(index_html.contains("v1.0.7"));
        assert!(index_html.contains("46 deterministic solvers"));
        assert!(index_html.contains("S-100 to S-123"));
        assert!(include_str!("../../../../sw.js").contains("eigengraph-pwa-v1.0.7-cf1"));
        assert!(crate::views::settings::ENGINEERING_MATH_CATALOG
            .iter()
            .any(|s| s.category_badge == "v0.9.4 Release" && s.title.contains("34 Tools")));
        assert_eq!(crate::core::registered_tool_names().len(), 46);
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
        let html = include_str!("../../../../index.html");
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
        let index_html = include_str!("../../../../index.html");
        let worker_js = include_str!("../../../../js/worker_webllm_bridge.js");
        assert!(worker_js.contains("Qwen3.5-4B-q4f16_1-MLC"));
        assert!(worker_js.contains("models.eigengraph.net/eigenthink-4b"));
        assert!(
            !worker_js.contains("huggingface.co") && !index_html.contains("huggingface.co"),
            "EigenThink weights must be hosted via Cloudflare R2 without huggingface.co"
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
        assert_eq!(names.len(), 46);
        for req in [
            "query_story_drift_irregularity",
            "manage_loads_and_grids",
            "control_camera_and_sun",
        ] {
            assert!(names.contains(&req), "Registry missing {req}");
        }
        let decls = gemini_function_declarations();
        assert_eq!(decls[0]["functionDeclarations"].as_array().unwrap().len(), 46);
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
        let gen_py = include_str!("../../../../ml/eigenthink/generate_dataset.py");
        let eval_py = include_str!("../../../../ml/eigenthink/eval_eigenthink.py");
        let train_py = include_str!("../../../../ml/eigenthink/train_eigenthink_4b_qlora.py");
        let ml_readme = include_str!("../../../../ml/eigenthink/README.md");
        for tool in [
            "query_story_drift_irregularity",
            "manage_loads_and_grids",
            "control_camera_and_sun",
        ] {
            assert!(gen_py.contains(tool), "generate_dataset.py missing {tool}");
            assert!(eval_py.contains(tool), "eval_eigenthink.py missing {tool}");
            assert!(ml_readme.contains(tool), "ml README missing {tool}");
        }
        assert!(eval_py.contains("len(REGISTERED_TOOLS) == 46"));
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
        let readme = include_str!("../../../../README.md");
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
        assert_eq!(env!("CARGO_PKG_VERSION"), "1.0.7");
        let index_html = include_str!("../../../../index.html");
        assert!(index_html.contains("v1.0.7"));
        assert!(index_html.contains("EigenThink 4B Local AI"));
        assert!(index_html.contains("46 deterministic solvers"));
        assert!(index_html.contains("S-100 to S-123"));
        assert!(!index_html.contains("huggingface.co"));
        assert!(include_str!("../../../../sw.js").contains("eigengraph-pwa-v1.0.7-cf1"));
        assert!(crate::views::settings::ENGINEERING_MATH_CATALOG
            .iter()
            .any(|s| s.category_badge == "v0.9.5 Release" && s.title.contains("37 Tools")));
        assert_eq!(crate::core::registered_tool_names().len(), 46);
        assert!(include_str!("../../../../README.md").contains("v1.0.7"));
        assert!(include_str!("../../../../docs/CHANGELOG.md").contains("v1.0.7"));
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
        assert_eq!(env!("CARGO_PKG_VERSION"), "1.0.7");
        let index_html = include_str!("../../../../index.html");
        assert!(index_html.contains("v1.0.7"));
        assert!(include_str!("../../../../sw.js").contains("eigengraph-pwa-v1.0.7-cf1"));
        assert!(crate::views::settings::ENGINEERING_MATH_CATALOG
            .iter()
            .any(|s| s.category_badge == "v0.9.6 Release" && s.title.contains("25 Engineering Studios")));
        assert!(include_str!("../../../../README.md").contains("v1.0.7"));
        let ifcx_earth = include_str!("../../../../docs/CHANGELOG.md");
        assert!(ifcx_earth.contains("v1.0.7"));
        assert!(ifcx_earth.contains("Phase 96"));
    }

    #[test]
    fn test_v0970_milestone_release_version_bump_and_capabilities() {
        assert_eq!(env!("CARGO_PKG_VERSION"), "1.0.7");
        assert!(include_str!("../../../../index.html").contains("v1.0.7"));
        assert!(include_str!("../../../../sw.js").contains("eigengraph-pwa-v1.0.7-cf1"));
        assert!(crate::views::settings::ENGINEERING_MATH_CATALOG
            .iter()
            .any(|s| s.category_badge == "v0.9.7 Release"
                && s.title.contains("Dead-Code Retirement")));
        assert!(include_str!("../../../../README.md").contains("v1.0.7"));
        assert!(include_str!("../../../../docs/USER_GUIDE.md").contains("EigenGraph User Guide"));
        assert!(include_str!("../../../../docs/UI_ARCHITECTURE.md").contains("All 31 Engineering Studio Ribbon Decks"));
        let ifcx_earth = include_str!("../../../../docs/CHANGELOG.md");
        assert!(ifcx_earth.contains("v1.0.7"));
        assert!(ifcx_earth.contains("Phase 97"));
    }

    #[test]
    fn test_v0980_milestone_release_version_bump_and_capabilities() {
        assert_eq!(env!("CARGO_PKG_VERSION"), "1.0.7");
        assert!(include_str!("../../../../index.html").contains("v1.0.7"));
        assert!(include_str!("../../../../sw.js").contains("eigengraph-pwa-v1.0.7-cf1"));
        assert!(crate::views::settings::ENGINEERING_MATH_CATALOG
            .iter()
            .any(|s| s.category_badge == "v0.9.8 Release"
                && s.title.contains("CSR Sparse FEM")));
        assert!(include_str!("../../../../README.md").contains("v1.0.7"));
        assert!(SLASH_COMMANDS.iter().any(|s| s.cmd == "/solver-bench"));
        let ifcx_earth = include_str!("../../../../docs/CHANGELOG.md");
        assert!(ifcx_earth.contains("v1.0.7"));
        assert!(ifcx_earth.contains("Phase 98"));
    }

    #[test]
    fn test_v0990_milestone_release_version_bump_and_capabilities() {
        assert_eq!(env!("CARGO_PKG_VERSION"), "1.0.7");
        assert!(include_str!("../../../../index.html").contains("v1.0.7"));
        assert!(include_str!("../../../../sw.js").contains("eigengraph-pwa-v1.0.7-cf1"));
        assert!(crate::views::settings::ENGINEERING_MATH_CATALOG
            .iter()
            .any(|s| s.category_badge == "v0.9.9 Release"
                && s.title.contains("Auto DED 2D")));
        assert!(include_str!("../../../../README.md").contains("v1.0.7"));
        assert!(SLASH_COMMANDS.iter().any(|s| s.cmd == "/ded"));
        assert!(SLASH_COMMANDS.iter().any(|s| s.cmd == "/vv-cert"));
        let ifcx_earth = include_str!("../../../../docs/CHANGELOG.md");
        assert!(ifcx_earth.contains("v1.0.7"));
        assert!(ifcx_earth.contains("Phase 99"));
    }

