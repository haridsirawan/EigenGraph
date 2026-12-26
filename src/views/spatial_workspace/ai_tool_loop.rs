//! ai_tool_loop.rs — Gemini & EigenThink (Qwen 3.5 4B) asynchronous polling,
//! deterministic tool-outcome dispatch, live GeoStream geocoding, and system prompt builders.
//! Extracted from `commands.rs` (`Update 9/10 -> v1.0.6`) to keep command dispatch modular.

use super::*;

use crate::core::{compute_site_environmental_coupling, BimProject};
use crate::models::StructuralMember;
use crate::views::{AiAssistantView, BuildView, UniversalCanvasState};

impl SpatialWorkspaceState {
    /// Polls asynchronous Gemini REST API replies and routes native `functionCall` loops or `[[...]]` directives.
    pub fn poll_gemini_replies(
        &mut self,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
        ai_assistant: &mut AiAssistantView,
    ) -> SpatialHudActions {
        let replies = crate::core::web_bridge::gemini_poll_responses();
        let mut out = SpatialHudActions::default();
        for reply in replies {
            let sub = self.handle_gemini_reply(reply, universal_canvas, build_view, ai_assistant);
            out.merge(sub);
        }
        out
    }

    /// Applies side-effects produced by deterministic Rust engineering tools (`Gemini` and `WebLLM` shared router).
    fn apply_agent_tool_outcome(
        &mut self,
        outcome: &crate::core::agent_tools::ToolExecutionOutcome,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
        out: &mut SpatialHudActions,
        refresh_eigenflow_after_batch: &mut bool,
    ) {
        if outcome.sync_fem_and_earth {
            out.sync_fem_and_earth = true;
        }
        if outcome.mutated_bim {
            let max_story = build_view.bim_bus.project.levels.len().saturating_sub(1);
            self.active_story_idx = self.active_story_idx.min(max_story);
            if outcome.fit_camera {
                self.active_canvas_mode = SpatialCanvasMode::EarthGlobe;
                universal_canvas.globe_mode = true;
                universal_canvas.ground_origin_anchored = true;
            }
        }
        if outcome.fit_camera {
            out.fit_camera = true;
        }
        if let Some((t_lat, t_lon, t_zoom)) = outcome.fly_target {
            universal_canvas.active_tool =
                crate::views::universal_canvas::UniversalCanvasTool::SelectPan;
            universal_canvas.world_map.set_center(t_lat, t_lon);
            universal_canvas.world_map.zoom_level = t_zoom;
            universal_canvas.ground_origin_lat_lon = (t_lat, t_lon);
            universal_canvas.ground_origin_anchored = true;
        }
        if let Some(sb_cmd) = outcome.section_box_update.clone() {
            match sb_cmd {
                crate::core::agent_tools::ToolSectionBoxCommand::Fit => {
                    universal_canvas
                        .section_box
                        .fit_to_bim_project(&build_view.bim_bus.project, 2.5);
                    universal_canvas.section_box.enabled = true;
                    universal_canvas.section_box.level_cut_mode = false;
                }
                crate::core::agent_tools::ToolSectionBoxCommand::Disable => {
                    universal_canvas.section_box.enabled = false;
                    universal_canvas.section_box.level_cut_mode = false;
                }
                crate::core::agent_tools::ToolSectionBoxCommand::LevelCut {
                    z_m,
                    story_idx,
                } => {
                    if let Some(z) = z_m {
                        universal_canvas
                            .section_box
                            .fit_to_bim_project(&build_view.bim_bus.project, 6.0);
                        universal_canvas.section_box.min_enu_m[2] =
                            universal_canvas.section_box.min_enu_m[2].min(z - 1.5);
                        universal_canvas.section_box.max_enu_m[2] = z;
                        universal_canvas.section_box.enabled = true;
                        universal_canvas.section_box.level_cut_mode = true;
                    } else {
                        universal_canvas.section_box.apply_level_cut(
                            &build_view.bim_bus.project,
                            story_idx.unwrap_or(self.active_story_idx),
                        );
                    }
                }
                crate::core::agent_tools::ToolSectionBoxCommand::SetBounds {
                    min_enu_m,
                    max_enu_m,
                    clip_terrain,
                } => {
                    universal_canvas.section_box.min_enu_m = min_enu_m;
                    universal_canvas.section_box.max_enu_m = max_enu_m;
                    universal_canvas.section_box.clip_terrain_and_city = clip_terrain;
                    universal_canvas.section_box.enabled = true;
                    universal_canvas.section_box.level_cut_mode = false;
                }
            }
        }
        if let Some(vg_cmd) = outcome.vg_command.clone() {
            match vg_cmd {
                crate::core::agent_tools::ToolVgCommand::ResetAll => {
                    universal_canvas.visibility_graphics.bim.reset_all();
                }
                crate::core::agent_tools::ToolVgCommand::ShowAllBim => {
                    universal_canvas.visibility_graphics.bim.show_all();
                }
                crate::core::agent_tools::ToolVgCommand::ClearOverlays => {
                    universal_canvas.hide_all_engineering_overlays();
                }
                crate::core::agent_tools::ToolVgCommand::IsolateCategory { category } => {
                    universal_canvas
                        .visibility_graphics
                        .bim
                        .isolate_category(&category);
                }
                crate::core::agent_tools::ToolVgCommand::SetCategory {
                    category,
                    visible,
                    locked,
                } => {
                    let bim_vg = &mut universal_canvas.visibility_graphics.bim;
                    match category.as_str() {
                        "columns" => {
                            if let Some(v) = visible {
                                bim_vg.show_columns = v;
                            }
                            if let Some(l) = locked {
                                bim_vg.lock_columns = l;
                            }
                        }
                        "beams" => {
                            if let Some(v) = visible {
                                bim_vg.show_beams = v;
                            }
                            if let Some(l) = locked {
                                bim_vg.lock_beams = l;
                            }
                        }
                        "walls" => {
                            if let Some(v) = visible {
                                bim_vg.show_walls = v;
                            }
                            if let Some(l) = locked {
                                bim_vg.lock_walls = l;
                            }
                        }
                        "slabs" => {
                            if let Some(v) = visible {
                                bim_vg.show_slabs = v;
                            }
                            if let Some(l) = locked {
                                bim_vg.lock_slabs = l;
                            }
                        }
                        "footings" => {
                            if let Some(v) = visible {
                                bim_vg.show_footings = v;
                            }
                            if let Some(l) = locked {
                                bim_vg.lock_footings = l;
                            }
                        }
                        "grid" => {
                            if let Some(v) = visible {
                                bim_vg.show_grid_and_axes = v;
                            }
                        }
                        _ => {}
                    }
                }
                crate::core::agent_tools::ToolVgCommand::ExportVgIfcx => {
                    out.export_vg_filtered_ifcx = true;
                }
            }
        }
        if let Some(cad_cmd) = outcome.cad_layer_command.clone() {
            match cad_cmd {
                crate::core::agent_tools::ToolCadLayerCommand::AddLayer { name, color_rgb } => {
                    let added = universal_canvas
                        .visibility_graphics
                        .add_custom_layer(&name, color_rgb);
                    if !added {
                        if let Some(existing) = universal_canvas
                            .visibility_graphics
                            .cad_layers
                            .iter()
                            .find(|l| {
                                l.id.eq_ignore_ascii_case(&name)
                                    || l.name.eq_ignore_ascii_case(&name)
                            })
                            .map(|l| l.id.clone())
                        {
                            universal_canvas.visibility_graphics.active_cad_layer_id = existing;
                        }
                    }
                }
                crate::core::agent_tools::ToolCadLayerCommand::SetActiveLayer { name } => {
                    if let Some(found) = universal_canvas
                        .visibility_graphics
                        .cad_layers
                        .iter()
                        .find(|l| {
                            l.id.eq_ignore_ascii_case(&name) || l.name.eq_ignore_ascii_case(&name)
                        })
                        .map(|l| l.id.clone())
                    {
                        universal_canvas.visibility_graphics.active_cad_layer_id = found;
                    }
                }
                crate::core::agent_tools::ToolCadLayerCommand::ConfigureLayer {
                    name,
                    visible,
                    locked,
                } => {
                    if let Some(layer) = universal_canvas
                        .visibility_graphics
                        .cad_layers
                        .iter_mut()
                        .find(|l| {
                            l.id.eq_ignore_ascii_case(&name) || l.name.eq_ignore_ascii_case(&name)
                        })
                    {
                        if let Some(v) = visible {
                            layer.visible = v;
                        }
                        if let Some(l) = locked {
                            layer.locked = l;
                        }
                    }
                }
                crate::core::agent_tools::ToolCadLayerCommand::ExportDraftingIfcx => {
                    out.export_drafting_ifcx = true;
                }
                crate::core::agent_tools::ToolCadLayerCommand::SetByLayer { enabled } => {
                    universal_canvas.visibility_graphics.color_by_layer = enabled;
                }
                crate::core::agent_tools::ToolCadLayerCommand::IsolateLayer { name } => {
                    if let Some(found) = universal_canvas
                        .visibility_graphics
                        .cad_layers
                        .iter()
                        .find(|l| {
                            l.id.eq_ignore_ascii_case(&name) || l.name.eq_ignore_ascii_case(&name)
                        })
                        .map(|l| l.id.clone())
                    {
                        universal_canvas.visibility_graphics.isolate_cad_layer(&found);
                    }
                }
                crate::core::agent_tools::ToolCadLayerCommand::ShowAllLayers => {
                    universal_canvas.visibility_graphics.show_all_cad_layers();
                }
                crate::core::agent_tools::ToolCadLayerCommand::DeleteLayer { name } => {
                    if let Some(found) = universal_canvas
                        .visibility_graphics
                        .cad_layers
                        .iter()
                        .find(|l| {
                            l.id.eq_ignore_ascii_case(&name) || l.name.eq_ignore_ascii_case(&name)
                        })
                        .map(|l| l.id.clone())
                    {
                        let _ = universal_canvas.delete_cad_layer_and_reassign_entities(&found);
                    }
                }
                crate::core::agent_tools::ToolCadLayerCommand::ApplyPreset { preset } => {
                    let std_preset = if preset == "iso13567" {
                        crate::views::universal_canvas::CadLayerStandardPreset::Iso13567
                    } else {
                        crate::views::universal_canvas::CadLayerStandardPreset::AiaStructural
                    };
                    let _ = universal_canvas
                        .visibility_graphics
                        .apply_standard_preset(std_preset);
                }
            }
        }
        if outcome.name == "run_autonomous_engineering_pipeline" && outcome.ok {
            universal_canvas.eigen_fusion_overlay_visible = true;
        }
        if let Some(ef_cmd) = outcome.eigenflow_command.clone() {
            match ef_cmd {
                crate::core::agent_tools::ToolEigenFlowCommand::OpenSensitivityAdvisor => {
                    *refresh_eigenflow_after_batch = true;
                    self.open_eigenflow_drawer(2);
                }
                crate::core::agent_tools::ToolEigenFlowCommand::RunCascade {
                    disrupted_element_id,
                    lambda,
                    show_3d,
                } => {
                    if let Some(eid) = disrupted_element_id {
                        universal_canvas.eigenflow_config.disrupted_element_id = Some(eid);
                    }
                    universal_canvas.eigenflow_config.stiffness_retention_lambda =
                        lambda.clamp(0.0, 0.90);
                    *refresh_eigenflow_after_batch = true;
                    if show_3d {
                        universal_canvas.eigenflow_overlay_visible = true;
                    }
                    self.open_eigenflow_drawer(2);
                }
                crate::core::agent_tools::ToolEigenFlowCommand::SyncFusionReport {
                    open_studio,
                    show_3d,
                    capture_delta_name,
                } => {
                    *refresh_eigenflow_after_batch = true;
                    if show_3d {
                        universal_canvas.eigenflow_overlay_visible = true;
                    }
                    if let Some(dname) = capture_delta_name {
                        if universal_canvas.ifcx_stage_stack.is_empty() {
                            universal_canvas.sync_ifcx_base_layer(&build_view.bim_bus.project);
                        }
                        let _ = universal_canvas
                            .capture_ifcx_delta_layer(&build_view.bim_bus.project, Some(&dname));
                    }
                    if open_studio {
                        self.open_eigenflow_drawer(3);
                    }
                }
            }
        }
        if let Some(res_cmd) = outcome.research_command.clone() {
            match res_cmd {
                crate::core::agent_tools::ToolResearchCommand::QueryIfcxGraph {
                    expression,
                    limit,
                } => {
                    if universal_canvas.ifcx_stage_stack.is_empty() {
                        universal_canvas.sync_ifcx_base_layer(&build_view.bim_bus.project);
                    }
                    self.ifcxql_query_input = expression.clone();
                    let doc = universal_canvas
                        .ifcx_stage_stack
                        .export_flattened_document("composed_stage");
                    let mut filter = crate::core::parse_ifcxql_expression(&expression);
                    filter.limit = limit.clamp(1, 200);
                    self.last_ifcxql_result = Some(doc.query_graph(&filter, &expression));
                    self.ifcx_stack_subtab = 3;
                    self.open_project_browser_drawer(2);
                }
                crate::core::agent_tools::ToolResearchCommand::ManageIfcxStack {
                    action,
                    layer_name,
                } => {
                    if universal_canvas.ifcx_stage_stack.is_empty() {
                        universal_canvas.sync_ifcx_base_layer(&build_view.bim_bus.project);
                    }
                    let target_id = layer_name.as_ref().and_then(|lname| {
                        let low = lname.to_ascii_lowercase();
                        universal_canvas
                            .ifcx_stage_stack
                            .layers
                            .iter()
                            .find(|l| {
                                l.id.eq_ignore_ascii_case(&low)
                                    || l.name.to_ascii_lowercase().contains(&low)
                            })
                            .map(|l| l.id.clone())
                    });
                    match action.as_str() {
                        "add_delta" => {
                            let _ = universal_canvas
                                .capture_ifcx_delta_layer(&build_view.bim_bus.project, layer_name.as_deref());
                        }
                        "mute" => {
                            if let Some(id) = target_id
                                .or_else(|| Some(universal_canvas.ifcx_stage_stack.active_layer_id.clone()))
                            {
                                let _ = universal_canvas.ifcx_stage_stack.toggle_mute(&id);
                            }
                        }
                        "solo" => {
                            if let Some(id) = target_id
                                .or_else(|| Some(universal_canvas.ifcx_stage_stack.active_layer_id.clone()))
                            {
                                let _ = universal_canvas.ifcx_stage_stack.solo_layer(&id);
                            }
                        }
                        "flatten" => out.export_flattened_ifcx = true,
                        "export_delta" => out.export_delta_ifcx = true,
                        _ => {}
                    }
                    self.ifcx_stack_subtab = 0;
                    self.open_project_browser_drawer(2);
                }
                crate::core::agent_tools::ToolResearchCommand::ManageIfcxVariants {
                    action,
                    variant_name,
                } => {
                    universal_canvas.ensure_ifcx_variant_baseline(&build_view.bim_bus.project);
                    match action.as_str() {
                        "generate_suite" => {
                            let _ = universal_canvas
                                .generate_research_variant_suite(&build_view.bim_bus.project);
                        }
                        "capture" => {
                            let name = variant_name
                                .unwrap_or_else(|| "Agent Research Option".to_string());
                            let _ = universal_canvas.capture_ifcx_variant(
                                &build_view.bim_bus.project,
                                &name,
                                "Captured via native research tool",
                            );
                        }
                        "switch" => {
                            if let Some(ref want) = variant_name {
                                let low = want.to_ascii_lowercase();
                                if let Some(vid) = universal_canvas
                                    .ifcx_variant_set
                                    .variants
                                    .iter()
                                    .find(|v| {
                                        v.id.eq_ignore_ascii_case(&low)
                                            || v.name.to_ascii_lowercase().contains(&low)
                                    })
                                    .map(|v| v.id.clone())
                                {
                                    if universal_canvas
                                        .switch_ifcx_variant(&vid, &mut build_view.bim_bus)
                                        .is_ok()
                                    {
                                        out.sync_fem_and_earth = true;
                                    }
                                }
                            }
                        }
                        "export_ifcx" => out.export_variant_set_ifcx = true,
                        "export_csv" => out.export_variant_csv = true,
                        "export_latex" => out.export_variant_latex = true,
                        _ => {}
                    }
                    self.ifcx_stack_subtab = 1;
                    self.open_project_browser_drawer(2);
                }
                crate::core::agent_tools::ToolResearchCommand::RunParametricSweep {
                    parameter,
                    start_value,
                    end_value,
                    steps,
                    apply_top_retrofit,
                } => {
                    let param = match parameter.to_ascii_lowercase().as_str() {
                        "beam" | "beam_scale" | "beam_depth" => {
                            crate::core::ExperimentSweepParameter::BeamDepthScale
                        }
                        "lambda" | "damage_lambda" | "retention" => {
                            crate::core::ExperimentSweepParameter::DamageRetentionLambda
                        }
                        "slab" | "slab_thickness" => {
                            crate::core::ExperimentSweepParameter::SlabThicknessMm
                        }
                        _ => crate::core::ExperimentSweepParameter::ColumnSizeScale,
                    };
                    universal_canvas.experiment_sweep_config = crate::core::ExperimentSweepConfig {
                        parameter: param,
                        start_value,
                        end_value,
                        steps: steps.clamp(2, 12),
                    };
                    let _ = universal_canvas.run_experiment_sweep(&build_view.bim_bus.project);
                    if apply_top_retrofit {
                        let model = build_view.bim_bus.project.to_structural_model();
                        if let Ok(sens) =
                            crate::core::EigenGateEngine::evaluate_sensitivity_and_retrofit_advisor(
                                &model,
                            )
                        {
                            if let Some(top) = sens.candidates.first() {
                                let _ = universal_canvas.apply_eigengate_retrofit_as_delta_ifcx(
                                    &mut build_view.bim_bus,
                                    top.member_id,
                                    top.strategy,
                                );
                                out.sync_fem_and_earth = true;
                            }
                        }
                    }
                    self.ifcx_stack_subtab = 2;
                    self.open_project_browser_drawer(2);
                }
            }
        }
        if let Some(fd_cmd) = outcome.force_diagram_command.clone() {
            universal_canvas.force_diagram_combo = fd_cmd.combination;
            if let Some(dk) = fd_cmd.diagram_kind {
                universal_canvas.force_diagram_mode = dk;
            }
            let _ = universal_canvas.ensure_force_diagram_snapshot(&build_view.bim_bus.project);
            if fd_cmd.export_sheet_s121 {
                out.export_force_diagrams_s121 = true;
            }
        }
        if let Some(m_cmd) = outcome.measurement_command.clone() {
            use crate::core::agent_tools::ToolMeasurementCommand;
            use crate::views::universal_canvas::SpatialMeasureMode;
            match m_cmd {
                ToolMeasurementCommand::Pin {
                    mode,
                    points_enu_m,
                    note,
                } => {
                    let m = match mode.trim().to_ascii_lowercase().as_str() {
                        "clear_height" => SpatialMeasureMode::ClearHeight,
                        "polygon_area" => SpatialMeasureMode::PolygonArea,
                        _ => SpatialMeasureMode::Distance3D,
                    };
                    let _ = universal_canvas
                        .measure_3d
                        .add_pinned_annotation(m, points_enu_m, note);
                }
                ToolMeasurementCommand::Activate { mode } => {
                    universal_canvas.measure_3d.active = true;
                    universal_canvas.measure_active = true;
                    if let Some(m_str) = mode {
                        if let Some(m) = SpatialMeasureMode::parse(&m_str) {
                            universal_canvas.measure_3d.mode = m;
                        }
                    }
                    universal_canvas.measure_3d.clear_pending();
                }
                ToolMeasurementCommand::Deactivate => {
                    universal_canvas.measure_3d.active = false;
                    universal_canvas.measure_active = false;
                    universal_canvas.measure_3d.clear_pending();
                }
                ToolMeasurementCommand::SetVisible(vis) => {
                    universal_canvas.measure_3d.show_annotations = vis;
                }
                ToolMeasurementCommand::ClearAll => {
                    universal_canvas.clear_measure();
                }
                ToolMeasurementCommand::ExportIfcx => {
                    out.export_measurements_3d_ifcx = true;
                }
            }
        }
        if let Some(ds_cmd) = outcome.drift_slab_command.clone() {
            universal_canvas.story_drift_config = ds_cmd.drift_config;
            if let Some(vis) = ds_cmd.show_drift_overlay {
                universal_canvas.show_story_drift_overlay = vis;
            }
            let _ = universal_canvas.ensure_story_drift_report(&build_view.bim_bus.project);
            if let Some(slab_cfg) = ds_cmd.slab_config {
                universal_canvas.slab_audit_config = slab_cfg;
                if let Some(vis) = ds_cmd.show_slab_overlay {
                    universal_canvas.show_slab_audit_overlay = vis;
                }
                let _ = universal_canvas.ensure_slab_audit_report(&build_view.bim_bus.project);
            } else if let Some(vis) = ds_cmd.show_slab_overlay {
                universal_canvas.show_slab_audit_overlay = vis;
            }
            if ds_cmd.export_sheet_s122 {
                out.export_sheet_s122_drift_slab = true;
            }
        }
        if let Some(lg_cmd) = outcome.loads_grids_command.clone() {
            use crate::core::agent_tools::ToolLoadsGridsCommand;
            use crate::core::IfcxReviewPinSeverity;
            match lg_cmd {
                ToolLoadsGridsCommand::ShowLoadArrows(v) => {
                    universal_canvas.show_load_arrows = v;
                }
                ToolLoadsGridsCommand::ShowDatumOverlay(v) => {
                    universal_canvas.show_3d_datum_overlay = v;
                }
                ToolLoadsGridsCommand::AddReviewPin {
                    title,
                    note,
                    pos_enu_m,
                    severity,
                    linked_element,
                } => {
                    let sev = match severity.trim().to_ascii_lowercase().as_str() {
                        "critical" | "crit" => IfcxReviewPinSeverity::Critical,
                        "info" => IfcxReviewPinSeverity::Info,
                        _ => IfcxReviewPinSeverity::Warning,
                    };
                    let _ = universal_canvas.add_review_pin(
                        &title,
                        &note,
                        pos_enu_m,
                        sev,
                        linked_element,
                    );
                }
                ToolLoadsGridsCommand::ResolveReviewPin { id } => {
                    let _ = universal_canvas.resolve_review_pin(id);
                }
                ToolLoadsGridsCommand::SetReviewPinsVisible(v) => {
                    universal_canvas.show_review_pins_overlay = v;
                }
                ToolLoadsGridsCommand::ClearReviewPins => {
                    universal_canvas.review_pins_bcf.clear();
                }
                ToolLoadsGridsCommand::ExportReviewPinsIfcx => {
                    out.export_review_pins_ifcx = true;
                }
            }
        }
        if let Some(cs_cmd) = outcome.camera_sun_command.clone() {
            if cs_cmd.sun_auto {
                universal_canvas.earth_world.camera.reset_sun_auto();
            }
            if let Some(hour) = cs_cmd.sun_hour {
                let lon = universal_canvas.ground_origin_lat_lon.1;
                universal_canvas
                    .earth_world
                    .camera
                    .set_local_sun_hour(hour, lon);
            }
            if cs_cmd.sun_azimuth_deg.is_some() || cs_cmd.sun_altitude_deg.is_some() {
                let az = cs_cmd
                    .sun_azimuth_deg
                    .unwrap_or(universal_canvas.earth_world.camera.sun_azimuth_deg);
                let alt = cs_cmd
                    .sun_altitude_deg
                    .unwrap_or(universal_canvas.earth_world.camera.sun_altitude_deg);
                universal_canvas.earth_world.camera.set_sun_angles(az, alt);
            }
            if cs_cmd.timelapse_playing.is_some() || cs_cmd.timelapse_speed_hrs_per_sec.is_some() {
                let play = cs_cmd.timelapse_playing.unwrap_or(true);
                universal_canvas
                    .earth_world
                    .camera
                    .set_sun_timelapse(play, cs_cmd.timelapse_speed_hrs_per_sec);
            }
            if cs_cmd.glazing_reflectivity.is_some() || cs_cmd.sky_dome_intensity.is_some() {
                let refl = cs_cmd
                    .glazing_reflectivity
                    .unwrap_or(universal_canvas.earth_world.camera.glazing_reflectivity);
                let sky = cs_cmd
                    .sky_dome_intensity
                    .unwrap_or(universal_canvas.earth_world.camera.sky_dome_intensity);
                universal_canvas
                    .earth_world
                    .camera
                    .set_glazing_and_sky(refl, sky);
            }
            if let Some(strength) = cs_cmd.edge_outline_strength {
                universal_canvas
                    .earth_world
                    .camera
                    .set_edge_outline_strength(strength);
            }
            if let Some(cam_action) = cs_cmd.camera_action.as_deref() {
                match cam_action {
                    "save" | "add" => {
                        let _ = universal_canvas
                            .capture_camera_preset(cs_cmd.preset_name.as_deref().unwrap_or(""));
                    }
                    "load" | "recall" | "go" => {
                        if let Some(name) = cs_cmd.preset_name.as_deref() {
                            let _ = self.recall_saved_camera_preset(
                                build_view,
                                universal_canvas,
                                name,
                            );
                        }
                    }
                    "delete" | "del" | "rm" => {
                        if let Some(name) = cs_cmd.preset_name.as_deref() {
                            let _ = universal_canvas.delete_camera_preset(name);
                        }
                    }
                    "tour_start" | "start" => {
                        let _ = universal_canvas.start_camera_tour(cs_cmd.tour_leg_secs);
                    }
                    "tour_stop" | "stop" => {
                        universal_canvas.stop_camera_tour();
                    }
                    _ => {}
                }
            }
        }
        if let Some(re_cmd) = outcome.real_earth_command.clone() {
            use crate::core::gis::RealEarthBasemapMode;
            if let Some(ref bm) = re_cmd.basemap {
                universal_canvas.real_earth_basemap = match bm.as_str() {
                    "hybrid" => RealEarthBasemapMode::Hybrid,
                    "osm" | "street" | "streetmap" => RealEarthBasemapMode::StreetMap,
                    "topo" | "topographic" => RealEarthBasemapMode::Topographic,
                    "vector" | "offline" => RealEarthBasemapMode::PureVectorOffline,
                    _ => RealEarthBasemapMode::Satellite,
                };
            }
            if let Some(d) = re_cmd.dem_enabled {
                universal_canvas.earth_dem_cache.enabled = d;
            }
            if let Some(o) = re_cmd.osm_enabled {
                universal_canvas.earth_osm_cache.enabled = o;
            }
            if let Some(c) = re_cmd.contours_enabled {
                universal_canvas.live_dem_contours_enabled = c;
            }
            if let Some(ci) = re_cmd.contour_interval_m {
                universal_canvas.live_dem_contour_interval_m = (ci.clamp(0.5, 25.0)) as f32;
            }
            if let Some(sh) = re_cmd.slope_hazard_enabled {
                universal_canvas.live_slope_hazard_enabled = sh;
            }
            if re_cmd.cache_action.as_deref() == Some("clear") {
                let _ = universal_canvas.clear_all_earth_tile_caches();
            }
        }
        if let Some(sp_cmd) = outcome.site_parcel_command.clone() {
            if let Some(parcel) = crate::core::gis::build_rectangular_site_parcel(
                &sp_cmd.name,
                sp_cmd.lat_lon,
                sp_cmd.width_m,
                sp_cmd.depth_m,
                0.0,
                sp_cmd.setback_m,
            ) {
                universal_canvas.site_frame_config = sp_cmd.frame_config;
                let _ = universal_canvas.commit_site_parcel(parcel);
            }
        }
        if let Some(o2_cmd) = outcome.ortho_2d_command.clone() {
            use crate::views::universal_canvas::Ortho2DViewMode;
            if let Some(idx) = o2_cmd.level_idx {
                let max_lvl = build_view.bim_bus.project.levels.len().saturating_sub(1);
                universal_canvas.ortho_2d.active_level_idx = idx.min(max_lvl);
            }
            if let Some(off_m) = o2_cmd.cut_offset_m {
                universal_canvas.ortho_2d.section_cut_offset_mm = off_m * 1000.0;
            }
            if let Some(dcr) = o2_cmd.show_dcr_colors {
                universal_canvas.ortho_2d.show_dcr_colors = dcr;
            }
            if let Some(tags) = o2_cmd.show_member_tags {
                universal_canvas.ortho_2d.show_member_tags = tags;
            }
            if let Some(dims) = o2_cmd.show_auto_dimensions {
                universal_canvas.ortho_2d.show_auto_dimensions = dims;
            }
            if let Some(aligned) = o2_cmd.parcel_aligned {
                universal_canvas.ortho_2d.align_to_parcel = aligned;
            }
            if let Some(ref m) = o2_cmd.mode {
                let mode = match m.as_str() {
                    "earth" | "3d" => Ortho2DViewMode::Earth3D,
                    "elev_n" | "north" => Ortho2DViewMode::ElevationNorth,
                    "elev_e" | "east" => Ortho2DViewMode::ElevationEast,
                    "elev_w" | "west" => Ortho2DViewMode::ElevationWest,
                    "elev_s" | "south" | "elev" => Ortho2DViewMode::ElevationSouth,
                    "sec_x" => Ortho2DViewMode::SectionX,
                    "sec_y" => Ortho2DViewMode::SectionY,
                    _ => Ortho2DViewMode::FloorPlan,
                };
                universal_canvas.set_ortho_2d_view(mode, &build_view.bim_bus.project);
            }
            if o2_cmd.sync_section_mark {
                let _ = universal_canvas.sync_section_cut_from_last_section_mark();
            }
            if o2_cmd.fit_view {
                universal_canvas.fit_active_ortho_2d_view(&build_view.bim_bus.project);
            }
            if o2_cmd.export_svg {
                let svg = crate::views::universal_canvas::render_ortho_2d_sheet_svg(
                    &build_view.bim_bus.project,
                    &universal_canvas.ortho_2d,
                    &[],
                    universal_canvas.active_site_parcel.as_ref(),
                    &universal_canvas.entities,
                );
                let slug = universal_canvas
                    .ortho_2d
                    .mode
                    .short_label()
                    .to_ascii_lowercase()
                    .replace(' ', "_");
                let fname = format!("eigengraph_{slug}_a3.svg");
                let _ = crate::core::web_bridge::save_text_file(&fname, &svg, "image/svg+xml");
            }
            if o2_cmd.export_sheet_pack {
                let pack_html = crate::views::universal_canvas::render_ortho_2d_sheet_pack_html(
                    &build_view.bim_bus.project,
                    &universal_canvas.ortho_2d,
                    &[],
                    universal_canvas.active_site_parcel.as_ref(),
                    &universal_canvas.entities,
                );
                let _ = crate::core::web_bridge::save_text_file(
                    "eigengraph_ortho_2d_sheet_pack.html",
                    &pack_html,
                    "text/html",
                );
            }
        }
        if let Some(sa_cmd) = outcome.site_audit_command.clone() {
            if let Some(ov) = sa_cmd.overrides {
                universal_canvas.design_overrides = ov;
            }
            let _ = universal_canvas.run_end_to_end_audit(&build_view.bim_bus.project);
            if sa_cmd.open_calc_trace {
                self.toggle_exclusive_drawer("calc_trace");
            }
            if sa_cmd.export_sheet_s123 {
                out.export_sheet_s123_site_audit = true;
            }
        }
        if let Some(ex_cmd) = outcome.deliverable_export_command.clone() {
            match ex_cmd.kind.as_str() {
                "s123" => out.export_sheet_s123_site_audit = true,
                "binder" => out.export_unified_dossier_binder = true,
                "audit_csv" => out.export_site_audit_csv = true,
                "audit_json" => out.export_site_audit_json = true,
                "earthwork_csv" => out.export_earthwork_csv = true,
                "earthwork_json" => out.export_earthwork_json = true,
                "ortho_svg" => {
                    let svg = crate::views::universal_canvas::render_ortho_2d_sheet_svg(
                        &build_view.bim_bus.project,
                        &universal_canvas.ortho_2d,
                        &[],
                        universal_canvas.active_site_parcel.as_ref(),
                        &universal_canvas.entities,
                    );
                    let _ = crate::core::web_bridge::save_text_file(
                        "eigengraph_ortho_2d_a3.svg",
                        &svg,
                        "image/svg+xml",
                    );
                }
                "ortho_pack_html" => {
                    let pack_html = crate::views::universal_canvas::render_ortho_2d_sheet_pack_html(
                        &build_view.bim_bus.project,
                        &universal_canvas.ortho_2d,
                        &[],
                        universal_canvas.active_site_parcel.as_ref(),
                        &universal_canvas.entities,
                    );
                    let _ = crate::core::web_bridge::save_text_file(
                        "eigengraph_ortho_2d_sheet_pack.html",
                        &pack_html,
                        "text/html",
                    );
                }
                "bcf_xml" => out.export_bcf_21_xml = true,
                _ => {}
            }
        }
        if let Some(pc_cmd) = outcome.pareto_code_command.clone() {
            if let Some(code) = pc_cmd.design_code {
                universal_canvas.design_overrides.design_code = code;
            }
            let _ = universal_canvas.run_pareto_value_engineering(&build_view.bim_bus.project);
            if let Some(obj) = pc_cmd.apply_objective {
                if universal_canvas
                    .apply_pareto_variant(&mut build_view.bim_bus.project, obj)
                    .is_some()
                {
                    out.sync_fem_and_earth = true;
                }
            }
            if pc_cmd.open_calc_trace {
                self.toggle_exclusive_drawer("calc_trace");
            }
        }
        if let Some(cb_cmd) = outcome.collab_bcf_command.clone() {
            match cb_cmd.action.as_str() {
                "create_pin" => {
                    let sev = match cb_cmd
                        .severity
                        .as_deref()
                        .unwrap_or("warning")
                        .to_ascii_lowercase()
                        .as_str()
                    {
                        "critical" | "high" => crate::core::IfcxReviewPinSeverity::Critical,
                        "info" | "low" => crate::core::IfcxReviewPinSeverity::Info,
                        _ => crate::core::IfcxReviewPinSeverity::Warning,
                    };
                    let mut pin = universal_canvas.add_review_pin(
                        cb_cmd.title.unwrap_or_else(|| "Review Issue".to_string()),
                        cb_cmd.note.unwrap_or_default(),
                        cb_cmd.pos_enu_m.unwrap_or([0.0, 0.0, 3.0]),
                        sev,
                        None,
                    );
                    if let Some(disc) = cb_cmd.discipline {
                        if let Some(stored) = universal_canvas
                            .review_pins_bcf
                            .iter_mut()
                            .find(|p| p.id == pin.id)
                        {
                            stored.discipline = disc.clone();
                            pin.discipline = disc;
                        }
                    }
                    self.push_trace(format!("Pinned BCF issue #{}: {}", pin.id, pin.title), true);
                }
                "resolve_pin" => {
                    if let Some(id) = cb_cmd.pin_id {
                        let _ = universal_canvas.resolve_review_pin(id);
                    }
                }
                "reopen_pin" => {
                    if let Some(id) = cb_cmd.pin_id {
                        let _ = universal_canvas.reopen_review_pin(id);
                    }
                }
                "export_bcf_xml" => {
                    out.export_bcf_21_xml = true;
                }
                "export_signed_bundle" => {
                    if let Ok(json) = universal_canvas.collab_state.export_bundle_json_with_pins(
                        &build_view.bim_bus.project.project_name,
                        &universal_canvas.review_pins_bcf,
                        cb_cmd.handover_note.as_deref(),
                    ) {
                        let _ = crate::core::web_bridge::save_text_file(
                            "eigengraph_handover.ifcx-bundle.json",
                            &json,
                            "application/json",
                        );
                    }
                }
                "verify_chain" => {
                    let (ok, count) = universal_canvas.collab_state.verify_chain();
                    self.push_trace(
                        format!(
                            "IFCX checkpoint chain: {} ({count} checkpoint(s))",
                            if ok { "VERIFIED" } else { "INTEGRITY ERROR" }
                        ),
                        ok,
                    );
                }
                "resolve_merge_conflicts" => {
                    let res = match cb_cmd
                        .resolution
                        .as_deref()
                        .unwrap_or("layered")
                        .to_ascii_lowercase()
                        .as_str()
                    {
                        "local" => crate::core::ifcx_collab::ConflictResolution::KeepLocal,
                        "incoming" | "peer" => {
                            crate::core::ifcx_collab::ConflictResolution::KeepIncoming
                        }
                        _ => crate::core::ifcx_collab::ConflictResolution::KeepBothLayered,
                    };
                    if let Some(ref mut merge) = universal_canvas.collab_state.last_merge {
                        let n = crate::core::ifcx_collab::resolve_all_conflicts(merge, res);
                        self.push_trace(
                            format!("Resolved {n} IFCX merge conflict(s) ({})", res.label()),
                            true,
                        );
                    }
                }
                "commit_merge_checkpoint" => {
                    let _ = universal_canvas.commit_ifcx_merge_checkpoint(
                        &build_view.bim_bus.project,
                        &[],
                        cb_cmd.label.as_deref(),
                    );
                }
                _ => {}
            }
        }
        if let Some(dr_cmd) = outcome.drainage_command.clone() {
            if let Some(r) = dr_cmd.rainfall_mm_hr {
                universal_canvas.drainage_rainfall_mm_hr = r.clamp(10.0, 400.0);
            }
            if dr_cmd.clear {
                universal_canvas.show_drainage_overlay = false;
                universal_canvas.cached_drainage_report = None;
            } else {
                let _ = universal_canvas.refresh_site_drainage();
                if let Some(vis) = dr_cmd.show_overlay {
                    universal_canvas.show_drainage_overlay = vis;
                }
            }
        }
        if let Some(bv_cmd) = outcome.borehole_viewcube_command.clone() {
            if let Some(ref act) = bv_cmd.borehole_action {
                match act.as_str() {
                    "add" => {
                        let preset = bv_cmd
                            .preset
                            .as_deref()
                            .map(crate::core::geotech::BoreholePreset::from_arg)
                            .unwrap_or(universal_canvas.subsurface_ssi.borehole_preset);
                        let _ = universal_canvas.add_site_borehole(
                            bv_cmd.east_m.unwrap_or(0.0),
                            bv_cmd.north_m.unwrap_or(0.0),
                            preset,
                            bv_cmd.allowable_bearing_kpa,
                            bv_cmd.groundwater_depth_m,
                        );
                    }
                    "grid" => {
                        let _ = universal_canvas.seed_parcel_corner_boreholes();
                    }
                    "clear" => {
                        universal_canvas.subsurface_ssi.site_boreholes.clear();
                    }
                    _ => {}
                }
            }
            if let Some(ref vc) = bv_cmd.viewcube_preset {
                match vc.as_str() {
                    "top" | "nadir" | "2d" => universal_canvas
                        .earth_world
                        .camera
                        .set_orientation_smooth(None, Some(0.0)),
                    "front" | "south" => universal_canvas
                        .earth_world
                        .camera
                        .set_orientation_smooth(Some(0.0), Some(60.0)),
                    "back" | "north" => universal_canvas
                        .earth_world
                        .camera
                        .set_orientation_smooth(Some(180.0), Some(60.0)),
                    "left" | "west" => universal_canvas
                        .earth_world
                        .camera
                        .set_orientation_smooth(Some(90.0), Some(60.0)),
                    "right" | "east" => universal_canvas
                        .earth_world
                        .camera
                        .set_orientation_smooth(Some(270.0), Some(60.0)),
                    "iso_ne" => universal_canvas
                        .earth_world
                        .camera
                        .set_orientation_smooth(Some(225.0), Some(42.0)),
                    "iso_nw" => universal_canvas
                        .earth_world
                        .camera
                        .set_orientation_smooth(Some(135.0), Some(42.0)),
                    "iso_se" => universal_canvas
                        .earth_world
                        .camera
                        .set_orientation_smooth(Some(315.0), Some(42.0)),
                    "iso_sw" => universal_canvas
                        .earth_world
                        .camera
                        .set_orientation_smooth(Some(45.0), Some(42.0)),
                    _ => universal_canvas
                        .earth_world
                        .camera
                        .set_orientation_smooth(Some(35.0), Some(38.0)),
                }
            }
        }
    }

