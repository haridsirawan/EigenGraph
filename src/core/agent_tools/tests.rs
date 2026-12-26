//! Unit tests for the 42-tool deterministic engineering registry.

use super::*;
use crate::core::bim::BimProject;

#[test]
fn test_v0874_headless_tool_registry_and_execution() {
    let decls = gemini_function_declarations();
    let fn_decls = decls[0]["functionDeclarations"]
        .as_array()
        .expect("functionDeclarations array");
    assert_eq!(fn_decls.len(), 42);
    for expected in registered_tool_names() {
        assert!(
            fn_decls.iter().any(|d| d["name"].as_str() == Some(*expected)),
            "Missing tool schema for {expected}"
        );
    }

    let mut bus = BimCommandBus::from_project(BimProject::sample_bimcraft_building());
    let site = SiteEnvironmentalCoupling::default();

    let inspect = execute_headless_tool(
        &GeminiToolCall {
            name: "inspect_model".to_string(),
            args: json!({}),
        },
        &mut bus,
        &site,
        (-6.2088, 106.8456),
        0,
        false,
    );
    assert!(inspect.ok);
    assert!(inspect.result_json["counts"]["columns"].as_u64().unwrap_or(0) > 0);

    let audit = execute_headless_tool(
        &GeminiToolCall {
            name: "run_structural_audit".to_string(),
            args: json!({}),
        },
        &mut bus,
        &site,
        (-6.2088, 106.8456),
        0,
        false,
    );
    assert!(audit.ok, "Audit failed: {}", audit.summary);
    assert!(audit.result_json["min_system_eigengate"].as_f64().is_some());

    let solar = execute_headless_tool(
        &GeminiToolCall {
            name: "run_solar_ottv".to_string(),
            args: json!({ "glazing": "low_e", "shading": "louvers", "wwr_pct": 38.0 }),
        },
        &mut bus,
        &site,
        (-6.2088, 106.8456),
        0,
        false,
    );
    assert!(solar.ok);
    assert!(solar.result_json["overall_ottv_w_m2"].as_f64().unwrap_or(0.0) > 0.0);

    let daylight = execute_headless_tool(
        &GeminiToolCall {
            name: "run_daylight_analysis".to_string(),
            args: json!({ "palette": "minimalist", "typology": "office", "vlt": 0.68 }),
        },
        &mut bus,
        &site,
        (-6.2088, 106.8456),
        0,
        false,
    );
    assert!(daylight.ok);
    assert!(daylight.result_json["sda_300_50_pct"].as_f64().is_some());

    let mep = execute_headless_tool(
        &GeminiToolCall {
            name: "run_mep_systems".to_string(),
            args: json!({ "hvac_preset": "chilled_ahu", "fire_hazard": "ord_1" }),
        },
        &mut bus,
        &site,
        (-6.2088, 106.8456),
        0,
        false,
    );
    assert!(mep.ok);
    assert!(mep.result_json["hvac_cooling_tr"].as_f64().unwrap_or(0.0) > 0.0);
    assert!(mep.result_json["segment_count"].as_u64().unwrap_or(0) >= 8);

    let clash = execute_headless_tool(
        &GeminiToolCall {
            name: "run_clash_detection".to_string(),
            args: json!({ "clearance_mm": 60.0, "auto_resolve": true }),
        },
        &mut bus,
        &site,
        (-6.2088, 106.8456),
        0,
        false,
    );
    assert!(clash.ok);
    assert!(clash.result_json["recommended_plenum_drop_m"].as_f64().is_some());

    let util = execute_headless_tool(
        &GeminiToolCall {
            name: "run_urban_utilities".to_string(),
            args: json!({ "rainfall_mm_hr": 110.0, "water_capacity_lps": 80.0 }),
        },
        &mut bus,
        &site,
        (-6.2088, 106.8456),
        0,
        false,
    );
    assert!(util.ok);
    assert!(util.result_json["water_trunk_dn_mm"].as_u64().unwrap_or(0) >= 150);
    assert!(util.result_json["segment_count"].as_u64().unwrap_or(0) >= 6);

    let inter = execute_headless_tool(
        &GeminiToolCall {
            name: "evaluate_road_intersections".to_string(),
            args: json!({ "prefer_roundabouts": true }),
        },
        &mut bus,
        &site,
        (-6.2088, 106.8456),
        0,
        false,
    );
    assert!(inter.ok);
    assert!(inter.result_json["total_intersections"].as_u64().is_some());

    let promo = execute_headless_tool(
        &GeminiToolCall {
            name: "promote_city_building_to_bim".to_string(),
            args: json!({}),
        },
        &mut bus,
        &site,
        (-6.2088, 106.8456),
        0,
        false,
    );
    assert!(promo.ok && promo.mutated_bim && promo.sync_fem_and_earth);
    assert!(promo.result_json["columns"].as_u64().unwrap_or(0) >= 6);

    let col_id = bus.project.columns[0].id;
    let resize = execute_headless_tool(
        &GeminiToolCall {
            name: "resize_column".to_string(),
            args: json!({ "column_id": col_id, "width_mm": 550, "depth_mm": 550 }),
        },
        &mut bus,
        &site,
        (-6.2088, 106.8456),
        0,
        false,
    );
    assert!(resize.ok && resize.mutated_bim && resize.sync_fem_and_earth);
    assert!((bus.project.columns[0].width_mm - 550.0).abs() < 1e-6);

    let prev_levels = bus.project.levels.len();
    let story = execute_headless_tool(
        &GeminiToolCall {
            name: "add_story".to_string(),
            args: json!({ "height_mm": 3600 }),
        },
        &mut bus,
        &site,
        (-6.2088, 106.8456),
        0,
        false,
    );
    assert!(story.ok && bus.project.levels.len() == prev_levels + 1);

    let sec = execute_headless_tool(
        &GeminiToolCall {
            name: "set_section_box".to_string(),
            args: json!({ "mode": "level_cut", "z_cut_m": 4.2 }),
        },
        &mut bus,
        &site,
        (-6.2088, 106.8456),
        0,
        false,
    );
    assert!(sec.ok);
    assert!(matches!(
        sec.section_box_update,
        Some(ToolSectionBoxCommand::LevelCut { z_m: Some(z), .. }) if (z - 4.2).abs() < 1e-4
    ));

    let vg = execute_headless_tool(
        &GeminiToolCall {
            name: "set_visibility_graphics".to_string(),
            args: json!({ "mode": "set_category", "category": "columns", "locked": true, "visible": true }),
        },
        &mut bus,
        &site,
        (-6.2088, 106.8456),
        0,
        false,
    );
    assert!(vg.ok);
    assert_eq!(
        vg.vg_command,
        Some(ToolVgCommand::SetCategory {
            category: "columns".to_string(),
            visible: Some(true),
            locked: Some(true),
        })
    );

    let cad = execute_headless_tool(
        &GeminiToolCall {
            name: "manage_cad_layers".to_string(),
            args: json!({ "mode": "add", "layer_name": "S-FOUNDATION-GRID", "color_hex": "#22C55E" }),
        },
        &mut bus,
        &site,
        (-6.2088, 106.8456),
        0,
        false,
    );
    assert!(cad.ok);
    assert_eq!(
        cad.cad_layer_command,
        Some(ToolCadLayerCommand::AddLayer {
            name: "S-FOUNDATION-GRID".to_string(),
            color_rgb: [34, 197, 94],
        })
    );

    let mut ef_bus = BimCommandBus::from_project(BimProject::sample_bimcraft_building());
    let sens = execute_headless_tool(
        &GeminiToolCall {
            name: "run_eigengate_n2_sensitivity".to_string(),
            args: json!({ "open_studio": true }),
        },
        &mut ef_bus,
        &site,
        (-6.2088, 106.8456),
        0,
        false,
    );
    assert!(sens.ok, "Sensitivity failed: {}", sens.summary);
    assert_eq!(
        sens.eigenflow_command,
        Some(ToolEigenFlowCommand::OpenSensitivityAdvisor)
    );
    assert!(sens.result_json["candidates"]
        .as_array()
        .is_some_and(|a| !a.is_empty()));

    let cascade = execute_headless_tool(
        &GeminiToolCall {
            name: "run_eigenflow_cascade".to_string(),
            args: json!({ "lambda": 0.0, "show_3d": true }),
        },
        &mut ef_bus,
        &site,
        (-6.2088, 106.8456),
        0,
        false,
    );
    assert!(cascade.ok, "Cascade failed: {}", cascade.summary);
    assert!(cascade.result_json["wave_count"].as_u64().unwrap_or(0) >= 1);
    assert_eq!(
        cascade.eigenflow_command,
        Some(ToolEigenFlowCommand::RunCascade {
            disrupted_element_id: None,
            lambda: 0.0,
            show_3d: true,
        })
    );

    let bad = execute_headless_tool(
        &GeminiToolCall {
            name: "nonexistent_tool".to_string(),
            args: json!({}),
        },
        &mut bus,
        &site,
        (-6.2088, 106.8456),
        0,
        false,
    );
    assert!(!bad.ok);
    assert!(bad.result_json["error"].as_str().is_some());
}

