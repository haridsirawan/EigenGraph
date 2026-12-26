//! Deterministic execution dispatcher for all 42 registered GeoBIM & structural engineering tools.

use super::*;

/// Executes a structured engineering tool call with optional urban GIS scene & TIN terrain context.
#[allow(clippy::too_many_arguments)]
pub fn execute_headless_tool_with_city(
    call: &GeminiToolCall,
    bim_bus: &mut BimCommandBus,
    site: &SiteEnvironmentalCoupling,
    site_lat_lon: (f64, f64),
    active_story_idx: usize,
    section_box_enabled: bool,
    city_scene: Option<&crate::core::gis::IfcxCityScene>,
    tin: Option<&crate::core::gis::TinSurfaceMesh>,
    sea_level_m: f32,
) -> ToolExecutionOutcome {
    let name = call.name.trim();
    match name {
        "inspect_model" => {
            let include_elements = call
                .args
                .get("include_elements")
                .and_then(|v| v.as_bool())
                .unwrap_or(true);
            let proj = &bim_bus.project;
            let mut lvls = proj.levels.clone();
            lvls.sort_by(|a, b| a.elevation_mm.total_cmp(&b.elevation_mm));
            let levels_json: Vec<Value> = lvls
                .iter()
                .map(|l| {
                    json!({
                        "id": l.id,
                        "name": l.name,
                        "elevation_m": (l.elevation_mm * 0.001 * 100.0).round() / 100.0
                    })
                })
                .collect();
            let cols_json: Vec<Value> = if include_elements {
                proj.columns
                    .iter()
                    .take(24)
                    .map(|c| {
                        json!({
                            "id": c.id,
                            "name": c.name,
                            "width_mm": c.width_mm,
                            "depth_mm": c.depth_mm,
                            "profile": c.profile_name
                        })
                    })
                    .collect()
            } else {
                Vec::new()
            };
            let beams_json: Vec<Value> = if include_elements {
                proj.runs
                    .iter()
                    .take(24)
                    .map(|r| {
                        json!({
                            "id": r.id,
                            "name": r.name,
                            "width_mm": r.width_mm,
                            "depth_mm": r.depth_mm,
                            "profile": r.profile_name
                        })
                    })
                    .collect()
            } else {
                Vec::new()
            };
            let walls_json: Vec<Value> = if include_elements {
                proj.walls
                    .iter()
                    .take(24)
                    .map(|w| {
                        json!({
                            "id": w.id,
                            "name": w.name,
                            "base_level_id": w.base_level_id,
                            "start_m": [(w.start.0 * 0.001 * 100.0).round() / 100.0, (w.start.1 * 0.001 * 100.0).round() / 100.0],
                            "end_m": [(w.end.0 * 0.001 * 100.0).round() / 100.0, (w.end.1 * 0.001 * 100.0).round() / 100.0],
                            "length_m": (w.length_mm() * 0.001 * 100.0).round() / 100.0,
                            "thickness_mm": w.thickness_mm,
                            "is_structural": w.is_structural,
                            "openings_count": w.openings.len(),
                        })
                    })
                    .collect()
            } else {
                Vec::new()
            };
            let slabs_json: Vec<Value> = if include_elements {
                proj.slabs
                    .iter()
                    .take(12)
                    .map(|s| {
                        json!({
                            "id": s.id,
                            "name": s.name,
                            "level_id": s.level_id,
                            "thickness_mm": s.thickness_mm,
                            "is_roof": s.is_roof,
                            "roof_slope_deg": s.roof_slope_deg,
                        })
                    })
                    .collect()
            } else {
                Vec::new()
            };
            let footings_json: Vec<Value> = if include_elements {
                proj.footings
                    .iter()
                    .take(16)
                    .map(|f| {
                        json!({
                            "id": f.id,
                            "name": f.name,
                            "pos_m": [(f.pos.0 * 0.001 * 100.0).round() / 100.0, (f.pos.1 * 0.001 * 100.0).round() / 100.0],
                            "width_mm": f.width_mm,
                            "length_mm": f.length_mm,
                            "thickness_mm": f.thickness_mm,
                        })
                    })
                    .collect()
            } else {
                Vec::new()
            };
            let plan_extents_m = proj.plan_extents_mm().map(|([min_x, min_y], [max_x, max_y])| {
                json!({
                    "min_m": [min_x * 0.001, min_y * 0.001],
                    "max_m": [max_x * 0.001, max_y * 0.001],
                })
            });
            let curved_walls = proj.walls.iter().filter(|w| w.is_curved()).count();
            let curved_runs = proj.runs.iter().filter(|r| r.is_curved()).count();
            let curved_slabs = proj.slabs.iter().filter(|s| s.is_curved()).count();
            let topo = crate::core::bim_topology::BimTopologyGraph::from_bim_project(
                proj,
                crate::core::bim_topology::DEFAULT_JUNCTION_WELD_TOL_MM,
            );
            let (j_free, j_l, j_t, j_hub, j_iso) = topo.junction_stats();
            let summary = format!(
                "{}: {} elements ({} cols, {} beams, {} walls, {} slabs, {} footings), {} levels",
                proj.project_name,
                proj.element_count(),
                proj.columns.len(),
                proj.runs.len(),
                proj.walls.len(),
                proj.slabs.len(),
                proj.footings.len(),
                proj.levels.len()
            );
            ToolExecutionOutcome {
                name: name.to_string(),
                ok: true,
                summary,
                result_json: json!({
                    "ok": true,
                    "project_name": proj.project_name,
                    "element_count": proj.element_count(),
                    "counts": {
                        "levels": proj.levels.len(),
                        "columns": proj.columns.len(),
                        "beams": proj.runs.len(),
                        "walls": proj.walls.len(),
                        "slabs": proj.slabs.len(),
                        "footings": proj.footings.len(),
                    },
                    "fluid_bim": {
                        "curved_walls": curved_walls,
                        "curved_runs": curved_runs,
                        "curved_slabs": curved_slabs,
                        "junctions": {
                            "total": topo.junctions.len(),
                            "free_ends": j_free,
                            "corners_l": j_l,
                            "tee": j_t,
                            "hub_cross": j_hub,
                            "isolated_points": j_iso,
                        }
                    },
                    "plan_extents_m": plan_extents_m,
                    "site": {
                        "label": site.site_label,
                        "lat_deg": site_lat_lon.0,
                        "lon_deg": site_lat_lon.1,
                        "elevation_m": site.elevation_m,
                        "seismic_pga_ss_g": site.seismic_pga_ss_g,
                        "design_wind_ms": site.design_wind_ms,
                    },
                    "active_story_idx": active_story_idx,
                    "section_box_enabled": section_box_enabled,
                    "levels": levels_json,
                    "columns_sample": cols_json,
                    "beams_sample": beams_json,
                    "walls_sample": walls_json,
                    "slabs_sample": slabs_json,
                    "footings_sample": footings_json,
                }),
                mutated_bim: false,
                sync_fem_and_earth: false,
                fit_camera: false,
                section_box_update: None,
                fly_target: None,
                vg_command: None,
                cad_layer_command: None,
                eigenflow_command: None,
                research_command: None,
                force_diagram_command: None,
                measurement_command: None,
                drift_slab_command: None,
                loads_grids_command: None,
                camera_sun_command: None,
                real_earth_command: None,
                site_parcel_command: None,
                ortho_2d_command: None,
                site_audit_command: None,
                deliverable_export_command: None,
                pareto_code_command: None,
                collab_bcf_command: None,
                drainage_command: None,
                borehole_viewcube_command: None,
            }
        }
        "run_structural_audit" => {
            if bim_bus.project.is_empty() {
                return ToolExecutionOutcome::err(
                    name,
                    "Active BIM project is empty; add columns/beams or adopt a massing first.",
                );
            }
            let model = bim_bus.project.to_structural_model();
            if model.elements.is_empty() {
                return ToolExecutionOutcome::err(
                    name,
                    "No analytical 3D frame elements found in active BIM project.",
                );
            }
            match EigenGateEngine::evaluate_redundancy(&model) {
                Ok(eval) => {
                    let max_dcr = eval
                        .member_results
                        .iter()
                        .map(|m| m.utilization_initial)
                        .fold(0.0_f64, f64::max);
                    let top_critical: Vec<Value> = eval
                        .member_results
                        .iter()
                        .take(8)
                        .map(|m| {
                            json!({
                                "member_id": m.member_id,
                                "name": m.member_name,
                                "dcr": (m.utilization_initial * 1000.0).round() / 1000.0,
                                "eigengate_ari": (m.eigengate * 1000.0).round() / 1000.0,
                            })
                        })
                        .collect();
                    let summary = format!(
                        "FEM+EigenGate Audit: {} members, Max DCR={:.1}%, Min ARI={:.3}, Critical={}",
                        eval.member_results.len(),
                        max_dcr * 100.0,
                        eval.min_system_eigengate,
                        eval.critical_members_count
                    );
                    ToolExecutionOutcome {
                        name: name.to_string(),
                        ok: true,
                        summary,
                        result_json: json!({
                            "ok": true,
                            "kinematic_stable": eval.kinematic_guard.is_stable,
                            "member_count": eval.member_results.len(),
                            "max_dcr": max_dcr,
                            "max_dcr_pct": max_dcr * 100.0,
                            "min_system_eigengate": eval.min_system_eigengate,
                            "average_eigengate": eval.average_eigengate,
                            "critical_members_count": eval.critical_members_count,
                            "members_sample": top_critical,
                        }),
                        mutated_bim: false,
                        sync_fem_and_earth: false,
                        fit_camera: false,
                        section_box_update: None,
                        fly_target: None,
                        vg_command: None,
                        cad_layer_command: None,
                eigenflow_command: None,
                research_command: None,
                force_diagram_command: None,
                measurement_command: None,
                drift_slab_command: None,
                loads_grids_command: None,
                camera_sun_command: None,
                real_earth_command: None,
                site_parcel_command: None,
                ortho_2d_command: None,
                site_audit_command: None,
                deliverable_export_command: None,
                pareto_code_command: None,
                collab_bcf_command: None,
                drainage_command: None,
                borehole_viewcube_command: None,
                    }
                }
                Err(err) => ToolExecutionOutcome::err(name, err),
            }
        }
        "run_solar_ottv" => {
            let mut cfg = SolarEnvelopeConfig::default();
            if let Some(glazing) = call.args.get("glazing").and_then(|v| v.as_str()) {
                let preset = match glazing.trim().to_ascii_lowercase().as_str() {
                    "clear" | "clear_single" => GlazingPerformancePreset::ClearSingle,
                    "tinted" | "tinted_double" => GlazingPerformancePreset::TintedDouble,
                    "triple" | "triple_high_perf" => GlazingPerformancePreset::TripleHighPerf,
                    _ => GlazingPerformancePreset::LowESpectrallySelective,
                };
                cfg.apply_glazing(preset);
            }
            if let Some(shading) = call.args.get("shading").and_then(|v| v.as_str()) {
                cfg.shading_strategy = match shading.trim().to_ascii_lowercase().as_str() {
                    "none" => SolarShadingStrategy::None,
                    "fins" | "vertical_fins" => SolarShadingStrategy::VerticalFins,
                    "louvers" | "eggcrate" => SolarShadingStrategy::EggCrateLouvers,
                    _ => SolarShadingStrategy::HorizontalOverhang,
                };
            }
            if let Some(wwr) = arg_f64(&call.args, "wwr_pct") {
                cfg.wwr_pct = wwr.clamp(10.0, 85.0);
            }
            if let Some(hr) = arg_f64(&call.args, "hour_local") {
                cfg.inspection_hour_local = hr.clamp(6.0, 18.0);
            }
            let rep = evaluate_solar_envelope(&bim_bus.project, Some(site), None, &cfg);
            let summary = format!(
                "Solar OTTV={:.1} W/m² (SNI 6389 <= {:.0}: {}), RTTV={:.1} W/m², Cooling={:.1} kWh/m²/yr",
                rep.overall_ottv_w_m2,
                rep.config.ottv_limit_w_m2,
                if rep.sni_6389_compliant { "PASS" } else { "FAIL" },
                rep.rttv_roof_w_m2,
                rep.annual_cooling_kwh_m2
            );
            ToolExecutionOutcome {
                name: name.to_string(),
                ok: true,
                summary,
                result_json: json!({
                    "ok": true,
                    "overall_ottv_w_m2": rep.overall_ottv_w_m2,
                    "rttv_roof_w_m2": rep.rttv_roof_w_m2,
                    "ottv_limit_w_m2": rep.config.ottv_limit_w_m2,
                    "sni_6389_compliant": rep.sni_6389_compliant,
                    "annual_cooling_kwh_m2": rep.annual_cooling_kwh_m2,
                    "peak_solar_load_kw": rep.peak_solar_load_kw,
                    "worst_orientation": rep.worst_orientation,
                    "verdict": rep.summary_verdict,
                }),
                mutated_bim: false,
                sync_fem_and_earth: false,
                fit_camera: false,
                section_box_update: None,
                fly_target: None,
                vg_command: None,
                cad_layer_command: None,
                eigenflow_command: None,
                research_command: None,
                force_diagram_command: None,
                measurement_command: None,
                drift_slab_command: None,
                loads_grids_command: None,
                camera_sun_command: None,
                real_earth_command: None,
                site_parcel_command: None,
                ortho_2d_command: None,
                site_audit_command: None,
                deliverable_export_command: None,
                pareto_code_command: None,
                collab_bcf_command: None,
                drainage_command: None,
                borehole_viewcube_command: None,
            }
        }
        "run_daylight_analysis" => {
            let mut cfg = DaylightInteriorConfig::default();
            if let Some(pal) = call.args.get("palette").and_then(|v| v.as_str()) {
                cfg.finish_palette = match pal.trim().to_ascii_lowercase().as_str() {
                    "timber" => InteriorFinishPalette::ExecutiveWarmTimber,
                    "concrete" => InteriorFinishPalette::IndustrialExposedConcrete,
                    "cleanroom" | "healthcare" => InteriorFinishPalette::HealthcareCleanroom,
                    _ => InteriorFinishPalette::MinimalistDaylight,
                };
            }
            if let Some(typ) = call.args.get("typology").and_then(|v| v.as_str()) {
                cfg.space_typology = match typ.trim().to_ascii_lowercase().as_str() {
                    "classroom" => InteriorSpaceTypology::Classroom,
                    "healthcare" | "clinic" => InteriorSpaceTypology::HealthcareWard,
                    "retail" => InteriorSpaceTypology::RetailShowroom,
                    "residential" => InteriorSpaceTypology::ResidentialSuite,
                    _ => InteriorSpaceTypology::OpenOffice,
                };
            }
            if let Some(vlt) = arg_f64(&call.args, "vlt") {
                cfg.visible_transmittance_vlt = vlt.clamp(0.20, 0.88);
            }
            let rep = evaluate_daylight_interior(&bim_bus.project, Some(site), None, None, &cfg);
            let summary = format!(
                "Daylight: sDA={:.1}%, ASE={:.1}%, DGP={:.2}, LEED v4.1={} pts",
                rep.sda_300_50_pct, rep.ase_1000_250_pct, rep.peak_dgp_glare, rep.leed_v41_credits
            );
            ToolExecutionOutcome {
                name: name.to_string(),
                ok: true,
                summary,
                result_json: json!({
                    "ok": true,
                    "mean_lux": rep.mean_lux,
                    "mean_daylight_factor_pct": rep.mean_daylight_factor_pct,
                    "sda_300_50_pct": rep.sda_300_50_pct,
                    "ase_1000_250_pct": rep.ase_1000_250_pct,
                    "udi_300_3000_pct": rep.udi_300_3000_pct,
                    "peak_dgp_glare": rep.peak_dgp_glare,
                    "leed_v41_credits": rep.leed_v41_credits,
                    "en_17037_compliant": rep.en_17037_compliant,
                    "verdict": rep.summary_verdict,
                }),
                mutated_bim: false,
                sync_fem_and_earth: false,
                fit_camera: false,
                section_box_update: None,
                fly_target: None,
                vg_command: None,
                cad_layer_command: None,
                eigenflow_command: None,
                research_command: None,
                force_diagram_command: None,
                measurement_command: None,
                drift_slab_command: None,
                loads_grids_command: None,
                camera_sun_command: None,
                real_earth_command: None,
                site_parcel_command: None,
                ortho_2d_command: None,
                site_audit_command: None,
                deliverable_export_command: None,
                pareto_code_command: None,
                collab_bcf_command: None,
                drainage_command: None,
                borehole_viewcube_command: None,
            }
        }
        "run_mep_systems" => {
            use crate::core::mep_engine::{
                evaluate_mep_systems, FireHazardClass, HvacSystemPreset, MepSystemsConfig,
            };
            let solar_rep =
                evaluate_solar_envelope(&bim_bus.project, Some(site), None, &SolarEnvelopeConfig::default());
            let mut cfg = MepSystemsConfig::default();
            if let Some(hp) = call.args.get("hvac_preset").and_then(|v| v.as_str()) {
                cfg.hvac_preset = match hp.trim().to_ascii_lowercase().as_str() {
                    "chilled_ahu" | "ahu" | "chiller" => HvacSystemPreset::ChilledWaterAhu,
                    "packaged_dx" | "dx" => HvacSystemPreset::PackagedDxDucted,
                    _ => HvacSystemPreset::VrfInverter,
                };
            }
            if let Some(fh) = call.args.get("fire_hazard").and_then(|v| v.as_str()) {
                cfg.fire_hazard = match fh.trim().to_ascii_lowercase().as_str() {
                    "ord_1" | "ordinary_1" | "ord1" => FireHazardClass::OrdinaryHazardGroup1,
                    "ord_2" | "ordinary_2" | "ord2" => FireHazardClass::OrdinaryHazardGroup2,
                    _ => FireHazardClass::LightHazard,
                };
            }
            if let Some(occ) = arg_f64(&call.args, "occupant_density_m2") {
                cfg.occupant_density_m2_per_person = occ.clamp(4.0, 35.0);
            }
            let rep = evaluate_mep_systems(&bim_bus.project, Some(site), Some(&solar_rep), &cfg);
            ToolExecutionOutcome {
                name: name.to_string(),
                ok: true,
                summary: rep.summary_verdict.clone(),
                result_json: json!({
                    "ok": true,
                    "stories": rep.stories,
                    "total_gfa_m2": rep.total_gfa_m2,
                    "hvac_cooling_tr": rep.cooling_tr,
                    "hvac_duct_w_mm": rep.duct_width_mm,
                    "hvac_duct_h_mm": rep.duct_height_mm,
                    "plumbing_pipe_dn_mm": rep.plumbing_pipe_dn_mm,
                    "elec_demand_kva": rep.elec_demand_kva,
                    "elec_breaker_at": rep.elec_breaker_at,
                    "elec_voltage_drop_pct": rep.elec_voltage_drop_pct,
                    "fire_pump_flow_lpm": rep.fire.fire_pump_flow_lpm,
                    "sprinkler_heads": rep.fire.total_sprinkler_heads,
                    "segment_count": rep.segments_3d.len(),
                    "estimated_mep_cost_usd": rep.estimated_mep_cost_usd,
                    "all_codes_compliant": rep.all_codes_compliant,
                }),
                mutated_bim: false,
                sync_fem_and_earth: false,
                fit_camera: false,
                section_box_update: None,
                fly_target: None,
                vg_command: None,
                cad_layer_command: None,
                eigenflow_command: None,
                research_command: None,
                force_diagram_command: None,
                measurement_command: None,
                drift_slab_command: None,
                loads_grids_command: None,
                camera_sun_command: None,
                real_earth_command: None,
                site_parcel_command: None,
                ortho_2d_command: None,
                site_audit_command: None,
                deliverable_export_command: None,
                pareto_code_command: None,
                collab_bcf_command: None,
                drainage_command: None,
                borehole_viewcube_command: None,
            }
        }
        "run_clash_detection" => {
            use crate::core::clash_engine::{evaluate_spatial_clashes, SpatialClashConfig};
            use crate::core::mep_engine::{evaluate_mep_systems, MepSystemsConfig};
            let solar_rep = evaluate_solar_envelope(
                &bim_bus.project,
                Some(site),
                None,
                &SolarEnvelopeConfig::default(),
            );
            let mut mep_cfg = MepSystemsConfig::default();
            let mut clash_cfg = SpatialClashConfig::default();
            if let Some(tol) = arg_f64(&call.args, "clearance_mm") {
                clash_cfg.clearance_tolerance_mm = tol.clamp(10.0, 250.0);
            }
            let auto_resolve = call
                .args
                .get("auto_resolve")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let mep_rep =
                evaluate_mep_systems(&bim_bus.project, Some(site), Some(&solar_rep), &mep_cfg);
            let mut clash_rep = evaluate_spatial_clashes(&bim_bus.project, &mep_rep, &clash_cfg);
            if auto_resolve && clash_rep.recommended_plenum_drop_m > mep_cfg.plenum_drop_below_slab_m {
                mep_cfg.plenum_drop_below_slab_m = clash_rep.recommended_plenum_drop_m;
                let mep_fixed =
                    evaluate_mep_systems(&bim_bus.project, Some(site), Some(&solar_rep), &mep_cfg);
                clash_rep = evaluate_spatial_clashes(&bim_bus.project, &mep_fixed, &clash_cfg);
            }
            let top_clashes: Vec<Value> = clash_rep
                .clashes
                .iter()
                .take(8)
                .map(|c| {
                    json!({
                        "bcf_guid": c.bcf_guid,
                        "severity": c.severity.short_label(),
                        "pair": format!("{} vs {}", c.element_a_tag, c.element_b_tag),
                        "penetration_mm": c.penetration_mm,
                        "action": c.recommended_action,
                    })
                })
                .collect();
            ToolExecutionOutcome {
                name: name.to_string(),
                ok: true,
                summary: clash_rep.summary_verdict.clone(),
                result_json: json!({
                    "ok": true,
                    "hard_clashes": clash_rep.hard_clashes,
                    "clearance_warnings": clash_rep.clearance_warnings,
                    "sleeve_advisories": clash_rep.sleeve_advisories,
                    "max_penetration_mm": clash_rep.max_penetration_mm,
                    "recommended_plenum_drop_m": clash_rep.recommended_plenum_drop_m,
                    "coordination_pass": clash_rep.coordination_pass,
                    "auto_resolved": auto_resolve,
                    "top_clashes": top_clashes,
                }),
                mutated_bim: false,
                sync_fem_and_earth: false,
                fit_camera: false,
                section_box_update: None,
                fly_target: None,
                vg_command: None,
                cad_layer_command: None,
                eigenflow_command: None,
                research_command: None,
                force_diagram_command: None,
                measurement_command: None,
                drift_slab_command: None,
                loads_grids_command: None,
                camera_sun_command: None,
                real_earth_command: None,
                site_parcel_command: None,
                ortho_2d_command: None,
                site_audit_command: None,
                deliverable_export_command: None,
                pareto_code_command: None,
                collab_bcf_command: None,
                drainage_command: None,
                borehole_viewcube_command: None,
            }
        }
        "run_urban_utilities" => {
            use crate::core::gis::{
                evaluate_urban_utilities, IfcxCityScene, UrbanUtilitiesConfig,
            };
            let mut cfg = UrbanUtilitiesConfig::default();
            if let Some(r) = arg_f64(&call.args, "rainfall_mm_hr") {
                cfg.design_rainfall_mm_hr = r.clamp(20.0, 240.0);
            }
            if let Some(w) = arg_f64(&call.args, "water_capacity_lps") {
                cfg.water_supply_capacity_lps = w.clamp(10.0, 1500.0);
            }
            if let Some(s) = arg_f64(&call.args, "sewer_capacity_lps") {
                cfg.sewer_plant_capacity_lps = s.clamp(20.0, 4000.0);
            }
            if let Some(mva) = arg_f64(&call.args, "substation_mva") {
                cfg.substation_capacity_mva = mva.clamp(1.0, 250.0);
            }
            let fallback_city = IfcxCityScene::default();
            let city = city_scene.unwrap_or(&fallback_city);
            let rep = evaluate_urban_utilities(
                city,
                &bim_bus.project,
                tin,
                sea_level_m,
                Some(site),
                &cfg,
            );
            let b = &rep.balance;
            ToolExecutionOutcome {
                name: name.to_string(),
                ok: true,
                summary: rep.summary_verdict.clone(),
                result_json: json!({
                    "ok": true,
                    "road_corridor_count": rep.road_corridor_count,
                    "connected_parcels": rep.connected_parcels,
                    "water_peak_demand_lps": b.water_peak_demand_lps,
                    "water_utilization_pct": b.water_utilization_pct,
                    "water_trunk_dn_mm": b.water_trunk_dn_mm,
                    "sewer_total_demand_lps": b.total_drainage_demand_lps,
                    "sewer_utilization_pct": b.sewer_utilization_pct,
                    "sewer_trunk_dn_mm": b.sewer_trunk_dn_mm,
                    "power_demand_mva": b.power_demand_mva,
                    "power_utilization_pct": b.power_utilization_pct,
                    "mv_cable_mm2": b.mv_cable_mm2,
                    "estimated_infra_capex_usd": rep.estimated_infra_capex_usd,
                    "all_utilities_adequate": rep.all_utilities_adequate,
                    "segment_count": rep.segments_3d.len(),
                }),
                mutated_bim: false,
                sync_fem_and_earth: false,
                fit_camera: false,
                section_box_update: None,
                fly_target: None,
                vg_command: None,
                cad_layer_command: None,
                eigenflow_command: None,
                research_command: None,
                force_diagram_command: None,
                measurement_command: None,
                drift_slab_command: None,
                loads_grids_command: None,
                camera_sun_command: None,
                real_earth_command: None,
                site_parcel_command: None,
                ortho_2d_command: None,
                site_audit_command: None,
                deliverable_export_command: None,
                pareto_code_command: None,
                collab_bcf_command: None,
                drainage_command: None,
                borehole_viewcube_command: None,
            }
        }
        "evaluate_road_intersections" => {
            use crate::core::gis::{
                detect_and_evaluate_road_intersections, CityIntersectionConfig, IfcxCityScene,
            };
            let mut cfg = CityIntersectionConfig::default();
            if let Some(rb) = call
                .args
                .get("prefer_roundabouts")
                .and_then(|v| v.as_bool())
            {
                cfg.prefer_roundabouts = rb;
            }
            if let Some(sr) = arg_f64(&call.args, "snap_radius_m") {
                cfg.snap_radius_m = sr.clamp(4.0, 24.0);
            }
            let fallback_city = IfcxCityScene::default();
            let city = city_scene.unwrap_or(&fallback_city);
            let rep = detect_and_evaluate_road_intersections(city, tin, sea_level_m, &cfg);
            let junctions: Vec<Value> = rep
                .intersections
                .iter()
                .take(8)
                .map(|j| {
                    json!({
                        "name": j.name,
                        "kind": j.kind.short_label(),
                        "branches": j.branch_count,
                        "peak_vph": j.peak_vph,
                        "avg_delay_sec": j.avg_delay_sec,
                        "los": j.los.short_label(),
                    })
                })
                .collect();
            ToolExecutionOutcome {
                name: name.to_string(),
                ok: true,
                summary: rep.summary_verdict.clone(),
                result_json: json!({
                    "ok": true,
                    "total_intersections": rep.total_intersections,
                    "roundabout_count": rep.roundabout_count,
                    "signalized_count": rep.signalized_count,
                    "worst_los": rep.worst_los.short_label(),
                    "avg_delay_sec": rep.avg_delay_sec,
                    "all_los_acceptable": rep.all_los_acceptable,
                    "junctions": junctions,
                }),
                mutated_bim: false,
                sync_fem_and_earth: false,
                fit_camera: false,
                section_box_update: None,
                fly_target: None,
                vg_command: None,
                cad_layer_command: None,
                eigenflow_command: None,
                research_command: None,
                force_diagram_command: None,
                measurement_command: None,
                drift_slab_command: None,
                loads_grids_command: None,
                camera_sun_command: None,
                real_earth_command: None,
                site_parcel_command: None,
                ortho_2d_command: None,
                site_audit_command: None,
                deliverable_export_command: None,
                pareto_code_command: None,
                collab_bcf_command: None,
                drainage_command: None,
                borehole_viewcube_command: None,
            }
        }
        "promote_city_building_to_bim" => {
            use crate::core::gis::{
                promote_city_building_to_bim, IfcxSpatialZone, IfcxZoneKind, ZoneDensityTier,
            };
            let requested_id = arg_usize(&call.args, "zone_id");
            let candidate_zone = city_scene
                .and_then(|c| {
                    if let Some(zid) = requested_id {
                        c.zones.iter().find(|z| z.id == zid).cloned()
                    } else {
                        c.zones
                            .iter()
                            .filter(|z| Some(z.id) != c.promoted_zone_id)
                            .filter_map(|z| z.synthesize_procedural_building().map(|b| (z, b.gfa_m2)))
                            .max_by(|a, b| a.1.total_cmp(&b.1))
                            .map(|(z, _)| z.clone())
                    }
                })
                .unwrap_or_else(|| IfcxSpatialZone {
                    id: requested_id.unwrap_or(1),
                    name: "Zone_Com_Promo".to_string(),
                    kind: IfcxZoneKind::Commercial,
                    center_enu_m: [0.0, 0.0],
                    width_m: 28.0,
                    depth_m: 24.0,
                    rotation_deg: 0.0,
                    synthesize_context_towers: true,
                    tree_density: 2,
                    density: ZoneDensityTier::MediumDensity,
                });
            let Some((new_bim, summary)) =
                promote_city_building_to_bim(&candidate_zone, site_lat_lon)
            else {
                return ToolExecutionOutcome::err(
                    name,
                    "Selected parcel does not contain a promotable procedural building.",
                );
            };
            bim_bus.project = new_bim;
            ToolExecutionOutcome {
                name: name.to_string(),
                ok: true,
                summary: summary.summary_line.clone(),
                result_json: json!({
                    "ok": true,
                    "zone_id": summary.zone_id,
                    "building_name": summary.building_name,
                    "zone_kind": summary.zone_kind_label,
                    "floors": summary.floors,
                    "gfa_m2": summary.gfa_m2,
                    "columns": summary.columns,
                    "beams": summary.beams,
                    "walls": summary.walls,
                    "levels": summary.levels,
                }),
                mutated_bim: true,
                sync_fem_and_earth: true,
                fit_camera: true,
                section_box_update: None,
                fly_target: Some((summary.target_lat_lon.0, summary.target_lat_lon.1, 17.8)),
                vg_command: None,
                cad_layer_command: None,
                eigenflow_command: None,
                research_command: None,
                force_diagram_command: None,
                measurement_command: None,
                drift_slab_command: None,
                loads_grids_command: None,
                camera_sun_command: None,
                real_earth_command: None,
                site_parcel_command: None,
                ortho_2d_command: None,
                site_audit_command: None,
                deliverable_export_command: None,
                pareto_code_command: None,
                collab_bcf_command: None,
                drainage_command: None,
                borehole_viewcube_command: None,
            }
        }
        "resize_column" => {
            let Some(column_id) = arg_usize(&call.args, "column_id") else {
                return ToolExecutionOutcome::err(name, "Missing integer argument 'column_id'.");
            };
            let Some(width_mm) = arg_f64(&call.args, "width_mm") else {
                return ToolExecutionOutcome::err(name, "Missing numeric argument 'width_mm'.");
            };
            let Some(depth_mm) = arg_f64(&call.args, "depth_mm") else {
                return ToolExecutionOutcome::err(name, "Missing numeric argument 'depth_mm'.");
            };
            let rot = bim_bus
                .project
                .columns
                .iter()
                .find(|c| c.id == column_id)
                .map(|c| c.rotation_deg)
                .unwrap_or(0.0);
            let w = width_mm.clamp(150.0, 2500.0);
            let d = depth_mm.clamp(150.0, 2500.0);
            let profile_name = format!("RC {:.0}x{:.0}", w, d);
            match bim_bus.execute(BimCommand::ResizeColumn {
                column_id,
                width_mm: w,
                depth_mm: d,
                rotation_deg: rot,
                profile_name: profile_name.clone(),
            }) {
                Ok(msg) => ToolExecutionOutcome {
                    name: name.to_string(),
                    ok: true,
                    summary: msg.clone(),
                    result_json: json!({
                        "ok": true,
                        "column_id": column_id,
                        "width_mm": w,
                        "depth_mm": d,
                        "profile": profile_name,
                        "message": msg,
                    }),
                    mutated_bim: true,
                    sync_fem_and_earth: true,
                    fit_camera: false,
                    section_box_update: None,
                    fly_target: None,
                    vg_command: None,
                    cad_layer_command: None,
                eigenflow_command: None,
                research_command: None,
                force_diagram_command: None,
                measurement_command: None,
                drift_slab_command: None,
                loads_grids_command: None,
                camera_sun_command: None,
                real_earth_command: None,
                site_parcel_command: None,
                ortho_2d_command: None,
                site_audit_command: None,
                deliverable_export_command: None,
                pareto_code_command: None,
                collab_bcf_command: None,
                drainage_command: None,
                borehole_viewcube_command: None,
                },
                Err(err) => ToolExecutionOutcome::err(name, err),
            }
        }
        "resize_beam" => {
            let Some(run_id) = arg_usize(&call.args, "run_id") else {
                return ToolExecutionOutcome::err(name, "Missing integer argument 'run_id'.");
            };
            let Some(width_mm) = arg_f64(&call.args, "width_mm") else {
                return ToolExecutionOutcome::err(name, "Missing numeric argument 'width_mm'.");
            };
            let Some(depth_mm) = arg_f64(&call.args, "depth_mm") else {
                return ToolExecutionOutcome::err(name, "Missing numeric argument 'depth_mm'.");
            };
            let w = width_mm.clamp(120.0, 2000.0);
            let d = depth_mm.clamp(150.0, 2500.0);
            let profile_name = format!("RC {:.0}x{:.0}", w, d);
            match bim_bus.execute(BimCommand::ResizeRun {
                run_id,
                width_mm: w,
                depth_mm: d,
                profile_name: profile_name.clone(),
            }) {
                Ok(msg) => ToolExecutionOutcome {
                    name: name.to_string(),
                    ok: true,
                    summary: msg.clone(),
                    result_json: json!({
                        "ok": true,
                        "run_id": run_id,
                        "width_mm": w,
                        "depth_mm": d,
                        "profile": profile_name,
                        "message": msg,
                    }),
                    mutated_bim: true,
                    sync_fem_and_earth: true,
                    fit_camera: false,
                    section_box_update: None,
                    fly_target: None,
                    vg_command: None,
                    cad_layer_command: None,
                eigenflow_command: None,
                research_command: None,
                force_diagram_command: None,
                measurement_command: None,
                drift_slab_command: None,
                loads_grids_command: None,
                camera_sun_command: None,
                real_earth_command: None,
                site_parcel_command: None,
                ortho_2d_command: None,
                site_audit_command: None,
                deliverable_export_command: None,
                pareto_code_command: None,
                collab_bcf_command: None,
                drainage_command: None,
                borehole_viewcube_command: None,
                },
                Err(err) => ToolExecutionOutcome::err(name, err),
            }
        }
        "add_story" => {
            let height_mm = arg_f64(&call.args, "height_mm")
                .unwrap_or(3500.0)
                .clamp(2200.0, 8000.0);
            let max_elev = bim_bus
                .project
                .levels
                .iter()
                .map(|l| l.elevation_mm)
                .fold(0.0_f64, f64::max);
            let next_num = bim_bus.project.levels.len() + 1;
            let new_elev = max_elev + height_mm;
            match bim_bus.execute(BimCommand::AddLevel {
                name: format!("Level {next_num}"),
                elevation_mm: new_elev,
            }) {
                Ok(msg) => ToolExecutionOutcome {
                    name: name.to_string(),
                    ok: true,
                    summary: msg.clone(),
                    result_json: json!({
                        "ok": true,
                        "level_count": bim_bus.project.levels.len(),
                        "elevation_m": new_elev * 0.001,
                        "message": msg,
                    }),
                    mutated_bim: true,
                    sync_fem_and_earth: true,
                    fit_camera: true,
                    section_box_update: None,
                    fly_target: None,
                    vg_command: None,
                    cad_layer_command: None,
                eigenflow_command: None,
                research_command: None,
                force_diagram_command: None,
                measurement_command: None,
                drift_slab_command: None,
                loads_grids_command: None,
                camera_sun_command: None,
                real_earth_command: None,
                site_parcel_command: None,
                ortho_2d_command: None,
                site_audit_command: None,
                deliverable_export_command: None,
                pareto_code_command: None,
                collab_bcf_command: None,
                drainage_command: None,
                borehole_viewcube_command: None,
                },
                Err(err) => ToolExecutionOutcome::err(name, err),
            }
        }
        "auto_repair_model" => match bim_bus.repair_critical_members(&[]) {
            Ok(rep) => ToolExecutionOutcome {
                name: name.to_string(),
                ok: true,
                summary: rep.summary.clone(),
                result_json: json!({
                    "ok": true,
                    "before_min_eigengate": rep.before_min_eigengate,
                    "after_min_eigengate": rep.after_min_eigengate,
                    "before_max_dcr": rep.before_max_dcr,
                    "after_max_dcr": rep.after_max_dcr,
                    "upgraded_columns": rep.upgraded_columns,
                    "upgraded_beams": rep.upgraded_beams,
                    "added_braces": rep.added_braces,
                    "summary": rep.summary,
                }),
                mutated_bim: true,
                sync_fem_and_earth: true,
                fit_camera: false,
                section_box_update: None,
                fly_target: None,
                vg_command: None,
                cad_layer_command: None,
                eigenflow_command: None,
                research_command: None,
                force_diagram_command: None,
                measurement_command: None,
                drift_slab_command: None,
                loads_grids_command: None,
                camera_sun_command: None,
                real_earth_command: None,
                site_parcel_command: None,
                ortho_2d_command: None,
                site_audit_command: None,
                deliverable_export_command: None,
                pareto_code_command: None,
                collab_bcf_command: None,
                drainage_command: None,
                borehole_viewcube_command: None,
            },
            Err(err) => ToolExecutionOutcome::err(name, err),
        },
        "set_section_box" => {
            let mode = call
                .args
                .get("mode")
                .and_then(|v| v.as_str())
                .unwrap_or("fit")
                .trim()
                .to_ascii_lowercase();
            let (cmd, summary) = match mode.as_str() {
                "off" | "disable" => (
                    ToolSectionBoxCommand::Disable,
                    "Disabled WebGPU 3D Section Box".to_string(),
                ),
                "level_cut" | "level" => {
                    let z_m = arg_f64(&call.args, "z_cut_m").map(|z| z as f32);
                    let story_idx = arg_usize(&call.args, "story_idx");
                    (
                        ToolSectionBoxCommand::LevelCut { z_m, story_idx },
                        format!("Enabled Active Level Cut Plane (z={z_m:?}, story={story_idx:?})"),
                    )
                }
                "bounds" => {
                    let Some(min_enu_m) = arg_vec3(&call.args, "min_xyz") else {
                        return ToolExecutionOutcome::err(
                            name,
                            "bounds mode requires 'min_xyz': [x, y, z].",
                        );
                    };
                    let Some(max_enu_m) = arg_vec3(&call.args, "max_xyz") else {
                        return ToolExecutionOutcome::err(
                            name,
                            "bounds mode requires 'max_xyz': [x, y, z].",
                        );
                    };
                    let clip_terrain = call
                        .args
                        .get("clip_terrain")
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false);
                    (
                        ToolSectionBoxCommand::SetBounds {
                            min_enu_m,
                            max_enu_m,
                            clip_terrain,
                        },
                        format!(
                            "Set 3D Section Box bounds {:?}..{:?} (clip_terrain={clip_terrain})",
                            min_enu_m, max_enu_m
                        ),
                    )
                }
                _ => (
                    ToolSectionBoxCommand::Fit,
                    "Fitted 3D Section Box to active BIM project".to_string(),
                ),
            };
            ToolExecutionOutcome {
                name: name.to_string(),
                ok: true,
                summary: summary.clone(),
                result_json: json!({ "ok": true, "mode": mode, "message": summary }),
                mutated_bim: false,
                sync_fem_and_earth: false,
                fit_camera: false,
                section_box_update: Some(cmd),
                fly_target: None,
                vg_command: None,
                cad_layer_command: None,
                eigenflow_command: None,
                research_command: None,
                force_diagram_command: None,
                measurement_command: None,
                drift_slab_command: None,
                loads_grids_command: None,
                camera_sun_command: None,
                real_earth_command: None,
                site_parcel_command: None,
                ortho_2d_command: None,
                site_audit_command: None,
                deliverable_export_command: None,
                pareto_code_command: None,
                collab_bcf_command: None,
                drainage_command: None,
                borehole_viewcube_command: None,
            }
        }
        "fly_to_location" => {
            let Some(lat) = arg_f64(&call.args, "lat") else {
                return ToolExecutionOutcome::err(name, "Missing numeric argument 'lat'.");
            };
            let Some(lon) = arg_f64(&call.args, "lon") else {
                return ToolExecutionOutcome::err(name, "Missing numeric argument 'lon'.");
            };
            let zoom = arg_f64(&call.args, "zoom").unwrap_or(16.5).clamp(2.0, 19.0) as f32;
            let lat_c = lat.clamp(-85.0, 85.0);
            let lon_c = lon.clamp(-180.0, 180.0);
            let summary = format!("Flying Earth 3D camera -> ({lat_c:.4}°, {lon_c:.4}°) @ z{zoom:.1}");
            ToolExecutionOutcome {
                name: name.to_string(),
                ok: true,
                summary: summary.clone(),
                result_json: json!({
                    "ok": true,
                    "lat": lat_c,
                    "lon": lon_c,
                    "zoom": zoom,
                    "message": summary,
                }),
                mutated_bim: false,
                sync_fem_and_earth: false,
                fit_camera: true,
                section_box_update: None,
                fly_target: Some((lat_c, lon_c, zoom)),
                vg_command: None,
                cad_layer_command: None,
                eigenflow_command: None,
                research_command: None,
                force_diagram_command: None,
                measurement_command: None,
                drift_slab_command: None,
                loads_grids_command: None,
                camera_sun_command: None,
                real_earth_command: None,
                site_parcel_command: None,
                ortho_2d_command: None,
                site_audit_command: None,
                deliverable_export_command: None,
                pareto_code_command: None,
                collab_bcf_command: None,
                drainage_command: None,
                borehole_viewcube_command: None,
            }
        }
        "set_visibility_graphics" => {
            let mode = call
                .args
                .get("mode")
                .and_then(|v| v.as_str())
                .unwrap_or("set_category")
                .trim()
                .to_ascii_lowercase();
            let raw_cat = call.args.get("category").and_then(|v| v.as_str());
            let visible = call.args.get("visible").and_then(|v| v.as_bool());
            let locked = call.args.get("locked").and_then(|v| v.as_bool());
            let (cmd, summary) = match mode.as_str() {
                "reset_all" | "reset" => (
                    ToolVgCommand::ResetAll,
                    "Reset BIM Visibility/Graphics: all categories visible & unlocked".to_string(),
                ),
                "show_all" => (
                    ToolVgCommand::ShowAllBim,
                    "Revealed all BIM Visibility/Graphics categories".to_string(),
                ),
                "clear_overlays" | "clear" => (
                    ToolVgCommand::ClearOverlays,
                    "Cleared active 3D engineering overlays".to_string(),
                ),
                "export_vg_ifcx" | "export_ifcx" => (
                    ToolVgCommand::ExportVgIfcx,
                    "Exported VG-filtered IFCX (IFC 5) OpenBIM snapshot".to_string(),
                ),
                "isolate" => {
                    let Some(cat) = raw_cat.and_then(normalize_bim_vg_category) else {
                        return ToolExecutionOutcome::err(
                            name,
                            "isolate mode requires a valid 'category' ('columns', 'beams', 'walls', 'slabs', 'footings', or 'grid').",
                        );
                    };
                    (
                        ToolVgCommand::IsolateCategory {
                            category: cat.to_string(),
                        },
                        format!("Isolated BIM Visibility/Graphics category '{cat}'"),
                    )
                }
                "set_category" | "set" => {
                    let Some(cat) = raw_cat.and_then(normalize_bim_vg_category) else {
                        return ToolExecutionOutcome::err(
                            name,
                            "set_category mode requires a valid 'category' ('columns', 'beams', 'walls', 'slabs', 'footings', or 'grid').",
                        );
                    };
                    if visible.is_none() && locked.is_none() {
                        return ToolExecutionOutcome::err(
                            name,
                            "set_category mode requires 'visible' and/or 'locked' boolean.",
                        );
                    }
                    if cat == "grid" && locked.is_some() && visible.is_none() {
                        return ToolExecutionOutcome::err(
                            name,
                            "Structural grid axis visibility can be toggled, but grid axes cannot be locked.",
                        );
                    }
                    (
                        ToolVgCommand::SetCategory {
                            category: cat.to_string(),
                            visible,
                            locked,
                        },
                        format!(
                            "Updated BIM VG '{cat}' (visible={visible:?}, locked={locked:?})"
                        ),
                    )
                }
                _ => {
                    return ToolExecutionOutcome::err(
                        name,
                        "Unknown mode for set_visibility_graphics. Use 'set_category', 'isolate', 'show_all', 'reset_all', 'clear_overlays', or 'export_vg_ifcx'.",
                    );
                }
            };
            ToolExecutionOutcome {
                name: name.to_string(),
                ok: true,
                summary: summary.clone(),
                result_json: json!({
                    "ok": true,
                    "mode": mode,
                    "category": raw_cat,
                    "visible": visible,
                    "locked": locked,
                    "message": summary,
                }),
                mutated_bim: false,
                sync_fem_and_earth: false,
                fit_camera: false,
                section_box_update: None,
                fly_target: None,
                vg_command: Some(cmd),
                cad_layer_command: None,
                eigenflow_command: None,
                research_command: None,
                force_diagram_command: None,
                measurement_command: None,
                drift_slab_command: None,
                loads_grids_command: None,
                camera_sun_command: None,
                real_earth_command: None,
                site_parcel_command: None,
                ortho_2d_command: None,
                site_audit_command: None,
                deliverable_export_command: None,
                pareto_code_command: None,
                collab_bcf_command: None,
                drainage_command: None,
                borehole_viewcube_command: None,
            }
        }
        "manage_cad_layers" => {
            let mode = call
                .args
                .get("mode")
                .and_then(|v| v.as_str())
                .unwrap_or("set_active")
                .trim()
                .to_ascii_lowercase();
            let layer_name = call
                .args
                .get("layer_name")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty());
            let visible = call.args.get("visible").and_then(|v| v.as_bool());
            let locked = call.args.get("locked").and_then(|v| v.as_bool());
            let color_rgb = parse_hex_rgb_or_default(
                call.args.get("color_hex").and_then(|v| v.as_str()),
                [56, 189, 248],
            );
            let (cmd, summary) = match mode.as_str() {
                "add" | "create" => {
                    let Some(lname) = layer_name else {
                        return ToolExecutionOutcome::err(name, "add mode requires non-empty 'layer_name'.");
                    };
                    (
                        ToolCadLayerCommand::AddLayer {
                            name: lname.to_string(),
                            color_rgb,
                        },
                        format!("Created & activated CAD layer '{lname}' (RGB {:?})", color_rgb),
                    )
                }
                "set_active" | "activate" => {
                    let Some(lname) = layer_name else {
                        return ToolExecutionOutcome::err(name, "set_active mode requires 'layer_name'.");
                    };
                    (
                        ToolCadLayerCommand::SetActiveLayer {
                            name: lname.to_string(),
                        },
                        format!("Activated CAD drafting layer '{lname}'"),
                    )
                }
                "configure" | "set" => {
                    let Some(lname) = layer_name else {
                        return ToolExecutionOutcome::err(name, "configure mode requires 'layer_name'.");
                    };
                    if visible.is_none() && locked.is_none() {
                        return ToolExecutionOutcome::err(
                            name,
                            "configure mode requires 'visible' and/or 'locked' boolean.",
                        );
                    }
                    (
                        ToolCadLayerCommand::ConfigureLayer {
                            name: lname.to_string(),
                            visible,
                            locked,
                        },
                        format!("Configured CAD layer '{lname}' (visible={visible:?}, locked={locked:?})"),
                    )
                }
                "export_drafting_ifcx" | "export_ifcx" | "drafting_ifcx" => (
                    ToolCadLayerCommand::ExportDraftingIfcx,
                    "Exported IFCX-native 2D drafting layers & sketch (.ifcx)".to_string(),
                ),
                "export_dxf" | "dxf" => {
                    return ToolExecutionOutcome::err(
                        name,
                        "DXF export is retired; EigenGraph operates in IFCX-first mode. Use mode 'export_drafting_ifcx'.",
                    );
                }
                "set_by_layer" | "bylayer" => {
                    let Some(enabled) = call.args.get("by_layer").and_then(|v| v.as_bool()) else {
                        return ToolExecutionOutcome::err(
                            name,
                            "set_by_layer mode requires boolean 'by_layer'.",
                        );
                    };
                    (
                        ToolCadLayerCommand::SetByLayer { enabled },
                        format!("Set CAD ByLayer color override -> {enabled}"),
                    )
                }
                "isolate" | "solo" => {
                    let Some(lname) = layer_name else {
                        return ToolExecutionOutcome::err(name, "isolate mode requires 'layer_name'.");
                    };
                    (
                        ToolCadLayerCommand::IsolateLayer {
                            name: lname.to_string(),
                        },
                        format!("Isolated CAD layer '{lname}'"),
                    )
                }
                "show_all" => (
                    ToolCadLayerCommand::ShowAllLayers,
                    "Revealed all 2D CAD drafting layers".to_string(),
                ),
                "delete" | "remove" => {
                    let Some(lname) = layer_name else {
                        return ToolExecutionOutcome::err(name, "delete mode requires 'layer_name'.");
                    };
                    if lname.eq_ignore_ascii_case("0-sketch") {
                        return ToolExecutionOutcome::err(
                            name,
                            "Base CAD layer '0-Sketch' cannot be deleted.",
                        );
                    }
                    (
                        ToolCadLayerCommand::DeleteLayer {
                            name: lname.to_string(),
                        },
                        format!("Deleted custom CAD layer '{lname}' (entities migrate to 0-Sketch)"),
                    )
                }
                "apply_preset" | "preset" => {
                    let raw_preset = call
                        .args
                        .get("preset")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .trim()
                        .to_ascii_lowercase();
                    let norm = match raw_preset.as_str() {
                        "aia" | "aia_structural" | "ncs" => "aia",
                        "iso" | "iso13567" | "iso_13567" => "iso13567",
                        _ => {
                            return ToolExecutionOutcome::err(
                                name,
                                "apply_preset mode requires 'preset' as 'aia' or 'iso13567'.",
                            );
                        }
                    };
                    (
                        ToolCadLayerCommand::ApplyPreset {
                            preset: norm.to_string(),
                        },
                        format!("Applied CAD standard layer preset '{norm}'"),
                    )
                }
                _ => {
                    return ToolExecutionOutcome::err(
                        name,
                        "Unknown mode for manage_cad_layers. Use 'add', 'set_active', 'configure', 'isolate', 'show_all', 'delete', 'set_by_layer', 'apply_preset', or 'export_drafting_ifcx'.",
                    );
                }
            };
            ToolExecutionOutcome {
                name: name.to_string(),
                ok: true,
                summary: summary.clone(),
                result_json: json!({
                    "ok": true,
                    "mode": mode,
                    "layer_name": layer_name,
                    "visible": visible,
                    "locked": locked,
                    "color_rgb": color_rgb,
                    "message": summary,
                }),
                mutated_bim: false,
                sync_fem_and_earth: false,
                fit_camera: false,
                section_box_update: None,
                fly_target: None,
                vg_command: None,
                cad_layer_command: Some(cmd),
                eigenflow_command: None,
                research_command: None,
                force_diagram_command: None,
                measurement_command: None,
                drift_slab_command: None,
                loads_grids_command: None,
                camera_sun_command: None,
                real_earth_command: None,
                site_parcel_command: None,
                ortho_2d_command: None,
                site_audit_command: None,
                deliverable_export_command: None,
                pareto_code_command: None,
                collab_bcf_command: None,
                drainage_command: None,
                borehole_viewcube_command: None,
            }
        }
        "run_eigengate_n2_sensitivity" => {
            if bim_bus.project.is_empty() {
                return ToolExecutionOutcome::err(
                    name,
                    "Active BIM project is empty; add columns/beams or promote a parcel first.",
                );
            }
            let model = bim_bus.project.to_structural_model();
            if model.elements.len() < 2 || model.nodes.len() < 3 {
                return ToolExecutionOutcome::err(
                    name,
                    "Need at least 2 structural frame elements to evaluate N-2 sensitivity & retrofit advisor.",
                );
            }
            match EigenGateEngine::evaluate_sensitivity_and_retrofit_advisor(&model) {
                Ok(rep) => {
                    let top_candidates: Vec<Value> = rep
                        .candidates
                        .iter()
                        .take(6)
                        .map(|c| {
                            json!({
                                "member_id": c.member_id,
                                "member_name": c.member_name,
                                "strategy": c.strategy.label(),
                                "baseline_member_ari": c.baseline_member_ari,
                                "projected_member_ari": c.projected_member_ari,
                                "delta_system_ari": c.delta_system_ari,
                                "added_mass_kg": c.added_mass_kg,
                                "estimated_cost_usd": c.estimated_cost_usd,
                                "efficiency_ari_per_ton": c.efficiency_ari_per_ton,
                            })
                        })
                        .collect();
                    ToolExecutionOutcome {
                        name: name.to_string(),
                        ok: true,
                        summary: rep.summary_verdict.clone(),
                        result_json: json!({
                            "ok": true,
                            "baseline_min_ari": rep.baseline_min_ari,
                            "baseline_avg_ari": rep.baseline_avg_ari,
                            "baseline_critical_count": rep.baseline_critical_count,
                            "n2_coupled_mechanism_pairs": rep.n2_coupled_mechanism_pairs,
                            "n2_min_pair_ari": rep.n2_min_pair_ari,
                            "top_bottleneck_member_id": rep.top_bottleneck_member_id,
                            "top_bottleneck_name": rep.top_bottleneck_name,
                            "candidates": top_candidates,
                            "summary_verdict": rep.summary_verdict,
                        }),
                        mutated_bim: false,
                        sync_fem_and_earth: false,
                        fit_camera: false,
                        section_box_update: None,
                        fly_target: None,
                        vg_command: None,
                        cad_layer_command: None,
                        eigenflow_command: Some(ToolEigenFlowCommand::OpenSensitivityAdvisor),
                        research_command: None,
                force_diagram_command: None,
                measurement_command: None,
                drift_slab_command: None,
                loads_grids_command: None,
                camera_sun_command: None,
                real_earth_command: None,
                site_parcel_command: None,
                ortho_2d_command: None,
                site_audit_command: None,
                deliverable_export_command: None,
                pareto_code_command: None,
                collab_bcf_command: None,
                drainage_command: None,
                borehole_viewcube_command: None,
                    }
                }
                Err(err) => ToolExecutionOutcome::err(name, err),
            }
        }
        "run_eigenflow_cascade" => {
            use crate::core::eigenflow::{evaluate_eigenflow_cascade, EigenFlowConfig};

            let disrupted_element_id = arg_usize(&call.args, "disrupted_element_id");
            let lambda = arg_f64(&call.args, "lambda")
                .unwrap_or(0.0)
                .clamp(0.0, 0.90);
            let show_3d = call
                .args
                .get("show_3d")
                .and_then(|v| v.as_bool())
                .unwrap_or(true);
            let cfg = EigenFlowConfig {
                disrupted_element_id,
                stiffness_retention_lambda: lambda,
                ..EigenFlowConfig::default()
            };
            let rep = evaluate_eigenflow_cascade(&bim_bus.project, Some(site), &cfg);
            let waves_json: Vec<Value> = rep
                .waves
                .iter()
                .map(|w| {
                    json!({
                        "wave_index": w.wave_index,
                        "failed_element_ids": w.failed_element_ids,
                        "ufc_dif_omega": w.ufc_dif_omega,
                        "wave_shed_force_kn": w.wave_shed_force_kn,
                        "cumulative_failed_ratio_pct": w.cumulative_failed_ratio_pct,
                        "residual_stability_margin_ms": w.residual_stability_margin_ms,
                    })
                })
                .collect();
            ToolExecutionOutcome {
                name: name.to_string(),
                ok: true,
                summary: rep.summary_verdict.clone(),
                result_json: json!({
                    "ok": true,
                    "initiating_element_id": rep.initiating_element_id,
                    "initiating_element_name": rep.initiating_element_name,
                    "ufc_dynamic_increase_factor": rep.ufc_dynamic_increase_factor,
                    "wave_count": rep.waves.len(),
                    "waves": waves_json,
                    "total_failed_elements": rep.total_failed_elements,
                    "total_elements": rep.total_elements,
                    "damage_ratio_pct": rep.damage_ratio_pct,
                    "final_stability_margin_ms": rep.final_stability_margin_ms,
                    "final_residual_reserve_rrr": rep.final_residual_reserve_rrr,
                    "verdict": rep.verdict.label(),
                    "summary_verdict": rep.summary_verdict,
                }),
                mutated_bim: false,
                sync_fem_and_earth: false,
                fit_camera: false,
                section_box_update: None,
                fly_target: None,
                vg_command: None,
                cad_layer_command: None,
                eigenflow_command: Some(ToolEigenFlowCommand::RunCascade {
                    disrupted_element_id,
                    lambda,
                    show_3d,
                }),
                research_command: None,
                force_diagram_command: None,
                measurement_command: None,
                drift_slab_command: None,
                loads_grids_command: None,
                camera_sun_command: None,
                real_earth_command: None,
                site_parcel_command: None,
                ortho_2d_command: None,
                site_audit_command: None,
                deliverable_export_command: None,
                pareto_code_command: None,
                collab_bcf_command: None,
                drainage_command: None,
                borehole_viewcube_command: None,
            }
        }
        "query_ifcx_graph" => {
            use crate::core::ifcx::{parse_ifcxql_expression, IfcxDocument};

            let expression = call
                .args
                .get("expression")
                .and_then(|v| v.as_str())
                .unwrap_or("class:Ifc")
                .trim()
                .to_string();
            let mut filter = parse_ifcxql_expression(&expression);
            if let Some(lim) = arg_usize(&call.args, "limit") {
                filter.limit = lim.clamp(1, 200);
            }
            let doc = IfcxDocument::from_bim_project(
                &bim_bus.project,
                Some((site_lat_lon.0, site_lat_lon.1, site.elevation_m as f64)),
                0.0,
                None,
                None,
                None,
            );
            let res = doc.query_graph(&filter, &expression);
            let hits_json: Vec<Value> = res
                .hits
                .iter()
                .take(25)
                .map(|h| {
                    json!({
                        "path": h.path,
                        "ifc_class": h.ifc_class,
                        "name": h.name,
                        "storey": h.storey,
                        "dcr_ratio": h.dcr_ratio,
                        "eigengate_ari": h.eigengate_ari,
                        "namespaces": h.namespaces,
                    })
                })
                .collect();
            let summary = res.to_summary();
            ToolExecutionOutcome {
                name: name.to_string(),
                ok: true,
                summary,
                result_json: json!({
                    "ok": true,
                    "expression": res.expression,
                    "matched_count": res.matched_count,
                    "total_nodes_scanned": res.total_nodes_scanned,
                    "document_sha256_prefix": res.document_sha256_prefix,
                    "hits": hits_json,
                }),
                mutated_bim: false,
                sync_fem_and_earth: false,
                fit_camera: false,
                section_box_update: None,
                fly_target: None,
                vg_command: None,
                cad_layer_command: None,
                eigenflow_command: None,
                research_command: Some(ToolResearchCommand::QueryIfcxGraph {
                    expression,
                    limit: filter.limit,
                }),
                force_diagram_command: None,
                measurement_command: None,
                drift_slab_command: None,
                loads_grids_command: None,
                camera_sun_command: None,
                real_earth_command: None,
                site_parcel_command: None,
                ortho_2d_command: None,
                site_audit_command: None,
                deliverable_export_command: None,
                pareto_code_command: None,
                collab_bcf_command: None,
                drainage_command: None,
                borehole_viewcube_command: None,
            }
        }
        "manage_ifcx_stack" => {
            let action = call
                .args
                .get("action")
                .and_then(|v| v.as_str())
                .unwrap_or("inspect")
                .trim()
                .to_ascii_lowercase();
            let layer_name = call
                .args
                .get("layer_name")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());
            if !matches!(
                action.as_str(),
                "inspect" | "add_delta" | "mute" | "solo" | "flatten" | "export_delta"
            ) {
                return ToolExecutionOutcome::err(
                    name,
                    "Unknown action for manage_ifcx_stack. Use 'inspect', 'add_delta', 'mute', 'solo', 'flatten', or 'export_delta'.",
                );
            }
            let summary = format!(
                "IFCX Stage Stack action '{}'{}",
                action,
                layer_name
                    .as_ref()
                    .map(|l| format!(" (layer '{l}')"))
                    .unwrap_or_default()
            );
            ToolExecutionOutcome {
                name: name.to_string(),
                ok: true,
                summary: summary.clone(),
                result_json: json!({
                    "ok": true,
                    "action": action,
                    "layer_name": layer_name,
                    "message": summary,
                }),
                mutated_bim: false,
                sync_fem_and_earth: false,
                fit_camera: false,
                section_box_update: None,
                fly_target: None,
                vg_command: None,
                cad_layer_command: None,
                eigenflow_command: None,
                research_command: Some(ToolResearchCommand::ManageIfcxStack { action, layer_name }),
                force_diagram_command: None,
                measurement_command: None,
                drift_slab_command: None,
                loads_grids_command: None,
                camera_sun_command: None,
                real_earth_command: None,
                site_parcel_command: None,
                ortho_2d_command: None,
                site_audit_command: None,
                deliverable_export_command: None,
                pareto_code_command: None,
                collab_bcf_command: None,
                drainage_command: None,
                borehole_viewcube_command: None,
            }
        }
        "manage_ifcx_variants" => {
            let action = call
                .args
                .get("action")
                .and_then(|v| v.as_str())
                .unwrap_or("inspect")
                .trim()
                .to_ascii_lowercase();
            let variant_name = call
                .args
                .get("variant_name")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());
            if !matches!(
                action.as_str(),
                "inspect"
                    | "generate_suite"
                    | "capture"
                    | "switch"
                    | "export_ifcx"
                    | "export_csv"
                    | "export_latex"
            ) {
                return ToolExecutionOutcome::err(
                    name,
                    "Unknown action for manage_ifcx_variants. Use 'inspect', 'generate_suite', 'capture', 'switch', 'export_ifcx', 'export_csv', or 'export_latex'.",
                );
            }
            let baseline = crate::core::evaluate_bim_variant_metrics(&bim_bus.project);
            let summary = format!(
                "IFCX Variants '{}' (current Min EigenGate={:.3}, Max DCR={:.1}%, Cascade={})",
                action,
                baseline.min_eigengate,
                baseline.max_dcr_pct,
                baseline.cascade_verdict
            );
            ToolExecutionOutcome {
                name: name.to_string(),
                ok: true,
                summary: summary.clone(),
                result_json: json!({
                    "ok": true,
                    "action": action,
                    "variant_name": variant_name,
                    "baseline_metrics": {
                        "min_eigengate": baseline.min_eigengate,
                        "max_dcr_pct": baseline.max_dcr_pct,
                        "cascade_verdict": baseline.cascade_verdict,
                        "estimated_cost_usd": baseline.estimated_cost_usd,
                        "embodied_carbon_tco2e": baseline.embodied_carbon_tco2e,
                    },
                    "message": summary,
                }),
                mutated_bim: false,
                sync_fem_and_earth: false,
                fit_camera: false,
                section_box_update: None,
                fly_target: None,
                vg_command: None,
                cad_layer_command: None,
                eigenflow_command: None,
                research_command: Some(ToolResearchCommand::ManageIfcxVariants {
                    action,
                    variant_name,
                }),
                force_diagram_command: None,
                measurement_command: None,
                drift_slab_command: None,
                loads_grids_command: None,
                camera_sun_command: None,
                real_earth_command: None,
                site_parcel_command: None,
                ortho_2d_command: None,
                site_audit_command: None,
                deliverable_export_command: None,
                pareto_code_command: None,
                collab_bcf_command: None,
                drainage_command: None,
                borehole_viewcube_command: None,
            }
        }
        "run_parametric_sweep" => {
            use crate::core::ifcx::{
                run_parametric_experiment_sweep, ExperimentSweepConfig, ExperimentSweepParameter,
            };

            let raw_param = call
                .args
                .get("parameter")
                .and_then(|v| v.as_str())
                .unwrap_or("column_scale")
                .trim()
                .to_ascii_lowercase();
            let param = match raw_param.as_str() {
                "beam" | "beam_scale" | "beam_depth" => ExperimentSweepParameter::BeamDepthScale,
                "lambda" | "damage_lambda" | "retention" => {
                    ExperimentSweepParameter::DamageRetentionLambda
                }
                "slab" | "slab_thickness" => ExperimentSweepParameter::SlabThicknessMm,
                _ => ExperimentSweepParameter::ColumnSizeScale,
            };
            let (def_s, def_e) = param.default_range();
            let start_value = arg_f64(&call.args, "start_value").unwrap_or(def_s);
            let end_value = arg_f64(&call.args, "end_value").unwrap_or(def_e);
            let steps = arg_usize(&call.args, "steps").unwrap_or(5).clamp(2, 12);
            let apply_top_retrofit = call
                .args
                .get("apply_top_retrofit")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let cfg = ExperimentSweepConfig {
                parameter: param,
                start_value,
                end_value,
                steps,
            };
            let report = run_parametric_experiment_sweep(&bim_bus.project, &cfg);
            let pts_json: Vec<Value> = report
                .points
                .iter()
                .map(|p| {
                    json!({
                        "step": p.step_index + 1,
                        "value": p.parameter_value,
                        "min_eigengate": p.metrics.min_eigengate,
                        "max_dcr_pct": p.metrics.max_dcr_pct,
                        "cascade_verdict": p.metrics.cascade_verdict,
                        "estimated_cost_usd": p.metrics.estimated_cost_usd,
                        "embodied_carbon_tco2e": p.metrics.embodied_carbon_tco2e,
                    })
                })
                .collect();
            let best_eg = report
                .points
                .iter()
                .map(|p| p.metrics.min_eigengate)
                .fold(0.0_f64, f64::max);
            let summary = format!(
                "Parametric Sweep {} ({} steps [{:.2}..{:.2}]): peak Min EigenGate={:.3}{}",
                param.label(),
                steps,
                start_value,
                end_value,
                best_eg,
                if apply_top_retrofit {
                    " + Retrofit Delta queued"
                } else {
                    ""
                }
            );
            ToolExecutionOutcome {
                name: name.to_string(),
                ok: true,
                summary,
                result_json: json!({
                    "ok": true,
                    "parameter": param.short_label(),
                    "steps": steps,
                    "points": pts_json,
                    "apply_top_retrofit": apply_top_retrofit,
                }),
                mutated_bim: false,
                sync_fem_and_earth: apply_top_retrofit,
                fit_camera: false,
                section_box_update: None,
                fly_target: None,
                vg_command: None,
                cad_layer_command: None,
                eigenflow_command: None,
                research_command: Some(ToolResearchCommand::RunParametricSweep {
                    parameter: raw_param,
                    start_value,
                    end_value,
                    steps,
                    apply_top_retrofit,
                }),
                force_diagram_command: None,
                measurement_command: None,
                drift_slab_command: None,
                loads_grids_command: None,
                camera_sun_command: None,
                real_earth_command: None,
                site_parcel_command: None,
                ortho_2d_command: None,
                site_audit_command: None,
                deliverable_export_command: None,
                pareto_code_command: None,
                collab_bcf_command: None,
                drainage_command: None,
                borehole_viewcube_command: None,
            }
        }
        "create_building" => {
            let typology = call
                .args
                .get("typology")
                .and_then(|v| v.as_str())
                .unwrap_or("office");
            let mut spec = ParametricBuildingSpec::preset_for_typology(typology);
            if let Some(pname) = call
                .args
                .get("project_name")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                spec.project_name = pname.to_string();
            }
            if let Some(bx) = arg_usize(&call.args, "bays_x") {
                spec.bays_x = bx.clamp(1, 8);
            }
            if let Some(by) = arg_usize(&call.args, "bays_y") {
                spec.bays_y = by.clamp(1, 8);
            }
            if let Some(sx) = arg_f64(&call.args, "span_x_m") {
                spec.span_x_m = sx.clamp(2.5, 18.0);
            }
            if let Some(sy) = arg_f64(&call.args, "span_y_m") {
                spec.span_y_m = sy.clamp(2.5, 18.0);
            }
            if let Some(st) = arg_usize(&call.args, "stories") {
                spec.stories = st.clamp(1, 12);
                if arg_f64(&call.args, "column_mm").is_none() {
                    spec.column_mm = (300.0 + (spec.stories as f64) * 45.0).clamp(300.0, 900.0);
                }
            }
            if let Some(sh) = arg_f64(&call.args, "story_height_mm") {
                spec.story_height_mm = sh.clamp(2600.0, 6500.0);
            }
            if let Some(cm) = arg_f64(&call.args, "column_mm") {
                spec.column_mm = cm.clamp(200.0, 1400.0);
            }
            if let Some(bw) = arg_f64(&call.args, "beam_width_mm") {
                spec.beam_width_mm = bw.clamp(150.0, 800.0);
            }
            if let Some(bd) = arg_f64(&call.args, "beam_depth_mm") {
                spec.beam_depth_mm = bd.clamp(250.0, 1400.0);
            }
            if let Some(st) = arg_f64(&call.args, "slab_thickness_mm") {
                spec.slab_thickness_mm = st.clamp(100.0, 400.0);
            }
            if let Some(wt) = arg_f64(&call.args, "wall_thickness_mm") {
                spec.wall_thickness_mm = wt.clamp(100.0, 600.0);
            }
            if let Some(v) = arg_bool(&call.args, "include_walls") {
                spec.include_walls = v;
            }
            if let Some(v) = arg_bool(&call.args, "include_openings") {
                spec.include_openings = v;
            }
            if let Some(v) = arg_bool(&call.args, "include_footings") {
                spec.include_footings = v;
            }
            if let Some(v) = arg_bool(&call.args, "include_roof") {
                spec.include_roof = v;
            }
            if let Some(rs) = arg_f64(&call.args, "roof_slope_deg") {
                spec.roof_slope_deg = rs.clamp(0.0, 35.0);
            }
            if let Some(sys) = call.args.get("structural_system").and_then(|v| v.as_str()) {
                spec.structural_system = sys.trim().to_ascii_lowercase();
            }
            if let Some(clr) = arg_bool(&call.args, "clear_existing") {
                spec.clear_existing = clr;
            }
            let target_coords = match (
                arg_f64(&call.args, "target_lat"),
                arg_f64(&call.args, "target_lon"),
            ) {
                (Some(la), Some(lo)) => {
                    Some((la.clamp(-85.0, 85.0), lo.clamp(-180.0, 180.0), 18.2_f32))
                }
                _ => None,
            };

            match bim_bus.create_parametric_building(&spec) {
                Ok(rep) => ToolExecutionOutcome {
                    name: name.to_string(),
                    ok: true,
                    summary: rep.summary.clone(),
                    result_json: json!({
                        "ok": true,
                        "summary": rep.summary,
                        "footprint_width_m": rep.footprint_width_m,
                        "footprint_depth_m": rep.footprint_depth_m,
                        "total_height_m": rep.total_height_m,
                        "gfa_m2": rep.gfa_m2,
                        "target_lat_lon": target_coords.map(|(la, lo, _)| json!([la, lo])),
                        "counts": {
                            "levels": rep.levels,
                            "columns": rep.columns,
                            "beams": rep.beams,
                            "walls": rep.walls,
                            "openings": rep.openings,
                            "slabs": rep.slabs,
                            "footings": rep.footings,
                        },
                        "sample_wall_ids": rep.sample_wall_ids,
                        "sample_column_ids": rep.sample_column_ids,
                        "sample_beam_ids": rep.sample_beam_ids,
                    }),
                    mutated_bim: true,
                    sync_fem_and_earth: true,
                    fit_camera: true,
                    section_box_update: None,
                    fly_target: target_coords,
                    vg_command: None,
                    cad_layer_command: None,
                    eigenflow_command: None,
                    research_command: None,
                force_diagram_command: None,
                measurement_command: None,
                drift_slab_command: None,
                loads_grids_command: None,
                camera_sun_command: None,
                real_earth_command: None,
                site_parcel_command: None,
                ortho_2d_command: None,
                site_audit_command: None,
                deliverable_export_command: None,
                pareto_code_command: None,
                collab_bcf_command: None,
                drainage_command: None,
                borehole_viewcube_command: None,
                },
                Err(err) => ToolExecutionOutcome::err(name, err),
            }
        }
        "draw_bim_element" => {
            let was_empty = bim_bus.project.is_empty();
            let raw_kind = call
                .args
                .get("kind")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_ascii_lowercase();
            if raw_kind.is_empty() {
                return ToolExecutionOutcome::err(name, "Missing string argument 'kind'.");
            }
            let req_lvl = arg_usize(&call.args, "level_id");
            let story_idx = arg_usize(&call.args, "story_idx");
            let ensure_upper_level = |bus: &mut BimCommandBus| {
                if bus.project.levels.is_empty() {
                    let _ = bus.execute(BimCommand::AddLevel {
                        name: "Ground Level (+0.00m)".to_string(),
                        elevation_mm: 0.0,
                    });
                }
                if bus.project.levels.len() < 2 {
                    let top_elev = bus
                        .project
                        .levels
                        .last()
                        .map(|l| l.elevation_mm)
                        .unwrap_or(0.0)
                        + 3500.0;
                    let _ = bus.execute(BimCommand::AddLevel {
                        name: format!("Level 2 (+{:.2}m)", top_elev * 0.001),
                        elevation_mm: top_elev,
                    });
                }
            };

            let res: Result<(String, serde_json::Value), String> = (|| match raw_kind.as_str() {
                "wall" | "dinding" => {
                    let start = arg_p2_mm(&call.args, "start_m", "start_mm")
                        .ok_or_else(|| "wall requires 'start_m': [x, y].".to_string())?;
                    let end = arg_p2_mm(&call.args, "end_m", "end_mm")
                        .ok_or_else(|| "wall requires 'end_m': [x, y].".to_string())?;
                    ensure_upper_level(bim_bus);
                    let base_level_id = resolve_level_id(
                        &bim_bus.project,
                        req_lvl,
                        story_idx,
                        0,
                    );
                    let thickness_mm =
                        arg_f64(&call.args, "thickness_mm").unwrap_or(200.0).clamp(80.0, 1200.0);
                    let is_structural = arg_bool(&call.args, "is_structural").unwrap_or(true);
                    let msg = bim_bus.execute(BimCommand::AddWall {
                        base_level_id,
                        start,
                        end,
                        thickness_mm,
                        is_structural,
                    })?;
                    let id = bim_bus.project.walls.last().map(|w| w.id).unwrap_or(0);
                    Ok((
                        msg,
                        json!({ "ok": true, "kind": "wall", "element_id": id, "base_level_id": base_level_id }),
                    ))
                }
                "column" | "col" | "kolom" => {
                    let pos = arg_p2_mm(&call.args, "pos_m", "pos_mm")
                        .or_else(|| arg_p2_mm(&call.args, "start_m", "start_mm"))
                        .ok_or_else(|| "column requires 'pos_m': [x, y].".to_string())?;
                    ensure_upper_level(bim_bus);
                    let mut lvls = bim_bus.project.levels.clone();
                    lvls.sort_by(|a, b| a.elevation_mm.total_cmp(&b.elevation_mm));
                    let b_idx = story_idx.unwrap_or(0).min(lvls.len().saturating_sub(2));
                    let base_level_id = req_lvl.unwrap_or(lvls[b_idx].id);
                    let top_level_id = lvls
                        .iter()
                        .find(|l| l.elevation_mm > bim_bus.project.level_elevation(base_level_id))
                        .map(|l| l.id)
                        .unwrap_or_else(|| lvls.last().map(|l| l.id).unwrap_or(base_level_id));
                    let width_mm = arg_f64(&call.args, "width_mm").unwrap_or(400.0).clamp(150.0, 2500.0);
                    let depth_mm = arg_f64(&call.args, "depth_mm").unwrap_or(width_mm).clamp(150.0, 2500.0);
                    let is_round = arg_bool(&call.args, "is_round").unwrap_or(false);
                    let profile_name = call
                        .args
                        .get("profile_name")
                        .and_then(|v| v.as_str())
                        .filter(|s| !s.trim().is_empty())
                        .map(String::from)
                        .unwrap_or_else(|| format!("RC {:.0}x{:.0}", width_mm, depth_mm));
                    let msg = bim_bus.execute(BimCommand::AddColumn {
                        base_level_id,
                        top_level_id,
                        pos,
                        width_mm,
                        depth_mm,
                        is_round,
                        profile_name,
                    })?;
                    let id = bim_bus.project.columns.last().map(|c| c.id).unwrap_or(0);
                    Ok((
                        msg,
                        json!({ "ok": true, "kind": "column", "element_id": id, "base_level_id": base_level_id, "top_level_id": top_level_id }),
                    ))
                }
                "beam" | "brace" | "balok" | "breis" => {
                    let start = arg_p2_mm(&call.args, "start_m", "start_mm")
                        .ok_or_else(|| "beam/brace requires 'start_m': [x, y].".to_string())?;
                    let end = arg_p2_mm(&call.args, "end_m", "end_mm")
                        .ok_or_else(|| "beam/brace requires 'end_m': [x, y].".to_string())?;
                    ensure_upper_level(bim_bus);
                    let level_id = resolve_level_id(
                        &bim_bus.project,
                        req_lvl,
                        story_idx.or(Some(1)),
                        1,
                    );
                    let category = if raw_kind == "brace" || raw_kind == "breis" {
                        RunCategory::StructuralBrace
                    } else {
                        RunCategory::StructuralBeam
                    };
                    let width_mm = arg_f64(&call.args, "width_mm").unwrap_or(300.0).clamp(100.0, 2000.0);
                    let depth_mm = arg_f64(&call.args, "depth_mm").unwrap_or(550.0).clamp(150.0, 3000.0);
                    let profile_name = call
                        .args
                        .get("profile_name")
                        .and_then(|v| v.as_str())
                        .filter(|s| !s.trim().is_empty())
                        .map(String::from)
                        .unwrap_or_else(|| format!("RC {:.0}x{:.0}", width_mm, depth_mm));
                    let msg = bim_bus.execute(BimCommand::AddBeamRun {
                        level_id,
                        category,
                        start,
                        end,
                        width_mm,
                        depth_mm,
                        justify: RunJustify::Top,
                        profile_name,
                    })?;
                    let id = bim_bus.project.runs.last().map(|r| r.id).unwrap_or(0);
                    Ok((
                        msg,
                        json!({ "ok": true, "kind": raw_kind, "element_id": id, "level_id": level_id }),
                    ))
                }
                "footing" | "pondasi" => {
                    let pos = arg_p2_mm(&call.args, "pos_m", "pos_mm")
                        .or_else(|| arg_p2_mm(&call.args, "start_m", "start_mm"))
                        .ok_or_else(|| "footing requires 'pos_m': [x, y].".to_string())?;
                    let level_id = resolve_level_id(&bim_bus.project, req_lvl, story_idx, 0);
                    let width_mm = arg_f64(&call.args, "width_mm").unwrap_or(1400.0).clamp(600.0, 8000.0);
                    let length_mm = arg_f64(&call.args, "length_mm").unwrap_or(width_mm).clamp(600.0, 8000.0);
                    let thickness_mm = arg_f64(&call.args, "thickness_mm").unwrap_or(450.0).clamp(250.0, 2500.0);
                    let msg = bim_bus.execute(BimCommand::AddFooting {
                        level_id,
                        pos,
                        width_mm,
                        length_mm,
                        thickness_mm,
                    })?;
                    let id = bim_bus.project.footings.last().map(|f| f.id).unwrap_or(0);
                    Ok((
                        msg,
                        json!({ "ok": true, "kind": "footing", "element_id": id, "level_id": level_id }),
                    ))
                }
                "slab" | "roof" | "pelat" | "atap" => {
                    let boundary = arg_polygon_mm(&call.args, "boundary_m", "boundary_mm")
                        .or_else(|| {
                            let a = arg_p2_mm(&call.args, "start_m", "start_mm")?;
                            let b = arg_p2_mm(&call.args, "end_m", "end_mm")?;
                            Some(vec![a, P2(b.0, a.1), b, P2(a.0, b.1)])
                        })
                        .ok_or_else(|| {
                            "slab/roof requires 'boundary_m': [[x,y], ...] with >= 3 vertices (or start_m & end_m box corners)."
                                .to_string()
                        })?;
                    ensure_upper_level(bim_bus);
                    let is_roof = raw_kind == "roof" || raw_kind == "atap";
                    let top_idx = bim_bus.project.levels.len().saturating_sub(1);
                    let level_id = resolve_level_id(
                        &bim_bus.project,
                        req_lvl,
                        story_idx.or(Some(if is_roof { top_idx } else { 1.min(top_idx) })),
                        1.min(top_idx),
                    );
                    let thickness_mm = arg_f64(&call.args, "thickness_mm").unwrap_or(160.0).clamp(80.0, 600.0);
                    let roof_slope_deg = if is_roof {
                        arg_f64(&call.args, "roof_slope_deg").unwrap_or(12.0).clamp(0.0, 35.0)
                    } else {
                        0.0
                    };
                    let msg = bim_bus.execute(BimCommand::AddSlab {
                        level_id,
                        boundary,
                        openings: Vec::new(),
                        thickness_mm,
                        is_roof,
                        roof_slope_deg,
                    })?;
                    let id = bim_bus.project.slabs.last().map(|s| s.id).unwrap_or(0);
                    Ok((
                        msg,
                        json!({ "ok": true, "kind": if is_roof { "roof" } else { "slab" }, "element_id": id, "level_id": level_id }),
                    ))
                }
                "opening" | "door" | "window" | "pintu" | "jendela" => {
                    let requested_wall = arg_usize(&call.args, "wall_id")
                        .or_else(|| arg_usize(&call.args, "element_id"));
                    let host_wall = if let Some(wid) = requested_wall {
                        bim_bus
                            .project
                            .walls
                            .iter()
                            .find(|w| w.id == wid)
                            .ok_or_else(|| format!("Wall #{wid} not found"))?
                    } else {
                        bim_bus
                            .project
                            .walls
                            .last()
                            .ok_or_else(|| "No walls exist yet; draw a wall first before placing a door or window.".to_string())?
                    };
                    let wall_id = host_wall.id;
                    let wall_len = host_wall.length_mm();
                    let kind = parse_opening_kind(
                        call.args.get("opening_kind").and_then(|v| v.as_str()),
                        &raw_kind,
                    );
                    let is_door = matches!(
                        kind,
                        OpeningKind::SingleDoor | OpeningKind::DoubleDoor | OpeningKind::SlidingDoor
                    );
                    let default_w = if matches!(kind, OpeningKind::DoubleDoor) {
                        1600.0
                    } else if is_door {
                        900.0
                    } else {
                        1500.0
                    };
                    let max_open_w = (wall_len - 120.0).max(300.0);
                    let width_mm = arg_f64(&call.args, "width_mm")
                        .unwrap_or(default_w)
                        .clamp(300.0, max_open_w);
                    let height_mm = arg_f64(&call.args, "height_mm")
                        .unwrap_or(if is_door { 2150.0 } else { 1200.0 })
                        .clamp(500.0, 3200.0);
                    let sill_height_mm = arg_f64(&call.args, "sill_height_mm")
                        .unwrap_or(if is_door { 0.0 } else { 900.0 })
                        .clamp(0.0, 2200.0);
                    let raw_offset = arg_f64(&call.args, "offset_along_mm")
                        .unwrap_or_else(|| (wall_len - width_mm) * 0.5);
                    let max_offset = (wall_len - width_mm - 55.0).max(55.0);
                    let offset_along_mm = raw_offset.clamp(55.0, max_offset);
                    let msg = bim_bus.execute(BimCommand::AddOpening {
                        wall_id,
                        kind,
                        offset_along_mm,
                        width_mm,
                        height_mm,
                        sill_height_mm,
                    })?;
                    Ok((
                        msg,
                        json!({
                            "ok": true,
                            "kind": raw_kind,
                            "wall_id": wall_id,
                            "width_mm": width_mm,
                            "height_mm": height_mm,
                            "offset_along_mm": offset_along_mm,
                        }),
                    ))
                }
                _ => Err(format!(
                    "Unsupported draw_bim_element kind '{raw_kind}'. Use 'wall', 'column', 'beam', 'brace', 'footing', 'slab', 'roof', 'door', 'window', or 'opening'."
                )),
            })();

            match res {
                Ok((msg, mut payload)) => {
                    payload["message"] = json!(msg.clone());
                    ToolExecutionOutcome {
                        name: name.to_string(),
                        ok: true,
                        summary: msg,
                        result_json: payload,
                        mutated_bim: true,
                        sync_fem_and_earth: true,
                        fit_camera: was_empty,
                        section_box_update: None,
                        fly_target: None,
                        vg_command: None,
                        cad_layer_command: None,
                        eigenflow_command: None,
                        research_command: None,
                force_diagram_command: None,
                measurement_command: None,
                drift_slab_command: None,
                loads_grids_command: None,
                camera_sun_command: None,
                real_earth_command: None,
                site_parcel_command: None,
                ortho_2d_command: None,
                site_audit_command: None,
                deliverable_export_command: None,
                pareto_code_command: None,
                collab_bcf_command: None,
                drainage_command: None,
                borehole_viewcube_command: None,
                    }
                }
                Err(err) => ToolExecutionOutcome::err(name, err),
            }
        }
        "modify_bim_element" => {
            let action = call
                .args
                .get("action")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_ascii_lowercase();
            let el_id = arg_usize(&call.args, "element_id");
            let wall_id_opt = arg_usize(&call.args, "wall_id").or(el_id);
            let res: Result<(String, bool), String> = (|| match action.as_str() {
                "move" => {
                    let id = el_id
                        .or_else(|| bim_bus.project.latest_element_id())
                        .ok_or_else(|| "No element_id provided or available to move.".to_string())?;
                    let dx_mm = arg_f64(&call.args, "dx_mm")
                        .or_else(|| arg_f64(&call.args, "dx_m").map(|m| m * 1000.0))
                        .unwrap_or(0.0);
                    let dy_mm = arg_f64(&call.args, "dy_mm")
                        .or_else(|| arg_f64(&call.args, "dy_m").map(|m| m * 1000.0))
                        .unwrap_or(0.0);
                    let msg = bim_bus.execute(BimCommand::MoveElement {
                        element_id: id,
                        delta: P2(dx_mm, dy_mm),
                    })?;
                    Ok((msg, false))
                }
                "rotate" => {
                    let id = el_id
                        .or_else(|| bim_bus.project.latest_element_id())
                        .ok_or_else(|| "No element_id provided or available to rotate.".to_string())?;
                    let angle_deg = arg_f64(&call.args, "angle_deg").unwrap_or(90.0);
                    let msg = bim_bus.execute(BimCommand::RotateElement {
                        element_id: id,
                        angle_deg,
                    })?;
                    Ok((msg, false))
                }
                "delete" | "remove" => {
                    let id = el_id
                        .or(wall_id_opt)
                        .ok_or_else(|| "Missing 'element_id' for delete.".to_string())?;
                    if !bim_element_exists(&bim_bus.project, id) {
                        return Err(format!("Element #{id} not found in active BIM project."));
                    }
                    let msg = bim_bus.execute(BimCommand::DeleteElement { element_id: id })?;
                    Ok((msg, false))
                }
                "resize_wall" => {
                    let wid = wall_id_opt
                        .or_else(|| bim_bus.project.latest_wall_id())
                        .ok_or_else(|| "Missing 'wall_id' (or 'element_id') for resize_wall.".to_string())?;
                    let cur_struct = bim_bus
                        .project
                        .walls
                        .iter()
                        .find(|w| w.id == wid)
                        .map(|w| w.is_structural)
                        .unwrap_or(true);
                    let thickness_mm = arg_f64(&call.args, "thickness_mm")
                        .unwrap_or(200.0)
                        .clamp(80.0, 1200.0);
                    let is_structural =
                        arg_bool(&call.args, "is_structural").unwrap_or(cur_struct);
                    let msg = bim_bus.execute(BimCommand::ResizeWall {
                        wall_id: wid,
                        thickness_mm,
                        is_structural,
                    })?;
                    Ok((msg, false))
                }
                "resize_footing" => {
                    let fid = el_id
                        .or_else(|| bim_bus.project.footings.first().map(|f| f.id))
                        .ok_or_else(|| "No footing found to resize.".to_string())?;
                    let width_mm = arg_f64(&call.args, "width_mm").unwrap_or(1800.0).clamp(600.0, 8000.0);
                    let length_mm = arg_f64(&call.args, "length_mm").unwrap_or(width_mm).clamp(600.0, 8000.0);
                    let thickness_mm = arg_f64(&call.args, "thickness_mm").unwrap_or(550.0).clamp(250.0, 2500.0);
                    let msg = bim_bus.execute(BimCommand::ResizeFooting {
                        footing_id: fid,
                        width_mm,
                        length_mm,
                        thickness_mm,
                    })?;
                    Ok((msg, false))
                }
                "resize_column" => {
                    let cid = el_id
                        .or_else(|| bim_bus.project.columns.first().map(|c| c.id))
                        .ok_or_else(|| "No column found to resize.".to_string())?;
                    let width_mm = arg_f64(&call.args, "width_mm").unwrap_or(450.0).clamp(150.0, 2500.0);
                    let depth_mm = arg_f64(&call.args, "depth_mm").unwrap_or(width_mm).clamp(150.0, 2500.0);
                    let rot = bim_bus
                        .project
                        .columns
                        .iter()
                        .find(|c| c.id == cid)
                        .map(|c| c.rotation_deg)
                        .unwrap_or(0.0);
                    let msg = bim_bus.execute(BimCommand::ResizeColumn {
                        column_id: cid,
                        width_mm,
                        depth_mm,
                        rotation_deg: rot,
                        profile_name: format!("RC {:.0}x{:.0}", width_mm, depth_mm),
                    })?;
                    Ok((msg, false))
                }
                "resize_beam" => {
                    let rid = el_id
                        .or_else(|| bim_bus.project.runs.first().map(|r| r.id))
                        .ok_or_else(|| "No beam run found to resize.".to_string())?;
                    let width_mm = arg_f64(&call.args, "width_mm").unwrap_or(300.0).clamp(120.0, 2000.0);
                    let depth_mm = arg_f64(&call.args, "depth_mm").unwrap_or(600.0).clamp(150.0, 2500.0);
                    let msg = bim_bus.execute(BimCommand::ResizeRun {
                        run_id: rid,
                        width_mm,
                        depth_mm,
                        profile_name: format!("RC {:.0}x{:.0}", width_mm, depth_mm),
                    })?;
                    Ok((msg, false))
                }
                "offset_wall" => {
                    let wid = wall_id_opt
                        .or_else(|| bim_bus.project.latest_wall_id())
                        .ok_or_else(|| "No wall available to offset.".to_string())?;
                    let offset_mm = arg_f64(&call.args, "offset_mm").unwrap_or(1000.0);
                    let msg = bim_bus.execute(BimCommand::OffsetWall {
                        wall_id: wid,
                        offset_mm,
                    })?;
                    Ok((msg, false))
                }
                "split_wall" => {
                    let wid = wall_id_opt
                        .or_else(|| bim_bus.project.latest_wall_id())
                        .ok_or_else(|| "No wall available to split.".to_string())?;
                    let split_pt = arg_p2_mm(&call.args, "split_pt_m", "split_pt_mm").or_else(|| {
                        bim_bus
                            .project
                            .walls
                            .iter()
                            .find(|w| w.id == wid)
                            .map(|w| (w.start + w.end) * 0.5)
                    }).ok_or_else(|| format!("Wall #{wid} not found"))?;
                    let msg = bim_bus.execute(BimCommand::SplitWall {
                        wall_id: wid,
                        split_pt,
                    })?;
                    Ok((msg, false))
                }
                "trim_extend_walls" => {
                    let wa = wall_id_opt
                        .ok_or_else(|| "Missing 'wall_id' for trim_extend_walls.".to_string())?;
                    let wb = arg_usize(&call.args, "wall_b_id")
                        .ok_or_else(|| "Missing 'wall_b_id' for trim_extend_walls.".to_string())?;
                    let msg = bim_bus.execute(BimCommand::TrimExtendWalls {
                        wall_a_id: wa,
                        wall_b_id: wb,
                    })?;
                    Ok((msg, false))
                }
                "mirror" => {
                    let cx = bim_bus
                        .project
                        .plan_extents_mm()
                        .map_or(0.0, |(a, b)| 0.5 * (a[0] + b[0]));
                    let msg = bim_bus.execute(BimCommand::MirrorElements {
                        axis_a: P2(cx, -10_000.0),
                        axis_b: P2(cx, 10_000.0),
                    })?;
                    Ok((msg, true))
                }
                "set_level_elevation" => {
                    let lid = resolve_level_id(
                        &bim_bus.project,
                        arg_usize(&call.args, "level_id").or(el_id),
                        None,
                        bim_bus.project.levels.len().saturating_sub(1),
                    );
                    let elevation_mm = arg_f64(&call.args, "elevation_mm")
                        .ok_or_else(|| "Missing 'elevation_mm' for set_level_elevation.".to_string())?;
                    let msg = bim_bus.execute(BimCommand::SetLevelElevation {
                        level_id: lid,
                        elevation_mm,
                    })?;
                    Ok((msg, true))
                }
                "reinforce_host" => {
                    let hid = el_id
                        .ok_or_else(|| "Missing 'element_id' for reinforce_host.".to_string())?;
                    let msg = bim_bus.execute(BimCommand::ReinforceHost {
                        host_id: hid,
                        preset: RebarPreset::default(),
                    })?;
                    Ok((msg, false))
                }
                "reinforce_all" => {
                    let msg = bim_bus.execute(BimCommand::ReinforceAllConcrete {
                        preset: RebarPreset::default(),
                    })?;
                    Ok((msg, false))
                }
                "auto_detect_rooms" => {
                    let lid = resolve_level_id(
                        &bim_bus.project,
                        arg_usize(&call.args, "level_id"),
                        None,
                        0,
                    );
                    let msg = bim_bus.execute(BimCommand::AutoDetectRooms { level_id: lid })?;
                    Ok((msg, false))
                }
                "undo" => {
                    let msg = bim_bus
                        .undo()
                        .ok_or_else(|| "Nothing left on BIM undo stack.".to_string())?;
                    Ok((msg, true))
                }
                "redo" => {
                    let msg = bim_bus
                        .redo()
                        .ok_or_else(|| "Nothing left on BIM redo stack.".to_string())?;
                    Ok((msg, true))
                }
                "clear" => {
                    let msg = bim_bus.execute_natural_language("clear")?;
                    Ok((msg, true))
                }
                _ => Err(format!(
                    "Unknown modify_bim_element action '{action}'. Use 'move', 'rotate', 'delete', 'resize_wall', 'resize_footing', 'resize_column', 'resize_beam', 'offset_wall', 'split_wall', 'trim_extend_walls', 'mirror', 'set_level_elevation', 'reinforce_host', 'reinforce_all', 'auto_detect_rooms', 'undo', 'redo', or 'clear'."
                )),
            })();

            match res {
                Ok((msg, fit_cam)) => ToolExecutionOutcome {
                    name: name.to_string(),
                    ok: true,
                    summary: msg.clone(),
                    result_json: json!({
                        "ok": true,
                        "action": action,
                        "message": msg,
                        "counts": {
                            "columns": bim_bus.project.columns.len(),
                            "beams": bim_bus.project.runs.len(),
                            "walls": bim_bus.project.walls.len(),
                            "slabs": bim_bus.project.slabs.len(),
                            "footings": bim_bus.project.footings.len(),
                            "rebars": bim_bus.project.rebars.len(),
                        }
                    }),
                    mutated_bim: true,
                    sync_fem_and_earth: true,
                    fit_camera: fit_cam,
                    section_box_update: None,
                    fly_target: None,
                    vg_command: None,
                    cad_layer_command: None,
                    eigenflow_command: None,
                    research_command: None,
                force_diagram_command: None,
                measurement_command: None,
                drift_slab_command: None,
                loads_grids_command: None,
                camera_sun_command: None,
                real_earth_command: None,
                site_parcel_command: None,
                ortho_2d_command: None,
                site_audit_command: None,
                deliverable_export_command: None,
                pareto_code_command: None,
                collab_bcf_command: None,
                drainage_command: None,
                borehole_viewcube_command: None,
                },
                Err(err) => ToolExecutionOutcome::err(name, err),
            }
        }
        "transform_building" => {
            let op_name = call
                .args
                .get("operation")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_ascii_lowercase();
            let capture_delta = arg_bool(&call.args, "capture_renovation_delta").unwrap_or(false);
            let delta_layer_name = call
                .args
                .get("delta_layer_name")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("EigenThink Renovation Delta")
                .to_string();

            let (op, fit_cam) = match op_name.as_str() {
                "add_stories" => (
                    BuildingTransformOp::AddStories {
                        count: arg_usize(&call.args, "count").unwrap_or(1),
                        story_height_mm: arg_f64(&call.args, "story_height_mm").unwrap_or(3500.0),
                    },
                    true,
                ),
                "remove_top_story" => (BuildingTransformOp::RemoveTopStory, true),
                "scale_all_columns" => (
                    BuildingTransformOp::ScaleAllColumns {
                        width_mm: arg_f64(&call.args, "width_mm"),
                        depth_mm: arg_f64(&call.args, "depth_mm"),
                        scale_factor: arg_f64(&call.args, "scale_factor"),
                    },
                    false,
                ),
                "scale_all_beams" => (
                    BuildingTransformOp::ScaleAllBeams {
                        width_mm: arg_f64(&call.args, "width_mm"),
                        depth_mm: arg_f64(&call.args, "depth_mm"),
                        scale_factor: arg_f64(&call.args, "scale_factor"),
                    },
                    false,
                ),
                "set_uniform_story_height" => (
                    BuildingTransformOp::SetUniformStoryHeight {
                        story_height_mm: arg_f64(&call.args, "story_height_mm").unwrap_or(3600.0),
                    },
                    true,
                ),
                "add_perimeter_walls" => (
                    BuildingTransformOp::AddPerimeterWalls {
                        thickness_mm: arg_f64(&call.args, "thickness_mm").unwrap_or(200.0),
                        include_openings: arg_bool(&call.args, "include_openings").unwrap_or(true),
                    },
                    false,
                ),
                "add_sloped_roof" => (
                    BuildingTransformOp::AddSlopedRoof {
                        roof_slope_deg: arg_f64(&call.args, "roof_slope_deg").unwrap_or(14.0),
                        thickness_mm: arg_f64(&call.args, "thickness_mm").unwrap_or(160.0),
                    },
                    true,
                ),
                _ => {
                    return ToolExecutionOutcome::err(
                        name,
                        "Unknown operation for transform_building. Use 'add_stories', 'remove_top_story', 'scale_all_columns', 'scale_all_beams', 'set_uniform_story_height', 'add_perimeter_walls', or 'add_sloped_roof'.",
                    );
                }
            };

            match bim_bus.transform_building(op) {
                Ok(msg) => ToolExecutionOutcome {
                    name: name.to_string(),
                    ok: true,
                    summary: msg.clone(),
                    result_json: json!({
                        "ok": true,
                        "operation": op_name,
                        "message": msg,
                        "capture_renovation_delta": capture_delta,
                        "counts": {
                            "levels": bim_bus.project.levels.len(),
                            "columns": bim_bus.project.columns.len(),
                            "beams": bim_bus.project.runs.len(),
                            "walls": bim_bus.project.walls.len(),
                            "slabs": bim_bus.project.slabs.len(),
                        }
                    }),
                    mutated_bim: true,
                    sync_fem_and_earth: true,
                    fit_camera: fit_cam,
                    section_box_update: None,
                    fly_target: None,
                    vg_command: None,
                    cad_layer_command: None,
                    eigenflow_command: None,
                    research_command: if capture_delta {
                        Some(ToolResearchCommand::ManageIfcxStack {
                            action: "add_delta".to_string(),
                            layer_name: Some(delta_layer_name),
                        })
                    } else {
                        None
                    },
                    force_diagram_command: None,
                    measurement_command: None,
                    drift_slab_command: None,
                    loads_grids_command: None,
                    camera_sun_command: None,
                real_earth_command: None,
                site_parcel_command: None,
                ortho_2d_command: None,
                site_audit_command: None,
                deliverable_export_command: None,
                pareto_code_command: None,
                collab_bcf_command: None,
                drainage_command: None,
                borehole_viewcube_command: None,
                },
                Err(err) => ToolExecutionOutcome::err(name, err),
            }
        }
        "run_eigen_fusion_loop" => {
            use crate::core::eigen_fusion::{run_eigen_fusion_pipeline, EigenFusionConfig};

            let mut cfg = EigenFusionConfig::default();
            if let Some(tau) = arg_f64(&call.args, "ari_threshold_tau") {
                cfg.ari_threshold_tau = tau;
            }
            if let Some(dcr) = arg_f64(&call.args, "dcr_threshold") {
                cfg.dcr_threshold = dcr;
            }
            if let Some(k) = arg_usize(&call.args, "top_k_escalations") {
                cfg.top_k_escalations = k;
            }
            if let Some(lam) = arg_f64(&call.args, "lambda") {
                cfg.stiffness_retention_lambda = lam;
            }
            if let Some(ar) = arg_bool(&call.args, "auto_retrofit") {
                cfg.auto_retrofit = ar;
            }
            if let Some(mi) = arg_usize(&call.args, "max_iterations") {
                cfg.max_iterations = mi;
            }
            if let Some(fnl) = arg_bool(&call.args, "force_nonlinear") {
                cfg.force_nonlinear = fnl;
            }
            if let Some(cap) = arg_bool(&call.args, "capture_ifcx_delta") {
                cfg.capture_ifcx_delta = cap;
            }
            let delta_layer_name = call
                .args
                .get("delta_layer_name")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("Eigen-Fusion Auto-Retrofit Delta")
                .to_string();

            match run_eigen_fusion_pipeline(bim_bus, site, site_lat_lon, &cfg) {
                Ok(rep) => {
                    let mutated = rep.total_retrofit_steps > 0;
                    let capture_delta_name = if cfg.capture_ifcx_delta && mutated {
                        Some(delta_layer_name.clone())
                    } else {
                        None
                    };
                    let iters_json: Vec<Value> = rep
                        .iterations
                        .iter()
                        .map(|r| {
                            json!({
                                "iteration": r.iteration,
                                "action_taken": r.action_taken,
                                "gate_decision": r.gate_decision.short_code(),
                                "min_ari": r.min_eigengate_ari,
                                "max_dcr_pct": r.max_dcr_pct,
                                "n2_mechanism_pairs": r.n2_mechanism_pairs,
                                "eigenflow_invoked": r.eigenflow_invoked,
                                "cascade_verdict": r.cascade_verdict,
                                "residual_reserve_rrr": r.residual_reserve_rrr,
                                "compute_savings_pct": r.compute_savings_pct,
                            })
                        })
                        .collect();
                    let latex_preview = rep.to_latex_table();
                    ToolExecutionOutcome {
                        name: name.to_string(),
                        ok: true,
                        summary: rep.summary_verdict.clone(),
                        result_json: json!({
                            "ok": true,
                            "baseline_ifcx_sha256_prefix": rep.baseline_ifcx_sha256_prefix,
                            "final_ifcx_sha256_prefix": rep.final_ifcx_sha256_prefix,
                            "initial_gate_decision": rep.initial_gate_decision.label(),
                            "final_gate_decision": rep.final_gate_decision.label(),
                            "converged": rep.converged,
                            "compute_savings_pct": rep.compute_savings_pct,
                            "total_retrofit_steps": rep.total_retrofit_steps,
                            "total_added_mass_kg": rep.total_added_mass_kg,
                            "total_added_cost_usd": rep.total_added_cost_usd,
                            "bottleneck_member_ids": rep.bottleneck_member_ids,
                            "iterations": iters_json,
                            "summary_verdict": rep.summary_verdict,
                            "latex_table_preview": latex_preview,
                        }),
                        mutated_bim: mutated,
                        sync_fem_and_earth: mutated,
                        fit_camera: false,
                        section_box_update: None,
                        fly_target: None,
                        vg_command: None,
                        cad_layer_command: None,
                        eigenflow_command: Some(ToolEigenFlowCommand::SyncFusionReport {
                            open_studio: true,
                            show_3d: rep.eigenflow_studio.is_some(),
                            capture_delta_name: capture_delta_name.clone(),
                        }),
                        research_command: capture_delta_name.map(|lname| {
                            ToolResearchCommand::ManageIfcxStack {
                                action: "add_delta".to_string(),
                                layer_name: Some(lname),
                            }
                        }),
                        force_diagram_command: None,
                        measurement_command: None,
                        drift_slab_command: None,
                        loads_grids_command: None,
                        camera_sun_command: None,
                real_earth_command: None,
                site_parcel_command: None,
                ortho_2d_command: None,
                site_audit_command: None,
                deliverable_export_command: None,
                pareto_code_command: None,
                collab_bcf_command: None,
                drainage_command: None,
                borehole_viewcube_command: None,
                    }
                }
                Err(err) => ToolExecutionOutcome::err(name, err),
            }
        }
        "design_detailed_building" => {
            let typology = call
                .args
                .get("typology")
                .and_then(|v| v.as_str())
                .unwrap_or("residential");
            let plan_shape = call
                .args
                .get("plan_shape")
                .and_then(|v| v.as_str())
                .map(BuildingPlanShape::from_str_lossy)
                .unwrap_or(BuildingPlanShape::Rectangular);
            let mut spec = DetailedBuildingSpec::for_typology_and_shape(typology, plan_shape);
            if let Some(pname) = call
                .args
                .get("project_name")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                spec.base.project_name = pname.to_string();
            }
            if let Some(bx) = arg_usize(&call.args, "bays_x") {
                spec.base.bays_x = bx.clamp(1, 8);
            }
            if let Some(by) = arg_usize(&call.args, "bays_y") {
                spec.base.bays_y = by.clamp(1, 8);
            }
            if let Some(sx) = arg_f64(&call.args, "span_x_m") {
                spec.base.span_x_m = sx.clamp(2.5, 18.0);
            }
            if let Some(sy) = arg_f64(&call.args, "span_y_m") {
                spec.base.span_y_m = sy.clamp(2.5, 18.0);
            }
            if let Some(st) = arg_usize(&call.args, "stories") {
                spec.base.stories = st.clamp(1, 12);
                if arg_f64(&call.args, "column_mm").is_none() {
                    spec.base.column_mm =
                        (300.0 + (spec.base.stories as f64) * 45.0).clamp(300.0, 900.0);
                }
            }
            if let Some(sh) = arg_f64(&call.args, "story_height_mm") {
                spec.base.story_height_mm = sh.clamp(2600.0, 6500.0);
            }
            if let Some(rs) = arg_f64(&call.args, "roof_slope_deg") {
                spec.base.roof_slope_deg = rs.clamp(0.0, 35.0);
            }
            if let Some(sys) = call.args.get("structural_system").and_then(|v| v.as_str()) {
                spec.base.structural_system = sys.trim().to_ascii_lowercase();
            }
            if let Some(v) = arg_bool(&call.args, "include_interior_rooms") {
                spec.include_interior_rooms = v;
            }
            if let Some(v) = arg_bool(&call.args, "include_balcony_canopy") {
                spec.include_balcony_canopy = v;
            }
            if let Some(v) = arg_bool(&call.args, "include_core_stairwell") {
                spec.include_core_stairwell = v;
            }
            if let Some(wb) = arg_usize(&call.args, "windows_per_bay") {
                spec.windows_per_bay = wb.clamp(1, 3);
            }
            if let Some(v) = arg_bool(&call.args, "include_rebar_3d") {
                spec.include_rebar_3d = v;
            }
            if let Some(v) = arg_bool(&call.args, "include_dimensions") {
                spec.include_dimensions = v;
            }
            let target_coords = match (
                arg_f64(&call.args, "target_lat"),
                arg_f64(&call.args, "target_lon"),
            ) {
                (Some(la), Some(lo)) => {
                    Some((la.clamp(-85.0, 85.0), lo.clamp(-180.0, 180.0), 18.2_f32))
                }
                _ => None,
            };

            match bim_bus.create_detailed_building(&spec) {
                Ok(rep) => ToolExecutionOutcome {
                    name: name.to_string(),
                    ok: true,
                    summary: rep.summary.clone(),
                    result_json: json!({
                        "ok": true,
                        "summary": rep.summary,
                        "plan_shape": rep.plan_shape,
                        "footprint_width_m": rep.footprint_width_m,
                        "footprint_depth_m": rep.footprint_depth_m,
                        "total_height_m": rep.total_height_m,
                        "gfa_m2": rep.gfa_m2,
                        "target_lat_lon": target_coords.map(|(la, lo, _)| json!([la, lo])),
                        "counts": {
                            "levels": rep.levels,
                            "columns": rep.columns,
                            "beams": rep.beams,
                            "walls": rep.walls,
                            "interior_partitions": rep.interior_partitions,
                            "openings": rep.openings,
                            "slabs": rep.slabs,
                            "footings": rep.footings,
                            "rooms": rep.rooms_count,
                            "rebars": rep.rebar_count,
                            "dimensions": rep.dimensions_count,
                        },
                        "room_names": rep.room_names,
                        "rebar_weight_kg": rep.rebar_weight_kg,
                        "has_balcony_canopy": rep.has_balcony_canopy,
                        "has_core_stairwell": rep.has_core_stairwell,
                    }),
                    mutated_bim: true,
                    sync_fem_and_earth: true,
                    fit_camera: true,
                    section_box_update: None,
                    fly_target: target_coords,
                    vg_command: None,
                    cad_layer_command: None,
                    eigenflow_command: None,
                    research_command: None,
                force_diagram_command: None,
                measurement_command: None,
                drift_slab_command: None,
                loads_grids_command: None,
                camera_sun_command: None,
                real_earth_command: None,
                site_parcel_command: None,
                ortho_2d_command: None,
                site_audit_command: None,
                deliverable_export_command: None,
                pareto_code_command: None,
                collab_bcf_command: None,
                drainage_command: None,
                borehole_viewcube_command: None,
                },
                Err(err) => ToolExecutionOutcome::err(name, err),
            }
        }
        "run_autonomous_engineering_pipeline" => {
            let prompt = call
                .args
                .get("prompt")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("Design a seismic multi-story building with Eigen-Fusion and S-119 dossier");
            let mut req = crate::core::eigen_pipeline::parse_autonomous_brief(
                prompt,
                site_lat_lon,
                None,
            );
            if let Some(loc) = call
                .args
                .get("location_query")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                req.location_query = Some(loc.to_string());
                if arg_f64(&call.args, "target_lat").is_none()
                    && arg_f64(&call.args, "target_lon").is_none()
                {
                    req.target_lat = None;
                    req.target_lon = None;
                }
            }
            if let Some(la) = arg_f64(&call.args, "target_lat") {
                req.target_lat = Some(la.clamp(-85.0, 85.0));
            }
            if let Some(lo) = arg_f64(&call.args, "target_lon") {
                req.target_lon = Some(lo.clamp(-180.0, 180.0));
            }
            if let Some(pname) = call
                .args
                .get("project_name")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                req.project_name = Some(pname.to_string());
            }
            if let Some(t) = call
                .args
                .get("typology")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                req.typology = Some(t.to_ascii_lowercase());
            }
            if let Some(ps) = call
                .args
                .get("plan_shape")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                req.plan_shape = Some(ps.to_ascii_lowercase());
            }
            if let Some(st) = arg_usize(&call.args, "stories") {
                req.stories = Some(st.clamp(1, 12));
            }
            if let Some(bx) = arg_usize(&call.args, "bays_x") {
                req.bays_x = Some(bx.clamp(1, 8));
            }
            if let Some(by) = arg_usize(&call.args, "bays_y") {
                req.bays_y = Some(by.clamp(1, 8));
            }
            if let Some(rs) = arg_f64(&call.args, "roof_slope_deg") {
                req.roof_slope_deg = Some(rs.clamp(0.0, 35.0));
            }
            if let Some(sys) = call
                .args
                .get("structural_system")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                req.structural_system = Some(sys.to_ascii_lowercase());
            }
            req.auto_converge_fusion = arg_bool(&call.args, "auto_converge_fusion").unwrap_or(true);
            req.generate_dossier = arg_bool(&call.args, "generate_dossier").unwrap_or(true);
            req.include_master_index_s000 =
                arg_bool(&call.args, "include_master_index").unwrap_or(false);

            let earth_world = crate::core::gis::PlanetaryWorldState::default();
            match crate::core::eigen_pipeline::run_autonomous_engineering_pipeline(
                bim_bus,
                &earth_world,
                &req,
            ) {
                Ok(rep) => {
                    let steps_json: Vec<Value> = rep
                        .steps
                        .iter()
                        .map(|s| {
                            json!({
                                "index": s.index,
                                "pillar": s.pillar,
                                "title": s.title,
                                "status": s.status.badge_label(),
                                "detail": s.detail,
                            })
                        })
                        .collect();
                    let capture_delta_name = if rep.fusion_report.total_retrofit_steps > 0 {
                        Some("Autonomous Eigen-Fusion Delta".to_string())
                    } else {
                        None
                    };
                    ToolExecutionOutcome {
                        name: name.to_string(),
                        ok: true,
                        summary: rep.summary.clone(),
                        result_json: json!({
                            "ok": true,
                            "resolved_site": rep.resolved_site_label,
                            "site_lat_lon": [rep.site_lat_lon.0, rep.site_lat_lon.1],
                            "seismic_ss_g": rep.site_hazard.seismic_ss_g,
                            "design_wind_ms": rep.site_hazard.design_wind_ms,
                            "building_summary": rep.building_report.summary,
                            "plan_shape": rep.building_report.plan_shape,
                            "levels": rep.building_report.levels,
                            "columns": rep.building_report.columns,
                            "rooms": rep.building_report.rooms_count,
                            "fusion_converged": rep.fusion_report.converged,
                            "compute_savings_pct": rep.fusion_report.compute_savings_pct,
                            "total_retrofit_steps": rep.fusion_report.total_retrofit_steps,
                            "s119_sha256": rep.s119_dossier.as_ref().map(|d| d.sha256_seal.clone()),
                            "s000_sha256": rep.s000_index.as_ref().map(|d| d.sha256_seal.clone()),
                            "steps": steps_json,
                        }),
                        mutated_bim: true,
                        sync_fem_and_earth: true,
                        fit_camera: true,
                        section_box_update: None,
                        fly_target: Some((rep.site_lat_lon.0, rep.site_lat_lon.1, 18.2)),
                        vg_command: None,
                        cad_layer_command: None,
                        eigenflow_command: Some(ToolEigenFlowCommand::SyncFusionReport {
                            open_studio: false,
                            show_3d: true,
                            capture_delta_name,
                        }),
                        research_command: None,
                force_diagram_command: None,
                measurement_command: None,
                drift_slab_command: None,
                loads_grids_command: None,
                camera_sun_command: None,
                real_earth_command: None,
                site_parcel_command: None,
                ortho_2d_command: None,
                site_audit_command: None,
                deliverable_export_command: None,
                pareto_code_command: None,
                collab_bcf_command: None,
                drainage_command: None,
                borehole_viewcube_command: None,
                    }
                }
                Err(err) => ToolExecutionOutcome::err(name, err),
            }
        }
        "batch_bim_commands" => {
            let Some(ops) = call.args.get("operations").and_then(|v| v.as_array()) else {
                return ToolExecutionOutcome::err(
                    name,
                    "Missing required 'operations' array of { tool, arguments } items.",
                );
            };
            if ops.is_empty() {
                return ToolExecutionOutcome::err(name, "'operations' array cannot be empty.");
            }
            let atomic = call
                .args
                .get("atomic")
                .and_then(|v| v.as_bool())
                .unwrap_or(true);
            let label = call
                .args
                .get("label")
                .and_then(|v| v.as_str())
                .unwrap_or("Atomic BIM Batch");

            let pre_snapshot = bim_bus.project.clone();
            let pre_undo_len = bim_bus.undo_stack.len();
            let mut op_summaries = Vec::new();
            let mut any_failed = false;
            let mut fail_msg = String::new();
            let mut any_mutated = false;
            let mut any_sync = false;
            let mut any_fit = false;
            let mut fly_target = None;

            for (idx, item) in ops.iter().take(32).enumerate() {
                let op_name = item
                    .get("tool")
                    .or_else(|| item.get("name"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .trim();
                if op_name.is_empty() {
                    any_failed = true;
                    fail_msg = format!("Operation #{idx} is missing 'tool' name.");
                    break;
                }
                if op_name == "batch_bim_commands" || op_name == "run_what_if_branch" {
                    any_failed = true;
                    fail_msg = format!(
                        "Nested meta-tool '{op_name}' is not allowed inside batch_bim_commands."
                    );
                    break;
                }
                let op_args = item
                    .get("arguments")
                    .or_else(|| item.get("args"))
                    .cloned()
                    .unwrap_or_else(|| json!({}));
                let outcome = execute_headless_tool_with_city(
                    &GeminiToolCall {
                        name: op_name.to_string(),
                        args: op_args,
                    },
                    bim_bus,
                    site,
                    site_lat_lon,
                    active_story_idx,
                    section_box_enabled,
                    city_scene,
                    tin,
                    sea_level_m,
                );
                any_mutated |= outcome.mutated_bim;
                any_sync |= outcome.sync_fem_and_earth;
                any_fit |= outcome.fit_camera;
                if outcome.fly_target.is_some() {
                    fly_target = outcome.fly_target;
                }
                op_summaries.push(json!({
                    "step": idx + 1,
                    "tool": op_name,
                    "ok": outcome.ok,
                    "summary": outcome.summary,
                }));
                if !outcome.ok {
                    any_failed = true;
                    fail_msg = format!("Step #{} ('{op_name}') failed: {}", idx + 1, outcome.summary);
                    if atomic {
                        break;
                    }
                }
            }

            if atomic && any_failed {
                bim_bus.project = pre_snapshot;
                bim_bus.undo_stack.truncate(pre_undo_len);
                return ToolExecutionOutcome::err(
                    name,
                    format!("{label} rolled back cleanly: {fail_msg}"),
                );
            }

            if any_mutated {
                bim_bus.undo_stack.truncate(pre_undo_len);
                bim_bus.undo_stack.push(pre_snapshot);
                bim_bus.redo_stack.clear();
            }

            let p = &bim_bus.project;
            let summary = format!(
                "{label}: executed {} op(s) cleanly (elements={}, cols={}, beams={}, walls={}, slabs={})",
                op_summaries.len(),
                p.element_count(),
                p.columns.len(),
                p.runs.len(),
                p.walls.len(),
                p.slabs.len(),
            );
            ToolExecutionOutcome {
                name: name.to_string(),
                ok: !any_failed,
                summary,
                result_json: json!({
                    "ok": !any_failed,
                    "label": label,
                    "atomic": atomic,
                    "operations_executed": op_summaries.len(),
                    "steps": op_summaries,
                    "counts": {
                        "elements": p.element_count(),
                        "columns": p.columns.len(),
                        "beams": p.runs.len(),
                        "walls": p.walls.len(),
                        "slabs": p.slabs.len(),
                        "rebars": p.rebars.len(),
                    }
                }),
                mutated_bim: any_mutated,
                sync_fem_and_earth: any_sync,
                fit_camera: any_fit,
                section_box_update: None,
                fly_target,
                vg_command: None,
                cad_layer_command: None,
                eigenflow_command: None,
                research_command: None,
                force_diagram_command: None,
                measurement_command: None,
                drift_slab_command: None,
                loads_grids_command: None,
                camera_sun_command: None,
                real_earth_command: None,
                site_parcel_command: None,
                ortho_2d_command: None,
                site_audit_command: None,
                deliverable_export_command: None,
                pareto_code_command: None,
                collab_bcf_command: None,
                drainage_command: None,
                borehole_viewcube_command: None,
            }
        }
        "run_what_if_branch" => {
            let Some(ops) = call.args.get("operations").and_then(|v| v.as_array()) else {
                return ToolExecutionOutcome::err(
                    name,
                    "Missing required 'operations' array of { tool, arguments } items.",
                );
            };
            if ops.is_empty() {
                return ToolExecutionOutcome::err(name, "'operations' array cannot be empty.");
            }
            let label = call
                .args
                .get("label")
                .and_then(|v| v.as_str())
                .unwrap_or("What-If Sandbox Branch");
            let commit_if_improved = call
                .args
                .get("commit_if_improved")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);

            let base_fem = evaluate_project_fem_summary(&bim_bus.project).ok();
            let base_bbs = bim_bus.project.compute_rebar_bbs_report();
            let mut sandbox_bus = BimCommandBus::from_project(bim_bus.project.clone());
            let mut steps = Vec::new();
            let mut failed_reason: Option<String> = None;

            for (idx, item) in ops.iter().take(24).enumerate() {
                let op_name = item
                    .get("tool")
                    .or_else(|| item.get("name"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .trim();
                if op_name.is_empty()
                    || op_name == "batch_bim_commands"
                    || op_name == "run_what_if_branch"
                {
                    failed_reason = Some(format!("Invalid sandbox op '{op_name}' at step #{idx}."));
                    break;
                }
                let op_args = item
                    .get("arguments")
                    .or_else(|| item.get("args"))
                    .cloned()
                    .unwrap_or_else(|| json!({}));
                let outcome = execute_headless_tool_with_city(
                    &GeminiToolCall {
                        name: op_name.to_string(),
                        args: op_args,
                    },
                    &mut sandbox_bus,
                    site,
                    site_lat_lon,
                    active_story_idx,
                    section_box_enabled,
                    city_scene,
                    tin,
                    sea_level_m,
                );
                steps.push(json!({
                    "step": idx + 1,
                    "tool": op_name,
                    "ok": outcome.ok,
                    "summary": outcome.summary,
                }));
                if !outcome.ok {
                    failed_reason = Some(format!(
                        "Branch step #{} ('{op_name}') failed: {}",
                        idx + 1,
                        outcome.summary
                    ));
                    break;
                }
            }

            if let Some(reason) = failed_reason {
                return ToolExecutionOutcome::err(name, reason);
            }

            let branch_fem = evaluate_project_fem_summary(&sandbox_bus.project);
            let branch_bbs = sandbox_bus.project.compute_rebar_bbs_report();
            let (improved_or_safe, delta_dcr, delta_eg, br_dcr, br_eg, br_crit, br_stable) =
                match (base_fem, branch_fem) {
                    (Some((b_dcr, b_eg, _, _, _)), Ok((n_dcr, n_eg, crit, _, stable))) => {
                        let dd = n_dcr - b_dcr;
                        let de = n_eg - b_eg;
                        let ok = stable && n_dcr <= b_dcr + 1e-4 && n_eg >= b_eg - 1e-4;
                        (ok, dd, de, n_dcr, n_eg, crit, stable)
                    }
                    (None, Ok((n_dcr, n_eg, crit, _, stable))) => {
                        (stable, 0.0, n_eg, n_dcr, n_eg, crit, stable)
                    }
                    (_, Err(_)) => (false, 0.0, 0.0, 0.0, 0.0, 0, false),
                };

            let mut committed = false;
            if commit_if_improved && improved_or_safe {
                let pre = bim_bus.project.clone();
                bim_bus.undo_stack.push(pre);
                bim_bus.project = sandbox_bus.project;
                bim_bus.redo_stack.clear();
                committed = true;
            }

            let delta_steel_kg = branch_bbs.total_weight_kg - base_bbs.total_weight_kg;
            let delta_conc_m3 = branch_bbs.total_concrete_m3 - base_bbs.total_concrete_m3;
            let summary = format!(
                "{label}: Branch DCR={:.1}% (Δ{:+.1}%), Min ARI={:.3} (Δ{:+.3}), ΔSteel={:+.1} kg, Committed={committed}",
                br_dcr * 100.0,
                delta_dcr * 100.0,
                br_eg,
                delta_eg,
                delta_steel_kg
            );
            ToolExecutionOutcome {
                name: name.to_string(),
                ok: true,
                summary,
                result_json: json!({
                    "ok": true,
                    "label": label,
                    "committed": committed,
                    "improved_or_safe": improved_or_safe,
                    "branch_kinematic_stable": br_stable,
                    "branch_max_dcr": br_dcr,
                    "delta_max_dcr": delta_dcr,
                    "branch_min_eigengate": br_eg,
                    "delta_min_eigengate": delta_eg,
                    "branch_critical_members": br_crit,
                    "delta_steel_kg": delta_steel_kg,
                    "delta_concrete_m3": delta_conc_m3,
                    "steps": steps,
                }),
                mutated_bim: committed,
                sync_fem_and_earth: committed,
                fit_camera: false,
                section_box_update: None,
                fly_target: None,
                vg_command: None,
                cad_layer_command: None,
                eigenflow_command: None,
                research_command: None,
                force_diagram_command: None,
                measurement_command: None,
                drift_slab_command: None,
                loads_grids_command: None,
                camera_sun_command: None,
                real_earth_command: None,
                site_parcel_command: None,
                ortho_2d_command: None,
                site_audit_command: None,
                deliverable_export_command: None,
                pareto_code_command: None,
                collab_bcf_command: None,
                drainage_command: None,
                borehole_viewcube_command: None,
            }
        }
        "query_force_diagrams" => {
            use crate::core::{FemSolver, ForceDiagramKind, LoadCombinationPreset};

            let combo = call
                .args
                .get("combination")
                .and_then(|v| v.as_str())
                .and_then(LoadCombinationPreset::from_arg)
                .unwrap_or(LoadCombinationPreset::EnvelopeMax);
            let diagram_kind = call
                .args
                .get("diagram_kind")
                .and_then(|v| v.as_str())
                .and_then(|raw| match raw.trim().to_ascii_lowercase().as_str() {
                    "bmd" | "moment" | "bending" => Some(ForceDiagramKind::BendingMoment),
                    "sfd" | "shear" => Some(ForceDiagramKind::ShearForce),
                    "afd" | "axial" | "nfd" => Some(ForceDiagramKind::AxialForce),
                    "reactions" | "react" | "supports" => Some(ForceDiagramKind::SupportReactions),
                    "off" | "none" | "clear" => Some(ForceDiagramKind::Off),
                    _ => None,
                });
            let export_sheet_s121 = arg_bool(&call.args, "export_sheet_s121").unwrap_or(false);

            let fem = bim_bus.project.to_structural_model();
            if fem.elements.is_empty() {
                return ToolExecutionOutcome::err(
                    name,
                    "No structural FEM elements found in active BIM model.",
                );
            }
            match FemSolver::solve_force_diagrams_for_combination(&fem, combo) {
                Ok(snap) => {
                    let mut sorted_mems = snap.members.clone();
                    sorted_mems.sort_by(|a, b| b.max_abs_moment_nm.total_cmp(&a.max_abs_moment_nm));
                    let top_members: Vec<Value> = sorted_mems
                        .iter()
                        .take(8)
                        .map(|m| {
                            json!({
                                "element_id": m.element_id,
                                "name": m.element_name,
                                "axial_kn": (m.axial_n * 0.001 * 100.0).round() / 100.0,
                                "max_shear_kn": (m.max_abs_shear_n * 0.001 * 100.0).round() / 100.0,
                                "max_moment_knm": (m.max_abs_moment_nm * 0.001 * 100.0).round() / 100.0,
                                "moment_mid_knm": (m.moment_mid_nm * 0.001 * 100.0).round() / 100.0,
                            })
                        })
                        .collect();
                    let mut sorted_rx = snap.reactions.clone();
                    sorted_rx.sort_by(|a, b| b.resultant_n.total_cmp(&a.resultant_n));
                    let top_reactions: Vec<Value> = sorted_rx
                        .iter()
                        .take(8)
                        .map(|r| {
                            json!({
                                "node_id": r.node_id,
                                "pos_m": r.pos_m,
                                "rx_kn": (r.force_n[0] * 0.001 * 100.0).round() / 100.0,
                                "ry_kn": (r.force_n[1] * 0.001 * 100.0).round() / 100.0,
                                "rz_kn": (r.force_n[2] * 0.001 * 100.0).round() / 100.0,
                                "resultant_kn": (r.resultant_n * 0.001 * 100.0).round() / 100.0,
                            })
                        })
                        .collect();
                    let summary = format!(
                        "{}: |Mmax|={:.1} kNm, |Vmax|={:.1} kN, |Nmax|={:.1} kN, ΣRy={:.1} kN, ΣVh={:.1} kN{}",
                        snap.combination_label,
                        snap.peak_moment_knm,
                        snap.peak_shear_kn,
                        snap.peak_axial_kn,
                        snap.total_vertical_reaction_kn,
                        snap.total_base_shear_kn,
                        if export_sheet_s121 { " + Sheet S-121 queued" } else { "" },
                    );
                    ToolExecutionOutcome {
                        name: name.to_string(),
                        ok: true,
                        summary,
                        result_json: json!({
                            "ok": true,
                            "combination": snap.combination.short_label(),
                            "combination_label": snap.combination_label,
                            "diagram_kind": diagram_kind.map(|k| k.label()),
                            "export_sheet_s121": export_sheet_s121,
                            "peak_moment_knm": snap.peak_moment_knm,
                            "peak_shear_kn": snap.peak_shear_kn,
                            "peak_axial_kn": snap.peak_axial_kn,
                            "total_vertical_reaction_kn": snap.total_vertical_reaction_kn,
                            "total_base_shear_kn": snap.total_base_shear_kn,
                            "member_count": snap.members.len(),
                            "support_count": snap.reactions.len(),
                            "top_members": top_members,
                            "top_reactions": top_reactions,
                        }),
                        mutated_bim: false,
                        sync_fem_and_earth: false,
                        fit_camera: false,
                        section_box_update: None,
                        fly_target: None,
                        vg_command: None,
                        cad_layer_command: None,
                        eigenflow_command: None,
                        research_command: None,
                        force_diagram_command: Some(ToolForceDiagramCommand {
                            combination: combo,
                            diagram_kind,
                            export_sheet_s121,
                        }),
                        measurement_command: None,
                        drift_slab_command: None,
                        loads_grids_command: None,
                        camera_sun_command: None,
                real_earth_command: None,
                site_parcel_command: None,
                ortho_2d_command: None,
                site_audit_command: None,
                deliverable_export_command: None,
                pareto_code_command: None,
                collab_bcf_command: None,
                drainage_command: None,
                borehole_viewcube_command: None,
                    }
                }
                Err(err) => ToolExecutionOutcome::err(name, err),
            }
        }
        "manage_3d_measurements" => {
            let Some(action_raw) = call.args.get("action").and_then(|v| v.as_str()) else {
                return ToolExecutionOutcome::err(
                    name,
                    "Missing required string parameter `action`.",
                );
            };
            let action = action_raw.trim().to_ascii_lowercase();
            let note = call
                .args
                .get("note")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            let mode = call
                .args
                .get("mode")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());

            let parse_points = || -> Result<Vec<[f32; 3]>, String> {
                let arr = call
                    .args
                    .get("points_enu_m")
                    .and_then(|v| v.as_array())
                    .ok_or_else(|| "Missing `points_enu_m` array of [x, y, z] coordinates.".to_string())?;
                let mut pts = Vec::with_capacity(arr.len());
                for item in arr {
                    let coords = item
                        .as_array()
                        .ok_or_else(|| "Each vertex in `points_enu_m` must be [x, y, z].".to_string())?;
                    if coords.len() < 3 {
                        return Err("Each [x, y, z] vertex needs 3 numeric components.".to_string());
                    }
                    let x = coords[0].as_f64().ok_or("Invalid X coordinate")? as f32;
                    let y = coords[1].as_f64().ok_or("Invalid Y coordinate")? as f32;
                    let z = coords[2].as_f64().ok_or("Invalid Z coordinate")? as f32;
                    pts.push([x, y, z]);
                }
                Ok(pts)
            };

            let (summary, result_json, cmd) = match action.as_str() {
                "pin_distance" => {
                    let pts = match parse_points() {
                        Ok(p) if p.len() >= 2 => p,
                        Ok(_) => {
                            return ToolExecutionOutcome::err(
                                name,
                                "`pin_distance` requires at least 2 [x, y, z] points.",
                            )
                        }
                        Err(e) => return ToolExecutionOutcome::err(name, e),
                    };
                    let mut d3 = 0.0_f64;
                    let mut dxy = 0.0_f64;
                    for w in pts.windows(2) {
                        let dx = (w[1][0] - w[0][0]) as f64;
                        let dy = (w[1][1] - w[0][1]) as f64;
                        let dz = (w[1][2] - w[0][2]) as f64;
                        d3 += (dx * dx + dy * dy + dz * dz).sqrt();
                        dxy += dx.hypot(dy);
                    }
                    let dz = (pts[pts.len() - 1][2] - pts[0][2]) as f64;
                    let slope_deg = if dxy < 1e-5 && dz.abs() < 1e-5 {
                        0.0
                    } else {
                        dz.abs().atan2(dxy).to_degrees()
                    };
                    (
                        format!(
                            "Pinned 3D Distance = {d3:.2} m (ΔXY {dxy:.2} m, ΔZ {dz:+.2} m, slope {slope_deg:.1}°)"
                        ),
                        json!({
                            "ok": true,
                            "action": "pin_distance",
                            "distance_3d_m": d3,
                            "horizontal_distance_m": dxy,
                            "delta_z_m": dz,
                            "slope_deg": slope_deg,
                            "note": note,
                        }),
                        ToolMeasurementCommand::Pin {
                            mode: "distance_3d".to_string(),
                            points_enu_m: pts,
                            note,
                        },
                    )
                }
                "pin_clear_height" => {
                    let pts = match parse_points() {
                        Ok(p) if p.len() >= 2 => p,
                        Ok(_) => {
                            return ToolExecutionOutcome::err(
                                name,
                                "`pin_clear_height` requires at least 2 [x, y, z] points.",
                            )
                        }
                        Err(e) => return ToolExecutionOutcome::err(name, e),
                    };
                    let z0 = pts[0][2] as f64;
                    let z1 = pts[pts.len() - 1][2] as f64;
                    let clear_h = (z1 - z0).abs();
                    (
                        format!("Pinned Clear-Height = {clear_h:.2} m (Z {z0:.2} -> {z1:.2} m)"),
                        json!({
                            "ok": true,
                            "action": "pin_clear_height",
                            "clear_height_m": clear_h,
                            "z_start_m": z0,
                            "z_end_m": z1,
                            "note": note,
                        }),
                        ToolMeasurementCommand::Pin {
                            mode: "clear_height".to_string(),
                            points_enu_m: pts,
                            note,
                        },
                    )
                }
                "pin_polygon_area" => {
                    let pts = match parse_points() {
                        Ok(p) if p.len() >= 3 => p,
                        Ok(_) => {
                            return ToolExecutionOutcome::err(
                                name,
                                "`pin_polygon_area` requires at least 3 [x, y, z] vertices.",
                            )
                        }
                        Err(e) => return ToolExecutionOutcome::err(name, e),
                    };
                    let n = pts.len();
                    let (mut nx, mut ny, mut nz) = (0.0_f64, 0.0_f64, 0.0_f64);
                    let mut perim = 0.0_f64;
                    for i in 0..n {
                        let a = pts[i];
                        let b = pts[(i + 1) % n];
                        let (x0, y0, z0) = (a[0] as f64, a[1] as f64, a[2] as f64);
                        let (x1, y1, z1) = (b[0] as f64, b[1] as f64, b[2] as f64);
                        nx += (y0 - y1) * (z0 + z1);
                        ny += (z0 - z1) * (x0 + x1);
                        nz += (x0 - x1) * (y0 + y1);
                        perim += ((x1 - x0).powi(2) + (y1 - y0).powi(2) + (z1 - z0).powi(2)).sqrt();
                    }
                    let area_m2 = 0.5 * (nx * nx + ny * ny + nz * nz).sqrt();
                    (
                        format!(
                            "Pinned 3D Polygon Area = {area_m2:.1} m² (Perimeter {perim:.1} m)"
                        ),
                        json!({
                            "ok": true,
                            "action": "pin_polygon_area",
                            "area_m2": area_m2,
                            "perimeter_m": perim,
                            "vertex_count": n,
                            "note": note,
                        }),
                        ToolMeasurementCommand::Pin {
                            mode: "polygon_area".to_string(),
                            points_enu_m: pts,
                            note,
                        },
                    )
                }
                "activate" => (
                    format!(
                        "3D Measure activated ({})",
                        mode.as_deref().unwrap_or("dist")
                    ),
                    json!({ "ok": true, "action": "activate", "mode": mode }),
                    ToolMeasurementCommand::Activate { mode },
                ),
                "deactivate" => (
                    "3D Measure deactivated".to_string(),
                    json!({ "ok": true, "action": "deactivate" }),
                    ToolMeasurementCommand::Deactivate,
                ),
                "show" => (
                    "3D Measurement pins visible".to_string(),
                    json!({ "ok": true, "action": "show" }),
                    ToolMeasurementCommand::SetVisible(true),
                ),
                "hide" => (
                    "3D Measurement pins hidden".to_string(),
                    json!({ "ok": true, "action": "hide" }),
                    ToolMeasurementCommand::SetVisible(false),
                ),
                "clear" => (
                    "Cleared all 3D measurement annotations".to_string(),
                    json!({ "ok": true, "action": "clear" }),
                    ToolMeasurementCommand::ClearAll,
                ),
                "export_ifcx" => (
                    "Queued native IFCX 3D measurement overlay export (.ifcx)".to_string(),
                    json!({ "ok": true, "action": "export_ifcx" }),
                    ToolMeasurementCommand::ExportIfcx,
                ),
                _ => {
                    return ToolExecutionOutcome::err(
                        name,
                        format!("Unknown `manage_3d_measurements` action '{action}'."),
                    )
                }
            };

            ToolExecutionOutcome {
                name: name.to_string(),
                ok: true,
                summary,
                result_json,
                mutated_bim: false,
                sync_fem_and_earth: false,
                fit_camera: false,
                section_box_update: None,
                fly_target: None,
                vg_command: None,
                cad_layer_command: None,
                eigenflow_command: None,
                research_command: None,
                force_diagram_command: None,
                measurement_command: Some(cmd),
                drift_slab_command: None,
                loads_grids_command: None,
                camera_sun_command: None,
                real_earth_command: None,
                site_parcel_command: None,
                ortho_2d_command: None,
                site_audit_command: None,
                deliverable_export_command: None,
                pareto_code_command: None,
                collab_bcf_command: None,
                drainage_command: None,
                borehole_viewcube_command: None,
            }
        }
        "query_story_drift_irregularity" => {
            use crate::core::{
                evaluate_slab_audit, evaluate_story_drift_and_irregularity, DriftRiskCategory,
                LoadCombinationPreset, SlabAuditConfig, SlabContourMetric, StoryDriftConfig,
            };

            let risk_category = match call
                .args
                .get("risk_category")
                .and_then(|v| v.as_str())
                .unwrap_or("cat2")
                .trim()
                .to_ascii_lowercase()
                .as_str()
            {
                "cat3" | "iii" | "3" => DriftRiskCategory::CatIII,
                "cat4" | "iv" | "4" => DriftRiskCategory::CatIV,
                _ => DriftRiskCategory::CatI_II,
            };
            let cd_factor = arg_f64(&call.args, "cd_factor")
                .unwrap_or(5.5)
                .clamp(1.0, 8.0);
            let load_combo = call
                .args
                .get("combination")
                .and_then(|v| v.as_str())
                .and_then(LoadCombinationPreset::from_arg)
                .unwrap_or(LoadCombinationPreset::Lc4_12D10E10L);
            let include_slab_audit = arg_bool(&call.args, "include_slab_audit").unwrap_or(true);
            let slab_metric = match call
                .args
                .get("slab_metric")
                .and_then(|v| v.as_str())
                .unwrap_or("deflection")
                .trim()
                .to_ascii_lowercase()
                .as_str()
            {
                "crack" | "wk" | "crack_width" => SlabContourMetric::CrackWidth,
                "punching" | "punching_shear" | "b0" => SlabContourMetric::PunchingShear,
                _ => SlabContourMetric::Deflection,
            };
            let deflection_limit_ratio = arg_f64(&call.args, "deflection_limit")
                .map(|v| if (v - 360.0).abs() < 20.0 { 360.0 } else { 240.0 })
                .unwrap_or(240.0);
            let fc_mpa = arg_f64(&call.args, "fc_mpa")
                .unwrap_or(30.0)
                .clamp(17.0, 90.0);
            let show_drift_overlay = arg_bool(&call.args, "show_drift_overlay").or(Some(true));
            let show_slab_overlay =
                arg_bool(&call.args, "show_slab_overlay").or(Some(include_slab_audit));
            let export_sheet_s122 = arg_bool(&call.args, "export_sheet_s122").unwrap_or(false);

            let fem = bim_bus.project.to_structural_model();
            if fem.elements.is_empty() {
                return ToolExecutionOutcome::err(
                    name,
                    "No structural FEM elements found in active BIM model.",
                );
            }
            let drift_config = StoryDriftConfig {
                risk_category,
                cd_factor,
                load_combo,
            };
            let drift_report = match evaluate_story_drift_and_irregularity(
                &fem,
                Some(&bim_bus.project),
                drift_config,
            ) {
                Ok(r) => r,
                Err(err) => return ToolExecutionOutcome::err(name, err),
            };

            let (slab_config, slab_json, slab_summary_part) = if include_slab_audit {
                let sc = SlabAuditConfig {
                    metric: slab_metric,
                    fc_mpa,
                    deflection_limit_ratio,
                    ..SlabAuditConfig::default()
                };
                let sr = evaluate_slab_audit(&bim_bus.project, sc);
                let sj = json!({
                    "metric": slab_metric.label(),
                    "panel_count": sr.panels.len(),
                    "punching_zone_count": sr.punching_zones.len(),
                    "max_deflection_mm": (sr.max_deflection_mm * 100.0).round() / 100.0,
                    "max_crack_width_mm": (sr.max_crack_width_mm * 1000.0).round() / 1000.0,
                    "max_punching_dcr": (sr.max_punching_dcr * 1000.0).round() / 1000.0,
                    "governing_status": sr.governing_status.label(),
                    "pass_count": sr.pass_count,
                    "warning_count": sr.warning_count,
                    "fail_count": sr.fail_count,
                });
                let sp = format!(
                    " | Slab ({}) δmax={:.1} mm, wk={:.2} mm, punching b0 DCR={:.2} ({})",
                    slab_metric.label(),
                    sr.max_deflection_mm,
                    sr.max_crack_width_mm,
                    sr.max_punching_dcr,
                    sr.governing_status.label(),
                );
                (Some(sc), Some(sj), sp)
            } else {
                (None, None, String::new())
            };

            let stories_json: Vec<Value> = drift_report
                .stories
                .iter()
                .map(|st| {
                    json!({
                        "story_index": st.story_index,
                        "level_name": st.level_name,
                        "story_height_m": (st.story_height_m * 100.0).round() / 100.0,
                        "drift_ratio_pct": (st.drift_ratio * 10000.0).round() / 100.0,
                        "allowable_drift_pct": (st.allowable_drift_ratio * 10000.0).round() / 100.0,
                        "torsional_ratio": (st.torsional_ratio * 1000.0).round() / 1000.0,
                        "torsional_ax": (st.torsional_ax * 1000.0).round() / 1000.0,
                        "torsional_status": st.torsional_status.label(),
                        "soft_story_status": st.soft_story_status.label(),
                        "pdelta_theta": (st.pdelta_theta * 10000.0).round() / 10000.0,
                        "pdelta_status": st.pdelta_status.label(),
                        "status": st.status.label(),
                    })
                })
                .collect();

            let summary = format!(
                "{}{} [{}]{}",
                drift_report.summary_line,
                if drift_report.overall_pass { "" } else { " (EXCEEDS CODE LIMIT)" },
                risk_category.short_label(),
                if export_sheet_s122 {
                    format!("{slab_summary_part} + Sheet S-122 queued")
                } else {
                    slab_summary_part
                },
            );

            ToolExecutionOutcome {
                name: name.to_string(),
                ok: true,
                summary,
                result_json: json!({
                    "ok": true,
                    "risk_category": risk_category.short_label(),
                    "cd_factor": cd_factor,
                    "combination": load_combo.short_label(),
                    "max_drift_ratio_pct": (drift_report.max_drift_ratio * 10000.0).round() / 100.0,
                    "allowable_drift_ratio_pct": (drift_report.allowable_drift_ratio * 10000.0).round() / 100.0,
                    "max_torsional_ratio": (drift_report.max_torsional_ratio * 1000.0).round() / 1000.0,
                    "max_pdelta_theta": (drift_report.max_pdelta_theta * 10000.0).round() / 10000.0,
                    "soft_story_count": drift_report.soft_story_count,
                    "torsional_irregular_count": drift_report.torsional_irregular_count,
                    "overall_pass": drift_report.overall_pass,
                    "stories": stories_json,
                    "slab_audit": slab_json,
                    "export_sheet_s122": export_sheet_s122,
                }),
                mutated_bim: false,
                sync_fem_and_earth: false,
                fit_camera: false,
                section_box_update: None,
                fly_target: None,
                vg_command: None,
                cad_layer_command: None,
                eigenflow_command: None,
                research_command: None,
                force_diagram_command: None,
                measurement_command: None,
                drift_slab_command: Some(ToolDriftSlabCommand {
                    drift_config,
                    slab_config,
                    show_drift_overlay,
                    show_slab_overlay,
                    export_sheet_s122,
                }),
                loads_grids_command: None,
                camera_sun_command: None,
                real_earth_command: None,
                site_parcel_command: None,
                ortho_2d_command: None,
                site_audit_command: None,
                deliverable_export_command: None,
                pareto_code_command: None,
                collab_bcf_command: None,
                drainage_command: None,
                borehole_viewcube_command: None,
            }
        }
        "manage_loads_and_grids" => {
            let Some(action_raw) = call.args.get("action").and_then(|v| v.as_str()) else {
                return ToolExecutionOutcome::err(
                    name,
                    "Missing required string parameter `action`.",
                );
            };
            let action = action_raw.trim().to_ascii_lowercase();
            let note = call
                .args
                .get("note")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            let pos_xy_mm = call
                .args
                .get("pos_m")
                .and_then(|v| v.as_array())
                .and_then(|a| {
                    if a.len() >= 2 {
                        Some(P2(
                            a[0].as_f64()? * 1000.0,
                            a[1].as_f64()? * 1000.0,
                        ))
                    } else {
                        None
                    }
                });
            let pos_enu_m = call
                .args
                .get("pos_m")
                .and_then(|v| v.as_array())
                .and_then(|a| {
                    if a.len() >= 3 {
                        Some([
                            a[0].as_f64()? as f32,
                            a[1].as_f64()? as f32,
                            a[2].as_f64()? as f32,
                        ])
                    } else if a.len() >= 2 {
                        Some([a[0].as_f64()? as f32, a[1].as_f64()? as f32, 4.0])
                    } else {
                        None
                    }
                });
            let top_level_id = bim_bus
                .project
                .levels
                .iter()
                .max_by(|a, b| a.elevation_mm.total_cmp(&b.elevation_mm))
                .map(|l| l.id)
                .unwrap_or(1);

            let mut mutated_bim = false;
            let mut sync_fem_and_earth = false;
            let mut cmd_out: Option<ToolLoadsGridsCommand> = None;
            let mut result_json = json!({ "ok": true, "action": action });

            let summary = match action.as_str() {
                "add_point_load" | "add_line_load" | "add_area_load" => {
                    let level_id = arg_usize(&call.args, "level_id").unwrap_or(top_level_id);
                    let target_element_id = arg_usize(&call.args, "element_id");
                    let val_fallback = arg_f64(&call.args, "value_kn");
                    let fx_kn = arg_f64(&call.args, "fx_kn").unwrap_or(0.0);
                    let fz_kn = arg_f64(&call.args, "fz_kn").unwrap_or(0.0);
                    let (kind, default_fy) = match action.as_str() {
                        "add_point_load" => (BimCustomLoadKind::PointNodal, -50.0),
                        "add_line_load" => (BimCustomLoadKind::LineDistributed, -15.0),
                        _ => (BimCustomLoadKind::AreaFloor, -4.5),
                    };
                    let fy_kn = arg_f64(&call.args, "fy_kn")
                        .or(val_fallback)
                        .unwrap_or(default_fy);
                    let pos_mm = pos_xy_mm.unwrap_or_else(|| {
                        if let Some(eid) = target_element_id {
                            if let Some(c) = bim_bus.project.columns.iter().find(|c| c.id == eid) {
                                return c.pos;
                            }
                            if let Some(r) = bim_bus.project.runs.iter().find(|r| r.id == eid) {
                                return P2((r.start.0 + r.end.0) * 0.5, (r.start.1 + r.end.1) * 0.5);
                            }
                        }
                        bim_bus
                            .project
                            .columns
                            .first()
                            .map(|c| c.pos)
                            .unwrap_or(P2(0.0, 0.0))
                    });
                    match bim_bus.execute(BimCommand::AddCustomLoad {
                        name: note.clone(),
                        kind,
                        level_id,
                        target_element_id,
                        pos_mm,
                        fx_kn,
                        fy_kn,
                        fz_kn,
                    }) {
                        Ok(msg) => {
                            mutated_bim = true;
                            sync_fem_and_earth = true;
                            cmd_out = Some(ToolLoadsGridsCommand::ShowLoadArrows(true));
                            result_json["custom_load_count"] = json!(bim_bus.project.custom_loads.len());
                            msg
                        }
                        Err(e) => return ToolExecutionOutcome::err(name, e),
                    }
                }
                "clear_loads" => match bim_bus.execute(BimCommand::ClearCustomLoads) {
                    Ok(msg) => {
                        mutated_bim = true;
                        sync_fem_and_earth = true;
                        msg
                    }
                    Err(e) => return ToolExecutionOutcome::err(name, e),
                },
                "show_loads" | "hide_loads" => {
                    let vis = action == "show_loads";
                    cmd_out = Some(ToolLoadsGridsCommand::ShowLoadArrows(vis));
                    format!("3D Custom Load Vectors {}", if vis { "ON" } else { "OFF" })
                }
                "show_datum" | "hide_datum" => {
                    let vis = action == "show_datum";
                    cmd_out = Some(ToolLoadsGridsCommand::ShowDatumOverlay(vis));
                    format!("3D Structural Grid & Level Datum {}", if vis { "ON" } else { "OFF" })
                }
                "add_grid_x" | "add_grid_y" => {
                    let (mut min_x, mut max_x, mut min_y, mut max_y) =
                        (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
                    for c in &bim_bus.project.columns {
                        min_x = min_x.min(c.pos.0);
                        max_x = max_x.max(c.pos.0);
                        min_y = min_y.min(c.pos.1);
                        max_y = max_y.max(c.pos.1);
                    }
                    for r in &bim_bus.project.runs {
                        min_x = min_x.min(r.start.0).min(r.end.0);
                        max_x = max_x.max(r.start.0).max(r.end.0);
                        min_y = min_y.min(r.start.1).min(r.end.1);
                        max_y = max_y.max(r.start.1).max(r.end.1);
                    }
                    if !min_x.is_finite() {
                        (min_x, max_x, min_y, max_y) = (0.0, 12000.0, 0.0, 10000.0);
                    }
                    let coord_mm = arg_f64(&call.args, "coord_m").unwrap_or(12.0) * 1000.0;
                    let custom_lbl = call
                        .args
                        .get("grid_label")
                        .and_then(|v| v.as_str())
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty());
                    let (label, start, end) = if action == "add_grid_x" {
                        let lbl = custom_lbl.unwrap_or_else(|| {
                            format!("{}", bim_bus.project.grids.len() + 1)
                        });
                        (lbl, P2(coord_mm, min_y - 1500.0), P2(coord_mm, max_y + 1500.0))
                    } else {
                        let ch = (b'A' + (bim_bus.project.grids.len() % 26) as u8) as char;
                        let lbl = custom_lbl.unwrap_or_else(|| ch.to_string());
                        (lbl, P2(min_x - 1500.0, coord_mm), P2(max_x + 1500.0, coord_mm))
                    };
                    match bim_bus.execute(BimCommand::AddGridLine { label, start, end }) {
                        Ok(msg) => {
                            mutated_bim = true;
                            sync_fem_and_earth = true;
                            cmd_out = Some(ToolLoadsGridsCommand::ShowDatumOverlay(true));
                            result_json["grid_count"] = json!(bim_bus.project.grids.len());
                            msg
                        }
                        Err(e) => return ToolExecutionOutcome::err(name, e),
                    }
                }
                "move_grid" | "delete_grid" => {
                    let target_lbl = call
                        .args
                        .get("grid_label")
                        .and_then(|v| v.as_str())
                        .map(|s| s.trim());
                    let grid_id = arg_usize(&call.args, "element_id").or_else(|| {
                        target_lbl.and_then(|lbl| {
                            bim_bus
                                .project
                                .grids
                                .iter()
                                .find(|g| g.label.eq_ignore_ascii_case(lbl))
                                .map(|g| g.id)
                        })
                    });
                    let Some(grid_id) = grid_id else {
                        return ToolExecutionOutcome::err(
                            name,
                            "Grid not found: specify `grid_label` or `element_id`.",
                        );
                    };
                    let res = if action == "move_grid" {
                        let delta_mm = arg_f64(&call.args, "delta_m").unwrap_or(0.5) * 1000.0;
                        bim_bus.execute(BimCommand::MoveGridLine {
                            grid_id,
                            delta_mm,
                            sync_hosted_elements: true,
                        })
                    } else {
                        bim_bus.execute(BimCommand::DeleteGridLine { grid_id })
                    };
                    match res {
                        Ok(msg) => {
                            mutated_bim = true;
                            sync_fem_and_earth = true;
                            cmd_out = Some(ToolLoadsGridsCommand::ShowDatumOverlay(true));
                            result_json["grid_count"] = json!(bim_bus.project.grids.len());
                            msg
                        }
                        Err(e) => return ToolExecutionOutcome::err(name, e),
                    }
                }
                "shift_level" => {
                    let req_lvl = arg_usize(&call.args, "level_id");
                    let lvl_opt = req_lvl
                        .and_then(|id| bim_bus.project.levels.iter().find(|l| l.id == id))
                        .or_else(|| req_lvl.and_then(|i| bim_bus.project.levels.get(i.saturating_sub(1))))
                        .or_else(|| bim_bus.project.levels.get(1))
                        .cloned();
                    let Some(lvl) = lvl_opt else {
                        return ToolExecutionOutcome::err(name, "Target story level not found.");
                    };
                    let new_elevation_mm = if let Some(abs_m) = arg_f64(&call.args, "new_elevation_m")
                    {
                        abs_m * 1000.0
                    } else {
                        lvl.elevation_mm + arg_f64(&call.args, "delta_m").unwrap_or(0.5) * 1000.0
                    };
                    let cascade_upper_levels = arg_bool(&call.args, "cascade_upper").unwrap_or(true);
                    match bim_bus.execute(BimCommand::ShiftLevelStoryHeight {
                        level_id: lvl.id,
                        new_elevation_mm,
                        cascade_upper_levels,
                    }) {
                        Ok(msg) => {
                            mutated_bim = true;
                            sync_fem_and_earth = true;
                            cmd_out = Some(ToolLoadsGridsCommand::ShowDatumOverlay(true));
                            msg
                        }
                        Err(e) => return ToolExecutionOutcome::err(name, e),
                    }
                }
                "rotate_elements" | "mirror_elements" => {
                    let mut targets: Vec<(BimElementKind, usize)> = Vec::new();
                    if let Some(eid) = arg_usize(&call.args, "element_id") {
                        if bim_bus.project.columns.iter().any(|c| c.id == eid) {
                            targets.push((BimElementKind::Column, eid));
                        }
                        if bim_bus.project.runs.iter().any(|r| r.id == eid) {
                            targets.push((BimElementKind::Run, eid));
                        }
                    } else {
                        for c in &bim_bus.project.columns {
                            targets.push((BimElementKind::Column, c.id));
                        }
                        for r in &bim_bus.project.runs {
                            targets.push((BimElementKind::Run, r.id));
                        }
                    }
                    if targets.is_empty() {
                        return ToolExecutionOutcome::err(name, "No BIM elements available to transform.");
                    }
                    let res = if action == "rotate_elements" {
                        let angle_deg = arg_f64(&call.args, "angle_deg").unwrap_or(90.0);
                        bim_bus.execute(BimCommand::RotateElementsBatch {
                            targets,
                            angle_deg,
                            pivot_mm: pos_xy_mm,
                        })
                    } else {
                        let centroid = bim_bus
                            .project
                            .selection_centroid_mm(&targets)
                            .unwrap_or(P2(0.0, 0.0));
                        let axis_spec = call
                            .args
                            .get("mirror_axis")
                            .and_then(|v| v.as_str())
                            .unwrap_or("x")
                            .trim();
                        let (axis_a, axis_b) = if let Some(g) = bim_bus
                            .project
                            .grids
                            .iter()
                            .find(|g| g.label.eq_ignore_ascii_case(axis_spec))
                        {
                            (g.start, g.end)
                        } else if axis_spec.eq_ignore_ascii_case("y") {
                            (centroid, P2(centroid.0 + 1000.0, centroid.1))
                        } else {
                            (centroid, P2(centroid.0, centroid.1 + 1000.0))
                        };
                        let copy = arg_bool(&call.args, "copy").unwrap_or(false);
                        bim_bus.execute(BimCommand::MirrorElementsBatch {
                            targets,
                            axis_a,
                            axis_b,
                            copy,
                        })
                    };
                    match res {
                        Ok(msg) => {
                            mutated_bim = true;
                            sync_fem_and_earth = true;
                            msg
                        }
                        Err(e) => return ToolExecutionOutcome::err(name, e),
                    }
                }
                "split_beam" => {
                    let Some(run_id) = arg_usize(&call.args, "element_id")
                        .or_else(|| bim_bus.project.runs.first().map(|r| r.id))
                    else {
                        return ToolExecutionOutcome::err(name, "No beam/run available to split.");
                    };
                    let ratio = arg_f64(&call.args, "split_ratio").unwrap_or(0.5);
                    match bim_bus.execute(BimCommand::SplitBeamRun { run_id, ratio }) {
                        Ok(msg) => {
                            mutated_bim = true;
                            sync_fem_and_earth = true;
                            result_json["run_count"] = json!(bim_bus.project.runs.len());
                            msg
                        }
                        Err(e) => return ToolExecutionOutcome::err(name, e),
                    }
                }
                "join_beams" => {
                    let Some(run_a_id) = arg_usize(&call.args, "element_id") else {
                        return ToolExecutionOutcome::err(
                            name,
                            "`join_beams` requires `element_id` and `second_element_id`.",
                        );
                    };
                    let Some(run_b_id) = arg_usize(&call.args, "second_element_id") else {
                        return ToolExecutionOutcome::err(
                            name,
                            "`join_beams` requires `second_element_id`.",
                        );
                    };
                    match bim_bus.execute(BimCommand::JoinBeamRuns { run_a_id, run_b_id }) {
                        Ok(msg) => {
                            mutated_bim = true;
                            sync_fem_and_earth = true;
                            result_json["run_count"] = json!(bim_bus.project.runs.len());
                            msg
                        }
                        Err(e) => return ToolExecutionOutcome::err(name, e),
                    }
                }
                "add_brace" => {
                    let pref_lvl = arg_usize(&call.args, "level_id").unwrap_or(1).max(1);
                    let bay_idx = arg_usize(&call.args, "bay_index").unwrap_or(0);
                    let x_brace = arg_bool(&call.args, "x_brace").unwrap_or(true);
                    let Some((base_level_id, top_level_id, start_mm, end_mm)) =
                        bim_bus.project.default_bracing_bay(pref_lvl, bay_idx)
                    else {
                        return ToolExecutionOutcome::err(
                            name,
                            "Need at least 2 story levels with bays before adding diagonal bracing.",
                        );
                    };
                    match bim_bus.execute(BimCommand::AddDiagonalBrace {
                        base_level_id,
                        top_level_id,
                        start_mm,
                        end_mm,
                        x_brace,
                        profile_name: "W150x24".to_string(),
                        width_mm: 150.0,
                        depth_mm: 150.0,
                    }) {
                        Ok(msg) => {
                            mutated_bim = true;
                            sync_fem_and_earth = true;
                            result_json["run_count"] = json!(bim_bus.project.runs.len());
                            msg
                        }
                        Err(e) => return ToolExecutionOutcome::err(name, e),
                    }
                }
                "add_review_pin" => {
                    let title = call
                        .args
                        .get("title")
                        .and_then(|v| v.as_str())
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .unwrap_or_else(|| "Structural Review Issue".to_string());
                    let severity = call
                        .args
                        .get("severity")
                        .and_then(|v| v.as_str())
                        .unwrap_or("warning")
                        .trim()
                        .to_ascii_lowercase();
                    let enu = pos_enu_m.unwrap_or_else(|| {
                        bim_bus
                            .project
                            .columns
                            .first()
                            .map(|c| [(c.pos.0 * 1e-3) as f32, (c.pos.1 * 1e-3) as f32, 3.5])
                            .unwrap_or([0.0, 0.0, 4.0])
                    });
                    let linked_element =
                        arg_usize(&call.args, "element_id").map(|id| format!("Element #{id}"));
                    cmd_out = Some(ToolLoadsGridsCommand::AddReviewPin {
                        title: title.clone(),
                        note: if note.is_empty() {
                            "Anchored in 3D Earth ENU coordinates".to_string()
                        } else {
                            note
                        },
                        pos_enu_m: enu,
                        severity: severity.clone(),
                        linked_element,
                    });
                    result_json["pos_enu_m"] = json!(enu);
                    result_json["severity"] = json!(severity);
                    format!(
                        "Pinned 3D BCF Review Issue '{title}' [{severity}] at ({:.1}, {:.1}, {:.1}) m",
                        enu[0], enu[1], enu[2]
                    )
                }
                "resolve_review_pin" => {
                    let pin_id = arg_usize(&call.args, "pin_id").unwrap_or(1) as u64;
                    cmd_out = Some(ToolLoadsGridsCommand::ResolveReviewPin { id: pin_id });
                    format!("Marked 3D BCF Review Pin #{pin_id} as Resolved")
                }
                "show_review_pins" | "hide_review_pins" => {
                    let vis = action == "show_review_pins";
                    cmd_out = Some(ToolLoadsGridsCommand::SetReviewPinsVisible(vis));
                    format!("3D BCF Review Pins overlay {}", if vis { "ON" } else { "OFF" })
                }
                "clear_review_pins" => {
                    cmd_out = Some(ToolLoadsGridsCommand::ClearReviewPins);
                    "Cleared all 3D BCF Review Pins".to_string()
                }
                "export_review_pins_ifcx" => {
                    cmd_out = Some(ToolLoadsGridsCommand::ExportReviewPinsIfcx);
                    "Queued native IFCX eigengraph::annotation::review_pins_bcf export (.ifcx)".to_string()
                }
                _ => {
                    return ToolExecutionOutcome::err(
                        name,
                        format!("Unknown `manage_loads_and_grids` action '{action}'."),
                    )
                }
            };

            result_json["summary"] = json!(summary);
            ToolExecutionOutcome {
                name: name.to_string(),
                ok: true,
                summary,
                result_json,
                mutated_bim,
                sync_fem_and_earth,
                fit_camera: false,
                section_box_update: None,
                fly_target: None,
                vg_command: None,
                cad_layer_command: None,
                eigenflow_command: None,
                research_command: None,
                force_diagram_command: None,
                measurement_command: None,
                drift_slab_command: None,
                loads_grids_command: cmd_out,
                camera_sun_command: None,
                real_earth_command: None,
                site_parcel_command: None,
                ortho_2d_command: None,
                site_audit_command: None,
                deliverable_export_command: None,
                pareto_code_command: None,
                collab_bcf_command: None,
                drainage_command: None,
                borehole_viewcube_command: None,
            }
        }
        "control_camera_and_sun" => {
            let sun_preset = call
                .args
                .get("sun_preset")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_ascii_lowercase());
            let mut sun_auto = false;
            let mut sun_azimuth_deg = arg_f64(&call.args, "sun_azimuth_deg").map(|v| v as f32);
            let mut sun_altitude_deg = arg_f64(&call.args, "sun_altitude_deg").map(|v| v as f32);
            if let Some(preset) = sun_preset.as_deref() {
                match preset {
                    "auto" | "reset" => sun_auto = true,
                    "morning" | "dawn" => {
                        sun_azimuth_deg.get_or_insert(96.0);
                        sun_altitude_deg.get_or_insert(26.0);
                    }
                    "noon" => {
                        sun_azimuth_deg.get_or_insert(180.0);
                        sun_altitude_deg.get_or_insert(68.0);
                    }
                    "dusk" | "golden" | "sunset" => {
                        sun_azimuth_deg.get_or_insert(262.0);
                        sun_altitude_deg.get_or_insert(12.0);
                    }
                    "night" => {
                        sun_azimuth_deg.get_or_insert(290.0);
                        sun_altitude_deg.get_or_insert(-6.0);
                    }
                    other => {
                        return ToolExecutionOutcome::err(
                            name,
                            format!("Unknown sun_preset '{other}'."),
                        )
                    }
                }
            }
            let sun_hour = arg_f64(&call.args, "sun_hour").map(|v| v as f32);
            let timelapse_playing = arg_bool(&call.args, "timelapse");
            let timelapse_speed_hrs_per_sec =
                arg_f64(&call.args, "timelapse_speed").map(|v| (v as f32).clamp(0.2, 6.0));
            let glazing_reflectivity =
                arg_f64(&call.args, "glazing_reflectivity").map(|v| (v as f32).clamp(0.2, 2.0));
            let sky_dome_intensity =
                arg_f64(&call.args, "sky_dome_intensity").map(|v| (v as f32).clamp(0.35, 1.8));
            let edge_outline_strength =
                arg_f64(&call.args, "edge_outline_strength").map(|v| (v as f32).clamp(0.0, 1.0));
            let camera_action = call
                .args
                .get("camera_action")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_ascii_lowercase())
                .filter(|s| !s.is_empty());
            let preset_name = call
                .args
                .get("preset_name")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());
            let tour_leg_secs =
                arg_f64(&call.args, "tour_leg_secs").map(|v| (v as f32).clamp(1.0, 15.0));

            if !sun_auto
                && sun_hour.is_none()
                && sun_azimuth_deg.is_none()
                && sun_altitude_deg.is_none()
                && timelapse_playing.is_none()
                && timelapse_speed_hrs_per_sec.is_none()
                && glazing_reflectivity.is_none()
                && sky_dome_intensity.is_none()
                && edge_outline_strength.is_none()
                && camera_action.is_none()
            {
                return ToolExecutionOutcome::err(
                    name,
                    "Specify at least one sun, timelapse, PBR, outline, or camera control argument.",
                );
            }

            let mut parts: Vec<String> = Vec::new();
            if sun_auto {
                parts.push("Sun=Auto".to_string());
            } else if let Some(h) = sun_hour {
                parts.push(format!("Sun={h:.1}h"));
            } else if sun_azimuth_deg.is_some() || sun_altitude_deg.is_some() {
                parts.push(format!(
                    "Sun Az={:.0}° Alt={:.0}°",
                    sun_azimuth_deg.unwrap_or(180.0),
                    sun_altitude_deg.unwrap_or(45.0)
                ));
            }
            if let Some(play) = timelapse_playing {
                parts.push(format!("Timelapse={}", if play { "ON" } else { "OFF" }));
            }
            if let Some(g) = glazing_reflectivity {
                parts.push(format!("Glazing={g:.2}x"));
            }
            if let Some(s) = sky_dome_intensity {
                parts.push(format!("Sky={s:.2}x"));
            }
            if let Some(e) = edge_outline_strength {
                parts.push(format!("Outlines={:.0}%", e * 100.0));
            }
            if let Some(ca) = camera_action.as_deref() {
                if let Some(pn) = preset_name.as_deref() {
                    parts.push(format!("Camera={ca}('{pn}')"));
                } else {
                    parts.push(format!("Camera={ca}"));
                }
            }
            let summary = format!("Updated WebGPU Environment/Camera: {}", parts.join(" · "));

            ToolExecutionOutcome {
                name: name.to_string(),
                ok: true,
                summary,
                result_json: json!({
                    "ok": true,
                    "sun_auto": sun_auto,
                    "sun_hour": sun_hour,
                    "sun_azimuth_deg": sun_azimuth_deg,
                    "sun_altitude_deg": sun_altitude_deg,
                    "timelapse_playing": timelapse_playing,
                    "timelapse_speed_hrs_per_sec": timelapse_speed_hrs_per_sec,
                    "glazing_reflectivity": glazing_reflectivity,
                    "sky_dome_intensity": sky_dome_intensity,
                    "edge_outline_strength": edge_outline_strength,
                    "camera_action": camera_action,
                    "preset_name": preset_name,
                    "tour_leg_secs": tour_leg_secs,
                }),
                mutated_bim: false,
                sync_fem_and_earth: false,
                fit_camera: false,
                section_box_update: None,
                fly_target: None,
                vg_command: None,
                cad_layer_command: None,
                eigenflow_command: None,
                research_command: None,
                force_diagram_command: None,
                measurement_command: None,
                drift_slab_command: None,
                loads_grids_command: None,
                camera_sun_command: Some(ToolCameraSunCommand {
                    sun_hour,
                    sun_azimuth_deg,
                    sun_altitude_deg,
                    sun_auto,
                    timelapse_playing,
                    timelapse_speed_hrs_per_sec,
                    glazing_reflectivity,
                    sky_dome_intensity,
                    edge_outline_strength,
                    camera_action,
                    preset_name,
                    tour_leg_secs,
                }),
                real_earth_command: None,
                site_parcel_command: None,
                ortho_2d_command: None,
                site_audit_command: None,
                deliverable_export_command: None,
                pareto_code_command: None,
                collab_bcf_command: None,
                drainage_command: None,
                borehole_viewcube_command: None,
            }
        }
        "control_real_earth" => {
            let basemap = call
                .args
                .get("basemap")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_ascii_lowercase())
                .filter(|s| !s.is_empty());
            let dem_enabled = call.args.get("dem_enabled").and_then(|v| v.as_bool());
            let osm_enabled = call.args.get("osm_enabled").and_then(|v| v.as_bool());
            let contours_enabled = call.args.get("contours_enabled").and_then(|v| v.as_bool());
            let contour_interval_m = call
                .args
                .get("contour_interval_m")
                .and_then(|v| v.as_f64())
                .map(|v| v.clamp(0.5, 25.0));
            let slope_hazard_enabled = call
                .args
                .get("slope_hazard_enabled")
                .and_then(|v| v.as_bool());
            let cache_action = call
                .args
                .get("cache_action")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_ascii_lowercase())
                .filter(|s| !s.is_empty());

            let mut parts = Vec::new();
            if let Some(ref b) = basemap {
                parts.push(format!("basemap={b}"));
            }
            if let Some(d) = dem_enabled {
                parts.push(format!("DEM={}", if d { "on" } else { "off" }));
            }
            if let Some(o) = osm_enabled {
                parts.push(format!("OSM={}", if o { "on" } else { "off" }));
            }
            if let Some(c) = contours_enabled {
                parts.push(format!("contours={}", if c { "on" } else { "off" }));
            }
            if let Some(ci) = contour_interval_m {
                parts.push(format!("interval={ci:.1}m"));
            }
            if let Some(sh) = slope_hazard_enabled {
                parts.push(format!("slope={}", if sh { "on" } else { "off" }));
            }
            if let Some(ref ca) = cache_action {
                parts.push(format!("cache={ca}"));
            }
            let summary = if parts.is_empty() {
                "Real Earth state queried".to_string()
            } else {
                format!("Updated Real Earth: {}", parts.join(" · "))
            };
            ToolExecutionOutcome {
                name: name.to_string(),
                ok: true,
                summary,
                result_json: json!({
                    "ok": true,
                    "basemap": basemap,
                    "dem_enabled": dem_enabled,
                    "osm_enabled": osm_enabled,
                    "contours_enabled": contours_enabled,
                    "contour_interval_m": contour_interval_m,
                    "slope_hazard_enabled": slope_hazard_enabled,
                    "cache_action": cache_action,
                }),
                mutated_bim: false,
                sync_fem_and_earth: false,
                fit_camera: false,
                section_box_update: None,
                fly_target: None,
                vg_command: None,
                cad_layer_command: None,
                eigenflow_command: None,
                research_command: None,
                force_diagram_command: None,
                measurement_command: None,
                drift_slab_command: None,
                loads_grids_command: None,
                camera_sun_command: None,
                real_earth_command: Some(ToolRealEarthCommand {
                    basemap,
                    dem_enabled,
                    osm_enabled,
                    contours_enabled,
                    contour_interval_m,
                    slope_hazard_enabled,
                    cache_action,
                }),
                site_parcel_command: None,
                ortho_2d_command: None,
                site_audit_command: None,
                deliverable_export_command: None,
                pareto_code_command: None,
                collab_bcf_command: None,
                drainage_command: None,
                borehole_viewcube_command: None,
            }
        }
        "manage_site_parcel_and_frame" => {
            let p_name = call
                .args
                .get("name")
                .and_then(|v| v.as_str())
                .filter(|s| !s.trim().is_empty())
                .unwrap_or("AI Site Parcel")
                .trim()
                .to_string();
            let lat = call
                .args
                .get("lat")
                .and_then(|v| v.as_f64())
                .unwrap_or(site_lat_lon.0)
                .clamp(-85.0, 85.0);
            let lon = call
                .args
                .get("lon")
                .and_then(|v| v.as_f64())
                .unwrap_or(site_lat_lon.1)
                .clamp(-180.0, 180.0);
            let width_m = call
                .args
                .get("width_m")
                .and_then(|v| v.as_f64())
                .unwrap_or(24.0)
                .clamp(8.0, 200.0);
            let depth_m = call
                .args
                .get("depth_m")
                .and_then(|v| v.as_f64())
                .unwrap_or(18.0)
                .clamp(8.0, 200.0);
            let setback_m = call
                .args
                .get("setback_m")
                .and_then(|v| v.as_f64())
                .unwrap_or(3.0)
                .clamp(0.0, 20.0);
            let grade_pad = call
                .args
                .get("grade_pad")
                .and_then(|v| v.as_bool())
                .unwrap_or(true);
            let generate_frame = call
                .args
                .get("generate_frame")
                .and_then(|v| v.as_bool())
                .unwrap_or(true);
            let system = match call
                .args
                .get("system")
                .and_then(|v| v.as_str())
                .unwrap_or("rc")
                .trim()
                .to_ascii_lowercase()
                .as_str()
            {
                "dual" | "shear" | "core" => crate::core::gis::SiteFrameSystem::DualShearWallCore,
                "steel" | "wf" => crate::core::gis::SiteFrameSystem::SteelWfFrame,
                _ => crate::core::gis::SiteFrameSystem::RcMomentFrame,
            };
            let frame_config = crate::core::gis::SiteFrameConfig {
                stories: call
                    .args
                    .get("stories")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(4)
                    .clamp(1, 40) as usize,
                basement_levels: call
                    .args
                    .get("basement_levels")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0)
                    .clamp(0, 2) as usize,
                bay_span_m: call
                    .args
                    .get("bay_span_m")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(6.0)
                    .clamp(3.5, 12.0),
                story_height_m: call
                    .args
                    .get("story_height_m")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(3.6)
                    .clamp(2.8, 6.0),
                system,
                align_to_parcel_edge: true,
                auto_size_sections: true,
            };

            let Some(parcel) = crate::core::gis::build_rectangular_site_parcel(
                &p_name,
                (lat, lon),
                width_m,
                depth_m,
                0.0,
                setback_m,
            ) else {
                return ToolExecutionOutcome::err(name, "Failed to build rectangular site parcel.");
            };
            let mut mutated_bim = false;
            let mut frame_json = json!(null);
            let mut summary = format!(
                "Site parcel '{p_name}' ({width_m:.1}×{depth_m:.1} m, {:.0} m², GSB {setback_m:.1} m)",
                parcel.area_m2
            );
            if generate_frame {
                let (proj, rep) = crate::core::gis::build_site_fitted_bim_project_with_config(
                    &parcel,
                    &frame_config,
                );
                *bim_bus = BimCommandBus::from_project(proj);
                mutated_bim = true;
                summary = format!(
                    "{summary} · Generated {} ({}F/{}B, {} cols, {} beams, {} walls)",
                    rep.system.short_label(),
                    frame_config.stories,
                    frame_config.basement_levels,
                    rep.column_count,
                    rep.beam_count,
                    rep.shear_wall_count
                );
                frame_json = json!({
                    "system": rep.system.short_label(),
                    "orientation_deg": rep.orientation_deg,
                    "active_bay_count": rep.active_bay_count,
                    "column_count": rep.column_count,
                    "beam_count": rep.beam_count,
                    "shear_wall_count": rep.shear_wall_count,
                });
            }

            ToolExecutionOutcome {
                name: name.to_string(),
                ok: true,
                summary,
                result_json: json!({
                    "ok": true,
                    "parcel_name": p_name,
                    "lat": lat,
                    "lon": lon,
                    "area_m2": parcel.area_m2,
                    "setback_m": setback_m,
                    "grade_pad": grade_pad,
                    "frame": frame_json,
                }),
                mutated_bim,
                sync_fem_and_earth: mutated_bim,
                fit_camera: mutated_bim,
                section_box_update: None,
                fly_target: Some((lat, lon, 17.5)),
                vg_command: None,
                cad_layer_command: None,
                eigenflow_command: None,
                research_command: None,
                force_diagram_command: None,
                measurement_command: None,
                drift_slab_command: None,
                loads_grids_command: None,
                camera_sun_command: None,
                real_earth_command: None,
                site_parcel_command: Some(ToolSiteParcelCommand {
                    name: p_name,
                    lat_lon: (lat, lon),
                    width_m,
                    depth_m,
                    setback_m,
                    grade_pad,
                    generate_frame,
                    frame_config,
                }),
                ortho_2d_command: None,
                site_audit_command: None,
                deliverable_export_command: None,
                pareto_code_command: None,
                collab_bcf_command: None,
                drainage_command: None,
                borehole_viewcube_command: None,
            }
        }
        "control_ortho_2d_view" => {
            let mode = call
                .args
                .get("mode")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_ascii_lowercase())
                .filter(|s| !s.is_empty());
            let level_idx = call
                .args
                .get("level_idx")
                .and_then(|v| v.as_u64())
                .map(|v| v as usize);
            let cut_offset_m = call.args.get("cut_offset_m").and_then(|v| v.as_f64());
            let show_dcr_colors = call.args.get("show_dcr_colors").and_then(|v| v.as_bool());
            let show_member_tags = call.args.get("show_member_tags").and_then(|v| v.as_bool());
            let show_auto_dimensions = call
                .args
                .get("show_auto_dimensions")
                .and_then(|v| v.as_bool());
            let parcel_aligned = call.args.get("parcel_aligned").and_then(|v| v.as_bool());
            let fit_view = call
                .args
                .get("fit_view")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let sync_section_mark = call
                .args
                .get("sync_section_mark")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let export_svg = call
                .args
                .get("export_svg")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let export_sheet_pack = call
                .args
                .get("export_sheet_pack")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);

            ToolExecutionOutcome {
                name: name.to_string(),
                ok: true,
                summary: format!(
                    "2D Ortho updated (mode={}, dcr={:?}, dims={:?}, aligned={:?}, svg={}, pack={})",
                    mode.as_deref().unwrap_or("keep"),
                    show_dcr_colors,
                    show_auto_dimensions,
                    parcel_aligned,
                    export_svg,
                    export_sheet_pack
                ),
                result_json: json!({
                    "ok": true,
                    "mode": mode,
                    "level_idx": level_idx,
                    "cut_offset_m": cut_offset_m,
                    "show_dcr_colors": show_dcr_colors,
                    "show_member_tags": show_member_tags,
                    "show_auto_dimensions": show_auto_dimensions,
                    "parcel_aligned": parcel_aligned,
                    "fit_view": fit_view,
                    "sync_section_mark": sync_section_mark,
                    "export_svg": export_svg,
                    "export_sheet_pack": export_sheet_pack,
                }),
                mutated_bim: false,
                sync_fem_and_earth: false,
                fit_camera: false,
                section_box_update: None,
                fly_target: None,
                vg_command: None,
                cad_layer_command: None,
                eigenflow_command: None,
                research_command: None,
                force_diagram_command: None,
                measurement_command: None,
                drift_slab_command: None,
                loads_grids_command: None,
                camera_sun_command: None,
                real_earth_command: None,
                site_parcel_command: None,
                ortho_2d_command: Some(ToolOrtho2DCommand {
                    mode,
                    level_idx,
                    cut_offset_m,
                    show_dcr_colors,
                    show_member_tags,
                    show_auto_dimensions,
                    parcel_aligned,
                    fit_view,
                    sync_section_mark,
                    export_svg,
                    export_sheet_pack,
                }),
                site_audit_command: None,
                deliverable_export_command: None,
                pareto_code_command: None,
                collab_bcf_command: None,
                drainage_command: None,
                borehole_viewcube_command: None,
            }
        }
        "run_site_code_audit" => {
            let mut ov = crate::core::StructuralDesignOverrides::default();
            let mut has_ov = false;
            if let Some(raw_code) = call.args.get("design_code").and_then(|v| v.as_str()) {
                if let Some(code) = crate::core::DesignCodeStandard::from_arg(raw_code) {
                    ov.design_code = code;
                    has_ov = true;
                }
            }
            if let Some(v) = call.args.get("floor_sdl_kpa").and_then(|v| v.as_f64()) {
                ov.floor_sdl_kpa = v;
                has_ov = true;
            }
            if let Some(v) = call.args.get("floor_ll_kpa").and_then(|v| v.as_f64()) {
                ov.floor_ll_kpa = v;
                has_ov = true;
            }
            if let Some(v) = call.args.get("roof_ll_kpa").and_then(|v| v.as_f64()) {
                ov.roof_ll_kpa = v;
                has_ov = true;
            }
            if let Some(v) = call.args.get("seismic_r_factor").and_then(|v| v.as_f64()) {
                ov.seismic_r_factor = v;
                has_ov = true;
            }
            if let Some(v) = call.args.get("seismic_ie_factor").and_then(|v| v.as_f64()) {
                ov.seismic_ie_factor = v;
                has_ov = true;
            }
            if let Some(v) = call.args.get("fc_mpa").and_then(|v| v.as_f64()) {
                ov.fc_mpa = v;
                has_ov = true;
            }
            if let Some(v) = call.args.get("fy_mpa").and_then(|v| v.as_f64()) {
                ov.fy_mpa = v;
                has_ov = true;
            }
            let auto_size_to_pass = call
                .args
                .get("auto_size_to_pass")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let open_calc_trace = call
                .args
                .get("open_calc_trace")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let export_sheet_s123 = call
                .args
                .get("export_sheet_s123")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);

            let (rep, mutated_bim, summary) = if auto_size_to_pass {
                let as_rep = crate::core::auto_size_bim_to_pass(
                    &mut bim_bus.project,
                    site,
                    true,
                    None,
                    &ov,
                    5,
                );
                (as_rep.final_audit, true, as_rep.summary)
            } else {
                let r = crate::core::run_end_to_end_structural_audit(
                    &bim_bus.project,
                    site,
                    true,
                    None,
                    &ov,
                );
                let s = r.summary_verdict.clone();
                (r, false, s)
            };

            ToolExecutionOutcome {
                name: name.to_string(),
                ok: rep.solver_converged,
                summary,
                result_json: json!({
                    "ok": rep.solver_converged,
                    "design_code": ov.design_code.short_badge(),
                    "overall_passed": rep.overall_passed,
                    "max_dcr": rep.max_dcr,
                    "governing_member": rep.governing_member_name,
                    "fundamental_period_t1_s": rep.fundamental_period_t1_s,
                    "min_eigengate_ari": rep.min_eigengate_ari,
                    "pdelta_max_theta": rep.max_pdelta_theta,
                    "scwb_min_ratio": rep.min_scwb_ratio,
                    "foundation_max_bearing_dcr": rep.foundation_max_bearing_dcr,
                    "total_cost_idr": rep.total_cost_idr,
                    "total_carbon_kgco2e": rep.total_carbon_kgco2e,
                    "calc_trace_count": rep.calc_trace.len(),
                    "auto_size_applied": mutated_bim,
                    "export_sheet_s123": export_sheet_s123,
                }),
                mutated_bim,
                sync_fem_and_earth: mutated_bim,
                fit_camera: false,
                section_box_update: None,
                fly_target: None,
                vg_command: None,
                cad_layer_command: None,
                eigenflow_command: None,
                research_command: None,
                force_diagram_command: None,
                measurement_command: None,
                drift_slab_command: None,
                loads_grids_command: None,
                camera_sun_command: None,
                real_earth_command: None,
                site_parcel_command: None,
                ortho_2d_command: None,
                site_audit_command: Some(ToolSiteAuditCommand {
                    overrides: if has_ov { Some(ov) } else { None },
                    auto_size_to_pass,
                    open_calc_trace,
                    export_sheet_s123,
                }),
                deliverable_export_command: None,
                pareto_code_command: None,
                collab_bcf_command: None,
                drainage_command: None,
                borehole_viewcube_command: None,
            }
        }
        "export_site_deliverables" => {
            let kind = call
                .args
                .get("kind")
                .and_then(|v| v.as_str())
                .unwrap_or("s123")
                .trim()
                .to_ascii_lowercase();
            let valid = matches!(
                kind.as_str(),
                "s123"
                    | "binder"
                    | "audit_csv"
                    | "audit_json"
                    | "earthwork_csv"
                    | "earthwork_json"
                    | "ortho_svg"
                    | "ortho_pack_html"
                    | "bcf_xml"
            );
            if !valid {
                return ToolExecutionOutcome::err(
                    name,
                    format!(
                        "Unsupported deliverable kind '{kind}'. Expected one of s123, binder, audit_csv, audit_json, earthwork_csv, earthwork_json, ortho_svg, ortho_pack_html, bcf_xml."
                    ),
                );
            }
            ToolExecutionOutcome {
                name: name.to_string(),
                ok: true,
                summary: format!("Queued site deliverable export: {kind}"),
                result_json: json!({
                    "ok": true,
                    "kind": kind,
                }),
                mutated_bim: false,
                sync_fem_and_earth: false,
                fit_camera: false,
                section_box_update: None,
                fly_target: None,
                vg_command: None,
                cad_layer_command: None,
                eigenflow_command: None,
                research_command: None,
                force_diagram_command: None,
                measurement_command: None,
                drift_slab_command: None,
                loads_grids_command: None,
                camera_sun_command: None,
                real_earth_command: None,
                site_parcel_command: None,
                ortho_2d_command: None,
                site_audit_command: None,
                deliverable_export_command: Some(ToolDeliverableExportCommand { kind }),
                pareto_code_command: None,
                collab_bcf_command: None,
                drainage_command: None,
                borehole_viewcube_command: None,
            }
        }
        "run_pareto_value_engineering" => {
            let mut ov = crate::core::StructuralDesignOverrides::default();
            let design_code = call
                .args
                .get("design_code")
                .and_then(|v| v.as_str())
                .and_then(crate::core::DesignCodeStandard::from_arg);
            if let Some(code) = design_code {
                ov.design_code = code;
            }
            let open_calc_trace = call
                .args
                .get("open_calc_trace")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let pareto = crate::core::evaluate_pareto_value_engineering(
                &bim_bus.project,
                site,
                true,
                None,
                &ov,
            );
            let apply_raw = call
                .args
                .get("apply_variant")
                .and_then(|v| v.as_str())
                .unwrap_or("none")
                .trim()
                .to_ascii_lowercase();
            let apply_objective = if apply_raw == "recommended" || apply_raw == "auto" {
                Some(pareto.recommended_objective)
            } else if apply_raw == "none" || apply_raw.is_empty() {
                None
            } else {
                crate::core::ParetoObjective::from_arg(&apply_raw)
            };
            let mut mutated_bim = false;
            if let Some(obj) = apply_objective {
                if let Some(var) = pareto.variants.iter().find(|v| v.objective == obj) {
                    bim_bus.project = var.project.clone();
                    mutated_bim = true;
                }
            }
            let variants_json: Vec<Value> = pareto
                .variants
                .iter()
                .map(|v| {
                    json!({
                        "objective": v.objective.short_label(),
                        "label": v.label,
                        "overall_passed": v.audit.overall_passed,
                        "max_dcr": v.audit.max_dcr,
                        "total_cost_idr": v.audit.total_cost_idr,
                        "cost_delta_pct": v.cost_delta_pct,
                        "total_carbon_kgco2e": v.audit.total_carbon_kgco2e,
                        "carbon_delta_pct": v.carbon_delta_pct,
                        "targeted_elements_touched": v.targeted_elements_touched,
                    })
                })
                .collect();
            ToolExecutionOutcome {
                name: name.to_string(),
                ok: true,
                summary: pareto.summary.clone(),
                result_json: json!({
                    "ok": true,
                    "design_code": ov.design_code.short_badge(),
                    "baseline_cost_idr": pareto.baseline_cost_idr,
                    "baseline_carbon_kgco2e": pareto.baseline_carbon_kgco2e,
                    "baseline_max_dcr": pareto.baseline_max_dcr,
                    "recommended_objective": pareto.recommended_objective.short_label(),
                    "applied_variant": apply_objective.map(|o| o.short_label()),
                    "variants": variants_json,
                }),
                mutated_bim,
                sync_fem_and_earth: mutated_bim,
                fit_camera: false,
                section_box_update: None,
                fly_target: None,
                vg_command: None,
                cad_layer_command: None,
                eigenflow_command: None,
                research_command: None,
                force_diagram_command: None,
                measurement_command: None,
                drift_slab_command: None,
                loads_grids_command: None,
                camera_sun_command: None,
                real_earth_command: None,
                site_parcel_command: None,
                ortho_2d_command: None,
                site_audit_command: None,
                deliverable_export_command: None,
                pareto_code_command: Some(ToolParetoCodeCommand {
                    design_code,
                    apply_objective,
                    open_calc_trace,
                }),
                collab_bcf_command: None,
                drainage_command: None,
                borehole_viewcube_command: None,
            }
        }
        "manage_ifcx_collab_and_bcf" => {
            let action = call
                .args
                .get("action")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_ascii_lowercase();
            let valid = matches!(
                action.as_str(),
                "create_pin"
                    | "resolve_pin"
                    | "reopen_pin"
                    | "export_bcf_xml"
                    | "export_signed_bundle"
                    | "verify_chain"
                    | "resolve_merge_conflicts"
                    | "commit_merge_checkpoint"
            );
            if !valid {
                return ToolExecutionOutcome::err(
                    name,
                    format!("Unsupported collab/BCF action '{action}'."),
                );
            }
            let title = call
                .args
                .get("title")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());
            let note = call
                .args
                .get("note")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            let discipline = call
                .args
                .get("discipline")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_ascii_uppercase());
            let severity = call
                .args
                .get("severity")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_ascii_lowercase());
            let pos_enu_m = call.args.get("pos_enu_m").and_then(|v| v.as_array()).and_then(|arr| {
                if arr.len() >= 3 {
                    Some([
                        arr[0].as_f64()? as f32,
                        arr[1].as_f64()? as f32,
                        arr[2].as_f64()? as f32,
                    ])
                } else {
                    None
                }
            });
            let pin_id = call.args.get("pin_id").and_then(|v| v.as_u64());
            let resolution = call
                .args
                .get("resolution")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_ascii_lowercase());
            let label = call
                .args
                .get("label")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_string());
            let handover_note = call
                .args
                .get("handover_note")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            let preview_uuid = if action == "create_pin" {
                let t = title.as_deref().unwrap_or("Review Issue");
                Some(crate::core::deterministic_uuid_v5(&format!(
                    "eigengraph:bcf:topic:{}:{}",
                    bim_bus.project.project_name, t
                )))
            } else {
                None
            };
            let xml_bytes = if action == "export_bcf_xml" {
                let xml = crate::core::export_bcf_21_markup_xml(&[], &bim_bus.project.project_name);
                Some(xml.len())
            } else {
                None
            };
            ToolExecutionOutcome {
                name: name.to_string(),
                ok: true,
                summary: format!("Queued IFCX collaboration/BCF action: {action}"),
                result_json: json!({
                    "ok": true,
                    "action": action,
                    "topic_guid_preview": preview_uuid,
                    "bcf_xml_preview_bytes": xml_bytes,
                    "discipline": discipline,
                    "resolution": resolution,
                }),
                mutated_bim: false,
                sync_fem_and_earth: false,
                fit_camera: false,
                section_box_update: None,
                fly_target: None,
                vg_command: None,
                cad_layer_command: None,
                eigenflow_command: None,
                research_command: None,
                force_diagram_command: None,
                measurement_command: None,
                drift_slab_command: None,
                loads_grids_command: None,
                camera_sun_command: None,
                real_earth_command: None,
                site_parcel_command: None,
                ortho_2d_command: None,
                site_audit_command: None,
                deliverable_export_command: None,
                pareto_code_command: None,
                collab_bcf_command: Some(ToolCollabBcfCommand {
                    action,
                    title,
                    note,
                    discipline,
                    severity,
                    pos_enu_m,
                    pin_id,
                    resolution,
                    label,
                    handover_note,
                }),
                drainage_command: None,
                borehole_viewcube_command: None,
            }
        }
        "run_site_drainage_analysis" => {
            let clear = call
                .args
                .get("clear")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let rainfall_mm_hr = call
                .args
                .get("rainfall_mm_hr")
                .and_then(|v| v.as_f64())
                .map(|r| r.clamp(10.0, 400.0));
            let runoff_coeff_c = call
                .args
                .get("runoff_coeff_c")
                .and_then(|v| v.as_f64())
                .map(|c| c.clamp(0.10, 0.98));
            let show_overlay = call.args.get("show_overlay").and_then(|v| v.as_bool());
            let (summary, result_json) = if clear {
                (
                    "Cleared Real Earth D8 drainage overlay.".to_string(),
                    json!({ "ok": true, "cleared": true }),
                )
            } else {
                let rain = rainfall_mm_hr.unwrap_or(120.0);
                let coeff = runoff_coeff_c.unwrap_or(0.65);
                let tin = crate::core::gis::TinSurfaceMesh::generate_from_dem_preset(
                    crate::core::gis::DemTerrainPreset::VolcanicFoothillsRidge,
                    120.0,
                    120.0,
                    20,
                    20,
                    1.0,
                );
                let rep = tin.compute_d8_drainage(rain, coeff, None);
                (
                    rep.summary.clone(),
                    json!({
                        "ok": true,
                        "rainfall_mm_hr": rep.rainfall_intensity_mm_hr,
                        "runoff_coeff_c": rep.runoff_coeff_c,
                        "peak_discharge_l_s": rep.peak_runoff_l_s,
                        "max_contributing_area_m2": rep.max_contributing_area_m2,
                        "streamline_count": rep.flow_paths.len(),
                        "ponding_sink_count": rep.ponding_sinks.len(),
                        "parcel_ponding_risk": rep.parcel_ponding_risk,
                    }),
                )
            };
            ToolExecutionOutcome {
                name: name.to_string(),
                ok: true,
                summary,
                result_json,
                mutated_bim: false,
                sync_fem_and_earth: false,
                fit_camera: false,
                section_box_update: None,
                fly_target: None,
                vg_command: None,
                cad_layer_command: None,
                eigenflow_command: None,
                research_command: None,
                force_diagram_command: None,
                measurement_command: None,
                drift_slab_command: None,
                loads_grids_command: None,
                camera_sun_command: None,
                real_earth_command: None,
                site_parcel_command: None,
                ortho_2d_command: None,
                site_audit_command: None,
                deliverable_export_command: None,
                pareto_code_command: None,
                collab_bcf_command: None,
                drainage_command: Some(ToolDrainageCommand {
                    rainfall_mm_hr,
                    runoff_coeff_c,
                    show_overlay,
                    clear,
                }),
                borehole_viewcube_command: None,
            }
        }
        "manage_site_boreholes_and_viewcube" => {
            let borehole_action = call
                .args
                .get("borehole_action")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_ascii_lowercase())
                .filter(|s| !s.is_empty());
            if let Some(ref act) = borehole_action {
                if !matches!(act.as_str(), "add" | "grid" | "list" | "clear") {
                    return ToolExecutionOutcome::err(
                        name,
                        format!("Unsupported borehole_action '{act}'. Expected add, grid, list, or clear."),
                    );
                }
            }
            let viewcube_preset = call
                .args
                .get("viewcube_preset")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_ascii_lowercase())
                .filter(|s| !s.is_empty());
            if let Some(ref vc) = viewcube_preset {
                if !matches!(
                    vc.as_str(),
                    "top"
                        | "nadir"
                        | "2d"
                        | "front"
                        | "south"
                        | "back"
                        | "north"
                        | "left"
                        | "west"
                        | "right"
                        | "east"
                        | "iso"
                        | "home"
                        | "iso_ne"
                        | "iso_nw"
                        | "iso_se"
                        | "iso_sw"
                ) {
                    return ToolExecutionOutcome::err(
                        name,
                        format!("Unsupported viewcube_preset '{vc}'."),
                    );
                }
            }
            let east_m = call.args.get("east_m").and_then(|v| v.as_f64());
            let north_m = call.args.get("north_m").and_then(|v| v.as_f64());
            let allowable_bearing_kpa = call
                .args
                .get("allowable_bearing_kpa")
                .and_then(|v| v.as_f64())
                .map(|q| q.clamp(40.0, 1200.0));
            let groundwater_depth_m = call
                .args
                .get("groundwater_depth_m")
                .and_then(|v| v.as_f64())
                .map(|g| g.clamp(0.0, 40.0));
            let preset = call
                .args
                .get("preset")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_string());
            let bh_preset = preset
                .as_deref()
                .map(crate::core::geotech::BoreholePreset::from_arg)
                .unwrap_or_default();
            let mut ssi_preview = crate::core::geotech::SubsurfaceSsiConfig::default();
            if borehole_action.as_deref() == Some("add") {
                let mut bh = crate::core::geotech::SiteBoreholePoint::from_preset(
                    1,
                    [east_m.unwrap_or(0.0), north_m.unwrap_or(0.0)],
                    bh_preset,
                    groundwater_depth_m.unwrap_or(3.0),
                );
                if let Some(qa) = allowable_bearing_kpa {
                    bh.allowable_bearing_kpa = qa;
                }
                ssi_preview.site_boreholes.push(bh);
            } else if borehole_action.as_deref() == Some("grid") {
                for (idx, pt) in [[-10.0, -10.0], [10.0, -10.0], [10.0, 10.0], [-10.0, 10.0]]
                    .into_iter()
                    .enumerate()
                {
                    ssi_preview.site_boreholes.push(
                        crate::core::geotech::SiteBoreholePoint::from_preset(
                            idx + 1,
                            pt,
                            bh_preset,
                            groundwater_depth_m.unwrap_or(3.0),
                        ),
                    );
                }
            }
            let qa_preview = ssi_preview
                .interpolate_bearing_kpa_at(0.0, 0.0)
                .map(|(q, _)| q);
            ToolExecutionOutcome {
                name: name.to_string(),
                ok: true,
                summary: format!(
                    "Site boreholes/ViewCube queued (borehole={}, viewcube={}, qa_preview={:?})",
                    borehole_action.as_deref().unwrap_or("none"),
                    viewcube_preset.as_deref().unwrap_or("none"),
                    qa_preview
                ),
                result_json: json!({
                    "ok": true,
                    "borehole_action": borehole_action,
                    "preview_borehole_count": ssi_preview.site_boreholes.len(),
                    "interpolated_qa_kpa_origin": qa_preview,
                    "viewcube_preset": viewcube_preset,
                }),
                mutated_bim: false,
                sync_fem_and_earth: false,
                fit_camera: false,
                section_box_update: None,
                fly_target: None,
                vg_command: None,
                cad_layer_command: None,
                eigenflow_command: None,
                research_command: None,
                force_diagram_command: None,
                measurement_command: None,
                drift_slab_command: None,
                loads_grids_command: None,
                camera_sun_command: None,
                real_earth_command: None,
                site_parcel_command: None,
                ortho_2d_command: None,
                site_audit_command: None,
                deliverable_export_command: None,
                pareto_code_command: None,
                collab_bcf_command: None,
                drainage_command: None,
                borehole_viewcube_command: Some(ToolBoreholeViewCubeCommand {
                    borehole_action,
                    east_m,
                    north_m,
                    allowable_bearing_kpa,
                    groundwater_depth_m,
                    preset,
                    viewcube_preset,
                }),
            }
        }
        _ => ToolExecutionOutcome::err(name, format!("Unknown engineering tool '{name}'.")),
    }
}