    /// Processes a single Gemini REST reply: executes native `functionCall` parts in a closed
    /// physics-verification loop, or renders text + legacy `[[...]]` directives.
    pub fn handle_gemini_reply(
        &mut self,
        reply: crate::core::web_bridge::GeminiApiReply,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
        ai_assistant: &mut AiAssistantView,
    ) -> SpatialHudActions {
        let mut out = SpatialHudActions::default();
        if self.gemini_inflight_req_id == Some(reply.request_id) {
            self.gemini_inflight_req_id = None;
        }
        if !reply.ok {
            let err = reply
                .error
                .unwrap_or_else(|| "Unknown Gemini API error".to_string());
            ai_assistant.chat_history.push(crate::models::ChatMessage {
                is_user: false,
                message: format!(
                    "[Gemini API Notice]: {err}\nOpen Settings -> Workspace Settings -> AI Copilot & Local WebLLM to verify your Gemini API Key or switch model to EigenAI Pro / WebLLM Qwen 3.5."
                ),
                time: crate::core::web_bridge::unix_timestamp_label(),
            });
            self.push_trace("Gemini API request failed (check Settings)", false);
            self.sessions_dirty = true;
            return out;
        }

        if !reply.function_calls.is_empty() {
            let (lat, lon) = universal_canvas.ground_origin_lat_lon;
            let site =
                compute_site_environmental_coupling(lat, lon, &universal_canvas.earth_world);
            let mut response_parts = Vec::with_capacity(reply.function_calls.len());
            let mut summaries = Vec::with_capacity(reply.function_calls.len());
            let mut refresh_eigenflow_after_batch = false;

            for call in &reply.function_calls {
                let outcome = crate::core::agent_tools::execute_headless_tool_with_city(
                    call,
                    &mut build_view.bim_bus,
                    &site,
                    (lat, lon),
                    self.active_story_idx,
                    universal_canvas.section_box.enabled,
                    Some(&universal_canvas.city_scene),
                    universal_canvas.active_site_tin.as_ref(),
                    universal_canvas.sea_level_m,
                );
                self.apply_agent_tool_outcome(
                    &outcome,
                    universal_canvas,
                    build_view,
                    &mut out,
                    &mut refresh_eigenflow_after_batch,
                );
                self.push_trace(format!("Tool {} -> {}", call.name, outcome.summary), outcome.ok);
                summaries.push(format!("• `{}`: {}", call.name, outcome.summary));
                response_parts.push(serde_json::json!({
                    "functionResponse": {
                        "name": outcome.name,
                        "response": { "result": outcome.result_json }
                    }
                }));
            }
            if refresh_eigenflow_after_batch {
                let rep = universal_canvas.run_eigenflow_studio(&build_view.bim_bus.project);
                universal_canvas.eigenflow_active_cascade_wave =
                    rep.cascade.waves.len().saturating_sub(1);
            }

            let model_content = reply.raw_model_content.clone().unwrap_or_else(|| {
                let parts: Vec<serde_json::Value> = reply
                    .function_calls
                    .iter()
                    .map(|c| {
                        serde_json::json!({
                            "functionCall": { "name": c.name, "args": c.args }
                        })
                    })
                    .collect();
                serde_json::json!({ "role": "model", "parts": parts })
            });
            self.gemini_tool_loop_contents.push(model_content);
            self.gemini_tool_loop_contents.push(serde_json::json!({
                "role": "user",
                "parts": response_parts
            }));

            let can_continue =
                self.gemini_tool_loop_depth < 5 && !self.gemini_api_key_draft.trim().is_empty();
            if can_continue {
                self.gemini_tool_loop_depth += 1;
                let model_id = if reply.model.trim().is_empty() {
                    self.active_gemini_model_id()
                } else {
                    reply.model.clone()
                };
                let tools = crate::core::agent_tools::gemini_function_declarations();
                if let Ok(next_id) = crate::core::web_bridge::gemini_send_raw_contents(
                    &self.gemini_api_key_draft,
                    &model_id,
                    &self.gemini_tool_loop_system_prompt,
                    &self.gemini_tool_loop_contents,
                    Some(&tools),
                ) {
                    self.gemini_inflight_req_id = Some(next_id);
                    self.sessions_dirty = true;
                    return out;
                }
            }

            let mut msg_lines = vec![format!(
                "[{} • Tools ({})]:",
                reply.model,
                reply.function_calls.len()
            )];
            if !reply.text.trim().is_empty() {
                msg_lines.push(reply.text.trim().to_string());
            }
            msg_lines.extend(summaries);
            ai_assistant.chat_history.push(crate::models::ChatMessage {
                is_user: false,
                message: msg_lines.join("\n"),
                time: crate::core::web_bridge::unix_timestamp_label(),
            });
            self.sessions_dirty = true;
            return out;
        }

        let (clean_text, directives) = parse_gemini_action_directives(&reply.text);
        let msg_idx = ai_assistant.chat_history.len();
        let final_msg = if clean_text.is_empty() {
            format!(
                "[{}] Prepared {} engineering directive(s).",
                reply.model,
                directives.len()
            )
        } else {
            format!("[{}]:\n{}", reply.model, clean_text)
        };
        ai_assistant.chat_history.push(crate::models::ChatMessage {
            is_user: false,
            message: final_msg,
            time: crate::core::web_bridge::unix_timestamp_label(),
        });
        self.turn_metadata.push(AntigravityTurnMeta {
            msg_index: msg_idx,
            mode_label: self.agent_mode.label().to_string(),
            model_label: self.active_model_display_label(),
            context_chips: Vec::new(),
            trace_steps: vec![format!("Gemini ({}) replied", reply.model)],
        });
        if !directives.is_empty() {
                    let mapped: Vec<PlannedProposalAction> = directives
                        .iter()
                        .map(|d| match d {
                            GeminiDirective::Fly { lat, lon, zoom } => PlannedProposalAction::FlyEarth {
                                lat: *lat,
                                lon: *lon,
                                zoom: *zoom,
                                label: format!("Gemini Target ({lat:.2}°, {lon:.2}°)"),
                            },
                            GeminiDirective::Bim(cmd) => PlannedProposalAction::ExecuteBimNl(cmd.clone()),
                            GeminiDirective::Repair => PlannedProposalAction::AutoRepair,
                            GeminiDirective::EigenGateAudit => PlannedProposalAction::ApplyEigenGateLens,
                            GeminiDirective::ResizeColumn { id, w_mm, d_mm } => {
                                PlannedProposalAction::ResizeColumn {
                                    column_id: *id,
                                    width_mm: *w_mm,
                                    depth_mm: *d_mm,
                                }
                            }
                            GeminiDirective::ResizeBeam { id, b_mm, h_mm } => {
                                PlannedProposalAction::ResizeBeam {
                                    run_id: *id,
                                    width_mm: *b_mm,
                                    depth_mm: *h_mm,
                                }
                            }
                            GeminiDirective::AddColumn { x_mm, y_mm, w_mm, d_mm } => {
                                PlannedProposalAction::AddColumnAt {
                                    x_mm: *x_mm,
                                    y_mm: *y_mm,
                                    width_mm: *w_mm,
                                    depth_mm: *d_mm,
                                }
                            }
                            GeminiDirective::ApplySiteSeismic => PlannedProposalAction::ApplySiteSeismic,
                            GeminiDirective::OpenSheet(pillar) => {
                                PlannedProposalAction::OpenSheet(*pillar)
                            }
                            GeminiDirective::AddStory => PlannedProposalAction::AddStory,
                            GeminiDirective::AddSlab => PlannedProposalAction::AddSlab,
                            GeminiDirective::BatchPinCity { query, city_name } => {
                                PlannedProposalAction::BatchPinCity {
                                    query: query.clone(),
                                    city_name: city_name.clone(),
                                }
                            }
                            GeminiDirective::PinActiveBuilding { lat, lon, heading_deg } => {
                                PlannedProposalAction::PinActiveBuilding {
                                    lat: *lat,
                                    lon: *lon,
                                    heading_deg: *heading_deg,
                                }
                            }
                            GeminiDirective::AuditNeighborhood => PlannedProposalAction::AuditNeighborhood,
                            GeminiDirective::EnableTerrainContours => PlannedProposalAction::EnableTerrainContours,
                            GeminiDirective::SwitchPureVector => PlannedProposalAction::SwitchPureVector,
                            GeminiDirective::ApplyDeformedLens => PlannedProposalAction::ApplyDeformedLens,
                            GeminiDirective::ApplyModalLens(m) => PlannedProposalAction::ApplyModalLens(*m),
                            GeminiDirective::SimulateN1(fid) => PlannedProposalAction::SimulateN1(*fid),
                            GeminiDirective::RestoreN1 => PlannedProposalAction::RestoreN1,
                            GeminiDirective::RunEqReplay(r) => PlannedProposalAction::RunEqReplay(*r),
                            GeminiDirective::TogglePlasticHinges => {
                                PlannedProposalAction::TogglePlasticHinges
                            }
                            GeminiDirective::ToggleTriDirectional(m) => {
                                PlannedProposalAction::ToggleTriDirectional(*m)
                            }
                            GeminiDirective::ToggleAutoMatchSa => {
                                PlannedProposalAction::ToggleAutoMatchSa
                            }
                            GeminiDirective::OpenFragilityTab => {
                                PlannedProposalAction::OpenFragilityTab
                            }
                            GeminiDirective::OpenShmDigitalTwin => {
                                PlannedProposalAction::OpenShmDigitalTwin
                            }
                            GeminiDirective::RunAtc20Triage => {
                                PlannedProposalAction::RunAtc20Triage
                            }
                            GeminiDirective::RunEvacuationRouting => {
                                PlannedProposalAction::RunEvacuationRouting
                            }
                            GeminiDirective::OpenEvacuationDrawer => {
                                PlannedProposalAction::OpenEvacuationDrawer
                            }
                            GeminiDirective::StartShmWatchdog => {
                                PlannedProposalAction::StartShmWatchdog
                            }
                            GeminiDirective::ConnectShmWs(url) => {
                                PlannedProposalAction::ConnectShmWs(url.clone())
                            }
                            GeminiDirective::TriggerWatchdogSim(mode) => {
                                PlannedProposalAction::TriggerWatchdogSim(mode.clone())
                            }
                            GeminiDirective::RunGpuMonteCarlo(n) => {
                                PlannedProposalAction::RunGpuMonteCarlo(*n)
                            }
                            GeminiDirective::ToggleGpuParticles => {
                                PlannedProposalAction::ToggleGpuParticles
                            }
                            GeminiDirective::ExportMcIfcx => PlannedProposalAction::ExportMcIfcx,
                            GeminiDirective::CreateCheckpoint(lbl) => {
                                PlannedProposalAction::CreateCheckpoint(lbl.clone())
                            }
                            GeminiDirective::ApproveCheckpoint => {
                                PlannedProposalAction::ApproveCheckpoint
                            }
                            GeminiDirective::RunIfcxMerge => PlannedProposalAction::RunIfcxMerge,
                            GeminiDirective::ToggleRiskHeatmap(m) => {
                                PlannedProposalAction::ToggleRiskHeatmap(*m)
                            }
                            GeminiDirective::RunTradeStudy(obj) => {
                                PlannedProposalAction::RunTradeStudy(*obj)
                            }
                            GeminiDirective::ExportPermitAnnex => {
                                PlannedProposalAction::ExportPermitAnnex
                            }
                            GeminiDirective::SyncPeerRelay(url) => {
                                PlannedProposalAction::SyncPeerRelay(url.clone())
                            }
                            GeminiDirective::RunBbsOptimize(len_m) => {
                                PlannedProposalAction::RunBbsOptimize(*len_m)
                            }
                            GeminiDirective::ToggleQaqc3d => PlannedProposalAction::ToggleQaqc3d,
                            GeminiDirective::ExportShopSvg => PlannedProposalAction::ExportShopSvg,
                            GeminiDirective::RunEigenFlow => PlannedProposalAction::RunEigenFlow,
                            GeminiDirective::OpenEigenFlowStudio => {
                                PlannedProposalAction::OpenEigenFlowStudio
                            }
                            GeminiDirective::RunPushover(pat) => {
                                PlannedProposalAction::RunPushover(*pat)
                            }
                            GeminiDirective::ToggleEigenFlow3d => {
                                PlannedProposalAction::ToggleEigenFlow3d
                            }
                            GeminiDirective::ExportEigenFlowAnnex => {
                                PlannedProposalAction::ExportEigenFlowAnnex
                            }
                            GeminiDirective::RunBlast { mass_kg, standoff_m } => {
                                PlannedProposalAction::RunBlast {
                                    mass_kg: *mass_kg,
                                    standoff_m: *standoff_m,
                                }
                            }
                            GeminiDirective::RunFire { minutes, story } => {
                                PlannedProposalAction::RunFire {
                                    minutes: *minutes,
                                    story: *story,
                                }
                            }
                            GeminiDirective::ToggleExtreme3d => {
                                PlannedProposalAction::ToggleExtreme3d
                            }
                            GeminiDirective::ExportExtremeAnnex => {
                                PlannedProposalAction::ExportExtremeAnnex
                            }
                            GeminiDirective::RunIsolation(iso) => {
                                PlannedProposalAction::RunIsolation(*iso)
                            }
                            GeminiDirective::ToggleIsolation3d => {
                                PlannedProposalAction::ToggleIsolation3d
                            }
                            GeminiDirective::ExportIsolationAnnex => {
                                PlannedProposalAction::ExportIsolationAnnex
                            }
                            GeminiDirective::RunWind {
                                speed_ms,
                                exposure,
                                azimuth_deg,
                            } => PlannedProposalAction::RunWind {
                                speed_ms: *speed_ms,
                                exposure: *exposure,
                                azimuth_deg: *azimuth_deg,
                            },
                            GeminiDirective::ToggleWind3d => PlannedProposalAction::ToggleWind3d,
                            GeminiDirective::ExportWindAnnex => {
                                PlannedProposalAction::ExportWindAnnex
                            }
                            GeminiDirective::RunShearWall {
                                tw_mm,
                                fc_mpa,
                                drift_ratio,
                            } => PlannedProposalAction::RunShearWall {
                                tw_mm: *tw_mm,
                                fc_mpa: *fc_mpa,
                                drift_ratio: *drift_ratio,
                            },
                            GeminiDirective::ToggleShearWall3d => {
                                PlannedProposalAction::ToggleShearWall3d
                            }
                            GeminiDirective::ExportShearWallAnnex => {
                                PlannedProposalAction::ExportShearWallAnnex
                            }
                            GeminiDirective::RunConnection {
                                conn_type,
                                bolt_dia_mm,
                                plate_thick_mm,
                            } => PlannedProposalAction::RunConnection {
                                conn_type: *conn_type,
                                bolt_dia_mm: *bolt_dia_mm,
                                plate_thick_mm: *plate_thick_mm,
                            },
                            GeminiDirective::ToggleConnection3d => {
                                PlannedProposalAction::ToggleConnection3d
                            }
                            GeminiDirective::ExportConnectionAnnex => {
                                PlannedProposalAction::ExportConnectionAnnex
                            }
                            GeminiDirective::RunPrestress {
                                profile,
                                num_strands,
                                fc_mpa,
                            } => PlannedProposalAction::RunPrestress {
                                profile: *profile,
                                num_strands: *num_strands,
                                fc_mpa: *fc_mpa,
                            },
                            GeminiDirective::TogglePrestress3d => {
                                PlannedProposalAction::TogglePrestress3d
                            }
                            GeminiDirective::ExportPrestressAnnex => {
                                PlannedProposalAction::ExportPrestressAnnex
                            }
                            GeminiDirective::RunComposite {
                                studs,
                                orientation,
                                unshored,
                            } => PlannedProposalAction::RunComposite {
                                studs: *studs,
                                orientation: *orientation,
                                unshored: *unshored,
                            },
                            GeminiDirective::ToggleComposite3d => {
                                PlannedProposalAction::ToggleComposite3d
                            }
                            GeminiDirective::ExportCompositeAnnex => {
                                PlannedProposalAction::ExportCompositeAnnex
                            }
                            GeminiDirective::RunReliability {
                                method,
                                target_beta,
                                limit_state,
                            } => PlannedProposalAction::RunReliability {
                                method: *method,
                                target_beta: *target_beta,
                                limit_state: *limit_state,
                            },
                            GeminiDirective::ToggleReliability3d => {
                                PlannedProposalAction::ToggleReliability3d
                            }
                            GeminiDirective::ExportReliabilityAnnex => {
                                PlannedProposalAction::ExportReliabilityAnnex
                            }
                            GeminiDirective::RunFoundation {
                                soil_type,
                                piles_x,
                                piles_y,
                                pile_length_m,
                            } => PlannedProposalAction::RunFoundation {
                                soil_type: *soil_type,
                                piles_x: *piles_x,
                                piles_y: *piles_y,
                                pile_length_m: *pile_length_m,
                            },
                            GeminiDirective::ToggleFoundation3d => {
                                PlannedProposalAction::ToggleFoundation3d
                            }
                            GeminiDirective::ExportFoundationAnnex => {
                                PlannedProposalAction::ExportFoundationAnnex
                            }
                            GeminiDirective::RunConstructionLca {
                                active_day,
                                steel_route,
                                concrete_mix,
                            } => PlannedProposalAction::RunConstructionLca {
                                active_day: *active_day,
                                steel_route: *steel_route,
                                concrete_mix: *concrete_mix,
                            },
                            GeminiDirective::ToggleConstruction3d => {
                                PlannedProposalAction::ToggleConstruction3d
                            }
                            GeminiDirective::ExportConstructionAnnex => {
                                PlannedProposalAction::ExportConstructionAnnex
                            }
                            GeminiDirective::ExportMasterDossierIndex => {
                                PlannedProposalAction::ExportMasterDossierIndex
                            }
                            GeminiDirective::RunSiteZoning {
                                preset,
                                kdb_pct,
                                klb_far,
                                max_height_m,
                            } => PlannedProposalAction::RunSiteZoning {
                                preset: *preset,
                                kdb_pct: *kdb_pct,
                                klb_far: *klb_far,
                                max_height_m: *max_height_m,
                            },
                            GeminiDirective::ToggleZoning3d => PlannedProposalAction::ToggleZoning3d,
                            GeminiDirective::ExportZoningIfcx => {
                                PlannedProposalAction::ExportZoningIfcx
                            }
                            GeminiDirective::RunSpatialProgram {
                                typology,
                                circulation_pct,
                                core_pct,
                            } => PlannedProposalAction::RunSpatialProgram {
                                typology: *typology,
                                circulation_pct: *circulation_pct,
                                core_pct: *core_pct,
                            },
                            GeminiDirective::ToggleProgram3d => PlannedProposalAction::ToggleProgram3d,
                            GeminiDirective::ExportProgramIfcx => {
                                PlannedProposalAction::ExportProgramIfcx
                            }
                            GeminiDirective::RunMassingStudy { archetype, bay_m } => {
                                PlannedProposalAction::RunMassingStudy {
                                    archetype: *archetype,
                                    bay_m: *bay_m,
                                }
                            }
                            GeminiDirective::AdoptMassingToBim { archetype } => {
                                PlannedProposalAction::AdoptMassingToBim {
                                    archetype: *archetype,
                                }
                            }
                            GeminiDirective::ToggleMassing3d => PlannedProposalAction::ToggleMassing3d,
                            GeminiDirective::ExportMassingIfcx => {
                                PlannedProposalAction::ExportMassingIfcx
                            }
                            GeminiDirective::RunDesignPipeline { prompt } => {
                                PlannedProposalAction::RunDesignPipeline {
                                    prompt: prompt.clone(),
                                }
                            }
                            GeminiDirective::ExportFeasibilityS115 => {
                                PlannedProposalAction::ExportFeasibilityS115
                            }
                            GeminiDirective::ExportDesignIfcx => {
                                PlannedProposalAction::ExportDesignIfcx
                            }
                            GeminiDirective::RunSolarEnvelope {
                                glazing,
                                shading,
                                wwr_pct,
                                hour_local,
                            } => PlannedProposalAction::RunSolarEnvelope {
                                glazing: *glazing,
                                shading: *shading,
                                wwr_pct: *wwr_pct,
                                hour_local: *hour_local,
                            },
                            GeminiDirective::ToggleSolar3d => PlannedProposalAction::ToggleSolar3d,
                            GeminiDirective::ExportSolarIfcx => {
                                PlannedProposalAction::ExportSolarIfcx
                            }
                            GeminiDirective::RunDaylightInterior {
                                palette,
                                typology,
                                vlt,
                            } => PlannedProposalAction::RunDaylightInterior {
                                palette: *palette,
                                typology: *typology,
                                vlt: *vlt,
                            },
                            GeminiDirective::ToggleDaylight3d => {
                                PlannedProposalAction::ToggleDaylight3d
                            }
                            GeminiDirective::ExportDaylightIfcx => {
                                PlannedProposalAction::ExportDaylightIfcx
                            }
                            GeminiDirective::InjectShmFault {
                                scenario,
                                severity_pct,
                                story,
                            } => PlannedProposalAction::InjectShmFault {
                                scenario: scenario.clone(),
                                severity_pct: *severity_pct,
                                story: *story,
                            },
                        })
                        .collect();
                    let preview: String = directives
                        .iter()
                        .map(|d| match d {
                            GeminiDirective::Fly { lat, lon, .. } => format!("Fly({lat:.2},{lon:.2})"),
                            GeminiDirective::Bim(c) => format!("BIM:{c}"),
                            GeminiDirective::Repair => "AutoRepair".to_string(),
                            GeminiDirective::EigenGateAudit => "EigenGate_Lens".to_string(),
                            GeminiDirective::ResizeColumn { id, w_mm, d_mm } => {
                                format!("ResizeCol#{id}({w_mm:.0}x{d_mm:.0})")
                            }
                            GeminiDirective::ResizeBeam { id, b_mm, h_mm } => {
                                format!("ResizeBeam#{id}({b_mm:.0}x{h_mm:.0})")
                            }
                            GeminiDirective::AddColumn { x_mm, y_mm, w_mm, d_mm } => {
                                format!("AddCol({x_mm:.0},{y_mm:.0},{w_mm:.0}x{d_mm:.0})")
                            }
                            GeminiDirective::ApplySiteSeismic => "SyncSiteSeismic".to_string(),
                            GeminiDirective::OpenSheet(pillar) => {
                                format!("OpenSheet({})", pillar.clean_name())
                            }
                            GeminiDirective::AddStory => "AddStory(+3.5m)".to_string(),
                            GeminiDirective::AddSlab => "AddSlab".to_string(),
                            GeminiDirective::BatchPinCity { query, city_name } => {
                                format!("BatchPin('{query}'->{city_name})")
                            }
                            GeminiDirective::PinActiveBuilding { lat, lon, heading_deg } => {
                                format!("PinSite({lat:.3},{lon:.3}@{heading_deg:.0}°)")
                            }
                            GeminiDirective::AuditNeighborhood => "AuditNeighborhood".to_string(),
                            GeminiDirective::EnableTerrainContours => "EnableTopoTIN".to_string(),
                            GeminiDirective::SwitchPureVector => "PureVectorEarth".to_string(),
                            GeminiDirective::ApplyDeformedLens => "LensDeformed".to_string(),
                            GeminiDirective::ApplyModalLens(m) => format!("LensModal(M{})", m + 1),
                            GeminiDirective::SimulateN1(fid) => format!("SimulateN1(#{fid})"),
                            GeminiDirective::RestoreN1 => "RestoreN1".to_string(),
                            GeminiDirective::RunEqReplay(_) => "AsyncEqReplay".to_string(),
                            GeminiDirective::TogglePlasticHinges => "ToggleHinges".to_string(),
                            GeminiDirective::ToggleTriDirectional(m) => {
                                format!(
                                    "TriDir({})",
                                    m.map(|v| v.short_label()).unwrap_or("Cycle")
                                )
                            }
                            GeminiDirective::ToggleAutoMatchSa => "MatchSaT1".to_string(),
                            GeminiDirective::OpenFragilityTab => "OpenFemaP58".to_string(),
                            GeminiDirective::OpenShmDigitalTwin => "OpenShmTwin".to_string(),
                            GeminiDirective::RunAtc20Triage => "Atc20Triage".to_string(),
                            GeminiDirective::RunEvacuationRouting => "RunEvacuation".to_string(),
                            GeminiDirective::OpenEvacuationDrawer => "OpenEvacDrawer".to_string(),
                            GeminiDirective::StartShmWatchdog => "StartShmWatchdog".to_string(),
                            GeminiDirective::ConnectShmWs(u) => format!("ConnectWs({u})"),
                            GeminiDirective::TriggerWatchdogSim(m) => format!("WatchdogSim({m})"),
                            GeminiDirective::RunGpuMonteCarlo(n) => format!("GpuMonteCarlo({n})"),
                            GeminiDirective::ToggleGpuParticles => "ToggleGpuParticles".to_string(),
                            GeminiDirective::ExportMcIfcx => "ExportMcIfcx".to_string(),
                            GeminiDirective::CreateCheckpoint(lbl) => {
                                format!("Checkpoint({})", if lbl.is_empty() { "Auto" } else { lbl })
                            }
                            GeminiDirective::ApproveCheckpoint => "ApproveCheckpoint".to_string(),
                            GeminiDirective::RunIfcxMerge => "ThreeWayMergeIfcx".to_string(),
                            GeminiDirective::ToggleRiskHeatmap(m) => format!(
                                "RiskHeatmap({})",
                                m.map(|v| v.short_label()).unwrap_or("Toggle")
                            ),
                            GeminiDirective::RunTradeStudy(obj) => format!(
                                "TradeStudy({})",
                                obj.map(|v| v.short_label()).unwrap_or("Balanced")
                            ),
                            GeminiDirective::ExportPermitAnnex => "ExportPermitAnnex(S-102)".to_string(),
                            GeminiDirective::SyncPeerRelay(url) => format!(
                                "SyncPeerRelay({})",
                                url.as_deref().unwrap_or("Active")
                            ),
                            GeminiDirective::RunBbsOptimize(len_m) => {
                                format!("RunBbsOptimize({len_m:.0}m)")
                            }
                            GeminiDirective::ToggleQaqc3d => "ToggleQaqc3D".to_string(),
                            GeminiDirective::ExportShopSvg => "ExportShopSvg(S-103)".to_string(),
                            GeminiDirective::RunEigenFlow => "RunEigenFlow(Woodbury)".to_string(),
                            GeminiDirective::OpenEigenFlowStudio => "OpenEigenFlowStudio".to_string(),
                            GeminiDirective::RunPushover(pat) => {
                                format!("RunPushover({})", pat.label())
                            }
                            GeminiDirective::ToggleEigenFlow3d => "ToggleEigenFlow3d".to_string(),
                            GeminiDirective::ExportEigenFlowAnnex => {
                                "ExportEigenFlowAnnex(S-104)".to_string()
                            }
                            GeminiDirective::RunBlast { mass_kg, standoff_m } => {
                                format!("RunBlast({mass_kg:.0}kg@{standoff_m:.1}m)")
                            }
                            GeminiDirective::RunFire { minutes, .. } => {
                                format!("RunFire({minutes:.0}m)")
                            }
                            GeminiDirective::ToggleExtreme3d => "ToggleExtreme3d".to_string(),
                            GeminiDirective::ExportExtremeAnnex => {
                                "ExportExtremeAnnex(S-105)".to_string()
                            }
                            GeminiDirective::RunIsolation(iso) => {
                                format!("RunIsolation({iso:?})")
                            }
                            GeminiDirective::ToggleIsolation3d => "ToggleIsolation3d".to_string(),
                            GeminiDirective::ExportIsolationAnnex => {
                                "ExportIsolationAnnex(S-106)".to_string()
                            }
                            GeminiDirective::RunWind {
                                speed_ms,
                                exposure,
                                azimuth_deg,
                            } => format!("RunWind({speed_ms:?}/{exposure:?}/{azimuth_deg:?})"),
                            GeminiDirective::ToggleWind3d => "ToggleWind3d".to_string(),
                            GeminiDirective::ExportWindAnnex => {
                                "ExportWindAnnex(S-107)".to_string()
                            }
                            GeminiDirective::RunShearWall {
                                tw_mm,
                                fc_mpa,
                                drift_ratio,
                            } => format!("RunShearWall({tw_mm:?}/{fc_mpa:?}/{drift_ratio:?})"),
                            GeminiDirective::ToggleShearWall3d => "ToggleShearWall3d".to_string(),
                            GeminiDirective::ExportShearWallAnnex => {
                                "ExportShearWallAnnex(S-108)".to_string()
                            }
                            GeminiDirective::RunConnection {
                                conn_type,
                                bolt_dia_mm,
                                plate_thick_mm,
                            } => format!("RunConnection({conn_type:?}/{bolt_dia_mm:?}/{plate_thick_mm:?})"),
                            GeminiDirective::ToggleConnection3d => {
                                "ToggleConnection3d".to_string()
                            }
                            GeminiDirective::ExportConnectionAnnex => {
                                "ExportConnectionAnnex(S-109)".to_string()
                            }
                            GeminiDirective::RunPrestress {
                                profile,
                                num_strands,
                                fc_mpa,
                            } => format!("RunPrestress({profile:?}/{num_strands:?}/{fc_mpa:?})"),
                            GeminiDirective::TogglePrestress3d => "TogglePrestress3d".to_string(),
                            GeminiDirective::ExportPrestressAnnex => {
                                "ExportPrestressAnnex(S-110)".to_string()
                            }
                            GeminiDirective::RunComposite {
                                studs,
                                orientation,
                                unshored,
                            } => format!("RunComposite({studs:?}/{orientation:?}/{unshored:?})"),
                            GeminiDirective::ToggleComposite3d => "ToggleComposite3d".to_string(),
                            GeminiDirective::ExportCompositeAnnex => {
                                "ExportCompositeAnnex(S-111)".to_string()
                            }
                            GeminiDirective::RunReliability {
                                method,
                                target_beta,
                                limit_state,
                            } => format!("RunReliability({method:?}/{target_beta:?}/{limit_state:?})"),
                            GeminiDirective::ToggleReliability3d => {
                                "ToggleReliability3d".to_string()
                            }
                            GeminiDirective::ExportReliabilityAnnex => {
                                "ExportReliabilityAnnex(S-112)".to_string()
                            }
                            GeminiDirective::RunFoundation {
                                soil_type,
                                piles_x,
                                piles_y,
                                pile_length_m,
                            } => format!("RunFoundation({soil_type:?}/{piles_x:?}x{piles_y:?}/{pile_length_m:?}m)"),
                            GeminiDirective::ToggleFoundation3d => {
                                "ToggleFoundation3d".to_string()
                            }
                            GeminiDirective::ExportFoundationAnnex => {
                                "ExportFoundationAnnex(S-113)".to_string()
                            }
                            GeminiDirective::RunConstructionLca {
                                active_day,
                                steel_route,
                                concrete_mix,
                            } => format!("RunConstructionLca(D{active_day:?}/{steel_route:?}/{concrete_mix:?})"),
                            GeminiDirective::ToggleConstruction3d => {
                                "ToggleConstruction3d".to_string()
                            }
                            GeminiDirective::ExportConstructionAnnex => {
                                "ExportConstructionAnnex(S-114)".to_string()
                            }
                            GeminiDirective::ExportMasterDossierIndex => {
                                "ExportMasterDossierIndex(S-000)".to_string()
                            }
                            GeminiDirective::RunSiteZoning {
                                preset,
                                kdb_pct,
                                klb_far,
                                max_height_m,
                            } => format!(
                                "RunSiteZoning({preset:?}/KDB:{kdb_pct:?}/KLB:{klb_far:?}/H:{max_height_m:?})"
                            ),
                            GeminiDirective::ToggleZoning3d => "ToggleZoning3d".to_string(),
                            GeminiDirective::ExportZoningIfcx => "ExportZoningIfcx".to_string(),
                            GeminiDirective::RunSpatialProgram {
                                typology,
                                circulation_pct,
                                core_pct,
                            } => format!(
                                "RunSpatialProgram({typology:?}/Circ:{circulation_pct:?}/Core:{core_pct:?})"
                            ),
                            GeminiDirective::ToggleProgram3d => "ToggleProgram3d".to_string(),
                            GeminiDirective::ExportProgramIfcx => "ExportProgramIfcx".to_string(),
                            GeminiDirective::RunMassingStudy { archetype, bay_m } => {
                                format!("RunMassingStudy({archetype:?}/Bay:{bay_m:?})")
                            }
                            GeminiDirective::AdoptMassingToBim { archetype } => {
                                format!("AdoptMassingToBim({archetype:?})")
                            }
                            GeminiDirective::ToggleMassing3d => "ToggleMassing3d".to_string(),
                            GeminiDirective::ExportMassingIfcx => "ExportMassingIfcx".to_string(),
                            GeminiDirective::RunDesignPipeline { prompt } => {
                                format!("RunDesignPipeline({prompt})")
                            }
                            GeminiDirective::ExportFeasibilityS115 => {
                                "ExportFeasibilityAnnex(S-115)".to_string()
                            }
                            GeminiDirective::ExportDesignIfcx => "ExportDesignIfcx".to_string(),
                            GeminiDirective::RunSolarEnvelope {
                                glazing,
                                shading,
                                wwr_pct,
                                hour_local,
                            } => format!(
                                "RunSolarEnvelope({glazing:?}/{shading:?}/WWR:{wwr_pct:?}/H:{hour_local:?})"
                            ),
                            GeminiDirective::ToggleSolar3d => "ToggleSolar3d".to_string(),
                            GeminiDirective::ExportSolarIfcx => "ExportSolarIfcx".to_string(),
                            GeminiDirective::RunDaylightInterior {
                                palette,
                                typology,
                                vlt,
                            } => format!("RunDaylight({palette:?}/{typology:?}/VLT:{vlt:?})"),
                            GeminiDirective::ToggleDaylight3d => "ToggleDaylight3d".to_string(),
                            GeminiDirective::ExportDaylightIfcx => "ExportDaylightIfcx".to_string(),
                            GeminiDirective::InjectShmFault {
                                scenario,
                                severity_pct,
                                story,
                            } => format!("ShmFault({scenario}:{severity_pct:.0}%@L{story})"),
                        })
                        .collect::<Vec<_>>()
                        .join(" + ");
                    if self.agent_mode == AgentExecutionMode::Planning {
                        self.queue_planning_proposal(
                            "Gemini Structured Action Plan",
                            "Review Gemini-proposed BIM / Earth changes before mutating the workspace.",
                            preview,
                            mapped,
                        );
                    } else {
                        let sub = self.apply_proposal_actions(&mapped, universal_canvas, build_view, ai_assistant);
                        out.merge(sub);
                    }
                }
        self.push_trace(format!("Gemini {} ready", reply.model), true);
        self.sessions_dirty = true;
        out
    }