#[test]
fn test_v106_update08_five_new_site_ortho_audit_deliverable_tools_42_total() {
    let names = registered_tool_names();
    assert_eq!(names.len(), 42);
    for t in [
        "control_real_earth",
        "manage_site_parcel_and_frame",
        "control_ortho_2d_view",
        "run_site_code_audit",
        "export_site_deliverables",
    ] {
        assert!(names.contains(&t), "missing tool {t}");
    }

    let mut bus = BimCommandBus::from_project(BimProject::sample_bimcraft_building());
    let site = SiteEnvironmentalCoupling::default();

    let re = execute_headless_tool(
        &GeminiToolCall {
            name: "control_real_earth".to_string(),
            args: json!({"basemap": "hybrid", "contours_enabled": true, "slope_hazard_enabled": true}),
        },
        &mut bus,
        &site,
        (-6.2088, 106.8456),
        0,
        false,
    );
    assert!(re.ok && re.real_earth_command.is_some());

    let sp = execute_headless_tool(
        &GeminiToolCall {
            name: "manage_site_parcel_and_frame".to_string(),
            args: json!({"name": "Lot 8", "width_m": 24.0, "depth_m": 18.0, "stories": 4, "system": "dual", "basement_levels": 1}),
        },
        &mut bus,
        &site,
        (-6.2088, 106.8456),
        0,
        false,
    );
    assert!(sp.ok && sp.mutated_bim && sp.site_parcel_command.is_some());

    let o2 = execute_headless_tool(
        &GeminiToolCall {
            name: "control_ortho_2d_view".to_string(),
            args: json!({"mode": "plan", "show_dcr_colors": true, "show_auto_dimensions": true, "export_svg": true}),
        },
        &mut bus,
        &site,
        (-6.2088, 106.8456),
        0,
        false,
    );
    assert!(o2.ok && o2.ortho_2d_command.is_some());

    let sa = execute_headless_tool(
        &GeminiToolCall {
            name: "run_site_code_audit".to_string(),
            args: json!({"auto_size_to_pass": false, "open_calc_trace": true, "export_sheet_s123": true}),
        },
        &mut bus,
        &site,
        (-6.2088, 106.8456),
        0,
        false,
    );
    assert!(sa.ok && sa.site_audit_command.is_some());
    assert_eq!(sa.result_json["calc_trace_count"], 11);

    let ex = execute_headless_tool(
        &GeminiToolCall {
            name: "export_site_deliverables".to_string(),
            args: json!({"kind": "audit_csv"}),
        },
        &mut bus,
        &site,
        (-6.2088, 106.8456),
        0,
        false,
    );
    assert!(ex.ok && ex.deliverable_export_command.is_some());

    let bad_ex = execute_headless_tool(
        &GeminiToolCall {
            name: "export_site_deliverables".to_string(),
            args: json!({"kind": "dxf"}),
        },
        &mut bus,
        &site,
        (-6.2088, 106.8456),
        0,
        false,
    );
    assert!(!bad_ex.ok);
}
