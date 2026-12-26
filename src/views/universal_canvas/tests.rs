use super::*;
use crate::theme::ThemeMode;

    fn sample_settings() -> WorkspaceCanvasSettings {
        WorkspaceCanvasSettings {
            theme_mode: ThemeMode::ProDark,
            canvas_height_ratio: 0.74,
            freeze_by_default: true,
            show_grid: true,
            snap_to_grid: true,
            grid_spacing_mm: 500.0,
            show_bim_base_layer: true,
            show_domain_overlay: true,
            sync_all_layers: true,
            show_floating_inspector: false,
            show_ai_copilot: true,
            unit_system: "kN, mm, MPa (Structural Metric)".to_string(),
            design_standard: "SNI 1729 / AISC 360-16".to_string(),
            solver_threads: 8,
            enable_svd_guard: true,
            enable_anti_leakage: true,
        }
    }

    #[test]
    fn test_unified_single_file_archive_roundtrip_and_tamper_detection() {
        let canvas = UniversalCanvasState::default();
        assert!(canvas.is_frozen);
        assert!(canvas.entities.is_empty());
        assert!(canvas.world_map.zoom_level < 3.0);

        let bim = BimProject::sample_bimcraft_building();
        let members = vec![StructuralMember::default()];
        let vars = vec![ParametricVariable {
            name: "L".to_string(),
            expression: "24000".to_string(),
            evaluated_value: 24000.0,
            unit: "mm".to_string(),
        }];

        let archive = canvas.build_unified_archive(&bim, &members, &vars, sample_settings());
        let json = archive.to_pretty_json().expect("serialize archive");
        let verified = UnifiedWorkspaceArchive::from_verified_json(&json).expect("verify archive");
        assert_eq!(verified.canvas_entities.len(), 0);
        assert_eq!(verified.members.len(), 1);
        assert_eq!(verified.bim_project.walls.len(), bim.walls.len());

        // Tampering with JSON content must fail SHA-256 verification
        let tampered = json.replace("24000", "99999");
        assert!(UnifiedWorkspaceArchive::from_verified_json(&tampered).is_err());
    }

    #[test]
    fn test_canvas_sync_across_pillars_undo_and_svg_export() {
        let mut canvas = UniversalCanvasState::default();
        let initial_len = canvas.entities.len();
        canvas.push_undo();
        canvas.entities.push(CanvasEntity {
            id: 99,
            pillar_badge: NavigationPillar::SafetyHealth.badge().to_string(),
            pillar_name: NavigationPillar::SafetyHealth.clean_name().to_string(),
            kind: CanvasShapeKind::Circle {
                center_mm: [6000.0, 4500.0],
                radius_mm: 3000.0,
            },
            color_rgb: [245, 158, 11],
            stroke_width: 2.5,
            layer_id: String::new(),
        });
        assert_eq!(canvas.count_for_pillar(NavigationPillar::SafetyHealth), 1);
        assert_eq!(canvas.entities.len(), initial_len + 1);

        let bim = BimProject::sample_bimcraft_building();
        let svg = canvas.export_svg(&bim, NavigationPillar::SafetyHealth);
        assert!(svg.contains("<circle"));

        assert!(canvas.undo());
        assert_eq!(canvas.entities.len(), initial_len);
        assert!(canvas.redo());
        assert_eq!(canvas.entities.len(), initial_len + 1);
    }

    #[test]
    fn test_canvas_ortho_translate_offset_mirror_and_delete() {
        let mut canvas = UniversalCanvasState::default();
        canvas.ortho_mode = true;
        assert_eq!(
            canvas.apply_ortho([1000.0, 1000.0], [4500.0, 1200.0]),
            [4500.0, 1000.0]
        );
        assert_eq!(
            canvas.apply_ortho([1000.0, 1000.0], [1150.0, 3800.0]),
            [1000.0, 3800.0]
        );

        canvas.entities.push(CanvasEntity {
            id: 1,
            pillar_badge: "3D".to_string(),
            pillar_name: "Geometry".to_string(),
            kind: CanvasShapeKind::Line {
                start_mm: [0.0, 0.0],
                end_mm: [3000.0, 0.0],
            },
            color_rgb: [56, 189, 248],
            stroke_width: 2.0,
            layer_id: String::new(),
        });
        canvas.next_entity_id = 2;
        canvas.selected_entity_id = Some(1);

        assert!(canvas.translate_selected_or_last(1000.0, 500.0));
        match &canvas.entities[0].kind {
            CanvasShapeKind::Line { start_mm, end_mm } => {
                assert_eq!(*start_mm, [1000.0, 500.0]);
                assert_eq!(*end_mm, [4000.0, 500.0]);
            }
            _ => panic!("expected line"),
        }

        assert!(canvas.offset_selected_or_last(500.0));
        assert_eq!(canvas.entities.len(), 2);
        assert!(canvas.mirror_selected_or_last(6000.0));
        assert_eq!(canvas.entities.len(), 3);
        assert!(canvas.delete_selected_or_last());
        assert_eq!(canvas.entities.len(), 2);
        assert!(canvas.undo());
        assert_eq!(canvas.entities.len(), 3);
    }

    #[test]
    fn test_canvas_precision_polar_relative_duplicate_and_rotate() {
        let mut canvas = UniversalCanvasState::default();
        let mut bim = BimProject::sample_bimcraft_building();

        let (dx, dy) = UniversalCanvasState::parse_cad_delta_expr("@5000<0").expect("polar 0 deg");
        assert!((dx - 5000.0).abs() < 1e-6);
        assert!(dy.abs() < 1e-6);

        let (dx2, dy2) =
            UniversalCanvasState::parse_cad_delta_expr("@1200,-600").expect("relative coords");
        assert_eq!((dx2, dy2), (1200.0, -600.0));

        let msg = canvas.execute_precision_command(
            "@4000<0",
            NavigationPillar::ResearchConcept,
            &mut bim,
        );
        assert!(msg.contains("Drew relative segment"));
        assert_eq!(canvas.entities.len(), 1);

        assert!(canvas.rotate_selected_or_last(90.0));
        match &canvas.entities[0].kind {
            CanvasShapeKind::Line { start_mm, end_mm } => {
                assert!((end_mm[1] - start_mm[1] - 4000.0).abs() < 1e-4);
            }
            _ => panic!("expected rotated line"),
        }

        assert!(canvas.duplicate_selected_or_last(1500.0, 0.0));
        assert_eq!(canvas.entities.len(), 2);
    }

    #[test]
    fn test_canvas_osnap_marquee_grid_array_and_promote_to_bim() {
        let mut canvas = UniversalCanvasState::default();
        let mut bim = BimProject::empty();

        // 1. Structural Grid Generation & OSNAP Intersection + Endpoint
        let created = canvas.generate_structural_grid(
            3,
            2,
            6000.0,
            5000.0,
            NavigationPillar::ParametricDED,
            [0.0, 0.0],
        );
        assert_eq!(created, 5); // 3 vertical + 2 horizontal axes

        let (ix0_pt, ix0_kind) =
            canvas.snap_point_with_osnap([40.0, 35.0], None, None, 200.0);
        assert!((ix0_pt[0]).abs() < 1e-3 && (ix0_pt[1]).abs() < 1e-3);
        assert_eq!(ix0_kind, OsnapKind::Intersection);

        let (mid_pt, mid_kind) =
            canvas.snap_point_with_osnap([25.0, 2520.0], None, None, 200.0);
        assert!(mid_pt[0].abs() < 1e-3 && (mid_pt[1] - 2500.0).abs() < 1e-3);
        assert_eq!(mid_kind, OsnapKind::Midpoint);

        let (perp_pt, perp_kind) = canvas.snap_point_with_osnap(
            [35.0, 1210.0],
            Some([3000.0, 1200.0]),
            None,
            200.0,
        );
        assert!(perp_pt[0].abs() < 1e-3 && (perp_pt[1] - 1200.0).abs() < 1e-3);
        assert_eq!(perp_kind, OsnapKind::Perpendicular);

        let (ix_pt, ix_kind) =
            canvas.snap_point_with_osnap([6030.0, 4985.0], None, None, 200.0);
        assert!((ix_pt[0] - 6000.0).abs() < 1e-3 && (ix_pt[1] - 5000.0).abs() < 1e-3);
        assert!(matches!(ix_kind, OsnapKind::Endpoint | OsnapKind::Intersection));

        // Standalone segment endpoint verifies pure Endpoint OSNAP without crossing axes
        canvas.entities.push(CanvasEntity {
            id: 89,
            pillar_badge: "P4".to_string(),
            pillar_name: "Parametric".to_string(),
            kind: CanvasShapeKind::Line {
                start_mm: [20000.0, 0.0],
                end_mm: [24000.0, 0.0],
            },
            color_rgb: [56, 189, 248],
            stroke_width: 2.0,
            layer_id: String::new(),
        });
        let (pure_end_pt, pure_end_kind) =
            canvas.snap_point_with_osnap([23980.0, 15.0], None, None, 200.0);
        assert!((pure_end_pt[0] - 24000.0).abs() < 1e-3 && pure_end_pt[1].abs() < 1e-3);
        assert_eq!(pure_end_kind, OsnapKind::Endpoint);
        canvas.entities.pop();

        // 2. Marquee Window (L->R) vs Crossing (R->L) selection + Multi-entity Array & Promote
        canvas.entities.push(CanvasEntity {
            id: 90,
            pillar_badge: "P4".to_string(),
            pillar_name: "Parametric".to_string(),
            kind: CanvasShapeKind::Rectangle {
                min_mm: [0.0, 0.0],
                max_mm: [6000.0, 5000.0],
            },
            color_rgb: [56, 189, 248],
            stroke_width: 2.0,
            layer_id: String::new(),
        });
        canvas.next_entity_id = 91;

        // Small Window marquee excluding the 6000x5000 rectangle should find 0 full-enclosed boxes inside [100,100]->[1000,1000]
        let win_cnt = canvas.select_marquee([100.0, 100.0], [1000.0, 1000.0]);
        assert_eq!(win_cnt, 0);

        // Crossing (Right->Left) over the edge intersects rectangle & lines
        let cross_cnt = canvas.select_marquee([1000.0, 1000.0], [-50.0, -50.0]);
        assert!(cross_cnt >= 3);

        // Window selection enclosing [0,0]->[6000,5000] excludes 12m horizontal axes (3 enclosed)
        assert_eq!(canvas.select_marquee([-50.0, -50.0], [6050.0, 5050.0]), 3);
        // Full Window selection enclosing all 5 grid axes + rectangle (6 entities)
        let full_win = canvas.select_marquee([-50.0, -50.0], [12050.0, 5050.0]);
        assert_eq!(full_win, 6);

        // Promote selection into 3D BIM Walls, Beams, Columns & Slabs
        let msg = canvas.execute_precision_command(
            "promote",
            NavigationPillar::GeometryAssembly,
            &mut bim,
        );
        assert!(msg.contains("Walls"));
        assert!(!bim.walls.is_empty());
        assert!(!bim.slabs.is_empty());
        assert!(!bim.columns.is_empty());

        // Rectangular ARRAY command
        let arr_msg = canvas.execute_precision_command(
            "array 2x2 7000 6000",
            NavigationPillar::GeometryAssembly,
            &mut bim,
        );
        assert!(arr_msg.contains("Arrayed 2x2"));
    }

    #[test]
    fn test_phase43_default_3d_google_earth_mode_and_archive_roundtrip() {
        use crate::core::gis::{EarthBrushAction, MegastructureKind, VectorEarthTheme};

        let mut canvas = UniversalCanvasState::default();
        assert!(canvas.globe_mode);
        assert_eq!(canvas.world_map.tile_provider, VectorEarthTheme::CityDaylight);
        assert!(canvas.world_map.zoom_level < 3.0);

        let before_co2 = canvas.earth_world.vitals.co2_ppm;
        let touched = canvas
            .earth_world
            .apply_brush(-1.0, 114.0, EarthBrushAction::PlantForest, true);
        assert!(touched > 0);
        assert!(canvas.earth_world.vitals.co2_ppm < before_co2);

        let id = canvas.earth_world.add_megastructure(
            MegastructureKind::TransStraitBridge,
            (-5.9, 105.9),
            (-6.1, 106.1),
        );
        assert!(id >= 1);
        assert_eq!(canvas.earth_world.megastructures.len(), 1);

        canvas.globe_mode = false;
        let bim = BimProject::sample_bimcraft_building();
        let members = vec![StructuralMember::default()];
        let vars = Vec::new();
        let archive = canvas.build_unified_archive(&bim, &members, &vars, sample_settings());
        let json = archive.to_pretty_json().expect("serialize archive");
        let _verified = UnifiedWorkspaceArchive::from_verified_json(&json).expect("verify archive");

        let mut restored = UniversalCanvasState::default();
        let mut out_bim = BimProject::default();
        let mut out_members = Vec::new();
        let mut out_vars = Vec::new();
        let out_settings = restored
            .apply_unified_archive(&json, &mut out_bim, &mut out_members, &mut out_vars)
            .expect("restore unified archive");

        assert!(!restored.globe_mode);
        assert_eq!(out_settings.solver_threads, sample_settings().solver_threads);
        assert_eq!(restored.earth_world.cells.len(), canvas.earth_world.cells.len());
        assert_eq!(restored.earth_world.megastructures.len(), 1);
        assert!((restored.earth_world.vitals.co2_ppm - canvas.earth_world.vitals.co2_ppm).abs() < 1e-6);
    }

    #[test]
    fn test_phase43_3d_globe_projection_and_responsive_viewport() {
        use crate::core::gis::{EarthBrushAction, EarthScenario, MegastructureKind};

        let mut canvas = UniversalCanvasState::default();
        let (slat, slon, szoom) = canvas
            .earth_world
            .load_scenario(EarthScenario::CoastalDeltaDefense);
        canvas.world_map.zoom_to_ground_site(slat, slon, szoom);
        canvas.ground_origin_lat_lon = (slat, slon);
        canvas.ground_origin_anchored = true;
        canvas
            .earth_world
            .apply_brush(slat, slon, EarthBrushAction::BuildSeawall, true);
        canvas.earth_world.add_megastructure(
            MegastructureKind::SolarCleanCorridor,
            (slat, slon),
            (slat + 0.8, slon + 1.2),
        );

        let mut bim = BimProject::sample_bimcraft_building();
        let mut members = vec![StructuralMember::default()];
        let mut vars = Vec::new();
        let theme = MacTheme::for_mode(ThemeMode::ProDark);
        let ws = sample_settings();

        for w in [1000.0_f32, 700.0, 390.0] {
            let ctx = egui::Context::default();
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(w, 820.0))),
                ..Default::default()
            };
            let mut max_right = 0.0_f32;
            let mut panel_right = 0.0_f32;
            let mut out = ctx.run_ui(input, |ui| {
                egui::CentralPanel::default().show(ui, |ui| {
                    panel_right = ui.max_rect().right();
                    let resp = ui.scope(|ui| {
                        canvas.show(
                            ui,
                            &theme,
                            NavigationPillar::GeometryAssembly,
                            &mut bim,
                            &mut members,
                            &mut vars,
                            ws.clone(),
                            0.0,
                        );
                    });
                    max_right = resp.response.rect.right();
                });
            });
            out.textures_delta.clear();
            assert!(canvas.last_globe_xform.is_some());
            assert!(
                max_right <= panel_right + 1.0,
                "Overflow at width {w}: content right {max_right} > panel right {panel_right}"
            );
        }

        let rect = canvas.last_canvas_rect.expect("canvas rect");
        let p = canvas.world_to_screen(rect, [0.0, 0.0]);
        assert!(rect.expand(40.0).contains(p));
        let back_mm = canvas.screen_to_world(rect, p);
        assert!(back_mm[0].abs() < 25_000_000.0 && back_mm[1].abs() < 25_000_000.0);
    }

    #[test]
    fn test_phase45_lifecycle_archive_roundtrip() {
        let mut canvas = UniversalCanvasState::default();
        canvas.ground_origin_lat_lon = (-6.12, 106.85);
        canvas.ground_origin_anchored = true;
        canvas.lifecycle_ops.mep_sizing.floor_area_m2 = 2450.0;
        canvas.lifecycle_ops.procurement.retention_pct = 7.5;
        canvas
            .lifecycle_ops
            .daily_diary
            .entries
            .push(crate::core::DailyDiaryEntry {
                day_label: "Day 45 (Thu)".to_string(),
                weather: "Clear".to_string(),
                temp_c: 32.0,
                workable_hours: 9.0,
                carpentry_crew: 22,
                rebar_crew: 18,
                concrete_crew: 16,
                mep_crew: 14,
                crane_util_pct: 91.0,
                pump_m3_poured: 140.0,
                incident_free: true,
                remarks: "Transfer deck pour complete".to_string(),
            });
        canvas.lifecycle_ops.qa_qc.ncrs[0].closed = true;

        let bim = BimProject::sample_bimcraft_building();
        let members = vec![StructuralMember::default()];
        let vars = Vec::new();
        let archive = canvas.build_unified_archive(&bim, &members, &vars, sample_settings());
        let json = archive.to_pretty_json().expect("serialize");

        let mut restored = UniversalCanvasState::default();
        let mut out_bim = BimProject::default();
        let mut out_members = Vec::new();
        let mut out_vars = Vec::new();
        let _ = restored
            .apply_unified_archive(&json, &mut out_bim, &mut out_members, &mut out_vars)
            .expect("restore");

        assert!((restored.lifecycle_ops.mep_sizing.floor_area_m2 - 2450.0).abs() < 1e-6);
        assert!((restored.lifecycle_ops.procurement.retention_pct - 7.5).abs() < 1e-6);
        assert_eq!(restored.lifecycle_ops.daily_diary.entries.len(), 4);
        assert!(restored.lifecycle_ops.qa_qc.ncrs[0].closed);
        assert!(restored.lifecycle_ops.site_coupling.seismic_pga_ss_g >= 0.85);
    }

    #[test]
    fn test_phase47_earth_zoom_drag_sensitivity_and_cursor_lock() {
        let mut canvas = UniversalCanvasState::default();
        canvas.globe_mode = true;
        let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(1000.0, 800.0));
        canvas.world_map.set_center(-6.2088, 106.8456);
        canvas.world_map.zoom_level = 16.0;
        canvas.last_globe_xform = Some(GlobeScreenTransform::from_view(
            rect,
            canvas.world_map.center_lat_lon.0,
            canvas.world_map.center_lat_lon.1,
            canvas.world_map.zoom_level,
            &canvas.earth_world.camera,
        ));

        // 1. At zoom=16.0, dragging right by 20px keeps ground movement ~20px on screen (no oversensitivity)
        let focus = Pos2::new(620.0, 360.0);
        let (pin_lat, pin_lon, hit_pin) = canvas.screen_to_lat_lon_with_hit(focus, rect);
        assert!(hit_pin);
        canvas.orbit_globe_by_pixels(rect, Vec2::new(20.0, 0.0), false, 0.016);
        // Inertia disabled above zoom 11.0 so site editing never slides after pointer release
        assert_eq!(canvas.earth_world.camera.angular_vel_lat, 0.0);
        assert_eq!(canvas.earth_world.camera.angular_vel_lon, 0.0);

        let moved_xf = canvas.last_globe_xform.as_ref().unwrap();
        let (after_drag_px, _, _) = moved_xf
            .project_lat_lon_elev(pin_lat, pin_lon, 0.0)
            .unwrap();
        let shift_x = (after_drag_px.x - focus.x) as f64;
        assert!(
            (shift_x - 20.0).abs() < 2.0,
            "20px globe drag at z=16.0 shifted point by {shift_x:.2}px instead of ~20px"
        );

        // 2. Cursor-anchored zoom at z=16.0 keeps the hovered Earth point under `focus`
        let (hover_lat, hover_lon, _) = canvas.screen_to_lat_lon_with_hit(focus, rect);
        canvas.apply_globe_zoom_at_screen(rect, 0.25, Some(focus));
        let post_xf = canvas.last_globe_xform.as_ref().unwrap();
        let (reproj, _, _) = post_xf
            .project_lat_lon_elev(hover_lat, hover_lon, 0.0)
            .unwrap();
        let lock_err = (reproj - focus).length();
        assert!(
            lock_err < 2.0,
            "Cursor-anchored Earth zoom drifted hover point by {lock_err:.2}px"
        );
    }

    #[test]
    fn test_v104_update06_revit_drafting_tools_and_modify_ops() {
        // 1. Complete Revit + AutoCAD tool gallery count & metadata
        assert_eq!(UniversalCanvasTool::ALL.len(), 38);
        for tool in UniversalCanvasTool::ALL {
            assert!(!tool.short_label().is_empty());
            assert!(!tool.tooltip().is_empty());
        }

        // 2. Pure-vector geometry helpers: regular polygon, 3-pt circumcircle arc & Catmull-Rom spline
        let hex = super::cad_ops::regular_polygon_points([0.0, 0.0], 1000.0, 6);
        assert_eq!(hex.len(), 6);
        for p in &hex {
            assert!((p[0].hypot(p[1]) - 1000.0).abs() < 1e-6);
        }
        let arc_pts = super::cad_ops::circumcircle_arc_points(
            [1000.0, 0.0],
            [0.0, 1000.0],
            [-1000.0, 0.0],
            16,
        );
        assert_eq!(arc_pts.len(), 17);
        for p in &arc_pts {
            assert!((p[0].hypot(p[1]) - 1000.0).abs() < 1e-3);
        }
        let spline_pts = super::cad_ops::catmull_rom_spline_points(
            &[[0.0, 0.0], [1000.0, 500.0], [2000.0, 0.0], [3000.0, 800.0]],
            8,
        );
        assert_eq!(spline_pts.len(), 25);

        // 3. Revit Modify operations: Split (SL), Trim/Extend (TR), Match Type (MA)
        let mut canvas = UniversalCanvasState::default();
        canvas.entities.push(CanvasEntity {
            id: 1,
            pillar_badge: "DRF".to_string(),
            pillar_name: "Drafting".to_string(),
            kind: CanvasShapeKind::Line {
                start_mm: [0.0, 0.0],
                end_mm: [4000.0, 0.0],
            },
            color_rgb: [255, 100, 0],
            stroke_width: 3.0,
            layer_id: "0-Sketch".to_string(),
        });
        canvas.entities.push(CanvasEntity {
            id: 2,
            pillar_badge: "DRF".to_string(),
            pillar_name: "Drafting".to_string(),
            kind: CanvasShapeKind::Line {
                start_mm: [5000.0, -1000.0],
                end_mm: [5000.0, 3000.0],
            },
            color_rgb: [0, 120, 255],
            stroke_width: 1.5,
            layer_id: "0-Sketch".to_string(),
        });
        canvas.next_entity_id = 3;
        canvas.selected_entity_ids = vec![1, 2];

        // Match Type copies color/stroke from #1 to #2
        assert_eq!(canvas.match_type_properties(), 1);
        assert_eq!(canvas.entities[1].color_rgb, [255, 100, 0]);
        assert!((canvas.entities[1].stroke_width - 3.0).abs() < 1e-4);

        // Trim/Extend intersects #1 and #2 cleanly at (5000, 0)
        assert!(canvas.trim_extend_selected_lines());
        if let CanvasShapeKind::Line { end_mm, .. } = canvas.entities[0].kind {
            assert!((end_mm[0] - 5000.0).abs() < 1e-3 && end_mm[1].abs() < 1e-3);
        } else {
            panic!("Expected Line");
        }

        // Split cuts #2 at its midpoint into two lines
        let pre_len = canvas.entities.len();
        assert!(canvas.split_selected_or_last());
        assert_eq!(canvas.entities.len(), pre_len + 1);

        // 4. Promote Polyline, Polygon, Arc, and HatchRegion cleanly to BIM
        canvas.entities.push(CanvasEntity {
            id: 10,
            pillar_badge: "DRF".to_string(),
            pillar_name: "Drafting".to_string(),
            kind: CanvasShapeKind::Polyline {
                points_mm: vec![[0.0, 0.0], [4000.0, 0.0], [4000.0, 3000.0]],
                closed: true,
            },
            color_rgb: [0, 180, 120],
            stroke_width: 2.0,
            layer_id: "0-Sketch".to_string(),
        });
        canvas.entities.push(CanvasEntity {
            id: 11,
            pillar_badge: "DRF".to_string(),
            pillar_name: "Drafting".to_string(),
            kind: CanvasShapeKind::Arc {
                start_mm: [0.0, 5000.0],
                mid_mm: [2000.0, 6200.0],
                end_mm: [4000.0, 5000.0],
            },
            color_rgb: [0, 180, 255],
            stroke_width: 2.0,
            layer_id: "0-Sketch".to_string(),
        });
        canvas.entities.push(CanvasEntity {
            id: 12,
            pillar_badge: "DRF".to_string(),
            pillar_name: "Drafting".to_string(),
            kind: CanvasShapeKind::Polygon {
                center_mm: [9000.0, 2000.0],
                radius_mm: 2000.0,
                sides: 6,
            },
            color_rgb: [180, 120, 255],
            stroke_width: 2.0,
            layer_id: "0-Sketch".to_string(),
        });
        canvas.entities.push(CanvasEntity {
            id: 13,
            pillar_badge: "DRF".to_string(),
            pillar_name: "Drafting".to_string(),
            kind: CanvasShapeKind::HatchRegion {
                min_mm: [0.0, 0.0],
                max_mm: [2000.0, 2000.0],
                pattern: HatchPattern::CrossHatch,
            },
            color_rgb: [120, 120, 120],
            stroke_width: 1.5,
            layer_id: "0-Sketch".to_string(),
        });
        canvas.entities.push(CanvasEntity {
            id: 14,
            pillar_badge: "DRF".to_string(),
            pillar_name: "Drafting".to_string(),
            kind: CanvasShapeKind::RevisionCloud {
                min_mm: [1000.0, 1000.0],
                max_mm: [3000.0, 3000.0],
                note: "Rev A".to_string(),
            },
            color_rgb: [255, 140, 0],
            stroke_width: 2.0,
            layer_id: "0-Sketch".to_string(),
        });
        canvas.entities.push(CanvasEntity {
            id: 15,
            pillar_badge: "DRF".to_string(),
            pillar_name: "Drafting".to_string(),
            kind: CanvasShapeKind::Ellipse {
                center_mm: [4000.0, 4000.0],
                rx_mm: 1500.0,
                ry_mm: 900.0,
            },
            color_rgb: [80, 200, 255],
            stroke_width: 2.0,
            layer_id: "0-Sketch".to_string(),
        });
        canvas.entities.push(CanvasEntity {
            id: 16,
            pillar_badge: "DRF".to_string(),
            pillar_name: "Drafting".to_string(),
            kind: CanvasShapeKind::Spline {
                control_pts_mm: vec![[0.0, 0.0], [1000.0, 1000.0], [2000.0, 0.0]],
            },
            color_rgb: [200, 80, 255],
            stroke_width: 2.0,
            layer_id: "0-Sketch".to_string(),
        });
        canvas.selected_entity_ids = vec![10, 11, 12, 13];
        let mut bim = BimProject::empty();
        let (w, _r, s) = canvas.promote_selection_to_bim(&mut bim);
        assert!(w >= 4, "Expected walls promoted from Polyline + Arc, got {w}");
        assert!(s >= 3, "Expected slabs promoted from Polyline + Polygon + Hatch, got {s}");
        assert!(bim.walls.iter().any(|wl| wl.alignment.is_some()), "Arc should promote to curved BimWall");

        // 5. Pure-vector SVG & IFCX overlay export cover every new primitive
        let svg = canvas.export_svg(&bim, NavigationPillar::ParametricDED);
        assert!(svg.contains("<polygon") && svg.contains("<ellipse") && svg.contains("<polyline"));
        let overlay = canvas.build_ifcx_drafting_overlay(true);
        assert_eq!(overlay.entities.len(), canvas.entities.len());
    }

    #[test]
    fn test_v104_update07_revit_detail_annotate_and_modify_complete() {
        let mut canvas = UniversalCanvasState::default();
        // Two perpendicular lines meeting at (5000, 0)
        canvas.entities.push(CanvasEntity {
            id: 1,
            pillar_badge: "DRF".to_string(),
            pillar_name: "Drafting".to_string(),
            kind: CanvasShapeKind::Line {
                start_mm: [0.0, 0.0],
                end_mm: [4000.0, 0.0],
            },
            color_rgb: [0, 120, 255],
            stroke_width: 2.0,
            layer_id: "0-Sketch".to_string(),
        });
        canvas.entities.push(CanvasEntity {
            id: 2,
            pillar_badge: "DRF".to_string(),
            pillar_name: "Drafting".to_string(),
            kind: CanvasShapeKind::Line {
                start_mm: [5000.0, 1000.0],
                end_mm: [5000.0, 5000.0],
            },
            color_rgb: [0, 120, 255],
            stroke_width: 2.0,
            layer_id: "0-Sketch".to_string(),
        });
        canvas.next_entity_id = 3;
        canvas.selected_entity_ids = vec![1, 2];

        // 1. Fillet Arc rounds the corner and spawns an Arc entity
        assert!(canvas.fillet_selected_lines(500.0));
        assert!(canvas
            .entities
            .iter()
            .any(|e| matches!(e.kind, CanvasShapeKind::Arc { .. })));

        // 2. Pin protects against deletion/modification
        let pin_id = canvas.entities[0].id;
        canvas.selected_entity_ids = vec![pin_id];
        assert_eq!(canvas.toggle_pin_selected(), (1, 0));
        assert!(!canvas.delete_selected_or_last());
        assert_eq!(canvas.toggle_pin_selected(), (0, 1));

        // 3. Chamfer bevels 2 new lines cleanly
        canvas.entities.push(CanvasEntity {
            id: 20,
            pillar_badge: "DRF".to_string(),
            pillar_name: "Drafting".to_string(),
            kind: CanvasShapeKind::Line { start_mm: [0.0, 8000.0], end_mm: [4000.0, 8000.0] },
            color_rgb: [0, 180, 90],
            stroke_width: 2.0,
            layer_id: "0-Sketch".to_string(),
        });
        canvas.entities.push(CanvasEntity {
            id: 21,
            pillar_badge: "DRF".to_string(),
            pillar_name: "Drafting".to_string(),
            kind: CanvasShapeKind::Line { start_mm: [4000.0, 8000.0], end_mm: [4000.0, 12000.0] },
            color_rgb: [0, 180, 90],
            stroke_width: 2.0,
            layer_id: "0-Sketch".to_string(),
        });
        canvas.next_entity_id = 22;
        canvas.selected_entity_ids = vec![20, 21];
        assert!(canvas.chamfer_selected_lines(500.0));

        // 4. Join -> Explode -> Scale -> Align -> Draw Order (Front/Back)
        canvas.entities.push(CanvasEntity {
            id: 30,
            pillar_badge: "DRF".to_string(),
            pillar_name: "Drafting".to_string(),
            kind: CanvasShapeKind::Rectangle { min_mm: [1000.0, 1000.0], max_mm: [3000.0, 2000.0] },
            color_rgb: [255, 160, 0],
            stroke_width: 2.0,
            layer_id: "0-Sketch".to_string(),
        });
        canvas.next_entity_id = 31;
        canvas.selected_entity_ids = vec![30];
        assert!(canvas.scale_selected_or_last(1.5));
        assert!(canvas.send_selected_to_back());
        assert_eq!(canvas.entities.first().unwrap().id, 30);
        assert!(canvas.bring_selected_to_front());
        assert_eq!(canvas.entities.last().unwrap().id, 30);
        assert_eq!(canvas.explode_selected_or_last(), 4);

        // 5. Align second entity left X edge to first entity
        let id_a = canvas.entities[0].id;
        let id_b = canvas.entities[1].id;
        canvas.selected_entity_ids = vec![id_a, id_b];
        let _ = canvas.align_selected_entities();

        // 6. All 7 new Detail & Annotate primitives export cleanly to SVG and IFCX
        let extras = [
            CanvasShapeKind::CenterLine { start_mm: [0.0, 0.0], end_mm: [4000.0, 0.0] },
            CanvasShapeKind::BreakLine { start_mm: [0.0, 500.0], end_mm: [4000.0, 500.0] },
            CanvasShapeKind::SectionMark { start_mm: [0.0, 1000.0], end_mm: [4000.0, 1000.0], label: "A-A".to_string() },
            CanvasShapeKind::AngularDim { vertex_mm: [0.0, 0.0], arm1_mm: [1000.0, 0.0], arm2_mm: [0.0, 1000.0] },
            CanvasShapeKind::RadialDim { center_mm: [0.0, 0.0], edge_mm: [1250.0, 0.0] },
            CanvasShapeKind::SpotElevation { pos_mm: [2000.0, 2000.0], elev_m: 3.60 },
            CanvasShapeKind::LeaderNote { tip_mm: [500.0, 500.0], tail_mm: [1500.0, 1500.0], text: "Typ. Rebar".to_string() },
        ];
        for (k, kind) in extras.into_iter().enumerate() {
            canvas.entities.push(CanvasEntity {
                id: 100 + k,
                pillar_badge: "DRF".to_string(),
                pillar_name: "Drafting".to_string(),
                kind,
                color_rgb: [40, 160, 255],
                stroke_width: 2.0,
                layer_id: "0-Sketch".to_string(),
            });
        }
        assert!((super::cad_ops::angle_between_arms_deg([0.0, 0.0], [1.0, 0.0], [0.0, 1.0]) - 90.0).abs() < 1e-6);
        let bim = BimProject::empty();
        let svg = canvas.export_svg(&bim, NavigationPillar::ParametricDED);
        assert!(svg.contains("A-A") && svg.contains("EL +3.60m") && svg.contains("Typ. Rebar"));
        let overlay = canvas.build_ifcx_drafting_overlay(true);
        assert_eq!(overlay.entities.len(), canvas.entities.len());
    }

    #[test]
    fn test_v104_update08_revit_docs_pick_bim_and_advanced_modify() {
        let mut canvas = UniversalCanvasState::default();
        let bim = BimProject::sample_bimcraft_building();

        // 1. Pick Lines (PL) projects BIM walls, beams & grids into editable 2D drafting entities
        let picked = canvas.pick_bim_edges_to_sketch(&bim);
        assert!(picked > 0, "Expected BIM edges picked into 2D sketch");

        // 2. Select Similar (SA) selects all matching entity types
        let sim_n = canvas.select_similar();
        assert!(sim_n >= 1);

        // 3. Polar Array (AR), Flip, and Distribute Horizontally
        canvas.entities.clear();
        canvas.selected_entity_ids.clear();
        for (i, x) in [0.0, 1000.0, 6000.0].into_iter().enumerate() {
            canvas.entities.push(CanvasEntity {
                id: i + 1,
                pillar_badge: "DRF".to_string(),
                pillar_name: "Drafting".to_string(),
                kind: CanvasShapeKind::SlopeArrow {
                    start_mm: [x, 0.0],
                    end_mm: [x, 2000.0],
                    slope_pct: 2.0,
                },
                color_rgb: [255, 140, 0],
                stroke_width: 2.0,
                layer_id: "0-Sketch".to_string(),
            });
        }
        canvas.next_entity_id = 10;
        canvas.selected_entity_ids = vec![1, 2, 3];
        assert!(canvas.distribute_selected_horizontally() >= 1);
        let (_, mid_x) = {
            let (mn, mx) = UniversalCanvasState::entity_aabb(&canvas.entities[1].kind);
            (mn[0], 0.5 * (mn[0] + mx[0]))
        };
        assert!((mid_x - 3000.0).abs() < 1e-2, "Expected middle item centered at 3000mm, got {mid_x}");
        assert!(canvas.flip_selected_entities());
        assert_eq!(canvas.radial_array_selected_or_last(6, 2000.0), 5);

        // 4. All 5 new architectural documentation primitives export cleanly to SVG & IFCX
        let docs = [
            CanvasShapeKind::ElevationMark { pos_mm: [0.0, 0.0], label: "EL-1".to_string(), dir_deg: 0.0 },
            CanvasShapeKind::DetailCallout { min_mm: [0.0, 0.0], max_mm: [2000.0, 1500.0], ref_label: "D1/S-204".to_string() },
            CanvasShapeKind::MatchLine { start_mm: [0.0, 0.0], end_mm: [5000.0, 0.0] },
            CanvasShapeKind::NorthArrow { pos_mm: [3000.0, 3000.0], rotation_deg: 15.0 },
            CanvasShapeKind::SlopeArrow { start_mm: [0.0, 1000.0], end_mm: [2000.0, 1000.0], slope_pct: 5.0 },
        ];
        for (k, kind) in docs.into_iter().enumerate() {
            canvas.entities.push(CanvasEntity {
                id: 50 + k,
                pillar_badge: "DRF".to_string(),
                pillar_name: "Drafting".to_string(),
                kind,
                color_rgb: [40, 160, 255],
                stroke_width: 2.0,
                layer_id: "0-Sketch".to_string(),
            });
        }
        let svg = canvas.export_svg(&bim, NavigationPillar::ParametricDED);
        assert!(svg.contains("EL-1") && svg.contains("D1/S-204") && svg.contains("MATCHLINE") && svg.contains("i=5.0%"));
        let overlay = canvas.build_ifcx_drafting_overlay(true);
        assert_eq!(overlay.entities.len(), canvas.entities.len());
    }

    #[test]
    fn test_v104_update09_revit_options_aec_symbols_and_align_modes() {
        let mut canvas = UniversalCanvasState::default();
        // 1. 6-mode Align + DistY + MirrorY
        for (i, y) in [0.0, 1000.0, 5000.0].into_iter().enumerate() {
            canvas.entities.push(CanvasEntity {
                id: i + 1,
                pillar_badge: "DRF".to_string(),
                pillar_name: "Drafting".to_string(),
                kind: CanvasShapeKind::Rectangle {
                    min_mm: [i as f64 * 1000.0, y],
                    max_mm: [i as f64 * 1000.0 + 600.0, y + 600.0],
                },
                color_rgb: [40, 160, 255],
                stroke_width: 2.0,
                layer_id: "0-Sketch".to_string(),
            });
        }
        canvas.next_entity_id = 10;
        canvas.selected_entity_ids = vec![1, 2, 3];
        assert!(canvas.distribute_selected_vertically() >= 1);
        assert!(canvas.align_selected_mode(AlignMode::Right) >= 1);
        let r0 = UniversalCanvasState::entity_aabb(&canvas.entities[0].kind).1[0];
        let r1 = UniversalCanvasState::entity_aabb(&canvas.entities[1].kind).1[0];
        assert!((r0 - r1).abs() < 1e-3);
        assert!(canvas.mirror_selected_across_y(0.0));

        // 2. 4 new architectural symbols + DoorSwing -> BimOpening promotion
        let mut bim = BimProject::sample_bimcraft_building();
        let pre_openings: usize = bim.walls.iter().map(|w| w.openings.len()).sum();
        let wall0 = bim.walls[0].clone();
        let door_id = 100;
        canvas.entities.push(CanvasEntity {
            id: door_id,
            pillar_badge: "DRF".to_string(),
            pillar_name: "Drafting".to_string(),
            kind: CanvasShapeKind::DoorSwing {
                hinge_mm: [wall0.start.0 + 400.0, wall0.start.1],
                latch_mm: [wall0.start.0 + 1300.0, wall0.start.1],
            },
            color_rgb: [255, 160, 0],
            stroke_width: 2.0,
            layer_id: "0-Sketch".to_string(),
        });
        canvas.entities.push(CanvasEntity {
            id: 101,
            pillar_badge: "DRF".to_string(),
            pillar_name: "Drafting".to_string(),
            kind: CanvasShapeKind::RoomTag {
                pos_mm: [2000.0, 2000.0],
                name: "Office".to_string(),
                number: "R01".to_string(),
                area_m2: 24.5,
            },
            color_rgb: [0, 180, 120],
            stroke_width: 1.5,
            layer_id: "0-Sketch".to_string(),
        });
        canvas.entities.push(CanvasEntity {
            id: 102,
            pillar_badge: "DRF".to_string(),
            pillar_name: "Drafting".to_string(),
            kind: CanvasShapeKind::StairRun { start_mm: [0.0, 0.0], end_mm: [0.0, 3200.0] },
            color_rgb: [80, 160, 255],
            stroke_width: 2.0,
            layer_id: "0-Sketch".to_string(),
        });
        canvas.entities.push(CanvasEntity {
            id: 103,
            pillar_badge: "DRF".to_string(),
            pillar_name: "Drafting".to_string(),
            kind: CanvasShapeKind::InsulationBatt { start_mm: [0.0, 500.0], end_mm: [3000.0, 500.0] },
            color_rgb: [200, 160, 80],
            stroke_width: 1.5,
            layer_id: "0-Sketch".to_string(),
        });
        canvas.selected_entity_ids = vec![door_id];
        let _ = canvas.promote_selection_to_bim(&mut bim);
        let post_openings: usize = bim.walls.iter().map(|w| w.openings.len()).sum();
        assert_eq!(post_openings, pre_openings + 1, "DoorSwing should promote to a real BimOpening");

        let svg = canvas.export_svg(&bim, NavigationPillar::ParametricDED);
        assert!(svg.contains("Office") && svg.contains("R01") && svg.contains("UP"));
        let overlay = canvas.build_ifcx_drafting_overlay(true);
        assert_eq!(overlay.entities.len(), canvas.entities.len());
    }

    #[test]
    fn test_v1040_milestone_release_version_bump_and_autocad_tools() {
        assert_eq!(env!("CARGO_PKG_VERSION"), "1.0.6");
        assert_eq!(UniversalCanvasTool::ALL.len(), 38);

        let mut canvas = UniversalCanvasState::default();
        // AutoCAD Line + vertical boundary for Extend (EX), Lengthen (LEN), Break (BR)
        canvas.entities.push(CanvasEntity {
            id: 1,
            pillar_badge: "DRF".to_string(),
            pillar_name: "Drafting".to_string(),
            kind: CanvasShapeKind::Line { start_mm: [0.0, 0.0], end_mm: [3000.0, 0.0] },
            color_rgb: [40, 160, 255],
            stroke_width: 2.0,
            layer_id: "0-Sketch".to_string(),
        });
        canvas.entities.push(CanvasEntity {
            id: 2,
            pillar_badge: "DRF".to_string(),
            pillar_name: "Drafting".to_string(),
            kind: CanvasShapeKind::Line { start_mm: [5000.0, -2000.0], end_mm: [5000.0, 2000.0] },
            color_rgb: [255, 160, 0],
            stroke_width: 2.0,
            layer_id: "0-Sketch".to_string(),
        });
        canvas.next_entity_id = 3;
        canvas.selected_entity_ids = vec![1];
        assert!(canvas.extend_line_to_boundary());
        if let CanvasShapeKind::Line { end_mm, .. } = canvas.entities[0].kind {
            assert!((end_mm[0] - 5000.0).abs() < 1e-2);
        } else {
            panic!("Expected Line");
        }
        assert!(canvas.lengthen_selected_line(1000.0));
        assert!(canvas.break_line_gap(400.0));

        // Purge removes zero-length degenerate lines
        canvas.entities.push(CanvasEntity {
            id: 9,
            pillar_badge: "DRF".to_string(),
            pillar_name: "Drafting".to_string(),
            kind: CanvasShapeKind::Line { start_mm: [0.0, 0.0], end_mm: [0.0, 0.0] },
            color_rgb: [255, 0, 0],
            stroke_width: 1.0,
            layer_id: "0-Sketch".to_string(),
        });
        assert_eq!(canvas.purge_degenerate_entities(), 1);

        // All 6 AutoCAD primitives + Area Inquiry + SVG/IFCX export
        let acad = [
            CanvasShapeKind::XLine { base_mm: [0.0, 0.0], dir_mm: [1000.0, 0.0] },
            CanvasShapeKind::Ray { start_mm: [0.0, 0.0], through_mm: [0.0, 1000.0] },
            CanvasShapeKind::NodePoint { pos_mm: [1000.0, 1000.0] },
            CanvasShapeKind::Donut { center_mm: [2000.0, 2000.0], inner_r_mm: 300.0, outer_r_mm: 600.0 },
            CanvasShapeKind::Wipeout { min_mm: [0.0, 0.0], max_mm: [1000.0, 500.0] },
            CanvasShapeKind::MText { pos_mm: [500.0, 500.0], text: "AUTOCAD NOTE".to_string() },
        ];
        for (k, kind) in acad.into_iter().enumerate() {
            canvas.entities.push(CanvasEntity {
                id: 50 + k,
                pillar_badge: "DRF".to_string(),
                pillar_name: "Drafting".to_string(),
                kind,
                color_rgb: [80, 200, 255],
                stroke_width: 1.5,
                layer_id: "0-Sketch".to_string(),
            });
        }
        canvas.selected_entity_ids.clear();
        let (area, len, cnt) = canvas.area_perimeter_inquiry();
        assert!(area > 0.5 && len > 5.0 && cnt == canvas.entities.len());
        let bim = BimProject::empty();
        let svg = canvas.export_svg(&bim, NavigationPillar::ParametricDED);
        assert!(svg.contains("AUTOCAD NOTE"));
        let overlay = canvas.build_ifcx_drafting_overlay(true);
        assert_eq!(overlay.entities.len(), canvas.entities.len());
    }

    #[test]
    fn test_v105_update05_terrain_aware_unprojection_and_cursor_zoom_lock() {
        use crate::core::gis::{DemTileKey, DEM_GRID_RES};

        let mut canvas = UniversalCanvasState::default();
        canvas.globe_mode = true;
        let center = (-6.2088, 106.8456);
        canvas.world_map.set_center(center.0, center.1);
        canvas.world_map.zoom_level = 15.5;
        canvas.ground_origin_lat_lon = center;
        canvas.ground_origin_anchored = true;
        canvas.earth_world.camera.tilt_deg = 32.0;

        // Seed sloped DEM tile around Jakarta at DEM_MAX_ZOOM (14)
        let dem_z = crate::core::gis::DEM_MAX_ZOOM;
        let (tx, ty) = crate::core::gis::WebMercator::lat_lon_to_tile_coords(
            center.0,
            center.1,
            dem_z as f32,
        );
        let key = DemTileKey {
            z: dem_z,
            x: tx.floor().max(0.0) as u32,
            y: ty.floor().max(0.0) as u32,
        };
        let n = DEM_GRID_RES;
        let mut elevs = vec![0.0_f32; n * n];
        for r in 0..n {
            for c in 0..n {
                elevs[r * n + c] = 100.0 + (c as f32) * 18.0 + (r as f32) * 12.0;
            }
        }
        assert!(canvas.earth_dem_cache.ingest_dem_tile(key, n, elevs));

        let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(1000.0, 800.0));
        canvas.last_globe_xform = Some(GlobeScreenTransform::from_view(
            rect,
            center.0,
            center.1,
            canvas.world_map.zoom_level,
            &canvas.earth_world.camera,
        ));

        let focus = Pos2::new(660.0, 320.0);
        let (lat_t, lon_t, rel_elev, hit_t) = canvas.screen_to_lat_lon_on_terrain(focus, rect);
        assert!(hit_t);
        assert!(
            rel_elev.abs() > 0.1,
            "expected nonzero terrain relief height under oblique focus ray, got {rel_elev}"
        );

        // Zoom in anchored to the terrain point at `focus`
        canvas.apply_globe_zoom_at_screen(rect, 0.25, Some(focus));
        let post_xf = canvas.last_globe_xform.as_ref().unwrap();
        let (reproj, _, _) = post_xf
            .project_lat_lon_elev(lat_t, lon_t, rel_elev)
            .unwrap();
        let err_px = (reproj - focus).length();
        assert!(
            err_px < 2.5,
            "Terrain-anchored zoom drifted ridge point by {err_px:.2}px"
        );
    }

    #[test]
    fn test_v105_update06_ortho_2d_transforms_fit_and_per_view_entity_scoping() {
        let mut st = Ortho2DViewState::default();
        assert!(!st.is_active());
        assert_eq!(st.active_view_key(), "");

        let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(1000.0, 700.0));
        st.mode = Ortho2DViewMode::FloorPlan;
        st.active_level_idx = 1;
        assert!(st.is_active());
        assert_eq!(st.active_view_key(), "plan:1");

        // Exact orthographic mm <-> screen roundtrip
        let pt_mm = [4500.0, -3200.0];
        let px = st.world_to_screen(rect, pt_mm);
        let back = st.screen_to_world(rect, px);
        assert!((back[0] - pt_mm[0]).abs() < 0.5);
        assert!((back[1] - pt_mm[1]).abs() < 0.5);

        // Zoom anchored at screen pixel preserves world coordinate under cursor
        let focus = Pos2::new(720.0, 260.0);
        let before = st.screen_to_world(rect, focus);
        st.zoom_at_screen(2.0, Some(focus), rect);
        let after = st.screen_to_world(rect, focus);
        assert!((before[0] - after[0]).abs() < 1.0);
        assert!((before[1] - after[1]).abs() < 1.0);

        // Per-view CAD entity scoping keeps sheet annotations isolated from 3D Real Earth & other sheets
        st.tag_entity_to_active_view(101);
        st.mode = Ortho2DViewMode::SectionX;
        st.tag_entity_to_active_view(202);
        assert!(st.is_entity_visible_in_current_view(202));
        assert!(!st.is_entity_visible_in_current_view(101));

        st.mode = Ortho2DViewMode::FloorPlan;
        st.active_level_idx = 1;
        assert!(st.is_entity_visible_in_current_view(101));
        assert!(!st.is_entity_visible_in_current_view(202));

        st.mode = Ortho2DViewMode::Earth3D;
        assert!(!st.is_entity_visible_in_current_view(101));
        assert!(!st.is_entity_visible_in_current_view(202));
        assert!(st.is_entity_visible_in_current_view(999)); // untagged / L0 entity visible
    }

    #[test]
    fn test_v105_update06_floor_plan_elevation_and_section_cut_projection() {
        let bim = BimProject::sample_bimcraft_building();
        assert!(bim.levels.len() >= 2);
        assert!(!bim.columns.is_empty());

        let elev = project_bim_elevation_or_section(
            &bim,
            Ortho2DViewMode::ElevationSouth,
            0.0,
            6000.0,
            None,
        );
        assert_eq!(elev.level_datums.len(), bim.levels.len());
        assert!(!elev.rects.is_empty());
        assert!(elev.rects.iter().all(|r| !r.is_cut));
        assert!(elev.rects.iter().any(|r| r.kind == crate::core::BimElementKind::Column));

        // Cut Section X right through the first column's Y coordinate
        let col_y = bim.columns[0].pos.1;
        let sec = project_bim_elevation_or_section(
            &bim,
            Ortho2DViewMode::SectionX,
            col_y,
            2500.0,
            None,
        );
        assert!(
            sec.rects
                .iter()
                .any(|r| r.kind == crate::core::BimElementKind::Column && r.is_cut),
            "expected column intersecting Section X cut plane at Y={col_y:.0}mm to be marked is_cut"
        );
        // Verify painter's order: non-cut background elements always precede cut elements
        let first_cut_idx = sec.rects.iter().position(|r| r.is_cut).unwrap();
        assert!(sec.rects[first_cut_idx..].iter().all(|r| r.is_cut));

        // Fit-to-BIM computes finite positive scale for both FloorPlan and Elevation
        let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(1000.0, 700.0));
        let mut st = Ortho2DViewState {
            mode: Ortho2DViewMode::ElevationSouth,
            ..Default::default()
        };
        st.fit_to_bim(&bim, None, rect);
        assert!(st.px_per_mm.is_finite() && st.px_per_mm > 0.002);
    }

    #[test]
    fn test_v105_update09_vault_recovery_prunes_corrupted_slot_and_preserves_v105_archive() {
        use crate::core::gis::RealEarthBasemapMode;
        use crate::core::VaultRecoveryStore;

        let mut canvas = UniversalCanvasState::default();
        canvas.real_earth_basemap = RealEarthBasemapMode::Hybrid;
        canvas.world_map.set_center(-6.2088, 106.8456);
        let _ = canvas.create_quick_rect_site_parcel(26.0, 20.0, 0.0);
        canvas.ortho_2d.mode = Ortho2DViewMode::SectionX;
        canvas.ortho_2d.section_cut_offset_mm = 3000.0;
        canvas.design_overrides.floor_ll_kpa = 4.5;
        canvas.design_overrides.seismic_r_factor = 6.0;

        let bim = BimProject::sample_bimcraft_building();
        let mut members = Vec::new();
        let mut vars = Vec::new();
        let archive = canvas.build_unified_archive(
            &bim,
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
        let valid_json = archive.to_pretty_json().expect("archive json");

        let mut store = VaultRecoveryStore::new();
        store.push_checkpoint("Jakarta Tower", "Valid Autosave", 24, &valid_json, false);
        store.push_checkpoint("Jakarta Tower", "Corrupt Autosave", 25, r#"{"ok":true}"#, false);
        // Simulate truncated/tampered latest checkpoint
        store.checkpoints[1].archive_json = r#"{"ok":false,"tampered":true}"#.to_string();

        let pruned = store.auto_prune_corrupted_slots();
        assert_eq!(pruned, 1);
        assert_eq!(store.checkpoints.len(), 1);
        assert!(store.latest_verified_recovery_summary().unwrap().contains("Jakarta Tower"));

        let pending = store.detect_unclean_session_on_startup().expect("valid pending");
        let (_, json_back) = store
            .get_verified_archive(Some(pending.slot_id))
            .expect("verified payload");

        let mut restored = UniversalCanvasState::default();
        let mut bim_r = bim.clone();
        restored
            .apply_unified_archive(json_back, &mut bim_r, &mut members, &mut vars)
            .expect("restore v1.0.5 archive");
        assert_eq!(restored.real_earth_basemap, RealEarthBasemapMode::Hybrid);
        assert!(restored.active_site_parcel.is_some());
        assert_eq!(restored.ortho_2d.mode, Ortho2DViewMode::SectionX);
        assert!((restored.ortho_2d.section_cut_offset_mm - 3000.0).abs() < 1e-3);
        assert!((restored.design_overrides.floor_ll_kpa - 4.5).abs() < 1e-4);
        assert!((restored.design_overrides.seismic_r_factor - 6.0).abs() < 1e-4);
    }

    #[test]
    fn test_v107_u05_parcel_aligned_rotated_2d_grids_quick_edit_and_batch_svg_pack() {
        use crate::core::gis::{
            build_rectangular_site_parcel, build_site_fitted_bim_project_with_config,
            SiteFrameConfig, SiteFrameSystem,
        };
        use crate::core::BimElementKind;

        let parcel = build_rectangular_site_parcel(
            "Rotated 25 deg Lot",
            (-6.2088, 106.8456),
            24.0,
            18.0,
            25.0,
            2.0,
        )
        .expect("rotated 25 deg parcel");
        let cfg = SiteFrameConfig {
            stories: 2,
            basement_levels: 0,
            bay_span_m: 6.0,
            story_height_m: 3.5,
            system: SiteFrameSystem::RcMomentFrame,
            align_to_parcel_edge: true,
            auto_size_sections: false,
        };
        let (mut bim, _gen) = build_site_fitted_bim_project_with_config(&parcel, &cfg);

        // Unaligned world projection loses vertical grid axes on a 25° rotated building
        let unaligned_s = project_bim_elevation_or_section_aligned(
            &bim,
            Ortho2DViewMode::ElevationSouth,
            0.0,
            6000.0,
            Some(&parcel),
            false,
        );
        assert!(
            unaligned_s.grid_axes.is_empty(),
            "expected world-axis ElevationSouth on 25° rotated frame to drop grids, got {:?}",
            unaligned_s.grid_axes
        );

        // Parcel U-V aligned projection recovers orthogonal grid axes cleanly on S & E elevations
        let aligned_s = project_bim_elevation_or_section_aligned(
            &bim,
            Ortho2DViewMode::ElevationSouth,
            0.0,
            6000.0,
            Some(&parcel),
            true,
        );
        let aligned_e = project_bim_elevation_or_section_aligned(
            &bim,
            Ortho2DViewMode::ElevationEast,
            0.0,
            6000.0,
            Some(&parcel),
            true,
        );
        assert!(
            aligned_s.grid_axes.len() >= 3,
            "expected >= 3 aligned South grid axes, got {}",
            aligned_s.grid_axes.len()
        );
        assert!(
            aligned_e.grid_axes.len() >= 3,
            "expected >= 3 aligned East grid axes, got {}",
            aligned_e.grid_axes.len()
        );

        // Exact round-trip between world XY and sheet U-V coordinates + rotated column picking
        let (origin_mm, az_rad) = resolve_ortho_alignment_frame(true, &bim, Some(&parcel));
        let col0 = bim.columns[0].clone();
        let uv = world_xy_to_sheet_uv([col0.pos.0, col0.pos.1], origin_mm, az_rad);
        let xy_back = sheet_uv_to_world_xy(uv, origin_mm, az_rad);
        assert!((xy_back[0] - col0.pos.0).abs() < 1e-6);
        assert!((xy_back[1] - col0.pos.1).abs() < 1e-6);

        let mut ortho = Ortho2DViewState::default();
        ortho.mode = Ortho2DViewMode::FloorPlan;
        ortho.align_to_parcel = true;
        ortho.active_level_idx = 0;
        let picked = pick_bim_element_in_ortho_2d(&bim, &ortho, uv, 200.0, Some(&parcel));
        assert_eq!(picked, Some((BimElementKind::Column, col0.id)));

        // Direct 2D quick resize & exact dimension setter across all 5 BIM categories
        let c_id = bim.columns[0].id;
        let cw0 = bim.columns[0].width_mm;
        assert!(quick_resize_bim_element_mm(&mut bim, (BimElementKind::Column, c_id), 50.0, 50.0).is_some());
        assert!((bim.columns[0].width_mm - (cw0 + 50.0)).abs() < 1e-6);
        assert!(set_bim_element_dimensions_mm(&mut bim, (BimElementKind::Column, c_id), 600.0, Some(500.0)).is_some());
        assert_eq!(bim.columns[0].profile_name, "C600x500");

        if let Some(r_id) = bim.runs.first().map(|r| r.id) {
            assert!(quick_resize_bim_element_mm(&mut bim, (BimElementKind::Run, r_id), 0.0, 50.0).is_some());
            assert!(set_bim_element_dimensions_mm(&mut bim, (BimElementKind::Run, r_id), 350.0, Some(650.0)).is_some());
            assert_eq!(bim.runs[0].profile_name, "B350x650");
        }
        if let Some(s_id) = bim.slabs.first().map(|s| s.id) {
            assert!(set_bim_element_dimensions_mm(&mut bim, (BimElementKind::Slab, s_id), 180.0, None).is_some());
            assert!((bim.slabs[0].thickness_mm - 180.0).abs() < 1e-6);
        }
        if let Some(f_id) = bim.footings.first().map(|f| f.id) {
            assert!(set_bim_element_dimensions_mm(&mut bim, (BimElementKind::Footing, f_id), 2000.0, Some(1800.0)).is_some());
            assert!((bim.footings[0].width_mm - 2000.0).abs() < 1e-6);
            assert!((bim.footings[0].length_mm - 1800.0).abs() < 1e-6);
        }

        // Batch 7-sheet pure-vector HTML5/SVG pack (0% raster, no double-hash strokes, deterministic SHA-256)
        let entities = vec![CanvasEntity {
            id: 901,
            pillar_badge: "DED".to_string(),
            pillar_name: "Drafting".to_string(),
            color_rgb: [244, 129, 32],
            stroke_width: 1.5,
            layer_id: String::new(),
            kind: CanvasShapeKind::Line {
                start_mm: [0.0, 0.0],
                end_mm: [4000.0, 0.0],
            },
        }];
        let pack_a = render_ortho_2d_sheet_pack_html(&bim, &ortho, &[], Some(&parcel), &entities);
        let pack_b = render_ortho_2d_sheet_pack_html(&bim, &ortho, &[], Some(&parcel), &entities);
        assert_eq!(pack_a, pack_b, "batch 2D SVG pack must be byte-deterministic");
        assert_eq!(pack_a.matches("<svg ").count(), 7, "expected 7 embedded A3 SVG sheets");
        assert!(!pack_a.contains("<image"), "2D SVG pack must remain 0% raster");
        assert!(!pack_a.contains("stroke=\"##"), "double-hash SVG stroke bug must be fixed");
        assert!(pack_a.contains("PARCEL U-V"));
        assert!(pack_a.contains("SHA-256 SEAL:"));
        assert!(pack_a.contains("stroke=\"#F48120\""));
    }