    /// Returns true while local WebGPU EigenThink (Qwen 3.5 9B) is downloading/initializing
    /// or has a prompt queued waiting for the model to finish loading.
    pub fn is_eigenthink_downloading_snapshot(
        &self,
        snap: &crate::core::web_bridge::WebLlmEngineSnapshot,
    ) -> bool {
        !snap.ready
            && snap.supported
            && (snap.status == "loading"
                || snap.busy
                || (self.webllm_pending_prompt.is_some() && snap.status != "error")
                || (self.is_webllm_armed() && snap.status == "idle"))
    }

    /// Automatically enables local WebGPU `EigenThink` (`AgentModelChoice::WebLlmLocal`)
    /// and signals one-shot background download whenever WebGPU is supported and the user
    /// has not explicitly overridden the model. Preserves `EigenThink` on transient download
    /// errors so users can retry instead of falling back to Copilot.
    pub fn apply_eigenthink_auto_lifecycle_snapshot(
        &mut self,
        snap: &crate::core::web_bridge::WebLlmEngineSnapshot,
    ) -> bool {
        if snap.supported {
            if snap.status != "error" {
                if !self.webllm_user_overrode_model
                    && self.agent_model == AgentModelChoice::EigenAiProFem
                {
                    self.agent_model = AgentModelChoice::WebLlmLocal;
                }
                if !self.webllm_autoload_triggered
                    && !self.webllm_user_overrode_model
                    && snap.status == "idle"
                    && !snap.busy
                    && !snap.ready
                {
                    self.webllm_autoload_triggered = true;
                    return true;
                }
            }
            false
        } else {
            if !self.webllm_user_overrode_model
                && self.agent_model == AgentModelChoice::WebLlmLocal
            {
                self.agent_model = AgentModelChoice::EigenAiProFem;
            }
            false
        }
    }

    /// Polls asynchronous local WebGPU EigenThink (Qwen 3.5 9B) replies and routes JSON-grounded GeoBIM/IFCX tools.
    pub fn poll_webllm_replies(
        &mut self,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
        ai_assistant: &mut AiAssistantView,
    ) -> SpatialHudActions {
        let auto_snap = crate::core::web_bridge::webllm_state_snapshot();
        if self.apply_eigenthink_auto_lifecycle_snapshot(&auto_snap) {
            crate::core::web_bridge::webllm_load_eigenthink();
        }

        if self.webllm_pending_prompt.is_some() {
            let snap = crate::core::web_bridge::webllm_state_snapshot();
            if snap.ready {
                if let Some((sys_prompt, msgs)) = self.webllm_pending_prompt.take() {
                    match crate::core::web_bridge::webllm_send_messages(
                        crate::core::web_bridge::EIGENTHINK_MODEL_ID,
                        &sys_prompt,
                        &msgs,
                    ) {
                        Ok(req_id) => {
                            self.webllm_inflight_req_id = Some(req_id);
                            self.webllm_pending_user_text = None;
                            if let Some(tl) = self.eigenthink_tool_timeline.as_mut() {
                                tl.status = EigenThinkTimelineRunStatus::Thinking;
                            }
                            self.push_trace("EigenThink ready — running queued prompt...", true);
                        }
                        Err(err) => {
                            self.webllm_pending_user_text = None;
                            if let Some(tl) = self.eigenthink_tool_timeline.as_mut() {
                                tl.status = EigenThinkTimelineRunStatus::Error;
                                tl.error_detail = Some(err.to_string());
                            }
                            ai_assistant.chat_history.push(crate::models::ChatMessage {
                                is_user: false,
                                message: format!(
                                    "[EigenThink]: Unable to start local inference ({err}). Click Retry Download to reload EigenThink."
                                ),
                                time: crate::core::web_bridge::unix_timestamp_label(),
                            });
                            self.push_trace("EigenThink inference failed", false);
                        }
                    }
                    self.sessions_dirty = true;
                }
            } else if snap.status == "error" || !snap.supported {
                self.webllm_pending_prompt = None;
                self.webllm_pending_user_text = None;
                let detail = if !snap.last_error.trim().is_empty() {
                    snap.last_error.trim().to_string()
                } else if !snap.supported {
                    "WebGPU unavailable on this browser/GPU adapter".to_string()
                } else {
                    "Download interrupted".to_string()
                };
                if let Some(tl) = self.eigenthink_tool_timeline.as_mut() {
                    tl.status = EigenThinkTimelineRunStatus::Error;
                    tl.error_detail = Some(detail.clone());
                }
                ai_assistant.chat_history.push(crate::models::ChatMessage {
                    is_user: false,
                    message: format!(
                        "[EigenThink]: Download/WebGPU error ({detail}). Click Retry Download to retry EigenThink."
                    ),
                    time: crate::core::web_bridge::unix_timestamp_label(),
                });
                self.push_trace("EigenThink download interrupted", false);
                self.sessions_dirty = true;
            }
        }

        let replies = crate::core::web_bridge::webllm_poll_responses();
        let mut out = SpatialHudActions::default();
        for reply in replies {
            let sub = self.handle_webllm_reply(reply, universal_canvas, build_view, ai_assistant);
            out.merge(sub);
        }
        out
    }

    /// Triggers an asynchronous Real-World Earth DEM + OSM Overpass fetch at `(lat, lon)`.
    pub fn trigger_real_world_site_load(&mut self, lat: f64, lon: f64, label: &str) {
        let radius = self.geo_stream_radius_m.clamp(80.0, 900.0);
        self.geo_stream_busy = true;
        self.geo_stream_status = format!("Streaming real-world DEM & OSM around {label} ({lat:.4}, {lon:.4})...");
        let _ = crate::core::web_bridge::geo_stream_fetch_site(lat, lon, radius, 9, label);
    }

    /// Drains asynchronous Real-World Earth geocoding and DEM/OSM site payloads onto `UniversalCanvasState`.
    pub fn poll_geo_stream_events(&mut self, universal_canvas: &mut UniversalCanvasState) {
        use crate::core::gis::{
            build_real_world_bundle_from_payloads, parse_nominatim_geocode_json,
            search_offline_city_catalog,
        };
        use crate::core::web_bridge::{geo_stream_poll_events, GeoStreamEvent};

        let events = geo_stream_poll_events();
        for ev in events {
            match ev {
                GeoStreamEvent::Geocode {
                    ok,
                    query,
                    json,
                    error,
                    ..
                } => {
                    self.geo_stream_busy = false;
                    let mut hits = if ok {
                        parse_nominatim_geocode_json(&json).unwrap_or_default()
                    } else {
                        Vec::new()
                    };
                    for off in search_offline_city_catalog(&query) {
                        if !hits.iter().any(|h| {
                            (h.lat - off.lat).abs() < 0.01 && (h.lon - off.lon).abs() < 0.01
                        }) {
                            hits.push(off);
                        }
                    }
                    if hits.is_empty() {
                        self.geo_stream_status = error.unwrap_or_else(|| {
                            format!("No places matched '{query}'. Try 'lat, lon' coordinates.")
                        });
                    } else {
                        self.geo_stream_status = format!(
                            "Found {} location(s) for '{query}' — click Fly & Load.",
                            hits.len()
                        );
                    }
                    self.geo_search_hits = hits;
                    if self.pending_fly_on_geocode
                        && (self.fly_geocode_last_query.is_empty()
                            || query.trim().eq_ignore_ascii_case(&self.fly_geocode_last_query))
                    {
                        self.pending_fly_on_geocode = false;
                        if let Some(top) = self.geo_search_hits.first().cloned() {
                            universal_canvas.ortho_2d.mode =
                                crate::views::universal_canvas::Ortho2DViewMode::Earth3D;
                            self.active_canvas_mode = SpatialCanvasMode::EarthGlobe;
                            universal_canvas.globe_mode = true;
                            universal_canvas.earth_osm_cache.clear_selection();
                            universal_canvas.earth_world.start_fly_to(
                                &universal_canvas.world_map,
                                top.lat,
                                top.lon,
                                16.0,
                                &top.display_name,
                            );
                            universal_canvas.ground_origin_lat_lon = (top.lat, top.lon);
                            universal_canvas.ground_origin_anchored = true;
                            self.selected_target = Some(SmartSelectionTarget::EarthSite {
                                lat: top.lat,
                                lon: top.lon,
                            });
                            self.push_trace(format!("Flying Earth -> {}", top.display_name), true);
                        }
                    }
                }
                GeoStreamEvent::SiteBundle {
                    lat,
                    lon,
                    radius_m,
                    grid_res,
                    place_label,
                    elevation_json,
                    overpass_json,
                    ..
                } => {
                    self.geo_stream_busy = false;
                    let bundle = build_real_world_bundle_from_payloads(
                        lat,
                        lon,
                        &place_label,
                        radius_m,
                        grid_res,
                        elevation_json.as_deref(),
                        overpass_json.as_deref(),
                    );
                    let chip = format!(
                        "Real Earth loaded: {} (DEM {:.1}..{:.1}m, {} buildings, {} roads)",
                        bundle.place_label,
                        bundle.min_elev_m,
                        bundle.max_elev_m,
                        bundle.building_count,
                        bundle.road_count
                    );
                    self.geo_stream_status = chip.clone();
                    universal_canvas.apply_real_world_site_bundle(bundle);
                    self.push_trace(chip, true);
                }
            }
        }
    }

    /// Processes a single EigenThink WebGPU response, executing deterministic Rust GeoBIM/IFCX tools when emitted.
    pub fn handle_webllm_reply(
        &mut self,
        reply: crate::core::web_bridge::WebLlmChatReply,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
        ai_assistant: &mut AiAssistantView,
    ) -> SpatialHudActions {
        let mut out = SpatialHudActions::default();
        if self.webllm_inflight_req_id == Some(reply.request_id) {
            self.webllm_inflight_req_id = None;
        }
        if !reply.ok {
            let err = reply
                .error
                .unwrap_or_else(|| "Unknown EigenThink WebGPU error".to_string());
            if let Some(tl) = self.eigenthink_tool_timeline.as_mut() {
                tl.status = EigenThinkTimelineRunStatus::Error;
                tl.error_detail = Some(err.clone());
            }
            ai_assistant.chat_history.push(crate::models::ChatMessage {
                is_user: false,
                message: format!(
                    "[EigenThink Notice]: {err}\nCheck Settings -> Workspace Settings -> EigenThink Local AI or switch to EigenAI Pro."
                ),
                time: crate::core::web_bridge::unix_timestamp_label(),
            });
            self.push_trace("EigenThink request failed (check Settings)", false);
            self.sessions_dirty = true;
            return out;
        }

        let parsed = crate::core::web_bridge::parse_webllm_geobim_turn(&reply.text);
        if self.webllm_json_tools_enabled
            && parsed.calls.is_empty()
            && !parsed.parse_errors.is_empty()
            && self.webllm_self_repair_attempts < 2
            && self.webllm_tool_loop_depth < Self::WEBLLM_MAX_TOOL_LOOP_DEPTH
        {
            let repair_depth = self.webllm_tool_loop_depth;
            let active_lbl = self.active_model_display_label();
            let tl = self.eigenthink_tool_timeline.get_or_insert_with(|| {
                EigenThinkToolTimeline::begin(
                    "",
                    &active_lbl,
                    false,
                    Self::WEBLLM_MAX_TOOL_LOOP_DEPTH,
                )
            });
            tl.record_self_repair(repair_depth, parsed.parse_errors.len());
            tl.status = EigenThinkTimelineRunStatus::Thinking;
            self.eigenthink_timeline_card_visible = true;

            self.webllm_tool_loop_messages.push(serde_json::json!({
                "role": "assistant",
                "content": reply.text.clone()
            }));
            let repair_payload = serde_json::json!({
                "tool_call_parse_errors": parsed.parse_errors,
                "instruction": "Your previous <tool_call> envelope could not be parsed cleanly. Re-emit valid <tool_call>{\"name\":\"TOOL_NAME\",\"arguments\":{...}}</tool_call> JSON, or answer directly without a <tool_call> tag if no tool execution is required."
            });
            self.webllm_tool_loop_messages.push(serde_json::json!({
                "role": "user",
                "content": repair_payload.to_string()
            }));
            Self::compact_webllm_tool_loop_messages(&mut self.webllm_tool_loop_messages, 2);
            self.webllm_self_repair_attempts += 1;
            self.webllm_tool_loop_depth += 1;
            let model_id = if reply.model.trim().is_empty() {
                self.webllm_model_id.clone()
            } else {
                reply.model.clone()
            };
            if let Ok(next_id) = crate::core::web_bridge::webllm_send_messages(
                &model_id,
                &self.webllm_tool_loop_system_prompt,
                &self.webllm_tool_loop_messages,
            ) {
                self.webllm_inflight_req_id = Some(next_id);
                self.push_trace("EigenThink: self-repairing malformed <tool_call> JSON", true);
                self.sessions_dirty = true;
                return out;
            }
        }

        let prose = parsed.prose;
        let tool_calls = parsed.calls;
        if self.webllm_json_tools_enabled && !tool_calls.is_empty() {
            let active_lbl = self.active_model_display_label();
            self.eigenthink_tool_timeline.get_or_insert_with(|| {
                EigenThinkToolTimeline::begin(
                    "",
                    &active_lbl,
                    false,
                    Self::WEBLLM_MAX_TOOL_LOOP_DEPTH,
                )
            });
            self.eigenthink_timeline_card_visible = true;
            let hop_depth = self.webllm_tool_loop_depth.saturating_add(1);

            let (lat, lon) = universal_canvas.ground_origin_lat_lon;
            let site =
                compute_site_environmental_coupling(lat, lon, &universal_canvas.earth_world);
            let mut summaries = Vec::with_capacity(tool_calls.len());
            let mut tool_results_json = Vec::with_capacity(tool_calls.len());
            let mut refresh_eigenflow_after_batch = false;

            // Wrap all mutations in one turn into a single atomic Undo checkpoint.
            let pre_turn_undo_len = build_view.bim_bus.undo_stack.len();
            let pre_turn_snapshot = build_view.bim_bus.project.clone();
            let mut any_turn_bim_mutation = false;
            let mut any_tool_failed = false;

            for call in &tool_calls {
                let outcome = crate::core::agent_tools::execute_headless_tool_with_city(
                    call,
                    &mut build_view.bim_bus,
                    &site,
                    (lat, lon),
                    self.active_story_idx,
                    universal_canvas.section_box.enabled,
                    Some(&universal_canvas.city_scene),
                    universal_canvas.active_site_tin.as_ref(),
                    universal_canvas.sea_level_m,
                );
                any_turn_bim_mutation |= outcome.mutated_bim;
                if !outcome.ok {
                    any_tool_failed = true;
                }
                if let Some(tl) = self.eigenthink_tool_timeline.as_mut() {
                    tl.record_tool_step(
                        hop_depth,
                        &call.name,
                        &call.args,
                        outcome.ok,
                        &outcome.summary,
                        outcome.mutated_bim,
                    );
                }
                self.apply_agent_tool_outcome(
                    &outcome,
                    universal_canvas,
                    build_view,
                    &mut out,
                    &mut refresh_eigenflow_after_batch,
                );
                self.push_trace(
                    format!("WebLLM Tool {} -> {}", call.name, outcome.summary),
                    outcome.ok,
                );
                summaries.push(format!("• `{}`: {}", call.name, outcome.summary));
                let mut row = serde_json::json!({
                    "name": outcome.name,
                    "ok": outcome.ok,
                    "summary": outcome.summary,
                    "result": outcome.result_json
                });
                if !outcome.ok {
                    row["expected_schema"] =
                        crate::core::agent_tools::tool_schema_for_names(&[&call.name]);
                }
                tool_results_json.push(row);
            }
            if any_turn_bim_mutation {
                build_view.bim_bus.undo_stack.truncate(pre_turn_undo_len);
                build_view.bim_bus.undo_stack.push(pre_turn_snapshot);
                build_view.bim_bus.redo_stack.clear();
            }
            if refresh_eigenflow_after_batch {
                let rep = universal_canvas.run_eigenflow_studio(&build_view.bim_bus.project);
                universal_canvas.eigenflow_active_cascade_wave =
                    rep.cascade.waves.len().saturating_sub(1);
            }

            let bbs = build_view.bim_bus.project.compute_rebar_bbs_report();
            if let Some(tl) = self.eigenthink_tool_timeline.as_mut() {
                tl.last_model_elements = Some(build_view.bim_bus.project.element_count());
                tl.last_rebar_kg = Some(format!("{:.1} kg", bbs.total_weight_kg));
            }

            let sig = Self::build_webllm_tool_signature(&tool_calls);
            let is_duplicate_call =
                self.webllm_last_tool_signature.as_deref() == Some(sig.as_str());
            self.webllm_last_tool_signature = Some(sig);

            if self.webllm_tool_loop_depth < Self::WEBLLM_MAX_TOOL_LOOP_DEPTH {
                self.webllm_tool_loop_messages.push(serde_json::json!({
                    "role": "assistant",
                    "content": reply.text.clone()
                }));
                let obs_payload = serde_json::json!({
                    "deterministic_tool_results": tool_results_json,
                    "model_health_snapshot": {
                        "elements": build_view.bim_bus.project.element_count(),
                        "rebars": build_view.bim_bus.project.rebars.len(),
                        "total_rebar_kg": (bbs.total_weight_kg * 10.0).round() / 10.0,
                        "congested_members": bbs.congested_members,
                        "any_tool_failed": any_tool_failed,
                        "duplicate_tool_signature": is_duplicate_call,
                    },
                    "goal_check_prompt": if is_duplicate_call {
                        "Identical tool signature repeated cleanly — synthesize your final grounded civil & structural engineering answer now without calling the same tool unchanged."
                    } else if any_tool_failed {
                        "One or more tools returned an error (`expected_schema` provided). Correct your arguments or choose another tool cleanly if needed; otherwise synthesize what is verified."
                    } else {
                        "Evaluate whether the user's architectural & structural objectives are fully satisfied. Continue calling inspection, compositional (`batch_bim_commands`/`run_what_if_branch`), or analysis tools if refinements/audits remain; once verified, respond directly with your engineering synthesis."
                    }
                });
                self.webllm_tool_loop_messages.push(serde_json::json!({
                    "role": "user",
                    "content": obs_payload.to_string()
                }));
                Self::compact_webllm_tool_loop_messages(&mut self.webllm_tool_loop_messages, 2);
                self.webllm_tool_loop_depth += 1;
                let model_id = if reply.model.trim().is_empty() {
                    self.webllm_model_id.clone()
                } else {
                    reply.model.clone()
                };
                if let Ok(next_id) = crate::core::web_bridge::webllm_send_messages(
                    &model_id,
                    &self.webllm_tool_loop_system_prompt,
                    &self.webllm_tool_loop_messages,
                ) {
                    self.webllm_inflight_req_id = Some(next_id);
                    if let Some(tl) = self.eigenthink_tool_timeline.as_mut() {
                        tl.status = EigenThinkTimelineRunStatus::Thinking;
                    }
                    self.sessions_dirty = true;
                    return out;
                }
            }

            if let Some(tl) = self.eigenthink_tool_timeline.as_mut() {
                tl.status = EigenThinkTimelineRunStatus::Completed;
            }
            let msg_idx = ai_assistant.chat_history.len();
            let mut msg_lines = vec![format!(
                "[{} • Deterministic Tools ({})]:",
                reply.model,
                tool_calls.len()
            )];
            if !prose.is_empty() {
                msg_lines.push(prose);
            }
            msg_lines.extend(summaries);
            ai_assistant.chat_history.push(crate::models::ChatMessage {
                is_user: false,
                message: msg_lines.join("\n"),
                time: crate::core::web_bridge::unix_timestamp_label(),
            });
            self.turn_metadata.push(AntigravityTurnMeta {
                msg_index: msg_idx,
                mode_label: self.agent_mode.label().to_string(),
                model_label: self.active_model_display_label(),
                context_chips: Vec::new(),
                trace_steps: vec![format!("WebLLM ({}) verified {} tool(s)", reply.model, tool_calls.len())],
            });
            self.sessions_dirty = true;
            return out;
        }

        let clean_display = if prose.is_empty() {
            crate::core::web_bridge::strip_qwen_think_blocks(&reply.text).0
        } else {
            prose
        };
        let mut trace_steps = Vec::new();
        if let Some(tl) = self.eigenthink_tool_timeline.as_mut() {
            tl.status = EigenThinkTimelineRunStatus::Completed;
            for step in tl.steps.iter().take(6) {
                let prefix = match step.status {
                    EigenThinkToolStepStatus::Succeeded => "✓",
                    EigenThinkToolStepStatus::Failed => "✗",
                    EigenThinkToolStepStatus::SelfRepaired => "↻",
                    EigenThinkToolStepStatus::Running => "•",
                };
                trace_steps.push(format!("{prefix} {}", step.tool_name));
            }
        }
        trace_steps.push("EigenThink replied".to_string());
        let msg_idx = ai_assistant.chat_history.len();
        ai_assistant.chat_history.push(crate::models::ChatMessage {
            is_user: false,
            message: format!("[{}]:\n{}", reply.model, clean_display),
            time: crate::core::web_bridge::unix_timestamp_label(),
        });
        self.turn_metadata.push(AntigravityTurnMeta {
            msg_index: msg_idx,
            mode_label: self.agent_mode.label().to_string(),
            model_label: self.active_model_display_label(),
            context_chips: Vec::new(),
            trace_steps,
        });
        self.push_trace(format!("WebLLM {} ready", reply.model), true);
        self.sessions_dirty = true;
        out
    }

    /// Formats all attached context pills into prompt metadata, trace step labels, and UI chip strings.
    pub fn build_enriched_context_payload(
        &self,
        project: &BimProject,
        members: &[StructuralMember],
        universal_canvas: &UniversalCanvasState,
    ) -> (Vec<String>, Vec<String>, String) {
        let mut chip_labels = Vec::new();
        let mut step_traces = Vec::new();
        let mut sections = Vec::new();

        for att in &self.attached_contexts {
            chip_labels.push(att.chip_label(project, self.selected_target));
            match att {
                AiContextAttachment::SelectedElement => {
                    if let Some(summary) =
                        self.format_selected_context_summary(project, members, universal_canvas)
                    {
                        step_traces.push("Read @Selected Element".to_string());
                        sections.push(format!("[Selected Element]: {summary}"));
                    }
                }
                AiContextAttachment::EarthSite => {
                    let (lat, lon) = match self.selected_target {
                        Some(SmartSelectionTarget::EarthSite { lat, lon }) => (lat, lon),
                        _ => universal_canvas.world_map.center_lat_lon,
                    };
                    let site = compute_site_environmental_coupling(
                        lat,
                        lon,
                        &universal_canvas.earth_world,
                    );
                    step_traces.push("Sampled Earth Site & Hazards".to_string());
                    sections.push(format!(
                        "[Earth Site ({lat:.3}°, {lon:.3}°) @ zoom {:.1}]: Elev {:.0}m, PGA Ss={:.2}g, Wind {:.0}m/s, Temp {:+.1}°C, CO2 {:.0} ppm",
                        universal_canvas.world_map.zoom_level,
                        site.elevation_m,
                        site.seismic_pga_ss_g,
                        site.design_wind_ms,
                        universal_canvas.earth_world.vitals.temp_anomaly_c,
                        universal_canvas.earth_world.vitals.co2_ppm,
                    ));
                }
                AiContextAttachment::WorldPortfolio => {
                    let sum = universal_canvas.world_index.portfolio_summary();
                    let reg_str = sum
                        .top_regions
                        .iter()
                        .map(|(r, c)| format!("{r} ({c})"))
                        .collect::<Vec<_>>()
                        .join(", ");
                    let crit_str = sum
                        .top_critical
                        .iter()
                        .map(|b| {
                            format!(
                                "{} @ ({:.3}°,{:.3}°) DCR={:.0}% EigenGate={:.2}",
                                b.name,
                                b.lat,
                                b.lon,
                                b.max_dcr * 100.0,
                                b.min_eigengate
                            )
                        })
                        .collect::<Vec<_>>()
                        .join("; ");
                    step_traces.push("Audited Global World Portfolio".to_string());
                    sections.push(format!(
                        "[Planetary World Portfolio]: Total={}, GPS-Verified={}, City-Hint={}, User-Pinned={}, Unlocated Staging={}, Critical Risk={}. Regions: [{}]. Top Critical: [{}]",
                        sum.total_buildings,
                        sum.gps_verified_count,
                        sum.city_hint_count,
                        sum.user_pinned_count,
                        sum.unlocated_count,
                        sum.critical_count,
                        reg_str,
                        crit_str
                    ));
                }
                AiContextAttachment::BimGeometry => {
                    step_traces.push("Scanned BIM Model Topology".to_string());
                    sections.push(format!(
                        "[BIM Topology '{}']: {} Columns, {} Beams/Runs, {} Walls, {} Slabs, {} Footings, {} Levels. Sample/Top Elements: {}",
                        project.project_name,
                        project.columns.len(),
                        project.runs.len(),
                        project.walls.len(),
                        project.slabs.len(),
                        project.footings.len(),
                        project.levels.len(),
                        Self::format_critical_bim_context(project, members),
                    ));
                }
                AiContextAttachment::FemRedundancy => {
                    let crit = members.iter().filter(|m| m.is_critical || m.eigengate < 0.70).count();
                    let min_eigengate = members
                        .iter()
                        .map(|m| m.eigengate)
                        .fold(1.0_f64, f64::min);
                    let max_dcr = members
                        .iter()
                        .map(|m| m.utilization * 100.0)
                        .fold(0.0_f64, f64::max);
                    let fc = &universal_canvas.earth_fem_cache;
                    let modal_tag = fc
                        .modal_modes
                        .first()
                        .map(|m| format!("T1={:.2}s ({:.2}Hz)", m.period_s, m.frequency_hz))
                        .unwrap_or_else(|| "T1=n/a".to_string());
                    let n1_tag = fc
                        .n1_simulation
                        .as_ref()
                        .map(|s| {
                            format!(
                                " | Active N-1 Removed '{}': {}, Post Max DCR={:.0}%, Post Δ={:.1}mm, Res EigenGate={:.2}",
                                s.removed_name,
                                if s.report.is_kinematic_mechanism { "MECHANISM" } else { "Stable" },
                                s.report.post_max_dcr * 100.0,
                                s.report.post_max_disp_mm,
                                s.report.residual_eigengate
                            )
                        })
                        .unwrap_or_default();
                    step_traces.push("Inspected FEM & EigenGate 6-DOF + Modal Redundancy".to_string());
                    sections.push(format!(
                        "[FEM & EigenGate 6-DOF Matrix]: {} members, Max DCR={:.1}%, Min EigenGate={:.3}, Critical (<0.70)={crit}, Δmax={:.1}mm, Drift={:.2}%, V_seismic={:.0}kN, {modal_tag}{n1_tag}. Bottlenecks: {}",
                        members.len(),
                        max_dcr,
                        min_eigengate,
                        fc.max_disp_mm,
                        fc.max_story_drift_ratio * 100.0,
                        fc.seismic_base_shear_kn,
                        Self::format_critical_bim_context(project, members),
                    ));
                }
                AiContextAttachment::ScheduleAndCost => {
                    let total_vol_m3: f64 = project
                        .columns
                        .iter()
                        .map(|c| (c.width_mm / 1000.0) * (c.depth_mm / 1000.0) * 3.5)
                        .sum::<f64>()
                        + project
                            .runs
                            .iter()
                            .map(|r| {
                                (r.width_mm / 1000.0)
                                    * (r.depth_mm / 1000.0)
                                    * (r.length_mm(0.0) / 1000.0)
                            })
                            .sum::<f64>();
                    let est_idr_m = total_vol_m3 * 3.85 + 240.0;
                    step_traces.push("Compiled 4D/5D QTO Metrics".to_string());
                    sections.push(format!(
                        "[4D/5D Summary]: Structural concrete volume ≈ {:.1} m³, Indicative RC budget ≈ Rp {:.1}M IDR",
                        total_vol_m3, est_idr_m
                    ));
                }
                AiContextAttachment::VaultWorkspace => {
                    let status = crate::core::InternalVault::connection_status();
                    let projs = crate::core::InternalVault::list_personal_vault_projects();
                    step_traces.push(format!("Read Vault '{}'", status.vault_name));
                    sections.push(format!(
                        "[Connected Vault '{}']: backend={:?}, projects={}, location={}",
                        status.vault_name, status.backend, projs.len(), status.location_label
                    ));
                }
                AiContextAttachment::VaultFile {
                    name,
                    rel_path,
                    size_bytes,
                    ..
                } => {
                    let snippet =
                        crate::core::InternalVault::read_vault_context_snippet(rel_path, 900)
                            .unwrap_or_default();
                    step_traces.push(format!("Read Vault file '{name}'"));
                    sections.push(format!(
                        "[Vault File '{rel_path}' ({size_bytes} B)]:\n{snippet}"
                    ));
                }
                AiContextAttachment::LocalFile {
                    filename,
                    size_bytes,
                    snippet,
                } => {
                    step_traces.push(format!("Read local file '{filename}'"));
                    sections.push(format!(
                        "[Attached File '{filename}' ({size_bytes} B)]:\n{snippet}"
                    ));
                }
                AiContextAttachment::ReferenceImage {
                    filename,
                    width_px,
                    height_px,
                    visual_brief,
                    ..
                } => {
                    let (lat, lon) = match self.selected_target {
                        Some(SmartSelectionTarget::EarthSite { lat, lon }) => (lat, lon),
                        _ => universal_canvas.ground_origin_lat_lon,
                    };
                    step_traces.push(format!("Analyzed reference photo '{filename}'"));
                    sections.push(format!(
                        "[Reference Building Photo '{filename}' ({width_px}x{height_px} px)]: {visual_brief}. Pointed Earth Coordinates: (lat={lat:.5}, lon={lon:.5}). If requested to draw/model/reconstruct it, invoke `create_building` (with `target_lat`: {lat:.5}, `target_lon`: {lon:.5}) and refine with `draw_bim_element`."
                    ));
                }
            }
        }

        (chip_labels, step_traces, sections.join("\n"))
    }


    /// Update `v0.9.1` (`9/10`): Builds the unified Gemini Copilot system prompt,
    /// dynamically enumerating all 29 registered native function tools (including detailed building synthesis,
    /// modification, and closed-loop 4-pillar `run_eigen_fusion_loop`) alongside live telemetry.
    pub fn build_gemini_copilot_system_prompt(
        &self,
        universal_canvas: &UniversalCanvasState,
        project: &BimProject,
        members: &[StructuralMember],
    ) -> String {
        let (lat, lon) = universal_canvas.ground_origin_lat_lon;
        let site = compute_site_environmental_coupling(lat, lon, &universal_canvas.earth_world);
        let crit_ctx = Self::format_critical_bim_context(project, members);
        let tool_list = crate::core::agent_tools::registered_tool_names().join(", ");

        let sec_box = if universal_canvas.section_box.enabled {
            if universal_canvas.section_box.level_cut_mode {
                format!(
                    "LEVEL_CUT z<={:.2}m (Story {})",
                    universal_canvas.section_box.max_enu_m[2], self.active_story_idx
                )
            } else {
                format!(
                    "ON [{:.1}..{:.1}, {:.1}..{:.1}, {:.1}..{:.1}]m",
                    universal_canvas.section_box.min_enu_m[0],
                    universal_canvas.section_box.max_enu_m[0],
                    universal_canvas.section_box.min_enu_m[1],
                    universal_canvas.section_box.max_enu_m[1],
                    universal_canvas.section_box.min_enu_m[2],
                    universal_canvas.section_box.max_enu_m[2],
                )
            }
        } else {
            "OFF".to_string()
        };

        let mep_ctx = universal_canvas
            .last_mep_report
            .as_ref()
            .map(|r| {
                format!(
                    " | MEP: {:.1} TR HVAC, {:.1} kVA, NFPA={} heads, codes={}",
                    r.cooling_tr,
                    r.elec_demand_kva,
                    r.fire.total_sprinkler_heads,
                    if r.all_codes_compliant { "PASS" } else { "REVIEW" }
                )
            })
            .unwrap_or_default();
        let clash_ctx = universal_canvas
            .last_clash_report
            .as_ref()
            .map(|r| {
                format!(
                    " | Clash BCF: {} hard, {} warn, rec_plenum={:.2}m",
                    r.hard_clashes, r.clearance_warnings, r.recommended_plenum_drop_m
                )
            })
            .unwrap_or_default();
        let util_ctx = universal_canvas
            .last_urban_utilities_report
            .as_ref()
            .map(|r| {
                format!(
                    " | Urban Utilities: Water={:.0}%, Sewer={:.0}%, Power={:.0}%",
                    r.balance.water_utilization_pct,
                    r.balance.sewer_utilization_pct,
                    r.balance.power_utilization_pct,
                )
            })
            .unwrap_or_default();
        let int_ctx = universal_canvas
            .last_intersection_report
            .as_ref()
            .map(|r| {
                format!(
                    " | Road Junctions: {} ({} roundabout, worst {})",
                    r.total_intersections,
                    r.roundabout_count,
                    r.worst_los.short_label(),
                )
            })
            .unwrap_or_default();
        let promo_ctx = universal_canvas
            .last_promotion_summary
            .as_ref()
            .map(|p| format!(" | Promoted Parcel: {} ({}F)", p.building_name, p.floors))
            .unwrap_or_default();
        let vg_hidden = universal_canvas.visibility_graphics.bim.hidden_labels();
        let vg_locked = universal_canvas.visibility_graphics.bim.locked_labels();
        let vg_ctx = format!(
            " | VG: hidden=[{}], locked=[{}]",
            if vg_hidden.is_empty() {
                "none".to_string()
            } else {
                vg_hidden.join(",")
            },
            if vg_locked.is_empty() {
                "none".to_string()
            } else {
                vg_locked.join(",")
            },
        );
        let active_cad_name = universal_canvas
            .visibility_graphics
            .active_cad_layer()
            .map(|l| format!("{} (vis={}, locked={})", l.name, l.visible, l.locked))
            .unwrap_or_else(|| universal_canvas.visibility_graphics.active_cad_layer_id.clone());
        let cad_ctx = format!(
            " | ActiveCADLayer={}, TotalCADLayers={}, ByLayer={}",
            active_cad_name,
            universal_canvas.visibility_graphics.cad_layers.len(),
            universal_canvas.visibility_graphics.color_by_layer,
        );
        let cascade_ctx = universal_canvas
            .last_eigenflow_report
            .as_ref()
            .map(|r| {
                format!(
                    " | EigenFlow Cascade: {}, waves={}, failed={}/{}, DIF={:.2}x",
                    r.cascade.verdict.label(),
                    r.cascade.waves.len(),
                    r.cascade.total_failed_elements,
                    r.cascade.total_elements,
                    r.cascade.ufc_dynamic_increase_factor
                )
            })
            .unwrap_or_default();
        let sens_ctx = universal_canvas
            .last_eigengate_sensitivity
            .as_ref()
            .and_then(|s| s.candidates.first().map(|c| (s, c)))
            .map(|(s, c)| {
                format!(
                    " | EigenGate Sensitivity: N-2 Mech={}, Top={} #{} ({:.1} ARI/t)",
                    s.n2_coupled_mechanism_pairs,
                    c.strategy.label(),
                    c.member_id,
                    c.efficiency_ari_per_ton
                )
            })
            .unwrap_or_default();

        let fusion_ctx = universal_canvas
            .last_eigen_fusion_report
            .as_ref()
            .map(|f| {
                format!(
                    " | Eigen-Fusion: {} -> {}, converged={}, savings={:.1}%",
                    f.initial_gate_decision.short_code(),
                    f.final_gate_decision.short_code(),
                    f.converged,
                    f.compute_savings_pct
                )
            })
            .unwrap_or_default();

        format!(
            "You are EigenAI inside EigenGraph (Geospatial Earth + OpenBIM/6-DOF FEM + MEP/BCF/Urban Infra platform). \
             Respond concisely in professional civil & structural engineering English. \
             Prefer calling the registered engineering function tools ({tool_list}) to inspect deterministic physics and verify modifications rather than guessing numbers. \
             Current Earth Site: ({lat:.3} deg, {lon:.3} deg), Elevation={:.1}m, Seismic Ss={:.2}g, Wind={:.1}m/s, SectionBox={sec_box}. \
             Active BIM '{}': elements={}, Slabs={}, FEM members={}. Top members: {crit_ctx}{mep_ctx}{clash_ctx}{util_ctx}{int_ctx}{promo_ctx}{vg_ctx}{cad_ctx}{cascade_ctx}{sens_ctx}{fusion_ctx}. \
             City Scene: {} roads, {} zones. Pure-Vector Sheets available: S-000, S-100..S-121; IFCX-native 2D drafting & VG-filtered IFCX exports supported via tools. \
             For legacy studio sheets not covered by function declarations, you may append bracket directives such as \
             [[OPEN_SHEET:Analysis|Scheduling|Budgeting|Sustainability|Safety|Report]].",
            site.elevation_m,
            site.seismic_pga_ss_g,
            site.design_wind_ms,
            project.project_name,
            project.element_count(),
            project.slabs.len(),
            members.len(),
            universal_canvas.city_scene.roads.len(),
            universal_canvas.city_scene.zones.len(),
        )
    }

    /// Maximum multi-step Goal-Driven loop turns for EigenThink WebGPU 9B orchestrator.
    pub const WEBLLM_MAX_TOOL_LOOP_DEPTH: u8 = 8;

    /// Computes a canonical signature of a WebLLM tool-call batch for duplicate-loop detection.
    pub fn build_webllm_tool_signature(
        calls: &[crate::core::agent_tools::GeminiToolCall],
    ) -> String {
        calls
            .iter()
            .map(|c| format!("{}::{}", c.name.trim(), c.args))
            .collect::<Vec<_>>()
            .join("|")
    }

    /// Compacts older `"deterministic_tool_results"` observation messages beyond the newest
    /// `keep_recent_obs` turns into 1-line summaries to keep WebGPU KV-cache VRAM lean.
    pub fn compact_webllm_tool_loop_messages(
        messages: &mut Vec<serde_json::Value>,
        keep_recent_obs: usize,
    ) {
        let obs_indices: Vec<usize> = messages
            .iter()
            .enumerate()
            .filter_map(|(idx, msg)| {
                let role_ok = msg.get("role").and_then(|v| v.as_str()) == Some("user");
                let content_str = msg.get("content").and_then(|v| v.as_str()).unwrap_or("");
                if role_ok && content_str.contains("\"deterministic_tool_results\"") {
                    Some(idx)
                } else {
                    None
                }
            })
            .collect();
        if obs_indices.len() <= keep_recent_obs {
            return;
        }
        let compact_upto = obs_indices.len() - keep_recent_obs;
        for &idx in &obs_indices[..compact_upto] {
            let summary_line = messages
                .get(idx)
                .and_then(|m| m.get("content"))
                .and_then(|v| v.as_str())
                .and_then(|raw| serde_json::from_str::<serde_json::Value>(raw).ok())
                .and_then(|v| {
                    v.get("deterministic_tool_results")
                        .and_then(|arr| arr.as_array())
                        .map(|arr| {
                            arr.iter()
                                .filter_map(|item| {
                                    let n = item.get("name").and_then(|s| s.as_str())?;
                                    let s = item.get("summary").and_then(|s| s.as_str()).unwrap_or("");
                                    Some(format!("{n}: {s}"))
                                })
                                .collect::<Vec<_>>()
                                .join(" | ")
                        })
                })
                .unwrap_or_else(|| "Previous tool results compacted".to_string());
            messages[idx]["content"] = serde_json::Value::String(format!(
                "[Compacted Tool Obs]: {summary_line}"
            ));
        }
    }

    /// Builds a Goal-Driven JSON-tool & open-reasoning system prompt tailored for EigenThink (Qwen 3.5 4B).
    pub fn build_webllm_geobim_system_prompt(
        &self,
        universal_canvas: &UniversalCanvasState,
        project: &BimProject,
        members: &[StructuralMember],
    ) -> String {
        let (lat, lon) = universal_canvas.ground_origin_lat_lon;
        let site = compute_site_environmental_coupling(lat, lon, &universal_canvas.earth_world);
        let crit_ctx = Self::format_critical_bim_context(project, members);
        let tool_list = crate::core::agent_tools::registered_tool_names().join(", ");
        let tool_guidance = if self.webllm_json_tools_enabled {
            format!(
                "Operating Modes (choose naturally per user request — never restrict yourself unnecessarily):\n\
                 1) Free-Form Conceptual Reasoning: For architectural theory, SNI 2847 / SNI 1726 / AISC 360 questions, or design trade-offs with no model mutation needed, answer directly in rich engineering prose WITHOUT forcing any <tool_call>.\n\
                 2) Exploratory & Goal-Driven Multi-Step Loop (Plan -> Act -> Audit -> Refine): You may call multiple read/modify/audit tools sequentially across up to {} steps until objectives are verified.\n\
                 3) Compositional Primitives & Sandbox: Use `batch_bim_commands` for bespoke atomic 3D structures in one undoable transaction, and `run_what_if_branch` to test structural alternatives safely before committing.\n\
                 Never guess FEM DCR/ARI numbers or geometry coordinates — use deterministic Rust tools via:\n\
                 <tool_call>{{\"name\":\"TOOL_NAME\",\"arguments\":{{}}}}</tool_call>\n\
                 Keep tool names & JSON arguments strictly in English schema. Coordinate inputs use meters (`[x, y]`).\n\
                 Key Examples:\n\
                 • Create 3-story 3x2 office / \"buat gedung kantor 3 lantai 3x2 bentang 6m\": <tool_call>{{\"name\":\"create_building\",\"arguments\":{{\"typology\":\"office\",\"bays_x\":3,\"bays_y\":2,\"span_x_m\":6.0,\"span_y_m\":5.5,\"stories\":3}}}}</tool_call>\n\
                 • Create LOD 350+ detailed house/villa: <tool_call>{{\"name\":\"design_detailed_building\",\"arguments\":{{\"typology\":\"residential\",\"plan_shape\":\"l_shape\",\"stories\":2,\"roof_slope_deg\":14,\"windows_per_bay\":2,\"include_interior_rooms\":true,\"include_balcony_canopy\":true,\"include_rebar_3d\":true}}}}</tool_call>\n\
                 • Bespoke atomic sequence (`batch_bim_commands`): <tool_call>{{\"name\":\"batch_bim_commands\",\"arguments\":{{\"label\":\"Custom bay\",\"operations\":[{{\"tool\":\"draw_bim_element\",\"arguments\":{{\"kind\":\"wall\",\"start_m\":[0,0],\"end_m\":[6,0]}}}},{{\"tool\":\"run_structural_audit\",\"arguments\":{{}}}}]}}}}</tool_call>\n\
                 • Safe What-If branch test (`run_what_if_branch`): <tool_call>{{\"name\":\"run_what_if_branch\",\"arguments\":{{\"label\":\"Upsize Col 1\",\"commit_if_improved\":true,\"operations\":[{{\"tool\":\"resize_column\",\"arguments\":{{\"column_id\":1,\"width_mm\":550,\"depth_mm\":550}}}}]}}}}</tool_call>\n\
                 • Full 4-stage pipeline / \"desain ruko 4 lantai tahan gempa di Surabaya lengkap dengan laporan\": <tool_call>{{\"name\":\"run_autonomous_engineering_pipeline\",\"arguments\":{{\"prompt\":\"Desain ruko 4 lantai tahan gempa di Surabaya\",\"location_query\":\"Surabaya\",\"typology\":\"commercial\",\"stories\":4,\"auto_converge_fusion\":true,\"generate_dossier\":true}}}}</tool_call>\n\
                 • Audit & inspect: <tool_call>{{\"name\":\"inspect_model\",\"arguments\":{{\"include_elements\":true}}}}</tool_call>, <tool_call>{{\"name\":\"run_structural_audit\",\"arguments\":{{}}}}</tool_call>, <tool_call>{{\"name\":\"query_ifcx_graph\",\"arguments\":{{\"expression\":\"class:IfcColumn\"}}}}</tool_call>.\n\
                 • Force diagrams & Sheet S-121: <tool_call>{{\"name\":\"query_force_diagrams\",\"arguments\":{{\"combination\":\"1.2d+1.6l\",\"diagram_kind\":\"bmd\",\"export_sheet_s121\":true}}}}</tool_call>.\n\
                 • Pin 3D measurement & IFCX export: <tool_call>{{\"name\":\"manage_3d_measurements\",\"arguments\":{{\"action\":\"pin_distance\",\"points_enu_m\":[[0,0,0],[3,4,0]],\"note\":\"Grid Span\"}}}}</tool_call>.\n\
                 • Story drift, irregularity, slab punching & Sheet S-122: <tool_call>{{\"name\":\"query_story_drift_irregularity\",\"arguments\":{{\"risk_category\":\"cat2\",\"include_slab_audit\":true,\"export_sheet_s122\":true}}}}</tool_call>.\n\
                 • Custom loads, parametric grids, bracing & BCF pins: <tool_call>{{\"name\":\"manage_loads_and_grids\",\"arguments\":{{\"action\":\"add_grid_x\",\"coord_m\":12.0,\"grid_label\":\"4\"}}}}</tool_call>.\n\
                 • Sun lighting, timelapse, edge outlines & camera tour: <tool_call>{{\"name\":\"control_camera_and_sun\",\"arguments\":{{\"sun_preset\":\"dusk\",\"edge_outline_strength\":0.6,\"timelapse\":true}}}}</tool_call>.\n\
                 • Real Earth tiles, DEM contours & slope map: <tool_call>{{\"name\":\"control_real_earth\",\"arguments\":{{\"basemap\":\"hybrid\",\"contours_enabled\":true,\"slope_hazard_enabled\":true}}}}</tool_call>.\n\
                 • Site parcel & aligned BIM framing: <tool_call>{{\"name\":\"manage_site_parcel_and_frame\",\"arguments\":{{\"name\":\"Main Lot\",\"width_m\":24,\"depth_m\":18,\"stories\":5,\"system\":\"dual\",\"basement_levels\":1}}}}</tool_call>.\n\
                 • Interactive 2D Ortho sheet & SVG: <tool_call>{{\"name\":\"control_ortho_2d_view\",\"arguments\":{{\"mode\":\"plan\",\"show_dcr_colors\":true,\"show_auto_dimensions\":true,\"export_svg\":true}}}}</tool_call>.\n\
                 • 11-step site-to-code audit & Auto-Size: <tool_call>{{\"name\":\"run_site_code_audit\",\"arguments\":{{\"design_code\":\"sni\",\"auto_size_to_pass\":true,\"open_calc_trace\":true,\"export_sheet_s123\":true}}}}</tool_call>.\n\
                 • Export S-123 / binder / CSV / JSON / sheet pack / BCF XML: <tool_call>{{\"name\":\"export_site_deliverables\",\"arguments\":{{\"kind\":\"audit_csv\"}}}}</tool_call>.\n\
                 • Pareto value-engineering (Min Cost / Min Carbon / Max Margin): <tool_call>{{\"name\":\"run_pareto_value_engineering\",\"arguments\":{{\"design_code\":\"eurocode\",\"apply_variant\":\"recommended\",\"open_calc_trace\":true}}}}</tool_call>.\n\
                 • Collaborative IFCX & BCF 2.1 handover: <tool_call>{{\"name\":\"manage_ifcx_collab_and_bcf\",\"arguments\":{{\"action\":\"create_pin\",\"title\":\"Column rebar check\",\"discipline\":\"STRUCT\",\"severity\":\"warning\"}}}}</tool_call>.\n\
                 • D8 surface drainage & runoff: <tool_call>{{\"name\":\"run_site_drainage_analysis\",\"arguments\":{{\"rainfall_mm_hr\":120,\"runoff_coeff_c\":0.65,\"show_overlay\":true}}}}</tool_call>.\n\
                 • Site boreholes & 3D ViewCube: <tool_call>{{\"name\":\"manage_site_boreholes_and_viewcube\",\"arguments\":{{\"borehole_action\":\"grid\",\"viewcube_preset\":\"iso_ne\"}}}}</tool_call>.\n\
                 Registered tools: {tool_list}.",
                Self::WEBLLM_MAX_TOOL_LOOP_DEPTH
            )
        } else {
            "Answer thoroughly using the provided IFCX/GeoBIM context telemetry.".to_string()
        };

        format!(
            "You are EigenThink (Qwen 3.5 4B), EigenGraph's on-device WebGPU civil & structural engineering AI (100% IFCX-first OpenBIM + 6-DOF FEM + EigenGate/EigenFlow + Planetary Earth). \
             Reply clearly in the user's language (English or Indonesian). \
             Earth Site: ({lat:.3} deg, {lon:.3} deg), Elev={:.1}m, Seismic Ss={:.2}g, Wind={:.1}m/s. \
             BIM '{}': elements={}, Slabs={}, FEM members={}, City Scene: {} roads, {} zones. \
             Key Telemetry: {crit_ctx}. Mode={}. {tool_guidance}",
            site.elevation_m,
            site.seismic_pga_ss_g,
            site.design_wind_ms,
            project.project_name,
            project.element_count(),
            project.slabs.len(),
            members.len(),
            universal_canvas.city_scene.roads.len(),
            universal_canvas.city_scene.zones.len(),
            self.agent_mode.label(),
        )
    }
}
