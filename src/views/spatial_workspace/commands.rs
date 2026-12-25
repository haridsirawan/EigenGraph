//! Planning proposals, Gemini reply polling, context payload builder, and `/` command executor.

use super::*;

use crate::core::{
    compute_site_environmental_coupling, BimCommand, BimElementKind, BimProject,
};
use crate::models::{DatabaseComponent, NavigationPillar, ProjectItem, StructuralMember};
use crate::views::build::{Ground3DAuthorTool, Render3DMode};
use crate::views::universal_canvas::UniversalCanvasTool;
use crate::views::{AiAssistantView, BuildView, UniversalCanvasState};

impl SpatialWorkspaceState {
    /// Queues an interactive proposal review card in `Planning` mode before applying model changes.
    pub fn queue_planning_proposal(
        &mut self,
        title: impl Into<String>,
        rationale: impl Into<String>,
        action_preview: impl Into<String>,
        actions: Vec<PlannedProposalAction>,
    ) -> u64 {
        let id = self.next_proposal_id;
        self.next_proposal_id += 1;
        self.pending_proposals.push(PlannedAgentProposal {
            id,
            title: title.into(),
            rationale: rationale.into(),
            action_preview: action_preview.into(),
            actions,
            status: ProposalStatus::Pending,
        });
        if self.pending_proposals.len() > 8 {
            let excess = self.pending_proposals.len() - 8;
            self.pending_proposals.drain(0..excess);
        }
        self.command_bar_expanded = true;
        id
    }

    /// Commits a list of planned structural/Earth actions via transactional `BimCommandBus` / canvas state.
    pub fn apply_proposal_actions(
        &mut self,
        planned: &[PlannedProposalAction],
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
        ai_assistant: &mut AiAssistantView,
    ) -> SpatialHudActions {
        let mut out = SpatialHudActions::default();
        for item in planned {
            match item {
                PlannedProposalAction::ExecuteBimNl(cmd) => {
                    if let Ok(msg) = build_view.bim_bus.execute_natural_language(cmd) {
                        self.active_canvas_mode = SpatialCanvasMode::EarthGlobe;
                        universal_canvas.globe_mode = true;
                        universal_canvas.ground_origin_anchored = true;
                        out.sync_fem_and_earth = true;
                        out.fit_camera = true;
                        self.push_trace(msg.clone(), true);
                        ai_assistant.chat_history.push(crate::models::ChatMessage {
                            is_user: false,
                            message: format!("[Applied BIM Proposal]: {msg}"),
                            time: crate::core::web_bridge::unix_timestamp_label(),
                        });
                    }
                }
                PlannedProposalAction::AutoRepair => {
                    out.run_auto_repair = true;
                    self.push_trace("Queued Structural Auto-Repair", true);
                }
                PlannedProposalAction::FlyEarth {
                    lat,
                    lon,
                    zoom,
                    label,
                } => {
                    self.active_canvas_mode = SpatialCanvasMode::EarthGlobe;
                    universal_canvas.globe_mode = true;
                    universal_canvas
                        .earth_world
                        .start_fly_to(&universal_canvas.world_map, *lat, *lon, *zoom as f32, label);
                    universal_canvas.ground_origin_lat_lon = (*lat, *lon);
                    universal_canvas.ground_origin_anchored = true;
                    self.selected_target = Some(SmartSelectionTarget::EarthSite {
                        lat: *lat,
                        lon: *lon,
                    });
                    self.push_trace(format!("Earth Fly-To -> {label}"), true);
                }
                PlannedProposalAction::AnchorSite { lat, lon } => {
                    out.anchor_and_build_site = Some((*lat, *lon));
                    self.push_trace(format!("Anchored BIM Site @ {lat:.3}°, {lon:.3}°"), true);
                }
                PlannedProposalAction::ApplyEigenGateLens => {
                    self.active_canvas_mode = SpatialCanvasMode::EarthGlobe;
                    universal_canvas.globe_mode = true;
                    self.apply_lens_to_views(
                        SpatialLens::EigenGateRedundancy,
                        build_view,
                        universal_canvas,
                    );
                    out.sync_fem_and_earth = true;
                    self.push_trace("Applied EigenGate Redundancy Heatmap Lens on Earth 3D", true);
                }
                PlannedProposalAction::ResizeColumn {
                    column_id,
                    width_mm,
                    depth_mm,
                } => {
                    let rot = build_view
                        .bim_bus
                        .project
                        .columns
                        .iter()
                        .find(|c| c.id == *column_id)
                        .map(|c| c.rotation_deg)
                        .unwrap_or(0.0);
                    if let Ok(msg) = build_view.bim_bus.execute(BimCommand::ResizeColumn {
                        column_id: *column_id,
                        width_mm: *width_mm,
                        depth_mm: *depth_mm,
                        rotation_deg: rot,
                        profile_name: format!("RC {:.0}x{:.0}", width_mm, depth_mm),
                    }) {
                        self.active_canvas_mode = SpatialCanvasMode::EarthGlobe;
                        out.sync_fem_and_earth = true;
                        self.push_trace(msg.clone(), true);
                        ai_assistant.chat_history.push(crate::models::ChatMessage {
                            is_user: false,
                            message: format!("[Applied Column Resize]: {msg}"),
                            time: crate::core::web_bridge::unix_timestamp_label(),
                        });
                    }
                }
                PlannedProposalAction::ResizeBeam {
                    run_id,
                    width_mm,
                    depth_mm,
                } => {
                    if let Ok(msg) = build_view.bim_bus.execute(BimCommand::ResizeRun {
                        run_id: *run_id,
                        width_mm: *width_mm,
                        depth_mm: *depth_mm,
                        profile_name: format!("RC {:.0}x{:.0}", width_mm, depth_mm),
                    }) {
                        self.active_canvas_mode = SpatialCanvasMode::EarthGlobe;
                        out.sync_fem_and_earth = true;
                        self.push_trace(msg.clone(), true);
                        ai_assistant.chat_history.push(crate::models::ChatMessage {
                            is_user: false,
                            message: format!("[Applied Beam Resize]: {msg}"),
                            time: crate::core::web_bridge::unix_timestamp_label(),
                        });
                    }
                }
                PlannedProposalAction::AddColumnAt {
                    x_mm,
                    y_mm,
                    width_mm,
                    depth_mm,
                } => {
                    let mut lvls = build_view.bim_bus.project.levels.clone();
                    lvls.sort_by(|a, b| a.elevation_mm.total_cmp(&b.elevation_mm));
                    let base_level_id = lvls.first().map(|l| l.id).unwrap_or(1);
                    let top_level_id = lvls.get(1).map(|l| l.id).unwrap_or(base_level_id);
                    if let Ok(msg) = build_view.bim_bus.execute(BimCommand::AddColumn {
                        base_level_id,
                        top_level_id,
                        pos: crate::core::P2(*x_mm, *y_mm),
                        width_mm: *width_mm,
                        depth_mm: *depth_mm,
                        is_round: false,
                        profile_name: format!("C{:.0}x{:.0}", width_mm, depth_mm),
                    }) {
                        self.active_canvas_mode = SpatialCanvasMode::EarthGlobe;
                        universal_canvas.globe_mode = true;
                        universal_canvas.ground_origin_anchored = true;
                        out.sync_fem_and_earth = true;
                        out.fit_camera = true;
                        self.push_trace(msg.clone(), true);
                        ai_assistant.chat_history.push(crate::models::ChatMessage {
                            is_user: false,
                            message: format!("[Added Column]: {msg}"),
                            time: crate::core::web_bridge::unix_timestamp_label(),
                        });
                    }
                }
                PlannedProposalAction::ApplySiteSeismic => {
                    out.apply_site_seismic = true;
                    out.sync_fem_and_earth = true;
                    self.push_trace("Coupled Earth Site Seismic & Wind Loads to FEM", true);
                }
                PlannedProposalAction::OpenSheet(pillar) => {
                    self.open_module_overlay(*pillar);
                    self.push_trace(format!("Opened {} Sheet", pillar.clean_name()), true);
                }
                PlannedProposalAction::AddStory => {
                    if self.add_story_above_top(build_view).is_ok() {
                        out.sync_fem_and_earth = true;
                        out.fit_camera = true;
                    }
                }
                PlannedProposalAction::AddSlab => {
                    if self.add_slab_at_active_story(build_view).is_ok() {
                        out.sync_fem_and_earth = true;
                    }
                }
                PlannedProposalAction::BatchPinCity { query, city_name } => {
                    if let Some((canon, lat, lon)) =
                        crate::core::gis::SlippyMapState::resolve_city_hint_in_text(city_name)
                    {
                        let moved = universal_canvas
                            .world_index
                            .relocate_city_batch(query, lat, lon, &canon);
                        if moved > 0 {
                            crate::core::InternalVault::save_world_spatial_index(&universal_canvas.world_index);
                        }
                        self.push_trace(format!("Batch-pinned {moved} models matching '{query}' -> {canon}"), moved > 0);
                        ai_assistant.chat_history.push(crate::models::ChatMessage {
                            is_user: false,
                            message: format!(
                                "[World Index]: Relocated {moved} Staging model(s) matching '{query}' onto {canon} ({lat:.4}°, {lon:.4}°)."
                            ),
                            time: crate::core::web_bridge::unix_timestamp_label(),
                        });
                    }
                }
                PlannedProposalAction::PinActiveBuilding { lat, lon, heading_deg } => {
                    universal_canvas.ground_origin_lat_lon = (*lat, *lon);
                    universal_canvas.ground_origin_anchored = true;
                    if let Some(rel) = universal_canvas.active_world_project_rel_path.clone() {
                        universal_canvas.world_index.pin_building_at(&rel, *lat, *lon, *heading_deg);
                        universal_canvas.pending_world_pin_event =
                            Some((rel, *lat, *lon, *heading_deg));
                    }
                    universal_canvas.earth_world.start_fly_to(
                        &universal_canvas.world_map,
                        *lat,
                        *lon,
                        18.0,
                        "Pinned Active Site",
                    );
                    universal_canvas.refresh_neighborhood_coupling(&build_view.bim_bus.project);
                    out.sync_fem_and_earth = true;
                    self.push_trace(format!("Pinned active model @ ({lat:.4}°, {lon:.4}°)"), true);
                }
                PlannedProposalAction::AuditNeighborhood => {
                    universal_canvas.refresh_neighborhood_coupling(&build_view.bim_bus.project);
                    let rep = &universal_canvas.neighborhood_report;
                    let summary = format!(
                        "[Neighborhood Coupled Audit]: Evaluated {} neighbor(s) within 220m • Pounding Risks={} • Tight Buffers={} • Min Gap={} • Recommended Wind Exposure={:?} • Venturi Speedup={:.2}x • Cascade Overlap={}",
                        rep.neighbors_evaluated,
                        rep.pounding_risk_count,
                        rep.tight_buffer_count,
                        rep.min_clear_gap_m.map_or("N/A".to_string(), |g| format!("{g:.2}m")),
                        rep.recommended_exposure,
                        rep.venturi_speedup_factor,
                        rep.cascade_overlap_count,
                    );
                    ai_assistant.chat_history.push(crate::models::ChatMessage {
                        is_user: false,
                        message: summary,
                        time: crate::core::web_bridge::unix_timestamp_label(),
                    });
                    self.push_trace(
                        format!(
                            "Neighborhood: {} checked, {} pounding risk(s)",
                            rep.neighbors_evaluated, rep.pounding_risk_count
                        ),
                        rep.pounding_risk_count == 0,
                    );
                }
                PlannedProposalAction::EnableTerrainContours => {
                    universal_canvas.show_terrain_contours = true;
                    universal_canvas.ensure_site_tin_generated();
                    self.push_trace("Enabled 3D TIN Terrain Contours & Slope Hazard", true);
                }
                PlannedProposalAction::SwitchPureVector => {
                    universal_canvas.world_map.tile_provider =
                        crate::core::gis::VectorEarthTheme::CoastalBlueprint;
                    universal_canvas.world_map.vector_site_overlay = true;
                    self.push_trace("Activated Coastal Blueprint Pure-Rust Vector Earth", true);
                }
                PlannedProposalAction::ApplyDeformedLens => {
                    self.apply_lens_to_views(SpatialLens::DeformedShape, build_view, universal_canvas);
                    self.push_trace("Activated 6-DOF Deformed Shape lens on Earth 3D", true);
                }
                PlannedProposalAction::ApplyModalLens(mode_idx) => {
                    universal_canvas.earth_bim_author.active_modal_mode = (*mode_idx).min(2);
                    universal_canvas.earth_bim_author.modal_anim_playing = true;
                    self.apply_lens_to_views(SpatialLens::ModalVibration, build_view, universal_canvas);
                    self.push_trace(
                        format!("Activated Animated Modal Mode {} on Earth 3D", mode_idx + 1),
                        true,
                    );
                }
                PlannedProposalAction::SimulateN1(fid) => {
                    out.toggle_n1_member = Some(*fid);
                    self.push_trace(format!("Triggered N-1 disruption on FEM #{fid}"), true);
                }
                PlannedProposalAction::RestoreN1 => {
                    out.restore_n1_simulation = true;
                    self.push_trace("Restored intact structure (N-1 cleared)", true);
                }
                PlannedProposalAction::RunEqReplay(rec_opt) => {
                    if let Some(rec) = rec_opt {
                        universal_canvas.ground_motion_replay_config.record = *rec;
                    }
                    self.apply_lens_to_views(
                        SpatialLens::TimeHistoryReplay,
                        build_view,
                        universal_canvas,
                    );
                    self.vault_drawer_open = false;
                    self.vault_path_popover_open = false;
                    self.context_picker_open = false;
                    self.history_popover_open = false;
                    self.api_key_popover_open = false;
                    self.ifcx_diff_drawer_open = false;
                    self.portfolio_drawer_open = false;
                    self.ground_motion_drawer_open = true;
                    out.run_async_ground_motion_replay = true;
                    self.push_trace("Dispatched Async StructGNN-CRC & EQ Replay", true);
                }
                PlannedProposalAction::TogglePlasticHinges => {
                    universal_canvas.ground_motion_replay_config.show_plastic_hinges =
                        !universal_canvas.ground_motion_replay_config.show_plastic_hinges;
                    self.apply_lens_to_views(
                        SpatialLens::TimeHistoryReplay,
                        build_view,
                        universal_canvas,
                    );
                    self.push_trace(
                        format!(
                            "3D ASCE 41-17 Plastic Hinges: {}",
                            if universal_canvas.ground_motion_replay_config.show_plastic_hinges {
                                "ON"
                            } else {
                                "OFF"
                            }
                        ),
                        true,
                    );
                }
                PlannedProposalAction::ToggleTriDirectional(mode_opt) => {
                    let next = mode_opt.unwrap_or_else(|| {
                        universal_canvas.ground_motion_replay_config.tridirectional_mode.next()
                    });
                    universal_canvas.ground_motion_replay_config.tridirectional_mode = next;
                    self.apply_lens_to_views(
                        SpatialLens::TimeHistoryReplay,
                        build_view,
                        universal_canvas,
                    );
                    out.run_async_ground_motion_replay = true;
                    self.push_trace(format!("Tri-Directional coupling: {}", next.short_label()), true);
                }
                PlannedProposalAction::ToggleAutoMatchSa => {
                    let next = !universal_canvas.ground_motion_replay_config.auto_match_sa_t1;
                    universal_canvas.ground_motion_replay_config.auto_match_sa_t1 = next;
                    self.ground_motion_drawer_tab = 1;
                    self.open_ground_motion_drawer();
                    out.run_async_ground_motion_replay = true;
                    self.push_trace(
                        format!("Auto Match Sa(T1) spectrum scaling: {}", if next { "ON" } else { "OFF" }),
                        true,
                    );
                }
                PlannedProposalAction::OpenShmDigitalTwin => {
                    self.shm_drawer_tab = 0;
                    self.open_shm_drawer();
                    self.apply_lens_to_views(
                        SpatialLens::ShmDigitalTwin,
                        build_view,
                        universal_canvas,
                    );
                    out.run_shm_digital_twin = true;
                    self.push_trace("Opened Live SHM Digital Twin & Modal Identification", true);
                }
                PlannedProposalAction::RunAtc20Triage => {
                    self.shm_drawer_tab = 1;
                    self.open_shm_drawer();
                    self.apply_lens_to_views(
                        SpatialLens::ShmDigitalTwin,
                        build_view,
                        universal_canvas,
                    );
                    out.run_shm_digital_twin = true;
                    self.push_trace("Executed Automated ATC-20 Post-Earthquake Placard Triage", true);
                }
                PlannedProposalAction::RunEvacuationRouting
                | PlannedProposalAction::OpenEvacuationDrawer => {
                    universal_canvas.evacuation_config.overlay_visible = true;
                    self.open_evacuation_drawer();
                    out.run_evacuation_routing = true;
                    self.push_trace("Computed Autonomous Multi-Hazard Evacuation & Emergency Lifelines", true);
                }
                PlannedProposalAction::StartShmWatchdog => {
                    self.shm_drawer_tab = 2;
                    self.open_shm_drawer();
                    self.apply_lens_to_views(
                        SpatialLens::ShmDigitalTwin,
                        build_view,
                        universal_canvas,
                    );
                    self.push_trace("Opened Live WebSocket SHM Watchdog", true);
                }
                PlannedProposalAction::ConnectShmWs(url) => {
                    self.shm_drawer_tab = 2;
                    self.open_shm_drawer();
                    out.connect_shm_ws = Some(url.clone());
                    self.push_trace(format!("Armed SHM WebSocket stream: {url}"), true);
                }
                PlannedProposalAction::TriggerWatchdogSim(mode_str) => {
                    let mode = crate::core::WatchdogSimMode::from_keyword(mode_str)
                        .unwrap_or(crate::core::WatchdogSimMode::AftershockPulse);
                    universal_canvas.shm_watchdog.start_simulator(mode);
                    self.shm_drawer_tab = 2;
                    self.open_shm_drawer();
                    self.apply_lens_to_views(
                        SpatialLens::ShmDigitalTwin,
                        build_view,
                        universal_canvas,
                    );
                    self.push_trace(format!("Started Live Watchdog Simulator: {}", mode.label()), true);
                }
                PlannedProposalAction::RunGpuMonteCarlo(n) => {
                    universal_canvas.monte_carlo_config.sample_count = (*n).clamp(256, 16_384);
                    self.ground_motion_drawer_tab = 2;
                    self.toggle_exclusive_drawer("ground_motion");
                    out.run_gpu_monte_carlo = Some(universal_canvas.monte_carlo_config.sample_count);
                    self.push_trace(
                        format!("Running GPU @compute FEMA P-58 Monte Carlo ({} samples)", n),
                        true,
                    );
                }
                PlannedProposalAction::ToggleGpuParticles => {
                    universal_canvas.monte_carlo_config.gpu_particles_enabled =
                        !universal_canvas.monte_carlo_config.gpu_particles_enabled;
                    let on = universal_canvas.monte_carlo_config.gpu_particles_enabled;
                    if on && !universal_canvas.district_hazard.any_active() {
                        universal_canvas.district_hazard.seismic_wave_active = true;
                        universal_canvas.district_hazard.venturi_wind_active = true;
                    }
                    self.push_trace(
                        if on {
                            format!(
                                "GPU @compute Hazard Particles ON ({})",
                                universal_canvas.monte_carlo_config.normalized_particle_count()
                            )
                        } else {
                            "GPU @compute Hazard Particles OFF".to_string()
                        },
                        true,
                    );
                }
                PlannedProposalAction::ExportMcIfcx => {
                    out.export_monte_carlo_ifcx = true;
                }
                PlannedProposalAction::CreateCheckpoint(lbl) => {
                    let clean_lbl = if lbl.trim().is_empty() {
                        universal_canvas.collab_state.checkpoint_label_draft.clone()
                    } else {
                        lbl.trim().to_string()
                    };
                    self.open_collab_drawer(0);
                    out.create_checkpoint_label = Some(clean_lbl);
                }
                PlannedProposalAction::ApproveCheckpoint => {
                    self.open_collab_drawer(0);
                    out.approve_checkpoint = true;
                }
                PlannedProposalAction::RunIfcxMerge => {
                    self.open_collab_drawer(0);
                    out.run_ifcx_three_way_merge = true;
                }
                PlannedProposalAction::ToggleRiskHeatmap(metric_opt) => {
                    if let Some(m) = metric_opt {
                        universal_canvas.collab_state.config.risk_metric = *m;
                        universal_canvas.collab_state.config.risk_heatmap_visible = true;
                    } else {
                        universal_canvas.collab_state.config.risk_heatmap_visible =
                            !universal_canvas.collab_state.config.risk_heatmap_visible;
                    }
                    self.open_collab_drawer(1);
                    if universal_canvas.collab_state.config.risk_heatmap_visible {
                        out.refresh_district_risk_field = true;
                    }
                }
                PlannedProposalAction::RunTradeStudy(obj_opt) => {
                    let obj = obj_opt.unwrap_or(universal_canvas.trade_study_config.objective);
                    universal_canvas.trade_study_config.objective = obj;
                    self.open_collab_drawer(2);
                    out.run_trade_study = Some(obj);
                    out.run_permit_compliance = true;
                }
                PlannedProposalAction::ExportPermitAnnex => {
                    self.open_collab_drawer(2);
                    out.export_permit_annex_svg = true;
                }
                PlannedProposalAction::SyncPeerRelay(url_opt) => {
                    self.open_collab_drawer(0);
                    if let Some(u) = url_opt {
                        out.connect_collab_relay = Some(u.clone());
                    }
                    out.sync_peer_relay_delta = true;
                }
                PlannedProposalAction::RunBbsOptimize(stock_m) => {
                    universal_canvas.field_fab_config.stock_length_m = *stock_m;
                    self.open_field_qaqc_drawer(0);
                    out.run_field_fabrication = Some(*stock_m);
                }
                PlannedProposalAction::ToggleQaqc3d => {
                    self.open_field_qaqc_drawer(1);
                    out.toggle_field_qaqc_3d = true;
                }
                PlannedProposalAction::ExportShopSvg => {
                    self.open_field_qaqc_drawer(0);
                    out.export_shop_drawing_svg = true;
                }
                PlannedProposalAction::RunEigenFlow => {
                    self.open_eigenflow_drawer(0);
                    out.run_eigenflow_studio = true;
                    self.push_trace("Queued Branch 2 EigenFlow Non-Linear Woodbury check", true);
                }
                PlannedProposalAction::OpenEigenFlowStudio => {
                    self.open_eigenflow_drawer(0);
                    out.run_eigenflow_studio = true;
                }
                PlannedProposalAction::RunPushover(pat) => {
                    self.open_eigenflow_drawer(1);
                    out.eigenflow_set_pattern = Some(*pat);
                }
                PlannedProposalAction::ToggleEigenFlow3d => {
                    self.open_eigenflow_drawer(0);
                    out.toggle_eigenflow_3d = true;
                }
                PlannedProposalAction::ExportEigenFlowAnnex => {
                    self.open_eigenflow_drawer(1);
                    out.export_eigenflow_svg = true;
                }
                PlannedProposalAction::RunBlast { mass_kg, standoff_m } => {
                    universal_canvas.extreme_events_config.mode =
                        crate::core::extreme_events::ExtremeEventMode::Blast;
                    universal_canvas.extreme_events_config.explosive_mass_kg = *mass_kg;
                    universal_canvas.extreme_events_config.standoff_distance_m = *standoff_m;
                    universal_canvas.extreme_events_overlay_visible = true;
                    self.open_extreme_events_drawer(0);
                    out.run_extreme_events = true;
                }
                PlannedProposalAction::RunFire { minutes, story } => {
                    universal_canvas.extreme_events_config.mode =
                        crate::core::extreme_events::ExtremeEventMode::StructuralFire;
                    universal_canvas.extreme_events_config.exposure_minutes = *minutes;
                    if let Some(st) = story {
                        universal_canvas.extreme_events_config.fire_story_idx = *st;
                    }
                    universal_canvas.extreme_events_overlay_visible = true;
                    self.open_extreme_events_drawer(1);
                    out.run_extreme_events = true;
                }
                PlannedProposalAction::ToggleExtreme3d => {
                    self.open_extreme_events_drawer(0);
                    out.toggle_extreme_events_3d = true;
                }
                PlannedProposalAction::ExportExtremeAnnex => {
                    self.open_extreme_events_drawer(0);
                    out.export_extreme_events_svg = true;
                }
                PlannedProposalAction::RunIsolation(iso) => {
                    universal_canvas.isolation_studio_config.isolator_type = *iso;
                    universal_canvas.isolation_overlay_visible = true;
                    self.open_isolation_drawer(0);
                    out.run_isolation_studio = true;
                }
                PlannedProposalAction::ToggleIsolation3d => {
                    self.open_isolation_drawer(0);
                    out.toggle_isolation_3d = true;
                }
                PlannedProposalAction::ExportIsolationAnnex => {
                    self.open_isolation_drawer(0);
                    out.export_isolation_svg = true;
                }
                PlannedProposalAction::RunWind {
                    speed_ms,
                    exposure,
                    azimuth_deg,
                } => {
                    if let Some(v) = speed_ms {
                        universal_canvas.wind_studio_config.basic_wind_speed_ms = *v;
                    }
                    if let Some(exp) = exposure {
                        universal_canvas.wind_studio_config.exposure = *exp;
                    }
                    if let Some(az) = azimuth_deg {
                        universal_canvas.wind_studio_config.wind_azimuth_deg = *az;
                    }
                    universal_canvas.wind_overlay_visible = true;
                    self.open_wind_drawer(0);
                    out.run_wind_studio = true;
                }
                PlannedProposalAction::ToggleWind3d => {
                    self.open_wind_drawer(0);
                    out.toggle_wind_3d = true;
                }
                PlannedProposalAction::ExportWindAnnex => {
                    self.open_wind_drawer(0);
                    out.export_wind_svg = true;
                }
                PlannedProposalAction::RunShearWall {
                    tw_mm,
                    fc_mpa,
                    drift_ratio,
                } => {
                    if let Some(tw) = tw_mm {
                        universal_canvas.shear_wall_studio_config.wall_thickness_mm = *tw;
                    }
                    if let Some(fc) = fc_mpa {
                        universal_canvas.shear_wall_studio_config.fc_mpa = *fc;
                    }
                    if let Some(dr) = drift_ratio {
                        universal_canvas.shear_wall_studio_config.design_drift_ratio = *dr;
                    }
                    universal_canvas.shear_wall_overlay_visible = true;
                    self.open_shear_wall_drawer(0);
                    out.run_shear_wall_studio = true;
                }
                PlannedProposalAction::ToggleShearWall3d => {
                    self.open_shear_wall_drawer(0);
                    out.toggle_shear_wall_3d = true;
                }
                PlannedProposalAction::ExportShearWallAnnex => {
                    self.open_shear_wall_drawer(0);
                    out.export_shear_wall_svg = true;
                }
                PlannedProposalAction::RunConnection {
                    conn_type,
                    bolt_dia_mm,
                    plate_thick_mm,
                } => {
                    if let Some(ct) = conn_type {
                        universal_canvas.connection_studio_config.connection_type = *ct;
                    }
                    if let Some(db) = bolt_dia_mm {
                        universal_canvas.connection_studio_config.bolt_diameter_mm = *db;
                    }
                    if let Some(tp) = plate_thick_mm {
                        universal_canvas.connection_studio_config.plate_thickness_mm = *tp;
                    }
                    universal_canvas.connection_overlay_visible = true;
                    self.open_connection_drawer(0);
                    out.run_connection_studio = true;
                }
                PlannedProposalAction::ToggleConnection3d => {
                    self.open_connection_drawer(0);
                    out.toggle_connection_3d = true;
                }
                PlannedProposalAction::ExportConnectionAnnex => {
                    self.open_connection_drawer(0);
                    out.export_connection_svg = true;
                }
                PlannedProposalAction::RunPrestress {
                    profile,
                    num_strands,
                    fc_mpa,
                } => {
                    if let Some(pr) = profile {
                        universal_canvas.prestress_studio_config.profile_kind = *pr;
                    }
                    if let Some(ns) = num_strands {
                        universal_canvas.prestress_studio_config.num_strands = *ns;
                    }
                    if let Some(fc) = fc_mpa {
                        universal_canvas.prestress_studio_config.fc_prime_mpa = *fc;
                    }
                    universal_canvas.prestress_overlay_visible = true;
                    self.open_prestress_drawer(0);
                    out.run_prestress_studio = true;
                }
                PlannedProposalAction::TogglePrestress3d => {
                    self.open_prestress_drawer(0);
                    out.toggle_prestress_3d = true;
                }
                PlannedProposalAction::ExportPrestressAnnex => {
                    self.open_prestress_drawer(0);
                    out.export_prestress_svg = true;
                }
                PlannedProposalAction::RunComposite {
                    studs,
                    orientation,
                    unshored,
                } => {
                    if let Some(st) = studs {
                        universal_canvas.composite_studio_config.studs_provided = *st;
                    }
                    if let Some(or) = orientation {
                        universal_canvas.composite_studio_config.deck_orientation = *or;
                    }
                    if let Some(un) = unshored {
                        universal_canvas.composite_studio_config.unshored = *un;
                    }
                    universal_canvas.composite_overlay_visible = true;
                    self.open_composite_drawer(0);
                    out.run_composite_studio = true;
                }
                PlannedProposalAction::ToggleComposite3d => {
                    self.open_composite_drawer(0);
                    out.toggle_composite_3d = true;
                }
                PlannedProposalAction::ExportCompositeAnnex => {
                    self.open_composite_drawer(0);
                    out.export_composite_svg = true;
                }
                PlannedProposalAction::RunReliability {
                    method,
                    target_beta,
                    limit_state,
                } => {
                    if let Some(m) = method {
                        universal_canvas.reliability_studio_config.method = *m;
                    }
                    if let Some(tb) = target_beta {
                        universal_canvas.reliability_studio_config.target_beta = tb.clamp(2.0, 5.5);
                    }
                    if let Some(ls) = limit_state {
                        universal_canvas.reliability_studio_config.limit_state = *ls;
                    }
                    universal_canvas.reliability_overlay_visible = true;
                    self.open_reliability_drawer(0);
                    out.run_reliability_studio = true;
                }
                PlannedProposalAction::ToggleReliability3d => {
                    self.open_reliability_drawer(0);
                    out.toggle_reliability_3d = true;
                }
                PlannedProposalAction::ExportReliabilityAnnex => {
                    self.open_reliability_drawer(0);
                    out.export_reliability_svg = true;
                }
                PlannedProposalAction::RunFoundation {
                    soil_type,
                    piles_x,
                    piles_y,
                    pile_length_m,
                } => {
                    if let Some(st) = soil_type {
                        universal_canvas.foundation_studio_config.soil_type = *st;
                    }
                    if let Some(nx) = piles_x {
                        universal_canvas.foundation_studio_config.piles_x = *nx;
                    }
                    if let Some(ny) = piles_y {
                        universal_canvas.foundation_studio_config.piles_y = *ny;
                    }
                    if let Some(lm) = pile_length_m {
                        universal_canvas.foundation_studio_config.pile_length_m = lm.clamp(6.0, 48.0);
                    }
                    universal_canvas.foundation_overlay_visible = true;
                    self.open_foundation_drawer(0);
                    out.run_foundation_studio = true;
                }
                PlannedProposalAction::ToggleFoundation3d => {
                    self.open_foundation_drawer(0);
                    out.toggle_foundation_3d = true;
                }
                PlannedProposalAction::ExportFoundationAnnex => {
                    self.open_foundation_drawer(0);
                    out.export_foundation_svg = true;
                }
                PlannedProposalAction::RunConstructionLca {
                    active_day,
                    steel_route,
                    concrete_mix,
                } => {
                    if let Some(d) = active_day {
                        universal_canvas.construction_lca_config.active_day = (*d).min(540);
                    }
                    if let Some(sr) = steel_route {
                        universal_canvas.construction_lca_config.steel_route = *sr;
                    }
                    if let Some(cm) = concrete_mix {
                        universal_canvas.construction_lca_config.concrete_mix = *cm;
                    }
                    universal_canvas.construction_lca_overlay_visible = true;
                    self.open_construction_lca_drawer(0);
                    out.run_construction_lca_studio = true;
                }
                PlannedProposalAction::ToggleConstruction3d => {
                    self.open_construction_lca_drawer(0);
                    out.toggle_construction_3d = true;
                }
                PlannedProposalAction::ExportConstructionAnnex => {
                    self.open_construction_lca_drawer(0);
                    out.export_construction_svg = true;
                }
                PlannedProposalAction::ExportMasterDossierIndex => {
                    out.export_master_dossier_svg = true;
                }
                PlannedProposalAction::RunSiteZoning {
                    preset,
                    kdb_pct,
                    klb_far,
                    max_height_m,
                } => {
                    if let Some(p) = preset {
                        universal_canvas.zoning_config.apply_preset(*p);
                    }
                    if let Some(kdb) = kdb_pct {
                        universal_canvas.zoning_config.kdb_bcr_pct = kdb.clamp(10.0, 90.0);
                    }
                    if let Some(klb) = klb_far {
                        universal_canvas.zoning_config.klb_far = klb.clamp(0.4, 24.0);
                    }
                    if let Some(mh) = max_height_m {
                        universal_canvas.zoning_config.max_height_m = mh.clamp(4.0, 350.0);
                    }
                    universal_canvas.zoning_overlay_visible = true;
                    self.open_zoning_drawer(0);
                    out.run_zoning_agent = true;
                }
                PlannedProposalAction::ToggleZoning3d => {
                    self.open_zoning_drawer(0);
                    out.toggle_zoning_3d = true;
                }
                PlannedProposalAction::ExportZoningIfcx => {
                    self.open_zoning_drawer(0);
                    out.export_zoning_ifcx = true;
                }
                PlannedProposalAction::RunSpatialProgram {
                    typology,
                    circulation_pct,
                    core_pct,
                } => {
                    if let Some(t) = typology {
                        universal_canvas.program_config.apply_typology(*t);
                    }
                    if let Some(c) = circulation_pct {
                        universal_canvas.program_config.circulation_factor_pct = c.clamp(5.0, 40.0);
                    }
                    if let Some(cr) = core_pct {
                        universal_canvas.program_config.core_ratio_pct = cr.clamp(6.0, 30.0);
                    }
                    universal_canvas.program_overlay_visible = true;
                    self.open_program_drawer(0);
                    out.run_spatial_program = true;
                }
                PlannedProposalAction::ToggleProgram3d => {
                    self.open_program_drawer(0);
                    out.toggle_program_3d = true;
                }
                PlannedProposalAction::ExportProgramIfcx => {
                    self.open_program_drawer(0);
                    out.export_program_ifcx = true;
                }
                PlannedProposalAction::RunMassingStudy { archetype, bay_m } => {
                    if let Some(a) = archetype {
                        universal_canvas.massing_config.selected_archetype = *a;
                    }
                    if let Some(b) = bay_m {
                        let clamped = b.clamp(4.8, 10.8);
                        universal_canvas.massing_config.bay_x_m = clamped;
                        universal_canvas.massing_config.bay_y_m = clamped;
                    }
                    universal_canvas.massing_overlay_visible = true;
                    self.open_massing_drawer(0);
                    out.run_massing_study = true;
                }
                PlannedProposalAction::AdoptMassingToBim { archetype } => {
                    if let Some(a) = archetype {
                        universal_canvas.massing_config.selected_archetype = *a;
                    }
                    let idx = crate::core::massing_agent::MassingArchetype::ALL
                        .iter()
                        .position(|&x| x == universal_canvas.massing_config.selected_archetype)
                        .unwrap_or(0);
                    self.open_massing_drawer(0);
                    out.adopt_massing_to_bim = Some(idx);
                }
                PlannedProposalAction::ToggleMassing3d => {
                    self.open_massing_drawer(0);
                    out.toggle_massing_3d = true;
                }
                PlannedProposalAction::ExportMassingIfcx => {
                    self.open_massing_drawer(0);
                    out.export_massing_ifcx = true;
                }
                PlannedProposalAction::RunDesignPipeline { prompt } => {
                    self.design_agent_brief_draft = prompt.clone();
                    self.open_design_agent_drawer();
                    out.run_design_pipeline = Some(prompt.clone());
                }
                PlannedProposalAction::ExportFeasibilityS115 => {
                    out.export_feasibility_s115 = true;
                }
                PlannedProposalAction::ExportDesignIfcx => {
                    out.export_design_ifcx = true;
                }
                PlannedProposalAction::RunSolarEnvelope {
                    glazing,
                    shading,
                    wwr_pct,
                    hour_local,
                } => {
                    if let Some(g) = glazing {
                        universal_canvas.solar_envelope_config.apply_glazing(*g);
                    }
                    if let Some(s) = shading {
                        universal_canvas.solar_envelope_config.shading_strategy = *s;
                    }
                    if let Some(w) = wwr_pct {
                        universal_canvas.solar_envelope_config.wwr_pct = *w;
                    }
                    if let Some(h) = hour_local {
                        universal_canvas.solar_envelope_config.inspection_hour_local = *h;
                    }
                    universal_canvas.solar_overlay_visible = true;
                    self.open_solar_drawer(0);
                    out.run_solar_envelope = true;
                }
                PlannedProposalAction::ToggleSolar3d => {
                    self.open_solar_drawer(0);
                    out.toggle_solar_3d = true;
                }
                PlannedProposalAction::ExportSolarIfcx => {
                    self.open_solar_drawer(0);
                    out.export_solar_ifcx = true;
                }
                PlannedProposalAction::RunDaylightInterior {
                    palette,
                    typology,
                    vlt,
                } => {
                    if let Some(p) = palette {
                        universal_canvas.daylight_config.finish_palette = *p;
                    }
                    if let Some(t) = typology {
                        universal_canvas.daylight_config.space_typology = *t;
                    }
                    if let Some(v) = vlt {
                        universal_canvas.daylight_config.visible_transmittance_vlt = *v;
                    }
                    universal_canvas.daylight_overlay_visible = true;
                    self.open_daylight_drawer(0);
                    out.run_daylight_interior = true;
                }
                PlannedProposalAction::ToggleDaylight3d => {
                    self.open_daylight_drawer(0);
                    out.toggle_daylight_3d = true;
                }
                PlannedProposalAction::ExportDaylightIfcx => {
                    self.open_daylight_drawer(0);
                    out.export_daylight_ifcx = true;
                }
                PlannedProposalAction::InjectShmFault {
                    scenario,
                    severity_pct,
                    story,
                } => {
                    let parsed = crate::core::ShmFaultScenario::from_keyword(scenario)
                        .unwrap_or(crate::core::ShmFaultScenario::SoftStoryFirstFloor);
                    universal_canvas.shm_twin_config.fault_scenario = parsed;
                    universal_canvas.shm_twin_config.severity_pct = severity_pct.clamp(0.0, 100.0);
                    universal_canvas.shm_twin_config.target_story = (*story).max(1);
                    self.shm_drawer_tab = 0;
                    self.open_shm_drawer();
                    self.apply_lens_to_views(
                        SpatialLens::ShmDigitalTwin,
                        build_view,
                        universal_canvas,
                    );
                    out.run_shm_digital_twin = true;
                    self.push_trace(
                        format!(
                            "Injected SHM Fault '{}' ({:.0}% @ L{})",
                            parsed.short_label(),
                            universal_canvas.shm_twin_config.severity_pct,
                            universal_canvas.shm_twin_config.target_story
                        ),
                        true,
                    );
                }
                PlannedProposalAction::OpenFragilityTab => {
                    universal_canvas.ground_motion_replay_config.show_fragility_loss_overlay = true;
                    self.ground_motion_drawer_tab = 1;
                    self.open_ground_motion_drawer();
                    self.apply_lens_to_views(
                        SpatialLens::TimeHistoryReplay,
                        build_view,
                        universal_canvas,
                    );
                    if universal_canvas.last_ground_motion_replay_report.is_none() {
                        out.run_async_ground_motion_replay = true;
                    }
                    self.push_trace("Opened Real-Time FEMA P-58 Fragility & Spectrum tab", true);
                }
            }
        }
        self.sessions_dirty = true;
        out
    }

    /// Commits a pending proposal card by ID when the user clicks `Apply Changes`.
    pub fn apply_proposal_by_id(
        &mut self,
        id: u64,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
        ai_assistant: &mut AiAssistantView,
    ) -> SpatialHudActions {
        let mut to_run: Option<Vec<PlannedProposalAction>> = None;
        if let Some(p) = self.pending_proposals.iter_mut().find(|p| p.id == id) {
            if p.status == ProposalStatus::Pending {
                p.status = ProposalStatus::Applied;
                to_run = Some(p.actions.clone());
            }
        }
        if let Some(actions_list) = to_run {
            self.apply_proposal_actions(&actions_list, universal_canvas, build_view, ai_assistant)
        } else {
            SpatialHudActions::default()
        }
    }

    /// Dismisses a pending proposal card by ID when the user clicks `Reject`.
    pub fn reject_proposal_by_id(&mut self, id: u64, ai_assistant: &mut AiAssistantView) {
        let mut rejected_title: Option<String> = None;
        if let Some(p) = self.pending_proposals.iter_mut().find(|p| p.id == id) {
            if p.status == ProposalStatus::Pending {
                p.status = ProposalStatus::Rejected;
                rejected_title = Some(p.title.clone());
            }
        }
        if let Some(title) = rejected_title {
            self.push_trace(format!("Rejected proposal: {title}"), false);
            ai_assistant.chat_history.push(crate::models::ChatMessage {
                is_user: false,
                message: format!("[Planning Mode]: Proposal '{title}' rejected; model unchanged."),
                time: crate::core::web_bridge::unix_timestamp_label(),
            });
            self.sessions_dirty = true;
        }
    }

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
                _ => {}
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

    pub fn apply_lens_to_views(
        &mut self,
        lens: SpatialLens,
        build_view: &mut BuildView,
        universal_canvas: &mut UniversalCanvasState,
    ) {
        use crate::views::universal_canvas::EarthBimLens;
        self.active_lens = lens;
        match lens {
            SpatialLens::Clean => {
                build_view.render_mode = Render3DMode::CsgSolidBrep;
                build_view.highlight_4d_erection = false;
                universal_canvas.show_domain_overlay = false;
                universal_canvas.earth_bim_author.active_lens = EarthBimLens::Clean;
                universal_canvas.force_diagram_mode = crate::core::ForceDiagramKind::Off;
            }
            SpatialLens::DcrHeatmap => {
                build_view.render_mode = Render3DMode::SolidShaded;
                build_view.color_mode = "DCR%".to_string();
                build_view.highlight_4d_erection = false;
                universal_canvas.show_domain_overlay = true;
                universal_canvas.earth_bim_author.active_lens = EarthBimLens::DcrHeatmap;
            }
            SpatialLens::EigenGateRedundancy => {
                build_view.render_mode = Render3DMode::SolidShaded;
                build_view.color_mode = "EigenGate".to_string();
                build_view.highlight_4d_erection = false;
                universal_canvas.show_domain_overlay = true;
                universal_canvas.earth_bim_author.active_lens = EarthBimLens::EigenGateRedundancy;
            }
            SpatialLens::AxialForce => {
                build_view.render_mode = Render3DMode::AxialForceNFD;
                build_view.highlight_4d_erection = false;
                universal_canvas.earth_bim_author.active_lens = EarthBimLens::MomentStress;
                universal_canvas.force_diagram_mode = crate::core::ForceDiagramKind::AxialForce;
                universal_canvas.ensure_force_diagram_snapshot(&build_view.bim_bus.project);
            }
            SpatialLens::ShearForce => {
                build_view.render_mode = Render3DMode::ShearForceSFD;
                build_view.highlight_4d_erection = false;
                universal_canvas.earth_bim_author.active_lens = EarthBimLens::MomentStress;
                universal_canvas.force_diagram_mode = crate::core::ForceDiagramKind::ShearForce;
                universal_canvas.ensure_force_diagram_snapshot(&build_view.bim_bus.project);
            }
            SpatialLens::BendingMoment => {
                build_view.render_mode = Render3DMode::BendingMomentBMD;
                build_view.highlight_4d_erection = false;
                universal_canvas.earth_bim_author.active_lens = EarthBimLens::MomentStress;
                universal_canvas.force_diagram_mode = crate::core::ForceDiagramKind::BendingMoment;
                universal_canvas.ensure_force_diagram_snapshot(&build_view.bim_bus.project);
            }
            SpatialLens::DeformedShape => {
                build_view.render_mode = Render3DMode::SolidShaded;
                build_view.highlight_4d_erection = false;
                universal_canvas.show_domain_overlay = true;
                universal_canvas.earth_bim_author.active_lens = EarthBimLens::DeformedShape;
            }
            SpatialLens::ModalVibration => {
                build_view.render_mode = Render3DMode::SolidShaded;
                build_view.highlight_4d_erection = false;
                universal_canvas.show_domain_overlay = true;
                universal_canvas.earth_bim_author.active_lens = EarthBimLens::ModalVibration;
                universal_canvas.earth_bim_author.modal_anim_playing = true;
            }
            SpatialLens::TimeHistoryReplay => {
                build_view.render_mode = Render3DMode::SolidShaded;
                build_view.highlight_4d_erection = false;
                universal_canvas.show_domain_overlay = true;
                universal_canvas.earth_bim_author.active_lens = EarthBimLens::TimeHistoryReplay;
            }
            SpatialLens::ShmDigitalTwin => {
                build_view.render_mode = Render3DMode::SolidShaded;
                build_view.highlight_4d_erection = false;
                universal_canvas.show_domain_overlay = true;
                universal_canvas.earth_bim_author.active_lens = EarthBimLens::ShmDigitalTwin;
            }
            SpatialLens::Erection4D => {
                build_view.render_mode = Render3DMode::CsgSolidBrep;
                build_view.highlight_4d_erection = true;
                build_view.simulation_4d_day = self.active_4d_day as usize;
                universal_canvas.show_domain_overlay = true;
                universal_canvas.earth_bim_author.active_lens = EarthBimLens::Erection4D;
            }
        }
    }

    /// Executes the 4-stage EigenThink Autonomous Pipeline from a prompt/photo brief and syncs UI telemetry.
    pub fn run_autonomous_pipeline_from_brief(
        &mut self,
        raw_brief: &str,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
        ai_assistant: &mut AiAssistantView,
        actions: &mut SpatialHudActions,
    ) -> Result<(), String> {
        let fallback_lat_lon = match self.selected_target {
            Some(SmartSelectionTarget::EarthSite { lat, lon }) => (lat, lon),
            _ => universal_canvas.ground_origin_lat_lon,
        };
        let attached_ref = self.attached_contexts.iter().find_map(|att| match att {
            AiContextAttachment::ReferenceImage {
                filename,
                width_px,
                height_px,
                ..
            } => Some((filename.as_str(), *width_px, *height_px)),
            _ => None,
        });
        let mut req = crate::core::eigen_pipeline::parse_autonomous_brief(
            raw_brief,
            fallback_lat_lon,
            attached_ref,
        );
        req.include_master_index_s000 = false;
        let rep = crate::core::eigen_pipeline::run_autonomous_engineering_pipeline(
            &mut build_view.bim_bus,
            &universal_canvas.earth_world,
            &req,
        )?;

        universal_canvas.apply_real_world_site_bundle(rep.real_world_bundle.clone());
        universal_canvas.ground_origin_lat_lon = rep.site_lat_lon;
        universal_canvas.ground_origin_anchored = true;
        universal_canvas
            .world_map
            .set_center(rep.site_lat_lon.0, rep.site_lat_lon.1);
        universal_canvas.world_map.zoom_level = universal_canvas.world_map.zoom_level.max(18.2);
        universal_canvas.globe_mode = true;
        self.active_canvas_mode = SpatialCanvasMode::EarthGlobe;

        if universal_canvas.ifcx_stage_stack.is_empty() {
            universal_canvas.sync_ifcx_base_layer(&build_view.bim_bus.project);
        }
        if rep.fusion_report.total_retrofit_steps > 0 {
            let _ = universal_canvas.capture_ifcx_delta_layer(
                &build_view.bim_bus.project,
                Some("Autonomous Eigen-Fusion Delta"),
            );
        }

        universal_canvas.last_eigen_fusion_report = Some(rep.fusion_report.clone());
        universal_canvas.eigen_fusion_overlay_visible = true;
        if let Some(ref s119) = rep.s119_dossier {
            universal_canvas.last_vector_dossier_seal = Some(s119.sha256_seal.clone());
        }

        let step_lines: Vec<String> = rep
            .steps
            .iter()
            .map(|s| format!("• [{}] {}: {}", s.status.badge_label(), s.title, s.detail))
            .collect();
        ai_assistant.chat_history.push(crate::models::ChatMessage {
            is_user: true,
            message: raw_brief.trim().to_string(),
            time: crate::core::web_bridge::unix_timestamp_label(),
        });
        ai_assistant.chat_history.push(crate::models::ChatMessage {
            is_user: false,
            message: format!(
                "[EigenThink 4-Stage Autonomous Pipeline]\n{}\n• Summary: {}",
                step_lines.join("\n"),
                rep.summary
            ),
            time: crate::core::web_bridge::unix_timestamp_label(),
        });

        self.push_trace(rep.summary.clone(), rep.fusion_report.converged);
        self.active_autonomous_pipeline = Some(rep);
        self.autonomous_pipeline_card_visible = true;
        self.command_bar_expanded = true;
        self.context_picker_open = false;
        self.sessions_dirty = true;
        actions.sync_fem_and_earth = true;
        actions.fit_camera = true;
        Ok(())
    }

    /// Executes any `/` slash command, `@Element` directive, or natural-language AI query.
    #[allow(clippy::too_many_arguments)]
    pub fn execute_spatial_input(
        &mut self,
        raw_input: &str,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
        ai_assistant: &mut AiAssistantView,
        members: &[StructuralMember],
        projects: &[ProjectItem],
        db_components: &mut Vec<DatabaseComponent>,
    ) -> SpatialHudActions {
        let mut actions = SpatialHudActions::default();
        let trimmed = raw_input.trim();
        if trimmed.is_empty() {
            return actions;
        }
        let lower = trimmed.to_lowercase();

        // 1. Slash Command Dispatch
        if lower.starts_with('/') {
            let mut parts = trimmed.splitn(2, char::is_whitespace);
            let cmd = parts.next().unwrap_or("").to_lowercase();
            let arg = parts.next().unwrap_or("").trim();

            match cmd.as_str() {
                "" | "/" => {
                    self.command_input = "/".to_string();
                    self.request_focus_command = true;
                }
                "/site-sheets" | "/ded-site" | "/export-site-ded" => {
                    let arg_l = arg.trim().to_ascii_lowercase();
                    self.toggle_exclusive_drawer("__none");
                    self.sheet_preview.active_sheet_idx = 0;
                    let site_ctx = universal_canvas.build_ded_site_context();
                    self.sheet_preview.ensure_sheets_with_context(
                        &build_view.bim_bus.project,
                        &self.title_block_profile,
                        site_ctx.as_ref(),
                    );
                    self.sheet_preview.open = true;
                    if arg_l == "export" {
                        actions.export_ded_drawing_set = true;
                        self.push_trace(
                            "Exporting pure-vector A3 S-200..S-205 drawing set stamped with live site context",
                            true,
                        );
                    } else {
                        self.push_trace(
                            "Opened pure-vector A3 S-200 Site Context & Floor Plan preview",
                            true,
                        );
                    }
                }
                "/solve-audit" | "/e2e-audit" | "/calc-trace" => {
                    let toks: Vec<String> = arg
                        .split_whitespace()
                        .map(|t| t.to_ascii_lowercase())
                        .collect();
                    let head = toks.first().map(String::as_str).unwrap_or("");
                    match head {
                        "" | "run" => {
                            if universal_canvas.active_site_parcel.is_none() {
                                let _ = universal_canvas
                                    .create_quick_rect_site_parcel(24.0, 18.0, 0.0);
                            }
                            if build_view.bim_bus.project.columns.is_empty() {
                                if let Some(parcel) = universal_canvas.active_site_parcel.clone() {
                                    let proj = crate::core::gis::build_site_fitted_bim_project(
                                        &parcel, 3, 6.0, 3.6,
                                    );
                                    build_view.bim_bus =
                                        crate::core::BimCommandBus::from_project(proj);
                                }
                            }
                            let rep = universal_canvas
                                .run_end_to_end_audit(&build_view.bim_bus.project);
                            universal_canvas.earth_bim_author.active_lens =
                                crate::views::universal_canvas::EarthBimLens::DcrHeatmap;
                            universal_canvas.hardware_shadows_enabled = true;
                            self.open_calc_trace_drawer();
                            actions.sync_fem_and_earth = true;
                            self.push_trace(rep.summary_verdict, rep.overall_passed);
                        }
                        "trace" | "open" => {
                            self.open_calc_trace_drawer();
                            self.push_trace("Opened Calculation Trace Inspector", true);
                        }
                        "fix" | "auto-size" | "autosize" | "optimize" => {
                            let rep = universal_canvas
                                .run_auto_size_to_pass(&mut build_view.bim_bus.project);
                            self.calc_trace_drawer_open = true;
                            actions.sync_fem_and_earth = true;
                            self.push_trace(rep.summary, rep.converged_pass);
                        }
                        "ll" | "sdl" | "r" | "ie" | "fc" | "ig-col" | "ig-beam" | "pin" => {
                            let val_opt = toks.get(1).map(String::as_str).unwrap_or("");
                            let mut ok = true;
                            match head {
                                "ll" => {
                                    if let Ok(v) = val_opt.parse::<f64>() {
                                        universal_canvas.design_overrides.floor_ll_kpa =
                                            v.clamp(0.5, 12.0);
                                    } else {
                                        ok = false;
                                    }
                                }
                                "sdl" => {
                                    if let Ok(v) = val_opt.parse::<f64>() {
                                        universal_canvas.design_overrides.floor_sdl_kpa =
                                            v.clamp(0.0, 10.0);
                                    } else {
                                        ok = false;
                                    }
                                }
                                "r" => {
                                    if let Ok(v) = val_opt.parse::<f64>() {
                                        universal_canvas.design_overrides.seismic_r_factor =
                                            v.clamp(1.5, 8.5);
                                    } else {
                                        ok = false;
                                    }
                                }
                                "ie" => {
                                    if let Ok(v) = val_opt.parse::<f64>() {
                                        universal_canvas.design_overrides.seismic_ie_factor =
                                            v.clamp(1.0, 1.5);
                                    } else {
                                        ok = false;
                                    }
                                }
                                "fc" => {
                                    if let Ok(v) = val_opt.parse::<f64>() {
                                        universal_canvas.design_overrides.fc_mpa =
                                            v.clamp(20.0, 60.0);
                                    } else {
                                        ok = false;
                                    }
                                }
                                "ig-col" => {
                                    if let Ok(v) = val_opt.parse::<f64>() {
                                        universal_canvas.design_overrides.col_ig_modifier =
                                            v.clamp(0.25, 1.0);
                                    } else {
                                        ok = false;
                                    }
                                }
                                "ig-beam" => {
                                    if let Ok(v) = val_opt.parse::<f64>() {
                                        universal_canvas.design_overrides.beam_ig_modifier =
                                            v.clamp(0.25, 1.0);
                                    } else {
                                        ok = false;
                                    }
                                }
                                "pin" => {
                                    universal_canvas.design_overrides.beam_end_pin_release =
                                        matches!(val_opt, "on" | "true" | "1" | "yes");
                                }
                                _ => {}
                            }
                            if ok {
                                let rep = universal_canvas
                                    .run_end_to_end_audit(&build_view.bim_bus.project);
                                actions.sync_fem_and_earth = true;
                                self.push_trace(rep.summary_verdict, rep.overall_passed);
                            } else {
                                self.push_trace(
                                    "Usage: /solve-audit [run|trace|ll <kPa>|sdl <kPa>|r <val>|ie <val>|fc <MPa>|ig-col <k>|ig-beam <k>|pin on|off]",
                                    false,
                                );
                            }
                        }
                        _ => {
                            self.push_trace(
                                "Usage: /solve-audit [run|trace|ll <kPa>|sdl <kPa>|r <val>|ie <val>|fc <MPa>|ig-col <k>|ig-beam <k>|pin on|off]",
                                false,
                            );
                        }
                    }
                }
                "/site-frame" | "/parcel-frame" => {
                    let mut cfg = universal_canvas.site_frame_config.clone();
                    let mut seen_num = 0usize;
                    for raw in arg.split_whitespace() {
                        let t = raw.trim().to_ascii_lowercase();
                        if let Some(sys) = crate::core::gis::SiteFrameSystem::parse_token(&t) {
                            cfg.system = sys;
                        } else if matches!(t.as_str(), "b0" | "0b") {
                            cfg.basement_levels = 0;
                        } else if matches!(t.as_str(), "b1" | "1b") {
                            cfg.basement_levels = 1;
                        } else if matches!(t.as_str(), "b2" | "2b") {
                            cfg.basement_levels = 2;
                        } else if matches!(t.as_str(), "axis" | "north") {
                            cfg.align_to_parcel_edge = false;
                        } else if matches!(t.as_str(), "align" | "obb") {
                            cfg.align_to_parcel_edge = true;
                        } else if let Some(v) = t.strip_prefix("bay=").and_then(|s| s.parse::<f64>().ok()) {
                            cfg.bay_span_m = v.clamp(3.0, 12.0);
                        } else if let Some(n) = t.strip_suffix('f').and_then(|s| s.parse::<usize>().ok()) {
                            cfg.stories = n.clamp(1, 16);
                            seen_num = seen_num.max(1);
                        } else if seen_num == 0 {
                            if let Ok(n) = t.parse::<usize>() {
                                cfg.stories = n.clamp(1, 16);
                                seen_num = 1;
                            }
                        } else if seen_num == 1 {
                            if let Ok(b) = t.parse::<f64>() {
                                cfg.bay_span_m = b.clamp(3.0, 12.0);
                                seen_num = 2;
                            }
                        }
                    }
                    universal_canvas.site_frame_config = cfg.clone();

                    if universal_canvas.active_site_parcel.is_none() {
                        let _ = universal_canvas.create_quick_rect_site_parcel(24.0, 18.0, 0.0);
                    }
                    if let Some(parcel) = universal_canvas.active_site_parcel.clone() {
                        let (proj, rep) =
                            crate::core::gis::build_site_fitted_bim_project_with_config(&parcel, &cfg);
                        universal_canvas.last_site_frame_report = Some(rep.clone());
                        build_view.bim_bus = crate::core::BimCommandBus::from_project(proj);
                        universal_canvas.ortho_2d.mode =
                            crate::views::universal_canvas::Ortho2DViewMode::Earth3D;
                        universal_canvas.globe_mode = true;
                        universal_canvas.hardware_shadows_enabled = true;
                        let spec = universal_canvas.active_sni1726_spectrum();
                        actions.sync_fem_and_earth = true;
                        actions.fit_camera = true;
                        let bsmnt_str = if rep.basement_levels > 0 {
                            format!("+{}B", rep.basement_levels)
                        } else {
                            String::new()
                        };
                        self.push_trace(
                            format!(
                                "Site Frame {} ({}F{bsmnt_str} @ {:.1}°: {} cols, {} beams, {} walls, {} slabs · {}/{}) • Sds {:.2}g / SDC {}",
                                rep.system.short_label(),
                                cfg.stories,
                                rep.orientation_deg,
                                rep.column_count,
                                rep.beam_count,
                                rep.shear_wall_count,
                                rep.slab_count,
                                rep.col_profile,
                                rep.beam_profile,
                                spec.sds_g,
                                spec.sdc
                            ),
                            true,
                        );
                    } else {
                        self.push_trace("Failed to create site parcel for frame generation", false);
                    }
                }
                "/site-shadow" | "/shadow-study" => {
                    let arg_l = arg.trim().to_ascii_lowercase();
                    let center_lon = universal_canvas.world_map.center_lat_lon.1;
                    match arg_l.as_str() {
                        "on" => {
                            universal_canvas.hardware_shadows_enabled = true;
                            self.push_trace("Live 2048px PCF hardware shadows enabled", true);
                        }
                        "off" => {
                            universal_canvas.hardware_shadows_enabled = false;
                            universal_canvas
                                .earth_world
                                .camera
                                .set_sun_timelapse(false, None);
                            self.push_trace("Hardware shadows disabled", true);
                        }
                        "play" => {
                            universal_canvas.hardware_shadows_enabled = true;
                            universal_canvas
                                .earth_world
                                .camera
                                .set_sun_timelapse(true, Some(1.5));
                            self.push_trace("Daylight shadow study playing (1.5 hr/s)", true);
                        }
                        "stop" | "pause" => {
                            universal_canvas
                                .earth_world
                                .camera
                                .set_sun_timelapse(false, None);
                            self.push_trace("Daylight shadow study paused", true);
                        }
                        other => {
                            if let Ok(hr) = other.parse::<f32>() {
                                universal_canvas.hardware_shadows_enabled = true;
                                universal_canvas
                                    .earth_world
                                    .camera
                                    .set_sun_timelapse(false, None);
                                universal_canvas
                                    .earth_world
                                    .camera
                                    .set_local_sun_hour(hr.clamp(0.0, 24.0), center_lon);
                                self.push_trace(
                                    format!("Shadow study sun hour set to {:05.2}", hr.clamp(0.0, 24.0)),
                                    true,
                                );
                            } else {
                                let next = !universal_canvas
                                    .earth_world
                                    .camera
                                    .sun_timelapse_playing;
                                universal_canvas.hardware_shadows_enabled = true;
                                universal_canvas
                                    .earth_world
                                    .camera
                                    .set_sun_timelapse(next, Some(1.5));
                                self.push_trace(
                                    format!(
                                        "Daylight shadow study {}",
                                        if next { "PLAYING" } else { "PAUSED" }
                                    ),
                                    true,
                                );
                            }
                        }
                    }
                }
                "/view2d" | "/plan2d" | "/elev2d" | "/sec2d" | "/sheet2d" => {
                    use crate::views::universal_canvas::Ortho2DViewMode;
                    let tokens: Vec<String> = arg
                        .split_whitespace()
                        .map(|t| t.to_ascii_lowercase())
                        .collect();
                    let head = tokens.first().map(String::as_str).unwrap_or("");
                    match head {
                        "earth" | "3d" | "exit" | "off" => {
                            universal_canvas.set_ortho_2d_view(
                                Ortho2DViewMode::Earth3D,
                                &build_view.bim_bus.project,
                            );
                            self.active_canvas_mode = SpatialCanvasMode::EarthGlobe;
                            self.push_trace("Returned to 3D Real Earth viewport", true);
                        }
                        "fit" => {
                            universal_canvas.fit_active_ortho_2d_view(&build_view.bim_bus.project);
                            self.push_trace("Fitted orthographic 2D sheet to BIM extents", true);
                        }
                        "" | "plan" => {
                            if let Some(lvl_tok) = tokens.get(1) {
                                if let Ok(idx) = lvl_tok.parse::<usize>() {
                                    let max_lvl =
                                        build_view.bim_bus.project.levels.len().saturating_sub(1);
                                    universal_canvas.ortho_2d.active_level_idx = idx.min(max_lvl);
                                }
                            }
                            universal_canvas.set_ortho_2d_view(
                                Ortho2DViewMode::FloorPlan,
                                &build_view.bim_bus.project,
                            );
                            let (_, lname, elev) = universal_canvas
                                .ortho_2d
                                .resolved_active_level(&build_view.bim_bus.project);
                            self.push_trace(
                                format!("Opened 2D Floor Plan: {lname} ({:+.2} m)", elev * 0.001),
                                true,
                            );
                        }
                        "elev" | "elevation" => {
                            let dir = tokens.get(1).map(String::as_str).unwrap_or("s");
                            let mode = match dir {
                                "n" | "north" => Ortho2DViewMode::ElevationNorth,
                                "e" | "east" => Ortho2DViewMode::ElevationEast,
                                "w" | "west" => Ortho2DViewMode::ElevationWest,
                                _ => Ortho2DViewMode::ElevationSouth,
                            };
                            universal_canvas.set_ortho_2d_view(mode, &build_view.bim_bus.project);
                            self.push_trace(format!("Opened {}", mode.display_name()), true);
                        }
                        "sec" | "section" => {
                            let axis = tokens.get(1).map(String::as_str).unwrap_or("x");
                            let mode = if axis == "y" {
                                Ortho2DViewMode::SectionY
                            } else {
                                Ortho2DViewMode::SectionX
                            };
                            if let Some(off_tok) = tokens.get(2) {
                                if let Ok(off_m) = off_tok.parse::<f64>() {
                                    universal_canvas.ortho_2d.section_cut_offset_mm =
                                        off_m * 1000.0;
                                }
                            }
                            universal_canvas.set_ortho_2d_view(mode, &build_view.bim_bus.project);
                            self.push_trace(
                                format!(
                                    "Opened {} @ {:+.1} m",
                                    mode.display_name(),
                                    universal_canvas.ortho_2d.section_cut_offset_mm * 0.001
                                ),
                                true,
                            );
                        }
                        "dcr" => {
                            let val = match tokens.get(1).map(String::as_str) {
                                Some("on") | Some("true") | Some("1") => true,
                                Some("off") | Some("false") | Some("0") => false,
                                _ => !universal_canvas.ortho_2d.show_dcr_colors,
                            };
                            universal_canvas.ortho_2d.show_dcr_colors = val;
                            self.push_trace(
                                format!(
                                    "2D Ortho DCR coloring: {}",
                                    if val { "ON" } else { "OFF" }
                                ),
                                true,
                            );
                        }
                        "tags" => {
                            let val = match tokens.get(1).map(String::as_str) {
                                Some("on") | Some("true") | Some("1") => true,
                                Some("off") | Some("false") | Some("0") => false,
                                _ => !universal_canvas.ortho_2d.show_member_tags,
                            };
                            universal_canvas.ortho_2d.show_member_tags = val;
                            self.push_trace(
                                format!(
                                    "2D Ortho member tags: {}",
                                    if val { "ON" } else { "OFF" }
                                ),
                                true,
                            );
                        }
                        "dims" => {
                            let val = match tokens.get(1).map(String::as_str) {
                                Some("on") | Some("true") | Some("1") => true,
                                Some("off") | Some("false") | Some("0") => false,
                                _ => !universal_canvas.ortho_2d.show_auto_dimensions,
                            };
                            universal_canvas.ortho_2d.show_auto_dimensions = val;
                            self.push_trace(
                                format!(
                                    "2D Ortho auto exterior dimensions: {}",
                                    if val { "ON" } else { "OFF" }
                                ),
                                true,
                            );
                        }
                        "sync" => {
                            if let Some(off_mm) = universal_canvas.sync_section_cut_from_last_section_mark() {
                                universal_canvas.fit_active_ortho_2d_view(&build_view.bim_bus.project);
                                self.push_trace(
                                    format!(
                                        "Synced {} to SectionMark @ {:+.2} m",
                                        universal_canvas.ortho_2d.mode.display_name(),
                                        off_mm * 0.001
                                    ),
                                    true,
                                );
                            } else {
                                self.push_trace("No SectionMark line found on canvas to sync", false);
                            }
                        }
                        "svg" => {
                            let svg = crate::views::universal_canvas::render_ortho_2d_sheet_svg(
                                &build_view.bim_bus.project,
                                &universal_canvas.ortho_2d,
                                members,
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
                            match crate::core::web_bridge::save_text_file(
                                &fname,
                                &svg,
                                "image/svg+xml",
                            ) {
                                Ok(_) => self.push_trace(
                                    format!("Exported pure-vector A3 SVG: {fname} ({} bytes)", svg.len()),
                                    true,
                                ),
                                Err(e) => self.push_trace(format!("SVG export failed: {e}"), false),
                            }
                        }
                        _ => {
                            self.push_trace(
                                "Usage: /view2d [earth|plan [lvl]|elev s|n|e|w|sec x|y [m]|dcr|tags|dims|sync|svg|fit]",
                                false,
                            );
                        }
                    }
                }
                "/compass" | "/north" | "/tilt" => {
                    let arg_l = arg.trim().to_ascii_lowercase();
                    if arg_l.is_empty() || arg_l == "north" || arg_l == "reset" {
                        universal_canvas.earth_world.camera.reset_north_smooth();
                        self.push_trace("Aligning compass heading smoothly to True North (0°)", true);
                    } else if arg_l == "2d" || arg_l == "top" || arg_l == "nadir" {
                        universal_canvas
                            .earth_world
                            .camera
                            .set_orientation_smooth(None, Some(0.0));
                        self.push_trace("Transitioning smoothly to top-down 2D nadir view (0° tilt)", true);
                    } else if arg_l == "3d" || arg_l == "oblique" {
                        universal_canvas
                            .earth_world
                            .camera
                            .set_orientation_smooth(None, Some(38.0));
                        self.push_trace("Transitioning smoothly to 3D oblique view (38° tilt)", true);
                    } else if let Some(rest) = arg_l.strip_prefix("tilt") {
                        if let Ok(deg) = rest.trim().parse::<f32>() {
                            let clamped = deg.clamp(0.0, 65.0);
                            universal_canvas
                                .earth_world
                                .camera
                                .set_orientation_smooth(None, Some(clamped));
                            self.push_trace(
                                format!("Transitioning camera tilt smoothly to {clamped:.1}°"),
                                true,
                            );
                        } else {
                            self.push_trace("Usage: /compass tilt <0..65>", false);
                        }
                    } else if let Some(rest) = arg_l.strip_prefix("heading") {
                        if let Ok(deg) = rest.trim().parse::<f32>() {
                            let h = deg.rem_euclid(360.0);
                            universal_canvas
                                .earth_world
                                .camera
                                .set_orientation_smooth(Some(h), None);
                            self.push_trace(
                                format!("Rotating camera heading smoothly to {h:.1}°"),
                                true,
                            );
                        } else {
                            self.push_trace("Usage: /compass heading <0..360>", false);
                        }
                    } else if let Ok(deg) = arg_l.parse::<f32>() {
                        let h = deg.rem_euclid(360.0);
                        universal_canvas
                            .earth_world
                            .camera
                            .set_orientation_smooth(Some(h), None);
                        self.push_trace(
                            format!("Rotating camera heading smoothly to {h:.1}°"),
                            true,
                        );
                    } else {
                        self.push_trace(
                            "Usage: /compass [north|2d|3d|tilt <deg>|heading <deg>]",
                            false,
                        );
                    }
                }
                "/site-parcel" | "/parcel" | "/pick-site" | "/set-site" => {
                    let arg_trim = arg.trim();
                    let arg_l = arg_trim.to_ascii_lowercase();
                    if arg_l.is_empty() || arg_l == "pick" || arg_l == "draw" {
                        self.active_canvas_mode = SpatialCanvasMode::EarthGlobe;
                        universal_canvas.start_site_parcel_pick();
                        self.push_trace(
                            "Site Parcel Pick enabled — click lot corners on Real Earth (click P1 / Enter to close)",
                            true,
                        );
                    } else if arg_l == "clear" || arg_l == "reset" {
                        let restored = universal_canvas.clear_active_site_parcel();
                        self.push_trace(
                            format!("Cleared active site parcel (restored {restored} OSM building(s))"),
                            true,
                        );
                    } else if arg_l == "osm" || arg_l == "redevelop" {
                        let center = universal_canvas.world_map.center_lat_lon;
                        if let Some(msg) = universal_canvas
                            .pick_osm_building_as_redevelopment_parcel(center.0, center.1)
                        {
                            self.push_trace(msg, true);
                        } else {
                            self.push_trace(
                                "No cached OSM building footprint under current view center",
                                false,
                            );
                        }
                    } else if let Some(rest) = arg_l.strip_prefix("setback") {
                        if let Ok(sb) = rest.trim().parse::<f64>() {
                            universal_canvas.parcel_setback_m = sb.clamp(0.0, 40.0);
                            if let Some(existing) = universal_canvas.active_site_parcel.clone() {
                                if let Some(rebuilt) =
                                    crate::core::gis::build_site_parcel_from_lat_lon(
                                        &existing.name,
                                        &existing.polygon_lat_lon,
                                        universal_canvas.parcel_setback_m,
                                        existing.source_osm_way_id,
                                    )
                                {
                                    let msg = universal_canvas.commit_site_parcel(rebuilt);
                                    self.push_trace(msg, true);
                                }
                            } else {
                                self.push_trace(
                                    format!(
                                        "Site parcel setback set to {:.1} m",
                                        universal_canvas.parcel_setback_m
                                    ),
                                    true,
                                );
                            }
                        } else {
                            self.push_trace("Usage: /site-parcel setback <meters>", false);
                        }
                    } else if let Some(rest) = arg_l.strip_prefix("grade") {
                        let elev = rest.trim().parse::<f32>().ok();
                        if let Some(msg) = universal_canvas.regrade_active_site_parcel(elev) {
                            self.push_trace(msg, true);
                        } else {
                            self.push_trace(
                                "No active site parcel — use `/site-parcel 30x25` or `/site-parcel pick` first",
                                false,
                            );
                        }
                    } else {
                        // Parse `<W>x<D>[@<deg>]`
                        let normalized = arg_l.replace('×', "x");
                        let (dim_part, az_deg) = match normalized.split_once('@') {
                            Some((d, a)) => (d.trim(), a.trim().parse::<f64>().unwrap_or(0.0)),
                            None => (normalized.as_str(), 0.0),
                        };
                        if let Some((ws, ds)) = dim_part.split_once('x') {
                            if let (Ok(w), Ok(d)) =
                                (ws.trim().parse::<f64>(), ds.trim().parse::<f64>())
                            {
                                self.active_canvas_mode = SpatialCanvasMode::EarthGlobe;
                                universal_canvas.globe_mode = true;
                                if let Some(msg) =
                                    universal_canvas.create_quick_rect_site_parcel(w, d, az_deg)
                                {
                                    self.push_trace(msg, true);
                                } else {
                                    self.push_trace(
                                        "Failed to construct site parcel from dimensions",
                                        false,
                                    );
                                }
                            } else {
                                self.push_trace(
                                    "Usage: /site-parcel [pick|30x25@15|osm|grade [elev]|setback <m>|clear]",
                                    false,
                                );
                            }
                        } else {
                            self.push_trace(
                                "Usage: /site-parcel [pick|30x25@15|osm|grade [elev]|setback <m>|clear]",
                                false,
                            );
                        }
                    }
                }
                "/earth-cache" | "/map-cache" | "/tile-cache" => {
                    let arg_l = arg.trim().to_ascii_lowercase();
                    if arg_l == "clear" {
                        let (i, d, o) = universal_canvas.clear_all_earth_tile_caches();
                        self.push_trace(
                            format!("Cleared Real Earth caches ({i} imagery, {d} DEM, {o} OSM + persistent IDB)"),
                            true,
                        );
                    } else {
                        let stats = crate::core::web_bridge::earth_tile_cache_stats();
                        self.push_trace(
                            format!(
                                "Earth Cache — RAM: {} img / {} DEM / {} OSM | IDB: {} tiles ({:.2} MB, {} hits, {} fetches)",
                                universal_canvas.earth_tile_atlas.loaded_tile_count(),
                                universal_canvas.earth_dem_cache.loaded_tile_count(),
                                universal_canvas.earth_osm_cache.loaded_tile_count(),
                                stats.total_tiles(),
                                stats.formatted_size_mb(),
                                stats.cache_hits,
                                stats.network_fetches
                            ),
                            true,
                        );
                    }
                }
                "/osm-3d" | "/osm-live" | "/context-3d" => {
                    let arg_l = arg.trim().to_ascii_lowercase();
                    match arg_l.as_str() {
                        "on" => {
                            universal_canvas.earth_osm_cache.enabled = true;
                            self.push_trace("Live 3D OSM context streaming enabled", true);
                        }
                        "off" => {
                            universal_canvas.earth_osm_cache.enabled = false;
                            self.push_trace("Live 3D OSM context streaming disabled", true);
                        }
                        "buildings" | "bldg" => {
                            universal_canvas.earth_osm_cache.show_buildings =
                                !universal_canvas.earth_osm_cache.show_buildings;
                            self.push_trace(
                                format!(
                                    "3D OSM Buildings {}",
                                    if universal_canvas.earth_osm_cache.show_buildings {
                                        "ON"
                                    } else {
                                        "OFF"
                                    }
                                ),
                                true,
                            );
                        }
                        "roads" | "road" => {
                            universal_canvas.earth_osm_cache.show_roads =
                                !universal_canvas.earth_osm_cache.show_roads;
                            self.push_trace(
                                format!(
                                    "3D OSM Roads {}",
                                    if universal_canvas.earth_osm_cache.show_roads {
                                        "ON"
                                    } else {
                                        "OFF"
                                    }
                                ),
                                true,
                            );
                        }
                        "water" | "rivers" => {
                            universal_canvas.earth_osm_cache.show_waterways =
                                !universal_canvas.earth_osm_cache.show_waterways;
                            self.push_trace(
                                format!(
                                    "3D OSM Waterways {}",
                                    if universal_canvas.earth_osm_cache.show_waterways {
                                        "ON"
                                    } else {
                                        "OFF"
                                    }
                                ),
                                true,
                            );
                        }
                        "clear" => {
                            universal_canvas.earth_osm_cache.clear_cache();
                            self.push_trace("Cleared cached 3D OSM context tiles", true);
                        }
                        _ => {
                            universal_canvas.earth_osm_cache.enabled =
                                !universal_canvas.earth_osm_cache.enabled;
                            self.push_trace(
                                format!(
                                    "Live 3D OSM context {}",
                                    if universal_canvas.earth_osm_cache.enabled {
                                        "ON"
                                    } else {
                                        "OFF"
                                    }
                                ),
                                true,
                            );
                        }
                    }
                }
                "/contours" | "/dem-contours" => {
                    let arg_l = arg.trim().to_ascii_lowercase();
                    if arg_l == "on" {
                        universal_canvas.live_dem_contours_enabled = true;
                    } else if arg_l == "off" {
                        universal_canvas.live_dem_contours_enabled = false;
                    } else if let Ok(v) = arg_l.parse::<f32>() {
                        if v.is_finite() {
                            universal_canvas.live_dem_contour_interval_m = v.clamp(0.5, 100.0);
                            universal_canvas.live_dem_contours_enabled = true;
                        }
                    } else {
                        universal_canvas.live_dem_contours_enabled =
                            !universal_canvas.live_dem_contours_enabled;
                    }
                    universal_canvas.terrain_analysis_cache_hash = 0;
                    if universal_canvas.live_dem_contours_enabled {
                        universal_canvas.refresh_live_terrain_analysis_if_needed();
                        let segs = universal_canvas
                            .cached_live_contours
                            .as_ref()
                            .map_or(0, |c| c.segments.len());
                        self.push_trace(
                            format!(
                                "Live DEM contours ON ({:.1} m interval, {segs} segments)",
                                universal_canvas.live_dem_contour_interval_m
                            ),
                            true,
                        );
                    } else {
                        self.push_trace("Live DEM contours OFF", true);
                    }
                }
                "/slope-map" | "/slope-hazard" | "/slope" => {
                    let arg_l = arg.trim().to_ascii_lowercase();
                    if arg_l == "on" {
                        universal_canvas.live_slope_hazard_enabled = true;
                    } else if arg_l == "off" {
                        universal_canvas.live_slope_hazard_enabled = false;
                    } else {
                        universal_canvas.live_slope_hazard_enabled =
                            !universal_canvas.live_slope_hazard_enabled;
                    }
                    universal_canvas.terrain_analysis_cache_hash = 0;
                    if universal_canvas.live_slope_hazard_enabled {
                        universal_canvas.refresh_live_terrain_analysis_if_needed();
                        if let Some(ref g) = universal_canvas.cached_slope_hazard {
                            self.push_trace(
                                format!(
                                    "SNI 8460 Slope Map ON · <15° {:.0}% · 15-30° {:.0}% · >30° {:.0}% (Max {:.1}°)",
                                    g.pct_flat, g.pct_moderate, g.pct_steep, g.max_slope_deg
                                ),
                                true,
                            );
                        } else {
                            self.push_trace("SNI 8460 Slope Map ON", true);
                        }
                    } else {
                        self.push_trace("SNI 8460 Slope Map OFF", true);
                    }
                }
                "/terrain-profile" | "/cut-fill-profile" => {
                    let arg_l = arg.trim().to_ascii_lowercase();
                    if arg_l == "off" || arg_l == "clear" {
                        universal_canvas.terrain_profile_enabled = false;
                        universal_canvas.active_terrain_profile = None;
                        self.push_trace("Terrain elevation profile cleared", true);
                    } else if arg_l.is_empty() && universal_canvas.terrain_profile_enabled {
                        universal_canvas.terrain_profile_enabled = false;
                        universal_canvas.active_terrain_profile = None;
                        self.push_trace("Terrain elevation profile OFF", true);
                    } else {
                        let explicit_len = arg_l.parse::<f64>().ok().filter(|v| v.is_finite());
                        let prof = universal_canvas.generate_terrain_profile(explicit_len);
                        self.push_trace(
                            format!(
                                "{} ({:.0}m) · {:.1}..{:.1}m · Max {:.1}° · Cut {:.1} / Fill {:.1} m²",
                                prof.label,
                                prof.total_length_m,
                                prof.min_elev_m,
                                prof.max_elev_m,
                                prof.max_slope_deg,
                                prof.cut_area_m2,
                                prof.fill_area_m2
                            ),
                            true,
                        );
                    }
                }
                "/dem-3d" | "/terrain-3d" | "/relief" => {
                    let arg_l = arg.trim().to_ascii_lowercase();
                    if arg_l == "on" {
                        universal_canvas.earth_dem_cache.enabled = true;
                        self.push_trace("Live 3D DEM relief enabled (AWS Terrarium)", true);
                    } else if arg_l == "off" {
                        universal_canvas.earth_dem_cache.enabled = false;
                        self.push_trace("Live 3D DEM relief disabled (flat ellipsoid)", true);
                    } else if arg_l == "tin" {
                        if let Some((min_e, max_e)) =
                            universal_canvas.extract_site_tin_from_live_dem(260.0)
                        {
                            self.push_trace(
                                format!("Extracted live DEM site TIN ({min_e:.1}..{max_e:.1} m)"),
                                true,
                            );
                        } else {
                            self.push_trace(
                                "No cached live DEM tiles at site yet — zoom closer or load /real-earth",
                                false,
                            );
                        }
                    } else if let Ok(val) = arg_l.parse::<f32>() {
                        universal_canvas.earth_dem_cache.enabled = true;
                        universal_canvas
                            .earth_dem_cache
                            .set_vertical_exaggeration(val);
                        self.push_trace(
                            format!(
                                "3D DEM vertical exaggeration set to {:.1}x",
                                universal_canvas.earth_dem_cache.vertical_exaggeration
                            ),
                            true,
                        );
                    } else {
                        universal_canvas.earth_dem_cache.enabled =
                            !universal_canvas.earth_dem_cache.enabled;
                        self.push_trace(
                            format!(
                                "Live 3D DEM relief {}",
                                if universal_canvas.earth_dem_cache.enabled {
                                    "ON"
                                } else {
                                    "OFF"
                                }
                            ),
                            true,
                        );
                    }
                }
                "/basemap" | "/sat" | "/imagery" | "/map-layer" => {
                    use crate::core::gis::RealEarthBasemapMode;
                    let next = if let Some(m) = RealEarthBasemapMode::from_token(&arg) {
                        m
                    } else if cmd == "/sat" || cmd == "/imagery" {
                        RealEarthBasemapMode::Satellite
                    } else {
                        universal_canvas.real_earth_basemap.cycle_next()
                    };
                    universal_canvas.real_earth_basemap = next;
                    universal_canvas
                        .earth_tile_atlas
                        .clear_for_basemap_switch(next);
                    self.active_canvas_mode = SpatialCanvasMode::EarthGlobe;
                    universal_canvas.globe_mode = true;
                    self.push_trace(format!("Real Earth basemap: {}", next.display_name()), true);
                }
                "/earth" | "/globe" | "/planet" => {
                    self.active_canvas_mode = SpatialCanvasMode::EarthGlobe;
                    universal_canvas.globe_mode = true;
                    universal_canvas.active_tool = UniversalCanvasTool::SelectPan;
                    universal_canvas.earth_bim_author.active_tool =
                        crate::views::universal_canvas::EarthBimTool::None;
                    let arg_l = arg.to_lowercase();
                    if let Some(m) = crate::core::gis::RealEarthBasemapMode::from_token(&arg_l) {
                        universal_canvas.real_earth_basemap = m;
                        universal_canvas
                            .earth_tile_atlas
                            .clear_for_basemap_switch(m);
                        self.push_trace(format!("Real Earth basemap: {}", m.display_name()), true);
                    } else if cmd == "/planet"
                        || matches!(arg_l.as_str(), "full" | "overview" | "world" | "planet" | "all")
                    {
                        let focus_lon = universal_canvas.world_map.center_lat_lon.1;
                        universal_canvas.earth_world.camera.tilt_deg = 12.0;
                        universal_canvas.earth_world.camera.heading_deg = 0.0;
                        universal_canvas.earth_world.show_atmosphere = true;
                        universal_canvas.earth_world.show_hotspots = true;
                        universal_canvas.earth_world.start_fly_to(
                            &universal_canvas.world_map,
                            4.0,
                            focus_lon,
                            1.55,
                            "Full Planet Earth",
                        );
                        self.push_trace("Framed Full Planet 3D Vector Earth", true);
                    } else {
                        self.push_trace("Focused 3D Earth Globe", true);
                    }
                }
                "/draft-fillet" | "/fa" => {
                    let r = arg.parse::<f64>().unwrap_or(universal_canvas.active_fillet_radius_mm);
                    universal_canvas.active_fillet_radius_mm = r.clamp(50.0, 5000.0);
                    let ok = universal_canvas.fillet_selected_lines(universal_canvas.active_fillet_radius_mm);
                    self.push_trace(
                        if ok { format!("Filleted corner (R={r:.0} mm)") } else { "Select 2 non-parallel lines.".to_string() },
                        ok,
                    );
                }
                "/draft-chamfer" | "/ch" => {
                    let d = arg.parse::<f64>().unwrap_or(universal_canvas.active_fillet_radius_mm);
                    let ok = universal_canvas.chamfer_selected_lines(d.clamp(50.0, 5000.0));
                    self.push_trace(
                        if ok { format!("Chamfered corner ({d:.0} mm)") } else { "Select 2 non-parallel lines.".to_string() },
                        ok,
                    );
                }
                "/draft-align" | "/al" => {
                    use crate::views::universal_canvas::AlignMode;
                    let n = match arg.to_lowercase().as_str() {
                        "right" | "r" => universal_canvas.align_selected_mode(AlignMode::Right),
                        "center" | "cx" => universal_canvas.align_selected_mode(AlignMode::CenterX),
                        "top" | "t" => universal_canvas.align_selected_mode(AlignMode::Top),
                        "bottom" | "b" => universal_canvas.align_selected_mode(AlignMode::Bottom),
                        "cy" => universal_canvas.align_selected_mode(AlignMode::CenterY),
                        "distx" => universal_canvas.distribute_selected_horizontally(),
                        "disty" => universal_canvas.distribute_selected_vertically(),
                        _ => universal_canvas.align_selected_mode(AlignMode::Left),
                    };
                    self.push_trace(format!("Aligned/Distributed {n} entities"), n > 0);
                }
                "/draft-scale" | "/re" => {
                    let k = arg.parse::<f64>().unwrap_or(1.25);
                    let ok = universal_canvas.scale_selected_or_last(k);
                    self.push_trace(format!("Scaled 2D selection {k:.2}×"), ok);
                }
                "/draft-pick-bim" | "/pl" => {
                    let n = universal_canvas.pick_bim_edges_to_sketch(&build_view.bim_bus.project);
                    self.push_trace(format!("Picked +{n} BIM edges to 2D sketch"), n > 0);
                }
                "/draft-polar" => {
                    let mut sp = arg.split_whitespace();
                    let count = sp.next().and_then(|s| s.parse::<usize>().ok()).unwrap_or(6);
                    let rad = sp.next().and_then(|s| s.parse::<f64>().ok()).unwrap_or(3000.0);
                    let n = universal_canvas.radial_array_selected_or_last(count, rad);
                    self.push_trace(format!("Polar arrayed +{n} copies ({count}×R={rad:.0} mm)"), n > 0);
                }
                "/draft-pin" | "/pn" => {
                    let (p, u) = universal_canvas.toggle_pin_selected();
                    self.push_trace(format!("Pinned +{p} / Unpinned +{u}"), p + u > 0);
                }
                "/draft-flip" => {
                    let ok = universal_canvas.flip_selected_entities();
                    self.push_trace("Flipped 2D selection orientation", ok);
                }
                "/draft-similar" | "/sa" => {
                    let n = universal_canvas.select_similar();
                    self.push_trace(format!("Selected {n} similar entities"), n > 0);
                }
                "/xl" | "/xline" => {
                    universal_canvas.active_tool = crate::views::universal_canvas::UniversalCanvasTool::XLine;
                    self.push_trace("AutoCAD Construction Line (XL) active", true);
                }
                "/ray" => {
                    universal_canvas.active_tool = crate::views::universal_canvas::UniversalCanvasTool::Ray;
                    self.push_trace("AutoCAD Ray active", true);
                }
                "/po" | "/point" => {
                    universal_canvas.active_tool = crate::views::universal_canvas::UniversalCanvasTool::NodePoint;
                    self.push_trace("AutoCAD Node Point (PO) active", true);
                }
                "/do" | "/donut" => {
                    universal_canvas.active_tool = crate::views::universal_canvas::UniversalCanvasTool::Donut;
                    self.push_trace("AutoCAD Donut (DO) active", true);
                }
                "/wi" | "/wipeout" => {
                    universal_canvas.active_tool = crate::views::universal_canvas::UniversalCanvasTool::Wipeout;
                    self.push_trace("AutoCAD Wipeout (WI) active", true);
                }
                "/mt" | "/mtext" => {
                    universal_canvas.active_tool = crate::views::universal_canvas::UniversalCanvasTool::MText;
                    self.push_trace("AutoCAD MText (MT) active", true);
                }
                "/ex" | "/extend" => {
                    let ok = universal_canvas.extend_line_to_boundary();
                    self.push_trace(if ok { "Extended Line to boundary" } else { "No crossing boundary ahead." }, ok);
                }
                "/len" | "/lengthen" => {
                    let d = arg.parse::<f64>().unwrap_or(500.0);
                    let ok = universal_canvas.lengthen_selected_line(d);
                    self.push_trace(format!("Lengthened Line {d:+.0} mm"), ok);
                }
                "/br" | "/break" => {
                    let g = arg.parse::<f64>().unwrap_or(400.0);
                    let ok = universal_canvas.break_line_gap(g);
                    self.push_trace(format!("Broke Line ({g:.0} mm gap)"), ok);
                }
                "/pu" | "/purge" => {
                    let n = universal_canvas.purge_degenerate_entities();
                    self.push_trace(format!("Purged {n} degenerate entities"), true);
                }
                "/aa" | "/area" | "/list" => {
                    let (a, l, c) = universal_canvas.area_perimeter_inquiry();
                    self.push_trace(format!("Inquiry ({c}): Area {a:.2} m² · Len {l:.2} m"), true);
                }
                "/landscape" | "/bay" => {
                    self.active_canvas_mode = SpatialCanvasMode::EarthGlobe;
                    universal_canvas.globe_mode = true;
                    universal_canvas.apply_landscape_preset(
                        crate::core::gis::DemTerrainPreset::ArchipelagoBayAndVolcano,
                    );
                    actions.fit_camera = true;
                    self.push_trace(
                        "Loaded Realistic Bay, Beach & Volcanic Peak Landscape + Coastal Ocean",
                        true,
                    );
                }
                "/fjord" => {
                    self.active_canvas_mode = SpatialCanvasMode::EarthGlobe;
                    universal_canvas.globe_mode = true;
                    universal_canvas.apply_landscape_preset(
                        crate::core::gis::DemTerrainPreset::FjordRiverValley,
                    );
                    actions.fit_camera = true;
                    self.push_trace(
                        "Loaded Realistic Alpine Fjord River Valley Landscape",
                        true,
                    );
                }
                "/island" => {
                    self.active_canvas_mode = SpatialCanvasMode::EarthGlobe;
                    universal_canvas.globe_mode = true;
                    universal_canvas.apply_landscape_preset(
                        crate::core::gis::DemTerrainPreset::CoastalIslandMetropolis,
                    );
                    actions.fit_camera = true;
                    self.push_trace(
                        "Loaded Realistic Coastal Island Harbor Landscape",
                        true,
                    );
                }
                "/sculpt" | "/raise" => {
                    universal_canvas.set_terrain_sculpt_brush(Some(
                        crate::core::gis::TerrainSculptBrush::Raise,
                    ));
                    self.push_trace("Activated 3D Terrain Raise Brush", true);
                }
                "/lower" => {
                    universal_canvas.set_terrain_sculpt_brush(Some(
                        crate::core::gis::TerrainSculptBrush::Lower,
                    ));
                    self.push_trace("Activated 3D Terrain Lower Brush", true);
                }
                "/flatten" => {
                    if let Ok(z) = arg.parse::<f32>() {
                        universal_canvas.terrain_sculpt.target_flatten_z_m = z.clamp(-20.0, 200.0);
                        universal_canvas.terrain_sculpt.auto_sample_flatten = false;
                    } else {
                        universal_canvas.terrain_sculpt.auto_sample_flatten = true;
                    }
                    universal_canvas.set_terrain_sculpt_brush(Some(
                        crate::core::gis::TerrainSculptBrush::Flatten,
                    ));
                    self.push_trace("Activated 3D Terrain Flatten Pad Brush", true);
                }
                "/smooth" => {
                    universal_canvas.set_terrain_sculpt_brush(Some(
                        crate::core::gis::TerrainSculptBrush::Smooth,
                    ));
                    self.push_trace("Activated 3D Terrain Smooth Brush", true);
                }
                "/carve" => {
                    universal_canvas.set_terrain_sculpt_brush(Some(
                        crate::core::gis::TerrainSculptBrush::CarveWater,
                    ));
                    self.push_trace("Activated 3D Carve Sea / River Channel Brush", true);
                }
                "/sealevel" => {
                    if let Ok(sl) = arg.parse::<f32>() {
                        universal_canvas.sea_level_m = sl.clamp(-10.0, 20.0);
                        universal_canvas.show_terrain_contours = true;
                        universal_canvas.realistic_landscape_enabled = true;
                        universal_canvas.show_water_surface = true;
                        universal_canvas.ensure_site_tin_generated();
                        self.push_trace(
                            format!("Adjusted Sea Level datum to {:+.2} m MSL", universal_canvas.sea_level_m),
                            true,
                        );
                    } else {
                        self.push_trace("Usage: /sealevel <elevation_m>", false);
                    }
                }
                "/sculpt-ifcx" => {
                    match universal_canvas.export_site_terraform_ifcx(&build_view.bim_bus.project) {
                        Ok(dest) => {
                            self.push_trace(format!("Exported IfcSite Terraform IFCX -> {dest}"), true);
                        }
                        Err(err) => {
                            self.push_trace(format!("IfcSite IFCX export failed: {err}"), false);
                        }
                    }
                }
                "/road-curve" => {
                    universal_canvas.set_road_author_mode(
                        false,
                        crate::core::gis::RoadDrawMode::CurvedSpline,
                    );
                    self.push_trace("Activated 3-Click Curved Bézier Road Tool", true);
                }
                "/road-straight" => {
                    universal_canvas.set_road_author_mode(
                        false,
                        crate::core::gis::RoadDrawMode::Straight,
                    );
                    self.push_trace("Activated Straight Terrain Road Tool", true);
                }
                "/bridge-curve" => {
                    universal_canvas.set_road_author_mode(
                        true,
                        crate::core::gis::RoadDrawMode::CurvedSpline,
                    );
                    self.push_trace("Activated Curved Cable-Stayed IfcBridge Tool", true);
                }
                "/road-demo" => {
                    universal_canvas.synthesize_demo_coastal_highway();
                    actions.fit_camera = true;
                    self.push_trace(
                        "Synthesized Curved Coastal Highway + Auto-Bridge Demo",
                        true,
                    );
                }
                "/zone-res" => {
                    let d = universal_canvas.city_scene.active_zone_density;
                    universal_canvas
                        .set_zone_author_mode(crate::core::gis::IfcxZoneKind::Residential, d);
                    self.push_trace("Equipped Road-Snapped Residential Zoning Brush", true);
                }
                "/zone-com" => {
                    let d = universal_canvas.city_scene.active_zone_density;
                    universal_canvas
                        .set_zone_author_mode(crate::core::gis::IfcxZoneKind::Commercial, d);
                    self.push_trace("Equipped Road-Snapped Commercial Zoning Brush", true);
                }
                "/zone-ind" => {
                    let d = universal_canvas.city_scene.active_zone_density;
                    universal_canvas
                        .set_zone_author_mode(crate::core::gis::IfcxZoneKind::Industrial, d);
                    self.push_trace("Equipped Road-Snapped Industrial Zoning Brush", true);
                }
                "/zone-park" => {
                    let d = universal_canvas.city_scene.active_zone_density;
                    universal_canvas
                        .set_zone_author_mode(crate::core::gis::IfcxZoneKind::Park, d);
                    self.push_trace("Equipped Urban Park Zoning Brush", true);
                }
                "/auto-zone" => {
                    let cnt = universal_canvas.auto_populate_road_parcels();
                    actions.fit_camera = true;
                    self.push_trace(
                        format!("Auto-Zoned +{cnt} road-snapped parcels & procedural IfcBuildings"),
                        true,
                    );
                }
                "/density" => {
                    let next = match arg.to_ascii_lowercase().as_str() {
                        "low" | "l" => crate::core::gis::ZoneDensityTier::LowDensity,
                        "med" | "medium" | "m" => crate::core::gis::ZoneDensityTier::MediumDensity,
                        "high" | "h" => crate::core::gis::ZoneDensityTier::HighDensity,
                        _ => universal_canvas.city_scene.active_zone_density.cycle_next(),
                    };
                    universal_canvas.city_scene.active_zone_density = next;
                    self.push_trace(format!("Zone Density set to {}", next.label()), true);
                }
                "/living-city" => {
                    universal_canvas.synthesize_full_living_coastal_city();
                    actions.fit_camera = true;
                    self.push_trace("Synthesized Full Living Coastal Metropolis", true);
                }
                "/forests" => {
                    let next = !universal_canvas.city_scene.ambience.show_procedural_forests;
                    universal_canvas.city_scene.ambience.show_procedural_forests = next;
                    self.push_trace(
                        format!(
                            "Procedural Biome Forests {}",
                            if next { "enabled" } else { "hidden" }
                        ),
                        true,
                    );
                }
                "/traffic" => {
                    let next = !universal_canvas.city_scene.ambience.show_animated_traffic;
                    universal_canvas.city_scene.ambience.show_animated_traffic = next;
                    self.push_trace(
                        format!("Animated Road Traffic {}", if next { "enabled" } else { "paused" }),
                        true,
                    );
                }
                "/shadows" => {
                    let arg_low = arg.trim().to_ascii_lowercase();
                    let next = match arg_low.as_str() {
                        "on" | "1" | "true" => true,
                        "off" | "0" | "false" => false,
                        _ => !universal_canvas.hardware_shadows_enabled,
                    };
                    universal_canvas.hardware_shadows_enabled = next;
                    universal_canvas.city_scene.ambience.show_dynamic_shadows = next;
                    self.push_trace(
                        format!(
                            "Hardware WebGPU 2048px PCF Soft Self-Shadows & Cast Shadows {}",
                            if next { "ON" } else { "OFF" }
                        ),
                        true,
                    );
                }
                "/time" => {
                    let lbl = universal_canvas.cycle_living_earth_time_of_day();
                    self.push_trace(format!("Solar Lighting -> {lbl}"), true);
                }
                "/sun" => {
                    let sub = arg.trim();
                    let low = sub.to_ascii_lowercase();
                    if low.is_empty() {
                        let cam = &universal_canvas.earth_world.camera;
                        self.push_trace(
                            format!(
                                "Sun Lighting [{}]: Az {:.0}° · Alt {:.0}° · Clock {:.1}h",
                                if cam.sun_manual_override { "Manual" } else { "Auto" },
                                cam.sun_azimuth_deg,
                                cam.sun_altitude_deg,
                                cam.sun_time_of_day,
                            ),
                            true,
                        );
                    } else if matches!(low.as_str(), "auto" | "reset") {
                        universal_canvas.earth_world.camera.reset_sun_auto();
                        self.push_trace(
                            "Sun lighting returned to astronomical solar-clock mode",
                            true,
                        );
                    } else if low == "noon" {
                        universal_canvas
                            .earth_world
                            .camera
                            .set_sun_angles(180.0, 68.0);
                        self.push_trace("Sun Override: Noon (Az 180° · Alt 68°)", true);
                    } else if matches!(low.as_str(), "dusk" | "golden" | "sunset") {
                        universal_canvas
                            .earth_world
                            .camera
                            .set_sun_angles(262.0, 12.0);
                        self.push_trace("Sun Override: Golden Dusk (Az 262° · Alt 12°)", true);
                    } else if matches!(low.as_str(), "morning" | "dawn") {
                        universal_canvas
                            .earth_world
                            .camera
                            .set_sun_angles(96.0, 26.0);
                        self.push_trace("Sun Override: Morning (Az 96° · Alt 26°)", true);
                    } else if low == "night" {
                        universal_canvas
                            .earth_world
                            .camera
                            .set_sun_angles(290.0, -6.0);
                        self.push_trace("Sun Override: Night (Az 290° · Alt -6°)", true);
                    } else {
                        let nums: Vec<f32> = sub
                            .split(|c: char| c.is_whitespace() || c == ',' || c == ';')
                            .filter(|s| !s.is_empty())
                            .filter_map(|s| s.parse::<f32>().ok())
                            .collect();
                        if let Some(&az) = nums.first() {
                            let alt = nums
                                .get(1)
                                .copied()
                                .unwrap_or(universal_canvas.earth_world.camera.sun_altitude_deg);
                            universal_canvas.earth_world.camera.set_sun_angles(az, alt);
                            let cam = &universal_canvas.earth_world.camera;
                            self.push_trace(
                                format!(
                                    "Sun Override: Az {:.0}° · Alt {:.0}° ({})",
                                    cam.sun_azimuth_deg,
                                    cam.sun_altitude_deg,
                                    cam.lighting_preset_label(),
                                ),
                                true,
                            );
                        } else {
                            self.push_trace(
                                "Usage: `/sun <azimuth> [altitude]` | `morning|noon|dusk|night|auto`",
                                false,
                            );
                        }
                    }
                }
                "/glaze" | "/glazing" => {
                    let sub = arg.trim();
                    let low = sub.to_ascii_lowercase();
                    if low.is_empty() {
                        let cam = &universal_canvas.earth_world.camera;
                        self.push_trace(
                            format!(
                                "PBR Glazing Reflectivity {:.2}x · Sky Dome Intensity {:.2}x",
                                cam.glazing_reflectivity, cam.sky_dome_intensity
                            ),
                            true,
                        );
                    } else if matches!(low.as_str(), "reset" | "default") {
                        universal_canvas
                            .earth_world
                            .camera
                            .set_glazing_and_sky(1.0, 1.0);
                        self.push_trace(
                            "PBR Glazing & Sky Dome reset to 1.00x / 1.00x",
                            true,
                        );
                    } else {
                        let nums: Vec<f32> = sub
                            .split(|c: char| c.is_whitespace() || c == ',' || c == ';')
                            .filter(|s| !s.is_empty())
                            .filter_map(|s| s.parse::<f32>().ok())
                            .collect();
                        if let Some(&refl) = nums.first() {
                            let sky = nums
                                .get(1)
                                .copied()
                                .unwrap_or(universal_canvas.earth_world.camera.sky_dome_intensity);
                            universal_canvas
                                .earth_world
                                .camera
                                .set_glazing_and_sky(refl, sky);
                            let cam = &universal_canvas.earth_world.camera;
                            self.push_trace(
                                format!(
                                    "PBR Glazing {:.2}x · Sky Dome {:.2}x",
                                    cam.glazing_reflectivity, cam.sky_dome_intensity
                                ),
                                true,
                            );
                        } else {
                            self.push_trace(
                                "Usage: `/glaze <reflectivity 0.2..2.0> [sky_intensity 0.35..1.8]` | `reset`",
                                false,
                            );
                        }
                    }
                }
                "/cam" | "/camera" => {
                    let trimmed = arg.trim();
                    let mut parts = trimmed.splitn(2, char::is_whitespace);
                    let verb = parts.next().unwrap_or("").trim().to_ascii_lowercase();
                    let rest = parts.next().unwrap_or("").trim();
                    match verb.as_str() {
                        "" | "list" | "ls" => {
                            if universal_canvas.saved_camera_presets.is_empty() {
                                self.push_trace(
                                    "No saved camera presets yet — use `/cam save <name>`",
                                    true,
                                );
                            } else {
                                let summary = universal_canvas
                                    .saved_camera_presets
                                    .iter()
                                    .map(|p| format!("#{} {}", p.id, p.name))
                                    .collect::<Vec<_>>()
                                    .join(" | ");
                                self.push_trace(format!("Saved Camera Views: {summary}"), true);
                            }
                        }
                        "save" | "add" => {
                            let preset = universal_canvas.capture_camera_preset(rest);
                            self.push_trace(
                                format!(
                                    "Saved 3D Camera View '{}' (#{} · Tilt {:.0}° · Az {:.0}°/Alt {:.0}°)",
                                    preset.name,
                                    preset.id,
                                    preset.tilt_deg,
                                    preset.sun_azimuth_deg,
                                    preset.sun_altitude_deg,
                                ),
                                true,
                            );
                        }
                        "load" | "recall" | "go" => {
                            if rest.is_empty() {
                                self.push_trace("Usage: `/cam load <id|name>`", false);
                            } else if self
                                .recall_saved_camera_preset(build_view, universal_canvas, rest)
                                .is_none()
                            {
                                self.push_trace(
                                    format!("Saved camera view '{rest}' not found"),
                                    false,
                                );
                            }
                        }
                        "delete" | "del" | "rm" => {
                            if let Some(removed) = universal_canvas.delete_camera_preset(rest) {
                                self.push_trace(
                                    format!(
                                        "Deleted Saved Camera View '{}' (#{})",
                                        removed.name, removed.id
                                    ),
                                    true,
                                );
                            } else {
                                self.push_trace(
                                    format!("Saved camera view '{rest}' not found"),
                                    false,
                                );
                            }
                        }
                        _ => {
                            if self
                                .recall_saved_camera_preset(build_view, universal_canvas, trimmed)
                                .is_none()
                            {
                                self.push_trace(
                                    "Usage: `/cam save [name]` | `/cam load <id|name>` | `/cam list` | `/cam delete <id|name>`",
                                    false,
                                );
                            }
                        }
                    }
                }
                "/outlines" => {
                    let sub = arg.trim().to_ascii_lowercase();
                    let next = match sub.as_str() {
                        "" => {
                            if universal_canvas.earth_world.camera.edge_outline_strength > 0.05 {
                                0.0
                            } else {
                                0.48
                            }
                        }
                        "off" | "false" | "hide" => 0.0,
                        "on" | "true" | "show" => 0.48,
                        _ => sub.parse::<f32>().unwrap_or(0.48).clamp(0.0, 1.0),
                    };
                    universal_canvas
                        .earth_world
                        .camera
                        .set_edge_outline_strength(next);
                    self.push_trace(
                        format!(
                            "WebGPU Architectural Edge/Crease Outlines -> {:.0}%",
                            next * 100.0
                        ),
                        true,
                    );
                }
                "/timelapse" => {
                    let parts: Vec<&str> = arg.split_whitespace().collect();
                    let sub = parts.first().map(|s| s.to_ascii_lowercase()).unwrap_or_default();
                    match sub.as_str() {
                        "off" | "stop" | "pause" => {
                            universal_canvas
                                .earth_world
                                .camera
                                .set_sun_timelapse(false, None);
                            self.push_trace("Paused 3D Sun-Path Timelapse", true);
                        }
                        "speed" => {
                            let spd = parts.get(1).and_then(|t| t.parse::<f32>().ok()).unwrap_or(2.0);
                            universal_canvas
                                .earth_world
                                .camera
                                .set_sun_timelapse(true, Some(spd));
                            self.push_trace(
                                format!("Started Sun-Path Timelapse ({spd:.2} hrs/s)"),
                                true,
                            );
                        }
                        "on" | "start" | "play" => {
                            universal_canvas
                                .earth_world
                                .camera
                                .set_sun_timelapse(true, None);
                            self.push_trace("Started 06:00-18:30 Sun-Path Timelapse", true);
                        }
                        _ => {
                            let next = !universal_canvas.earth_world.camera.sun_timelapse_playing;
                            universal_canvas
                                .earth_world
                                .camera
                                .set_sun_timelapse(next, None);
                            self.push_trace(
                                if next {
                                    "Started 06:00-18:30 Sun-Path Timelapse"
                                } else {
                                    "Paused 3D Sun-Path Timelapse"
                                },
                                true,
                            );
                        }
                    }
                }
                "/tour" => {
                    let parts: Vec<&str> = arg.split_whitespace().collect();
                    let sub = parts.first().map(|s| s.to_ascii_lowercase()).unwrap_or_default();
                    match sub.as_str() {
                        "off" | "stop" | "pause" => {
                            universal_canvas.stop_camera_tour();
                            self.push_trace("Stopped 3D Camera Flythrough Tour", true);
                        }
                        "speed" | "secs" => {
                            let secs = parts.get(1).and_then(|t| t.parse::<f32>().ok()).unwrap_or(3.5);
                            let msg = universal_canvas.start_camera_tour(Some(secs));
                            self.push_trace(msg, true);
                        }
                        "on" | "start" | "play" => {
                            let msg = universal_canvas.start_camera_tour(None);
                            self.push_trace(msg, true);
                        }
                        _ => {
                            if universal_canvas.camera_tour_playing {
                                universal_canvas.stop_camera_tour();
                                self.push_trace("Stopped 3D Camera Flythrough Tour", true);
                            } else {
                                let msg = universal_canvas.start_camera_tour(None);
                                self.push_trace(msg, true);
                            }
                        }
                    }
                }
                "/export-city" => {
                    match universal_canvas
                        .export_living_city_ifcx_bundle(&build_view.bim_bus.project)
                    {
                        Ok(dest) => {
                            self.push_trace(
                                format!("Exported Living City IFCX Bundle -> {dest}"),
                                true,
                            );
                        }
                        Err(err) => {
                            self.push_trace(format!("City IFCX export failed: {err}"), false);
                        }
                    }
                }
                "/section" | "/section-box" | "/cut" => {
                    let sub = arg.trim().to_ascii_lowercase();
                    let z_arg = sub.strip_prefix("z ").map(|s| s.trim()).unwrap_or(sub.as_str());
                    if let Ok(z_m) = z_arg.trim_end_matches('m').trim().parse::<f64>() {
                        if z_m.is_finite() {
                            let z_clamped = z_m.clamp(0.5, 120.0);
                            universal_canvas.earth_bim_author.section_cut_elev_m = z_clamped;
                            universal_canvas.earth_bim_author.section_cut_active = true;
                            universal_canvas
                                .section_box
                                .fit_to_bim_project(&build_view.bim_bus.project, 6.0);
                            universal_canvas.section_box.min_enu_m[2] =
                                universal_canvas.section_box.min_enu_m[2].min(z_clamped as f32 - 1.5);
                            universal_canvas.section_box.max_enu_m[2] = z_clamped as f32;
                            universal_canvas.section_box.enabled = true;
                            universal_canvas.section_box.level_cut_mode = true;
                            self.push_trace(
                                format!("Section Cut & 3D Box ON @ Z = {z_clamped:.1}m"),
                                true,
                            );
                        }
                    } else {
                        match sub.as_str() {
                            "on" => {
                                universal_canvas
                                    .section_box
                                    .reset_to_default_fit(&build_view.bim_bus.project);
                                universal_canvas.section_box.show_wireframe = true;
                                universal_canvas.earth_bim_author.section_cut_active = true;
                                self.push_trace(
                                    "3D Section Box & ±X/±Y/±Z Face Handles ON",
                                    true,
                                );
                            }
                            "off" => {
                                universal_canvas.section_box.enabled = false;
                                universal_canvas.section_box.level_cut_mode = false;
                                universal_canvas.earth_bim_author.section_cut_active = false;
                                self.push_trace("3D Section Box & Cut OFF", true);
                            }
                            "fit" | "reset" => {
                                universal_canvas
                                    .section_box
                                    .reset_to_default_fit(&build_view.bim_bus.project);
                                self.push_trace("3D Section Box fitted to active BIM project", true);
                            }
                            "cage" => {
                                let next = !universal_canvas.section_box.show_wireframe;
                                universal_canvas.section_box.show_wireframe = next;
                                if next && !universal_canvas.section_box.enabled {
                                    universal_canvas
                                        .section_box
                                        .reset_to_default_fit(&build_view.bim_bus.project);
                                }
                                self.push_trace(
                                    format!(
                                        "3D Section Box Wireframe Cage & Handles {}",
                                        if next { "ON" } else { "OFF" }
                                    ),
                                    true,
                                );
                            }
                            "site" => {
                                let next = !universal_canvas.section_box.clip_terrain_and_city;
                                universal_canvas.section_box.clip_terrain_and_city = next;
                                if next && !universal_canvas.section_box.enabled {
                                    universal_canvas
                                        .section_box
                                        .fit_to_bim_project(&build_view.bim_bus.project, 6.0);
                                    universal_canvas.section_box.enabled = true;
                                }
                                self.push_trace(
                                    format!(
                                        "Section Box site/city clipping {}",
                                        if next { "enabled" } else { "disabled" }
                                    ),
                                    true,
                                );
                            }
                            _ => {
                                let on = universal_canvas
                                    .toggle_section_box(&build_view.bim_bus.project);
                                universal_canvas.earth_bim_author.section_cut_active = on;
                                self.push_trace(
                                    format!(
                                        "3D Section Box {}",
                                        if on { "enabled" } else { "disabled" }
                                    ),
                                    true,
                                );
                            }
                        }
                    }
                }
                "/level-cut" => {
                    if let Ok(z_m) = arg.trim().parse::<f32>() {
                        universal_canvas
                            .section_box
                            .fit_to_bim_project(&build_view.bim_bus.project, 6.0);
                        universal_canvas.section_box.min_enu_m[2] =
                            universal_canvas.section_box.min_enu_m[2].min(z_m - 1.5);
                        universal_canvas.section_box.max_enu_m[2] = z_m;
                        universal_canvas.section_box.enabled = true;
                        universal_canvas.section_box.level_cut_mode = true;
                        self.push_trace(format!("Active Level Cut Plane -> Z <= {z_m:+.2} m"), true);
                    } else {
                        let on = universal_canvas
                            .toggle_level_cut(&build_view.bim_bus.project, self.active_story_idx);
                        self.push_trace(
                            format!(
                                "Active Level Cut Plane {}",
                                if on {
                                    format!("-> Z <= {:+.2} m", universal_canvas.section_box.max_enu_m[2])
                                } else {
                                    "disabled".to_string()
                                }
                            ),
                            true,
                        );
                    }
                }
                "/section-reset" => {
                    universal_canvas
                        .section_box
                        .fit_to_bim_project(&build_view.bim_bus.project, 2.5);
                    universal_canvas.section_box.enabled = false;
                    universal_canvas.section_box.level_cut_mode = false;
                    universal_canvas.section_box.clip_terrain_and_city = false;
                    self.push_trace("3D Section Box reset and disabled", true);
                }
                "/model" => {
                    let sub = arg.trim();
                    let sub_low = sub.to_ascii_lowercase();
                    if sub.is_empty() {
                        let model_lbl = self.active_model_display_label();
                        let api_id = self.active_gemini_model_id();
                        self.push_trace(
                            format!("Active AI Model: {model_lbl} (Gemini ID: {api_id})"),
                            true,
                        );
                    } else if matches!(
                        sub_low.as_str(),
                        "eigenthink" | "webllm" | "qwen" | "qwen3.5" | "local"
                    ) {
                        self.webllm_user_overrode_model = false;
                        self.agent_model = AgentModelChoice::WebLlmLocal;
                        self.push_trace(
                            format!("AI Model switched -> {}", self.active_model_display_label()),
                            true,
                        );
                    } else if matches!(sub_low.as_str(), "eigenai" | "pro-fem" | "fem") {
                        self.webllm_user_overrode_model = true;
                        self.agent_model = AgentModelChoice::EigenAiProFem;
                        self.push_trace("AI Model switched -> EigenAI Pro (FEM+EigenGate)", true);
                    } else if sub_low == "flash" {
                        self.webllm_user_overrode_model = true;
                        self.agent_model = AgentModelChoice::Gemini25Flash;
                        self.push_trace("AI Model switched -> Gemini 2.5 Flash", true);
                    } else if sub_low == "pro" {
                        self.webllm_user_overrode_model = true;
                        self.agent_model = AgentModelChoice::Gemini25Pro;
                        self.push_trace("AI Model switched -> Gemini 2.5 Pro", true);
                    } else if matches!(sub_low.as_str(), "reset" | "default" | "clear") {
                        self.custom_gemini_model_id.clear();
                        self.push_trace(
                            format!("Reset to preset model: {}", self.agent_model.label()),
                            true,
                        );
                    } else {
                        self.webllm_user_overrode_model = true;
                        self.custom_gemini_model_id = sub.to_string();
                        if self.agent_model == AgentModelChoice::EigenAiProFem
                            || self.agent_model == AgentModelChoice::WebLlmLocal
                        {
                            self.agent_model = AgentModelChoice::Gemini25Pro;
                        }
                        self.push_trace(format!("Custom Gemini Model ID -> {sub}"), true);
                    }
                }
                "/eigenthink" | "/webllm" => {
                    let mut tokens = arg.split_whitespace();
                    let subcmd = tokens.next().map(|s| s.to_ascii_lowercase());
                    match subcmd.as_deref() {
                        Some("weights") => {
                            let weight_arg = tokens.next();
                            let wasm_arg = tokens.next();
                            match weight_arg {
                                Some(w) if w.eq_ignore_ascii_case("finetuned") || w.eq_ignore_ascii_case("r2") => {
                                    let mut prefs = crate::core::web_bridge::webllm_load_prefs();
                                    prefs.model_id = crate::core::web_bridge::EIGENTHINK_FINETUNED_MODEL_ID.to_string();
                                    prefs.custom_model_url = crate::core::web_bridge::EIGENTHINK_FINETUNED_DEFAULT_R2_URL.to_string();
                                    prefs.custom_model_lib_url = crate::core::web_bridge::EIGENTHINK_FINETUNED_DEFAULT_WASM_URL.to_string();
                                    crate::core::web_bridge::webllm_save_prefs(&prefs);
                                    self.webllm_user_overrode_model = false;
                                    self.webllm_autoload_triggered = true;
                                    self.agent_model = AgentModelChoice::WebLlmLocal;
                                    self.webllm_model_id = prefs.model_id.clone();
                                    self.webllm_custom_model_url = prefs.custom_model_url.clone();
                                    self.webllm_custom_model_lib_url = prefs.custom_model_lib_url.clone();
                                    crate::core::web_bridge::webllm_load_model(
                                        &prefs.model_id,
                                        &prefs.custom_model_url,
                                        &prefs.custom_model_lib_url,
                                    );
                                    self.push_trace(
                                        format!(
                                            "EigenThink weights -> Cloudflare R2 ({}) — loading with prebuilt fallback",
                                            prefs.model_id
                                        ),
                                        true,
                                    );
                                }
                                Some(w) if w.eq_ignore_ascii_case("reset") => {
                                    let mut prefs = crate::core::web_bridge::webllm_load_prefs();
                                    prefs.model_id = crate::core::web_bridge::EIGENTHINK_MODEL_ID.to_string();
                                    prefs.custom_model_url.clear();
                                    prefs.custom_model_lib_url.clear();
                                    crate::core::web_bridge::webllm_save_prefs(&prefs);
                                    self.webllm_user_overrode_model = false;
                                    self.webllm_autoload_triggered = true;
                                    self.agent_model = AgentModelChoice::WebLlmLocal;
                                    self.webllm_model_id = prefs.model_id.clone();
                                    self.webllm_custom_model_url.clear();
                                    self.webllm_custom_model_lib_url.clear();
                                    crate::core::web_bridge::webllm_load_model(&prefs.model_id, "", "");
                                    self.push_trace(
                                        format!(
                                            "EigenThink weights reset -> prebuilt {}",
                                            prefs.model_id
                                        ),
                                        true,
                                    );
                                }
                                Some(raw_url) => {
                                    match crate::core::web_bridge::normalize_eigenthink_https_url(raw_url, true) {
                                        Ok(model_url) => {
                                            let lib_res = match wasm_arg {
                                                Some(raw_lib) => crate::core::web_bridge::normalize_eigenthink_https_url(raw_lib, false),
                                                None => Ok(String::new()),
                                            };
                                            match lib_res {
                                                Ok(model_lib_url) => {
                                                    let mut prefs = crate::core::web_bridge::webllm_load_prefs();
                                                    prefs.model_id = crate::core::web_bridge::EIGENTHINK_FINETUNED_MODEL_ID.to_string();
                                                    prefs.custom_model_url = model_url;
                                                    prefs.custom_model_lib_url = model_lib_url;
                                                    crate::core::web_bridge::webllm_save_prefs(&prefs);
                                                    self.webllm_user_overrode_model = false;
                                                    self.webllm_autoload_triggered = true;
                                                    self.agent_model = AgentModelChoice::WebLlmLocal;
                                                    self.webllm_model_id = prefs.model_id.clone();
                                                    self.webllm_custom_model_url = prefs.custom_model_url.clone();
                                                    self.webllm_custom_model_lib_url = prefs.custom_model_lib_url.clone();
                                                    crate::core::web_bridge::webllm_load_model(
                                                        &prefs.model_id,
                                                        &prefs.custom_model_url,
                                                        &prefs.custom_model_lib_url,
                                                    );
                                                    self.push_trace(
                                                        format!(
                                                            "EigenThink custom HTTPS weights -> {}",
                                                            prefs.custom_model_url
                                                        ),
                                                        true,
                                                    );
                                                }
                                                Err(e) => {
                                                    self.push_trace(format!("EigenThink WASM URL rejected: {e}"), false);
                                                }
                                            }
                                        }
                                        Err(e) => {
                                            self.push_trace(format!("EigenThink weight URL rejected: {e}"), false);
                                        }
                                    }
                                }
                                None => {
                                    let target = crate::core::web_bridge::resolve_eigenthink_weight_target(
                                        &crate::core::web_bridge::webllm_load_prefs(),
                                    );
                                    let src = if target.is_finetuned_custom {
                                        target.model_url.as_str()
                                    } else {
                                        "@mlc-ai/web-llm prebuilt"
                                    };
                                    self.push_trace(
                                        format!(
                                            "EigenThink Weights: {} ({}) — use `finetuned | <https_url> | reset`",
                                            target.model_id, src
                                        ),
                                        true,
                                    );
                                }
                            }
                        }
                        Some("status") => {
                            let snap = crate::core::web_bridge::webllm_state_snapshot();
                            let target = crate::core::web_bridge::resolve_eigenthink_weight_target(
                                &crate::core::web_bridge::webllm_load_prefs(),
                            );
                            self.push_trace(
                                format!(
                                    "EigenThink [{}] status={} cached={} src={}",
                                    target.model_id,
                                    snap.status,
                                    snap.cached_in_indexeddb,
                                    if target.is_finetuned_custom {
                                        target.model_url.as_str()
                                    } else {
                                        "prebuilt"
                                    }
                                ),
                                true,
                            );
                        }
                        Some("timeline") => {
                            let tl_arg = tokens.next().unwrap_or("").to_ascii_lowercase();
                            match tl_arg.as_str() {
                                "show" | "open" | "on" => {
                                    self.eigenthink_timeline_card_visible = true;
                                    self.eigenthink_timeline_expanded = true;
                                    self.push_trace("EigenThink Tool Timeline shown", true);
                                }
                                "hide" | "close" | "off" => {
                                    self.eigenthink_timeline_card_visible = false;
                                    self.push_trace("EigenThink Tool Timeline hidden", false);
                                }
                                "clear" | "reset" => {
                                    self.eigenthink_tool_timeline = None;
                                    self.eigenthink_timeline_card_visible = false;
                                    self.push_trace("EigenThink Tool Timeline cleared", true);
                                }
                                _ => {
                                    self.eigenthink_timeline_card_visible =
                                        !self.eigenthink_timeline_card_visible;
                                    let st = if self.eigenthink_timeline_card_visible {
                                        "shown"
                                    } else {
                                        "hidden"
                                    };
                                    self.push_trace(format!("EigenThink Tool Timeline {st}"), true);
                                }
                            }
                        }
                        _ => {
                            let snap = crate::core::web_bridge::webllm_state_snapshot();
                            self.webllm_user_overrode_model = false;
                            self.agent_model = AgentModelChoice::WebLlmLocal;
                            if snap.supported && snap.status == "idle" && !snap.busy && !snap.ready {
                                self.webllm_autoload_triggered = true;
                                crate::core::web_bridge::webllm_load_eigenthink();
                            }
                            actions.open_settings = true;
                            self.push_trace(
                                format!(
                                    "EigenThink ({}) status: {} — {}",
                                    crate::core::web_bridge::EIGENTHINK_MODEL_ID,
                                    snap.status,
                                    snap.progress_text
                                ),
                                true,
                            );
                        }
                    }
                }
                "/webllm-load" => {
                    self.webllm_user_overrode_model = false;
                    self.webllm_autoload_triggered = true;
                    self.agent_model = AgentModelChoice::WebLlmLocal;
                    crate::core::web_bridge::webllm_load_eigenthink();
                    self.push_trace(
                        "Loading EigenThink (Qwen 3.5 4B) into WebGPU VRAM...",
                        true,
                    );
                }
                "/webllm-unload" => {
                    self.webllm_user_overrode_model = true;
                    self.webllm_pending_prompt = None;
                    crate::core::web_bridge::webllm_unload_model();
                    self.push_trace("Unloaded EigenThink from WebGPU VRAM", true);
                }
                "/tools" => {
                    let sub = arg.trim().to_ascii_lowercase();
                    match sub.as_str() {
                        "on" | "enable" | "true" => {
                            self.gemini_native_tools_enabled = true;
                            self.push_trace("Native Gemini Function Calling enabled", true);
                        }
                        "off" | "disable" | "false" => {
                            self.gemini_native_tools_enabled = false;
                            self.push_trace("Native Gemini Function Calling disabled", true);
                        }
                        _ => {
                            let names = crate::core::agent_tools::registered_tool_names().join(", ");
                            self.push_trace(
                                format!(
                                    "Native Tools ({}): {names}",
                                    if self.gemini_native_tools_enabled { "ON" } else { "OFF" }
                                ),
                                true,
                            );
                        }
                    }
                }
                "/mep" | "/hvac" | "/plumbing" => {
                    self.open_mep_drawer(0);
                    actions.run_mep_systems = true;
                    self.push_trace("Evaluating Building MEP Systems (HVAC/Plumbing/Power/Fire)", true);
                }
                "/sprinkler" | "/fire-mep" => {
                    self.open_mep_drawer(1);
                    actions.run_mep_systems = true;
                    self.push_trace("Evaluating NFPA 13 Fire Sprinkler & 3D Risers", true);
                }
                "/mep-3d" => {
                    actions.toggle_mep_3d = true;
                }
                "/mep-ifcx" => {
                    actions.export_mep_ifcx = true;
                }
                "/clash" => {
                    self.open_clash_drawer(0);
                    actions.run_clash_guardrail = true;
                    self.push_trace("Scanning 3D Structure x MEP x Openings clashes", true);
                }
                "/bcf" => {
                    self.open_clash_drawer(1);
                    actions.run_clash_guardrail = true;
                }
                "/clash-3d" => {
                    actions.toggle_clash_3d = true;
                }
                "/clash-fix" => {
                    self.open_clash_drawer(0);
                    actions.auto_resolve_clashes = true;
                }
                "/clash-ifcx" => {
                    actions.export_clash_ifcx = true;
                }
                "/utilities" => {
                    self.open_utilities_drawer(0);
                    actions.run_urban_utilities = true;
                    self.push_trace("Evaluating Subsurface Urban Utilities (Water/Sewer/Power)", true);
                }
                "/water-net" => {
                    universal_canvas.urban_utilities_config.show_water = true;
                    self.open_utilities_drawer(0);
                    actions.run_urban_utilities = true;
                }
                "/sewer-net" => {
                    universal_canvas.urban_utilities_config.show_sewer = true;
                    self.open_utilities_drawer(0);
                    actions.run_urban_utilities = true;
                }
                "/power-grid" => {
                    universal_canvas.urban_utilities_config.show_power = true;
                    self.open_utilities_drawer(1);
                    actions.run_urban_utilities = true;
                }
                "/xray-util" => {
                    actions.toggle_urban_utilities_xray = true;
                }
                "/utilities-ifcx" => {
                    actions.export_urban_utilities_ifcx = true;
                }
                "/promote-bim" => {
                    let zid = arg.trim().parse::<usize>().ok();
                    self.open_city_hub_drawer(0);
                    actions.promote_city_zone_to_bim = Some(zid);
                    self.push_trace("Promoting city parcel building -> editable 6-DOF OpenBIM", true);
                }
                "/intersections" => {
                    self.open_city_hub_drawer(1);
                    actions.run_road_intersections = true;
                }
                "/roundabout" => {
                    self.open_city_hub_drawer(1);
                    actions.toggle_roundabout_mode = true;
                }
                "/intersections-ifcx" => {
                    actions.export_intersections_ifcx = true;
                }
                "/real-earth" => {
                    self.open_city_hub_drawer(2);
                    let q = arg.trim();
                    if let Some((la, lo)) = crate::core::gis::parse_raw_lat_lon(q) {
                        self.geo_search_query = q.to_string();
                        self.trigger_real_world_site_load(la, lo, &format!("{la:.4}, {lo:.4}"));
                    } else if !q.is_empty() {
                        self.geo_search_query = q.to_string();
                        self.geo_stream_busy = true;
                        self.geo_stream_status = format!("Searching '{q}'...");
                        let _ = crate::core::web_bridge::geo_stream_geocode(q);
                        self.push_trace(format!("Searching Real Earth for '{q}'..."), true);
                    } else {
                        let (la, lo) = universal_canvas.ground_origin_lat_lon;
                        self.trigger_real_world_site_load(la, lo, "Active Site");
                    }
                }
                "/load-site" => {
                    self.open_city_hub_drawer(2);
                    let (la, lo) = universal_canvas.ground_origin_lat_lon;
                    self.trigger_real_world_site_load(la, lo, &format!("Site ({la:.4}, {lo:.4})"));
                }
                "/replace-osm" | "/site-replace" => {
                    let zid = arg.trim().parse::<usize>().ok();
                    self.open_city_hub_drawer(2);
                    actions.replace_osm_footprint_lod400 = Some(zid);
                    self.push_trace(
                        "Replacing OSM footprint with Architectural LOD 400 BIM + Auto-Grade pad...",
                        true,
                    );
                }
                "/fusion-3d" => {
                    self.open_eigenflow_drawer(3);
                    actions.toggle_eigen_fusion_3d = true;
                }
                "/fusion-svg" | "/s119" => {
                    self.open_eigenflow_drawer(3);
                    actions.export_eigen_fusion_s119 = true;
                }
                "/autopilot" => {
                    let brief = if arg.trim().is_empty() {
                        "Design a 4-story seismic commercial building in Surabaya with full dossier"
                    } else {
                        arg.trim()
                    };
                    if let Err(err) = self.run_autonomous_pipeline_from_brief(
                        brief,
                        universal_canvas,
                        build_view,
                        ai_assistant,
                        &mut actions,
                    ) {
                        self.push_trace(format!("Autopilot error: {err}"), false);
                    }
                }
                "/gizmo" => {
                    let arg_low = arg.trim().to_ascii_lowercase();
                    if arg_low == "on" {
                        universal_canvas.gizmo_enabled = true;
                        self.push_trace(
                            format!(
                                "3D Manipulation Gizmo enabled (Snap {:.0} mm)",
                                universal_canvas.gizmo_snap_step_mm
                            ),
                            true,
                        );
                    } else if arg_low == "off" {
                        universal_canvas.gizmo_enabled = false;
                        self.push_trace("3D Manipulation Gizmo disabled", true);
                    } else if let Ok(step_mm) = arg_low.parse::<f64>() {
                        universal_canvas.gizmo_snap_step_mm = step_mm.clamp(50.0, 2000.0);
                        universal_canvas.gizmo_enabled = true;
                        self.push_trace(
                            format!(
                                "3D Gizmo snap step set to {:.0} mm",
                                universal_canvas.gizmo_snap_step_mm
                            ),
                            true,
                        );
                    } else {
                        universal_canvas.gizmo_enabled = !universal_canvas.gizmo_enabled;
                        self.push_trace(
                            format!(
                                "3D Manipulation Gizmo {}",
                                if universal_canvas.gizmo_enabled { "ON" } else { "OFF" }
                            ),
                            true,
                        );
                    }
                }
                "/rebar-3d" => {
                    let arg_low = arg.trim().to_ascii_lowercase();
                    let next = match arg_low.as_str() {
                        "on" => true,
                        "off" => false,
                        _ => !universal_canvas.rebar_3d_visible,
                    };
                    universal_canvas.rebar_3d_visible = next;
                    if next && build_view.bim_bus.project.rebars.is_empty() {
                        let _ = build_view.bim_bus.execute(
                            crate::core::BimCommand::ReinforceAllConcrete {
                                preset: crate::core::RebarPreset::default(),
                            },
                        );
                        actions.sync_fem_and_earth = true;
                    }
                    self.push_trace(
                        format!(
                            "3D SNI 2847 Rebar Cages {} ({} bars)",
                            if next { "ON" } else { "OFF" },
                            build_view.bim_bus.project.rebars.len()
                        ),
                        true,
                    );
                }
                "/xray-concrete" | "/xray-rc" => {
                    let arg_low = arg.trim().to_ascii_lowercase();
                    let next = match arg_low.as_str() {
                        "on" => true,
                        "off" => false,
                        _ => !universal_canvas.concrete_xray_mode,
                    };
                    universal_canvas.concrete_xray_mode = next;
                    if next {
                        universal_canvas.rebar_3d_visible = true;
                        if build_view.bim_bus.project.rebars.is_empty() {
                            let _ = build_view.bim_bus.execute(
                                crate::core::BimCommand::ReinforceAllConcrete {
                                    preset: crate::core::RebarPreset::default(),
                                },
                            );
                        }
                        actions.sync_fem_and_earth = true;
                    }
                    self.push_trace(
                        format!(
                            "Concrete X-Ray Mode {} (Translucent Shell + 3D Steel Cages)",
                            if next { "ON" } else { "OFF" }
                        ),
                        true,
                    );
                }
                "/bmd" | "/sfd" | "/afd" | "/reactions" => {
                    use crate::core::ForceDiagramKind;
                    let target_kind = match cmd.as_str() {
                        "/bmd" => ForceDiagramKind::BendingMoment,
                        "/sfd" => ForceDiagramKind::ShearForce,
                        "/afd" => ForceDiagramKind::AxialForce,
                        _ => ForceDiagramKind::SupportReactions,
                    };
                    let arg_trim = arg.trim().to_ascii_lowercase();
                    if let Ok(scale_val) = arg_trim.parse::<f32>() {
                        universal_canvas.force_diagram_scale = scale_val.clamp(0.25, 3.0);
                        universal_canvas.force_diagram_mode = target_kind;
                    } else {
                        let enable = match arg_trim.as_str() {
                            "on" => true,
                            "off" => false,
                            _ => universal_canvas.force_diagram_mode != target_kind,
                        };
                        universal_canvas.force_diagram_mode = if enable {
                            target_kind
                        } else {
                            ForceDiagramKind::Off
                        };
                    }
                    if universal_canvas.force_diagram_mode.is_active() {
                        if let Some(snap) = universal_canvas
                            .ensure_force_diagram_snapshot(&build_view.bim_bus.project)
                            .cloned()
                        {
                            let telemetry = match target_kind {
                                ForceDiagramKind::BendingMoment => format!(
                                    "M_max = {:.1} kN·m ({} members)",
                                    snap.peak_moment_knm,
                                    snap.members.len()
                                ),
                                ForceDiagramKind::ShearForce => format!(
                                    "V_max = {:.1} kN ({} members)",
                                    snap.peak_shear_kn,
                                    snap.members.len()
                                ),
                                ForceDiagramKind::AxialForce => format!(
                                    "N_max = {:.1} kN ({} members)",
                                    snap.peak_axial_kn,
                                    snap.members.len()
                                ),
                                ForceDiagramKind::SupportReactions => format!(
                                    "ΣRy = {:.1} kN, Base Shear = {:.1} kN ({} supports)",
                                    snap.total_vertical_reaction_kn,
                                    snap.total_base_shear_kn,
                                    snap.reactions.len()
                                ),
                                ForceDiagramKind::Off => String::new(),
                            };
                            self.push_trace(
                                format!(
                                    "3D WebGPU {} ON [{}] — {} (Scale {:.1}x)",
                                    target_kind.label(),
                                    snap.combination_label,
                                    telemetry,
                                    universal_canvas.force_diagram_scale
                                ),
                                true,
                            );
                        } else {
                            self.push_trace(
                                format!(
                                    "3D WebGPU {} ON (waiting for structural frame elements)",
                                    target_kind.label()
                                ),
                                true,
                            );
                        }
                    } else {
                        self.push_trace(
                            format!("3D WebGPU {} OFF", target_kind.label()),
                            true,
                        );
                    }
                }
                "/combo" => {
                    if arg.trim().is_empty() {
                        universal_canvas.force_diagram_combo =
                            universal_canvas.force_diagram_combo.next();
                    } else if let Some(parsed) = crate::core::LoadCombinationPreset::from_arg(&arg) {
                        universal_canvas.force_diagram_combo = parsed;
                    } else {
                        self.push_trace(
                            format!(
                                "Unknown load combination '{}'. Try: env, lc1, lc2, lc3, lc4, lc5, lc6",
                                arg.trim()
                            ),
                            false,
                        );
                        return actions;
                    };
                    let next_combo = universal_canvas.force_diagram_combo;
                    if let Some(snap) = universal_canvas
                        .ensure_force_diagram_snapshot(&build_view.bim_bus.project)
                        .cloned()
                    {
                        self.push_trace(
                            format!(
                                "Load Combination -> {} | M_max {:.1} kN·m · V_max {:.1} kN · N_max {:.1} kN · ΣRy {:.1} kN",
                                snap.combination_label,
                                snap.peak_moment_knm,
                                snap.peak_shear_kn,
                                snap.peak_axial_kn,
                                snap.total_vertical_reaction_kn
                            ),
                            true,
                        );
                    } else {
                        self.push_trace(
                            format!("Load Combination -> {}", next_combo.label()),
                            true,
                        );
                    }
                }
                "/loads" => {
                    use crate::core::{BimCommand, BimCustomLoadKind, P2};
                    let parts: Vec<&str> = arg.split_whitespace().collect();
                    let sub = parts.first().map(|s| s.to_ascii_lowercase()).unwrap_or_default();
                    let top_level_id = build_view
                        .bim_bus
                        .project
                        .levels
                        .iter()
                        .max_by(|a, b| {
                            a.elevation_mm
                                .partial_cmp(&b.elevation_mm)
                                .unwrap_or(std::cmp::Ordering::Equal)
                        })
                        .map(|l| l.id)
                        .unwrap_or(1);

                    match sub.as_str() {
                        "" | "on" | "off" => {
                            let enable = match sub.as_str() {
                                "on" => true,
                                "off" => false,
                                _ => !universal_canvas.show_load_arrows,
                            };
                            universal_canvas.show_load_arrows = enable;
                            if enable {
                                universal_canvas
                                    .ensure_force_diagram_snapshot(&build_view.bim_bus.project);
                                let auto_cnt = universal_canvas
                                    .cached_force_diagram_snapshot
                                    .as_ref()
                                    .map(|s| s.applied_loads.len())
                                    .unwrap_or(0);
                                let custom_cnt = build_view.bim_bus.project.custom_loads.len();
                                self.push_trace(
                                    format!(
                                        "3D WebGPU Load Arrows ON ({auto_cnt} FEM nodal + {custom_cnt} custom loads)"
                                    ),
                                    true,
                                );
                            } else {
                                self.push_trace("3D WebGPU Load Arrows OFF".to_string(), true);
                            }
                        }
                        "list" => {
                            universal_canvas
                                .ensure_force_diagram_snapshot(&build_view.bim_bus.project);
                            let auto_cnt = universal_canvas
                                .cached_force_diagram_snapshot
                                .as_ref()
                                .map(|s| s.applied_loads.len())
                                .unwrap_or(0);
                            let custom_cnt = build_view.bim_bus.project.custom_loads.len();
                            self.push_trace(
                                format!(
                                    "Structural Loads: {auto_cnt} coupled FEM nodal vectors, {custom_cnt} custom loads"
                                ),
                                true,
                            );
                        }
                        "clear" => {
                            match build_view.bim_bus.execute(BimCommand::ClearCustomLoads) {
                                Ok(msg) => {
                                    actions.sync_fem_and_earth = true;
                                    universal_canvas
                                        .ensure_force_diagram_snapshot(&build_view.bim_bus.project);
                                    self.push_trace(msg, true);
                                }
                                Err(e) => self.push_trace(e, false),
                            }
                        }
                        "add" => {
                            let kind_tok =
                                parts.get(1).map(|s| s.to_ascii_lowercase()).unwrap_or_default();
                            match kind_tok.as_str() {
                                "point" => {
                                    let fy_kn = parts
                                        .get(2)
                                        .and_then(|s| s.parse::<f64>().ok())
                                        .unwrap_or(-100.0);
                                    let fx_kn = parts
                                        .get(3)
                                        .and_then(|s| s.parse::<f64>().ok())
                                        .unwrap_or(0.0);
                                    let fz_kn = parts
                                        .get(4)
                                        .and_then(|s| s.parse::<f64>().ok())
                                        .unwrap_or(0.0);
                                    let (lvl_id, pos_mm, target_id) = match self.selected_target {
                                        Some(SmartSelectionTarget::Column(cid)) => build_view
                                            .bim_bus
                                            .project
                                            .columns
                                            .iter()
                                            .find(|c| c.id == cid)
                                            .map(|c| (c.top_level_id, c.pos, Some(cid)))
                                            .unwrap_or((top_level_id, P2(0.0, 0.0), None)),
                                        Some(SmartSelectionTarget::Beam(rid)) => build_view
                                            .bim_bus
                                            .project
                                            .runs
                                            .iter()
                                            .find(|r| r.id == rid)
                                            .map(|r| {
                                                (
                                                    r.level_id,
                                                    P2(
                                                        (r.start.0 + r.end.0) * 0.5,
                                                        (r.start.1 + r.end.1) * 0.5,
                                                    ),
                                                    Some(rid),
                                                )
                                            })
                                            .unwrap_or((top_level_id, P2(0.0, 0.0), None)),
                                        _ => {
                                            let centroid = build_view
                                                .bim_bus
                                                .project
                                                .columns
                                                .first()
                                                .map(|c| c.pos)
                                                .unwrap_or(P2(0.0, 0.0));
                                            (top_level_id, centroid, None)
                                        }
                                    };
                                    match build_view.bim_bus.execute(BimCommand::AddCustomLoad {
                                        name: String::new(),
                                        kind: BimCustomLoadKind::PointNodal,
                                        level_id: lvl_id,
                                        target_element_id: target_id,
                                        pos_mm,
                                        fx_kn,
                                        fy_kn,
                                        fz_kn,
                                    }) {
                                        Ok(msg) => {
                                            universal_canvas.show_load_arrows = true;
                                            actions.sync_fem_and_earth = true;
                                            universal_canvas.ensure_force_diagram_snapshot(
                                                &build_view.bim_bus.project,
                                            );
                                            self.push_trace(msg, true);
                                        }
                                        Err(e) => self.push_trace(e, false),
                                    }
                                }
                                "line" => {
                                    let w_kn_m = parts
                                        .get(2)
                                        .and_then(|s| s.parse::<f64>().ok())
                                        .unwrap_or(-15.0);
                                    let (lvl_id, pos_mm, target_id) = match self.selected_target {
                                        Some(SmartSelectionTarget::Beam(rid)) => build_view
                                            .bim_bus
                                            .project
                                            .runs
                                            .iter()
                                            .find(|r| r.id == rid)
                                            .map(|r| {
                                                (
                                                    r.level_id,
                                                    P2(
                                                        (r.start.0 + r.end.0) * 0.5,
                                                        (r.start.1 + r.end.1) * 0.5,
                                                    ),
                                                    Some(rid),
                                                )
                                            })
                                            .unwrap_or((top_level_id, P2(0.0, 0.0), None)),
                                        _ => (top_level_id, P2(0.0, 0.0), None),
                                    };
                                    match build_view.bim_bus.execute(BimCommand::AddCustomLoad {
                                        name: String::new(),
                                        kind: BimCustomLoadKind::LineDistributed,
                                        level_id: lvl_id,
                                        target_element_id: target_id,
                                        pos_mm,
                                        fx_kn: 0.0,
                                        fy_kn: w_kn_m,
                                        fz_kn: 0.0,
                                    }) {
                                        Ok(msg) => {
                                            universal_canvas.show_load_arrows = true;
                                            actions.sync_fem_and_earth = true;
                                            universal_canvas.ensure_force_diagram_snapshot(
                                                &build_view.bim_bus.project,
                                            );
                                            self.push_trace(msg, true);
                                        }
                                        Err(e) => self.push_trace(e, false),
                                    }
                                }
                                "area" => {
                                    let q_kn_m2 = parts
                                        .get(2)
                                        .and_then(|s| s.parse::<f64>().ok())
                                        .unwrap_or(-4.5);
                                    let target_slab = build_view
                                        .bim_bus
                                        .project
                                        .slabs
                                        .iter()
                                        .find(|s| s.level_id == top_level_id)
                                        .map(|s| s.id);
                                    match build_view.bim_bus.execute(BimCommand::AddCustomLoad {
                                        name: String::new(),
                                        kind: BimCustomLoadKind::AreaFloor,
                                        level_id: top_level_id,
                                        target_element_id: target_slab,
                                        pos_mm: P2(0.0, 0.0),
                                        fx_kn: 0.0,
                                        fy_kn: q_kn_m2,
                                        fz_kn: 0.0,
                                    }) {
                                        Ok(msg) => {
                                            universal_canvas.show_load_arrows = true;
                                            actions.sync_fem_and_earth = true;
                                            universal_canvas.ensure_force_diagram_snapshot(
                                                &build_view.bim_bus.project,
                                            );
                                            self.push_trace(msg, true);
                                        }
                                        Err(e) => self.push_trace(e, false),
                                    }
                                }
                                _ => {
                                    self.push_trace(
                                        "Usage: /loads [on|off|list|clear|add point <Fy_kN>|add line <w_kN_m>|add area <q_kN_m2>]"
                                            .to_string(),
                                        false,
                                    );
                                }
                            }
                        }
                        _ => {
                            self.push_trace(
                                "Usage: /loads [on|off|list|clear|add point <Fy_kN>|add line <w_kN_m>|add area <q_kN_m2>]"
                                    .to_string(),
                                false,
                            );
                        }
                    }
                }
                "/station" => {
                    let arg_trim = arg.trim().to_ascii_lowercase();
                    let snap = universal_canvas
                        .ensure_force_diagram_snapshot(&build_view.bim_bus.project)
                        .cloned();
                    let selected_fem = match self.selected_target {
                        Some(SmartSelectionTarget::Column(cid)) => universal_canvas
                            .earth_fem_cache
                            .fem_id(crate::core::BimElementKind::Column, cid)
                            .or_else(|| {
                                build_view.bim_bus.project.fem_id_for_bim_element(
                                    crate::core::BimElementKind::Column,
                                    cid,
                                )
                            }),
                        Some(SmartSelectionTarget::Beam(rid)) => universal_canvas
                            .earth_fem_cache
                            .fem_id(crate::core::BimElementKind::Run, rid)
                            .or_else(|| {
                                build_view.bim_bus.project.fem_id_for_bim_element(
                                    crate::core::BimElementKind::Run,
                                    rid,
                                )
                            }),
                        _ => None,
                    };
                    let member_opt = snap.as_ref().and_then(|s| {
                        selected_fem
                            .and_then(|fid| s.members.iter().find(|m| m.element_id == fid))
                            .or_else(|| {
                                s.members.iter().max_by(|a, b| {
                                    a.max_abs_moment_nm
                                        .partial_cmp(&b.max_abs_moment_nm)
                                        .unwrap_or(std::cmp::Ordering::Equal)
                                })
                            })
                    });

                    let ratio = match arg_trim.as_str() {
                        "" => universal_canvas.force_station_ratio,
                        "start" | "0" | "0%" => 0.0,
                        "mid" | "50" | "50%" => 0.5,
                        "end" | "100" | "100%" => 1.0,
                        "peak" => member_opt
                            .map(|m| m.governing_moment_station().ratio as f32)
                            .unwrap_or(0.5),
                        other => {
                            let num_str = other.trim_end_matches('%');
                            if let Ok(v) = num_str.parse::<f32>() {
                                if other.ends_with('%') || v > 1.0 {
                                    (v / 100.0).clamp(0.0, 1.0)
                                } else {
                                    v.clamp(0.0, 1.0)
                                }
                            } else {
                                self.push_trace(
                                    "Usage: /station [0..100|start|mid|end|peak]".to_string(),
                                    false,
                                );
                                return actions;
                            }
                        }
                    };
                    universal_canvas.force_station_ratio = ratio;
                    if let Some(m) = member_opt {
                        let st = m.evaluate_station(ratio as f64);
                        self.push_trace(
                            format!(
                                "Station {} @ {:.2}m ({:.0}%): M = {:+.2} kN·m · V = {:+.2} kN · N = {:+.2} kN",
                                m.element_name,
                                st.distance_m,
                                st.ratio * 100.0,
                                st.moment_knm,
                                st.shear_kn,
                                st.axial_kn
                            ),
                            true,
                        );
                    } else {
                        self.push_trace(
                            format!("Force station ratio set to {:.0}%", ratio * 100.0),
                            true,
                        );
                    }
                }
                "/select" => {
                    let filter = if arg.trim().is_empty() {
                        if universal_canvas.selected_bim_elements.is_empty() {
                            "all"
                        } else {
                            "clear"
                        }
                    } else {
                        arg.trim()
                    };
                    let cnt = universal_canvas
                        .select_bim_elements_by_filter(filter, &build_view.bim_bus.project);
                    if cnt == 0 {
                        self.selected_target = None;
                        self.push_trace("Cleared 3D BIM multi-selection".to_string(), true);
                    } else {
                        self.push_trace(
                            format!("Selected {cnt} 3D BIM elements (filter: {filter})"),
                            true,
                        );
                    }
                }
                "/copy" | "/move" => {
                    let is_copy = cmd == "/copy";
                    let targets = universal_canvas.active_bim_selection_list();
                    if targets.is_empty() {
                        self.push_trace(
                            "No BIM elements selected. Click, Shift+Click, Box-Select, or run /select first.",
                            false,
                        );
                        return actions;
                    }
                    let nums: Vec<f64> = arg
                        .split(|c: char| c.is_whitespace() || c == ',')
                        .filter_map(|t| t.trim().parse::<f64>().ok())
                        .collect();
                    let dx = nums.first().copied().unwrap_or(if is_copy { 4000.0 } else { 500.0 });
                    let dy = nums.get(1).copied().unwrap_or(0.0);
                    let bim_cmd = if is_copy {
                        crate::core::BimCommand::CopyElementsOffset {
                            targets,
                            delta: crate::core::P2(dx, dy),
                        }
                    } else {
                        crate::core::BimCommand::MoveElementsBatch {
                            targets,
                            delta: crate::core::P2(dx, dy),
                        }
                    };
                    match build_view.bim_bus.execute(bim_cmd) {
                        Ok(msg) => {
                            actions.sync_fem_and_earth = true;
                            self.push_trace(msg, true);
                        }
                        Err(err) => {
                            self.push_trace(err, false);
                        }
                    }
                }
                "/rotate" => {
                    let targets = universal_canvas.active_bim_selection_list();
                    if targets.is_empty() {
                        self.push_trace(
                            "No BIM elements selected for /rotate. Click, Shift+Click, or run /select first.",
                            false,
                        );
                        return actions;
                    }
                    let deg = arg
                        .split_whitespace()
                        .next()
                        .and_then(|t| t.trim_end_matches('°').parse::<f64>().ok())
                        .unwrap_or(90.0);
                    match build_view.bim_bus.execute(crate::core::BimCommand::RotateElementsBatch {
                        targets,
                        angle_deg: deg,
                        pivot_mm: None,
                    }) {
                        Ok(msg) => {
                            actions.sync_fem_and_earth = true;
                            self.push_trace(msg, true);
                        }
                        Err(err) => self.push_trace(err, false),
                    }
                }
                "/mirror" => {
                    let targets = universal_canvas.active_bim_selection_list();
                    if targets.is_empty() {
                        self.push_trace(
                            "No BIM elements selected for /mirror. Select elements or run /select first.",
                            false,
                        );
                        return actions;
                    }
                    let toks: Vec<&str> = arg.split_whitespace().collect();
                    let low = arg.to_ascii_lowercase();
                    let copy = toks.iter().any(|t| {
                        let tl = t.to_ascii_lowercase();
                        tl == "copy" || tl == "dup"
                    });
                    let centroid = build_view
                        .bim_bus
                        .project
                        .selection_centroid_mm(&targets)
                        .unwrap_or(crate::core::P2(0.0, 0.0));
                    let (axis_a, axis_b) = if toks
                        .first()
                        .map(|t| t.eq_ignore_ascii_case("grid"))
                        .unwrap_or(false)
                    {
                        let lbl = toks.get(1).copied().unwrap_or("A");
                        if let Some(g) = build_view
                            .bim_bus
                            .project
                            .grids
                            .iter()
                            .find(|g| g.label.eq_ignore_ascii_case(lbl))
                        {
                            (g.start, g.end)
                        } else {
                            self.push_trace(format!("Grid axis '{lbl}' not found for /mirror."), false);
                            return actions;
                        }
                    } else if low.starts_with("y") {
                        (centroid, crate::core::P2(centroid.0 + 1000.0, centroid.1))
                    } else {
                        (centroid, crate::core::P2(centroid.0, centroid.1 + 1000.0))
                    };
                    match build_view.bim_bus.execute(crate::core::BimCommand::MirrorElementsBatch {
                        targets,
                        axis_a,
                        axis_b,
                        copy,
                    }) {
                        Ok(msg) => {
                            actions.sync_fem_and_earth = true;
                            self.push_trace(msg, true);
                        }
                        Err(err) => self.push_trace(err, false),
                    }
                }
                "/split" => {
                    let run_id = match self.selected_target {
                        Some(SmartSelectionTarget::Beam(id)) => Some(id),
                        _ => universal_canvas
                            .highlighted_bim_element
                            .and_then(|(k, id)| {
                                if k == BimElementKind::Run {
                                    Some(id)
                                } else {
                                    None
                                }
                            })
                            .or_else(|| {
                                build_view.bim_bus.project.runs.first().map(|r| r.id)
                            }),
                    };
                    let Some(run_id) = run_id else {
                        self.push_trace("No beam/run available to split.", false);
                        return actions;
                    };
                    let ratio = arg
                        .split_whitespace()
                        .next()
                        .and_then(|t| t.parse::<f64>().ok())
                        .unwrap_or(0.5);
                    match build_view.bim_bus.execute(crate::core::BimCommand::SplitBeamRun {
                        run_id,
                        ratio,
                    }) {
                        Ok(msg) => {
                            actions.sync_fem_and_earth = true;
                            self.push_trace(msg, true);
                        }
                        Err(err) => self.push_trace(err, false),
                    }
                }
                "/brace" => {
                    let low = arg.to_ascii_lowercase();
                    let x_brace = !low.contains("single") && !low.contains("diag");
                    let bay_idx = arg
                        .split_whitespace()
                        .filter_map(|t| t.parse::<usize>().ok())
                        .next()
                        .unwrap_or(0);
                    let pref_lvl = universal_canvas.earth_bim_author.base_level_id.max(1);
                    if let Some((b_id, t_id, s_mm, e_mm)) =
                        build_view.bim_bus.project.default_bracing_bay(pref_lvl, bay_idx)
                    {
                        match build_view.bim_bus.execute(crate::core::BimCommand::AddDiagonalBrace {
                            base_level_id: b_id,
                            top_level_id: t_id,
                            start_mm: s_mm,
                            end_mm: e_mm,
                            x_brace,
                            profile_name: "W150x24".to_string(),
                            width_mm: 150.0,
                            depth_mm: 150.0,
                        }) {
                            Ok(msg) => {
                                actions.sync_fem_and_earth = true;
                                self.push_trace(msg, true);
                            }
                            Err(err) => self.push_trace(err, false),
                        }
                    } else {
                        self.push_trace(
                            "Need at least 2 story levels before adding diagonal bracing.",
                            false,
                        );
                    }
                }
                "/array" => {
                    let targets = universal_canvas.active_bim_selection_list();
                    if targets.is_empty() {
                        self.push_trace(
                            "No BIM elements selected for /array. Select elements or run /select first.",
                            false,
                        );
                        return actions;
                    }
                    let nums: Vec<f64> = arg
                        .split(|c: char| c.is_whitespace() || c == ',')
                        .filter_map(|t| t.trim().parse::<f64>().ok())
                        .collect();
                    let count_x = nums.first().copied().unwrap_or(3.0).max(1.0) as usize;
                    let spacing_x_mm = nums.get(1).copied().unwrap_or(4000.0);
                    let count_y = nums.get(2).copied().unwrap_or(1.0).max(1.0) as usize;
                    let spacing_y_mm = nums.get(3).copied().unwrap_or(0.0);
                    let story_copies = nums.get(4).copied().unwrap_or(0.0).max(0.0) as usize;
                    match build_view.bim_bus.execute(crate::core::BimCommand::ArrayElements {
                        targets,
                        count_x,
                        spacing_x_mm,
                        count_y,
                        spacing_y_mm,
                        story_copies,
                    }) {
                        Ok(msg) => {
                            actions.sync_fem_and_earth = true;
                            self.push_trace(msg, true);
                        }
                        Err(err) => {
                            self.push_trace(err, false);
                        }
                    }
                }
                "/delete-selected" => {
                    let targets = universal_canvas.active_bim_selection_list();
                    if targets.is_empty() {
                        self.push_trace("No BIM elements selected to delete.", false);
                        return actions;
                    }
                    match build_view.bim_bus.execute(
                        crate::core::BimCommand::DeleteElementsBatch { targets },
                    ) {
                        Ok(msg) => {
                            universal_canvas.clear_bim_selection();
                            self.selected_target = None;
                            actions.sync_fem_and_earth = true;
                            self.push_trace(msg, true);
                        }
                        Err(err) => {
                            self.push_trace(err, false);
                        }
                    }
                }
                "/rebar-bbs" | "/s120" => {
                    if build_view.bim_bus.project.rebars.is_empty() {
                        let _ = build_view.bim_bus.execute(
                            crate::core::BimCommand::ReinforceAllConcrete {
                                preset: crate::core::RebarPreset::default(),
                            },
                        );
                        actions.sync_fem_and_earth = true;
                    }
                    let bbs = build_view.bim_bus.project.compute_rebar_bbs_report();
                    actions.export_rebar_bbs_s120 = true;
                    self.push_trace(
                        format!(
                            "Sheet S-120 BBS ready: {:.1} kg ({:.1} kg/m3, {} bars, {} congested)",
                            bbs.total_weight_kg,
                            bbs.steel_intensity_kg_per_m3,
                            bbs.total_bars,
                            bbs.congested_members
                        ),
                        true,
                    );
                }
                "/forces-s121" | "/s121" | "/force-dossier" => {
                    actions.export_force_diagrams_s121 = true;
                    if let Some(snap) = universal_canvas
                        .ensure_force_diagram_snapshot(&build_view.bim_bus.project)
                    {
                        self.push_trace(
                            format!(
                                "Sheet S-121 Forces ready ({}: |M|={:.1} kNm, |V|={:.1} kN, ΣRy={:.0} kN)",
                                snap.combination.short_label(),
                                snap.peak_moment_knm,
                                snap.peak_shear_kn,
                                snap.total_vertical_reaction_kn,
                            ),
                            true,
                        );
                    } else {
                        self.push_trace(
                            "Sheet S-121 Force Diagrams export queued (run FEM / create frame if empty)",
                            true,
                        );
                    }
                }
                "/measure-ifcx" => {
                    actions.export_measurements_3d_ifcx = true;
                    self.push_trace(
                        format!(
                            "Exporting {} pinned 3D measurement(s) -> .ifcx",
                            universal_canvas.measure_3d.pinned.len()
                        ),
                        true,
                    );
                }
                "/s122" | "/drift-slab-s122" => {
                    actions.export_sheet_s122_drift_slab = true;
                    let d = universal_canvas
                        .ensure_story_drift_report(&build_view.bim_bus.project)
                        .cloned();
                    let s = universal_canvas
                        .ensure_slab_audit_report(&build_view.bim_bus.project)
                        .cloned();
                    if let (Some(dr), Some(sl)) = (d, s) {
                        self.push_trace(
                            format!(
                                "Sheet S-122 ready (Δ/h={:.2}%, Max δ={:.1}mm, b0={:.2})",
                                dr.max_drift_ratio * 100.0,
                                sl.max_deflection_mm,
                                sl.max_punching_dcr
                            ),
                            true,
                        );
                    } else {
                        self.push_trace("Sheet S-122 Drift & Slab Audit export queued", true);
                    }
                }
                "/s123" | "/site-audit-s123" => {
                    actions.export_sheet_s123_site_audit = true;
                    let rep = universal_canvas.run_end_to_end_audit(&build_view.bim_bus.project);
                    self.push_trace(
                        format!(
                            "Sheet S-123 ready (DCR={:.1}%, T1={:.2}s, {}/{} steps)",
                            rep.max_dcr * 100.0,
                            rep.fundamental_period_t1_s,
                            rep.calc_trace.len(),
                            9
                        ),
                        true,
                    );
                }
                "/export-audit" | "/audit-export" => {
                    let fmt = arg.trim().to_ascii_lowercase();
                    if fmt == "json" {
                        actions.export_site_audit_json = true;
                        self.push_trace("Site-to-Code audit JSON export queued", true);
                    } else {
                        actions.export_site_audit_csv = true;
                        self.push_trace("Site-to-Code audit CSV export queued", true);
                    }
                }
                "/export-earthwork" | "/earthwork-export" => {
                    let fmt = arg.trim().to_ascii_lowercase();
                    if universal_canvas.active_site_parcel.is_none() {
                        self.push_trace("No active site parcel — pick a parcel first (/parcel)", false);
                    } else if fmt == "json" {
                        actions.export_earthwork_json = true;
                        self.push_trace("Earthwork balance JSON export queued", true);
                    } else {
                        actions.export_earthwork_csv = true;
                        self.push_trace("Earthwork balance CSV export queued", true);
                    }
                }
                "/binder" | "/dossier-binder" | "/export-binder" => {
                    actions.export_unified_dossier_binder = true;
                    self.push_trace(
                        "Unified Multi-Sheet Dossier Binder export queued (S-000 + active sheets -> A3 HTML/SVG)",
                        true,
                    );
                }
                "/ded" | "/ded-set" | "/export-ded" => {
                    self.launchpad.checklist.step_sheet_exported = true;
                    actions.export_ded_drawing_set = true;
                    self.push_trace(
                        "Auto DED 2D Drawing Set export queued (S-200–S-205, true-scale ISO 128 A3 HTML/SVG)",
                        true,
                    );
                }
                "/vv-cert" | "/vv" | "/verify-cert" => {
                    self.launchpad.checklist.step_sheet_exported = true;
                    actions.export_vv_certificate_s099 = true;
                    self.push_trace(
                        "Open V&V Trust Lab run & Sheet S-099 certificate export queued",
                        true,
                    );
                }
                "/solver-bench" | "/sparse-bench" | "/fem-bench" => {
                    use crate::core::{
                        assemble_sparse_system, solve_sparse_with_backend, SparseBackendPreference,
                    };
                    let pref = match arg.trim().to_ascii_lowercase().as_str() {
                        "cpu" | "block-jacobi" => SparseBackendPreference::ForceCpuBlockJacobi,
                        "gpu" | "webgpu" | "wgpu" => SparseBackendPreference::PreferWebGpuMixed,
                        _ => SparseBackendPreference::Auto,
                    };
                    let model = build_view.bim_bus.project.to_structural_model();
                    #[cfg(not(target_arch = "wasm32"))]
                    let t0 = std::time::Instant::now();
                    match assemble_sparse_system(&model).and_then(|sys| {
                        solve_sparse_with_backend(&sys, pref, 1e-10, 5_000, None)
                    }) {
                        Ok(outcome) => {
                            #[cfg(not(target_arch = "wasm32"))]
                            let elapsed_ms = Some(t0.elapsed().as_secs_f64() * 1000.0);
                            #[cfg(target_arch = "wasm32")]
                            let elapsed_ms: Option<f64> = None;
                            self.push_trace(
                                format!(
                                    "Sparse FEM [{}]: {}",
                                    pref.label(),
                                    outcome.telemetry.format_badge(elapsed_ms)
                                ),
                                outcome.telemetry.converged,
                            );
                        }
                        Err(err) => {
                            self.push_trace(format!("Sparse FEM benchmark failed: {err}"), false);
                        }
                    }
                }
                "/profile" | "/workspace-profile" => {
                    if arg.trim().is_empty() {
                        self.set_workspace_profile_persisted(self.workspace_profile.next());
                    } else if let Some(parsed) = WorkspaceProfile::from_key(arg) {
                        self.set_workspace_profile_persisted(parsed);
                    } else {
                        self.push_trace(
                            "Unknown profile. Usage: /profile [core|arch|resilience|full]",
                            false,
                        );
                    }
                }
                "/infoview" | "/info-view" => {
                    use crate::core::FluidInfoViewMode;
                    let next = match arg.trim().to_ascii_lowercase().as_str() {
                        "" => universal_canvas.fluid_authoring.cycle_info_view_mode(),
                        "off" | "none" | "clean" => {
                            universal_canvas.fluid_authoring.info_view_mode = FluidInfoViewMode::Off;
                            universal_canvas.fluid_authoring.cached_info_view = None;
                            FluidInfoViewMode::Off
                        }
                        "dcr" | "heatmap" => {
                            universal_canvas.fluid_authoring.info_view_mode = FluidInfoViewMode::DcrHeatmap;
                            universal_canvas.fluid_authoring.cached_info_view = None;
                            FluidInfoViewMode::DcrHeatmap
                        }
                        "load" | "loadpath" | "path" => {
                            universal_canvas.fluid_authoring.info_view_mode = FluidInfoViewMode::LoadPathFlow;
                            universal_canvas.fluid_authoring.cached_info_view = None;
                            FluidInfoViewMode::LoadPathFlow
                        }
                        "eigengate" | "stability" | "he" => {
                            universal_canvas.fluid_authoring.info_view_mode = FluidInfoViewMode::StabilityEigenGate;
                            universal_canvas.fluid_authoring.cached_info_view = None;
                            FluidInfoViewMode::StabilityEigenGate
                        }
                        "sni" | "compliance" => {
                            universal_canvas.fluid_authoring.info_view_mode = FluidInfoViewMode::SniCompliance;
                            universal_canvas.fluid_authoring.cached_info_view = None;
                            FluidInfoViewMode::SniCompliance
                        }
                        "cost" | "carbon" | "co2" => {
                            universal_canvas.fluid_authoring.info_view_mode = FluidInfoViewMode::CostCarbonDelta;
                            universal_canvas.fluid_authoring.cached_info_view = None;
                            FluidInfoViewMode::CostCarbonDelta
                        }
                        "clash" | "xray" => {
                            universal_canvas.fluid_authoring.info_view_mode = FluidInfoViewMode::ClashXray;
                            universal_canvas.fluid_authoring.cached_info_view = None;
                            FluidInfoViewMode::ClashXray
                        }
                        _ => {
                            self.push_trace(
                                "Usage: /infoview [off|dcr|load|eigengate|sni|cost|clash]",
                                false,
                            );
                            universal_canvas.fluid_authoring.info_view_mode
                        }
                    };
                    self.push_trace(format!("Live Info View -> {}", next.label()), true);
                    if next != FluidInfoViewMode::Off {
                        self.launchpad.checklist.step_audit_run = true;
                    }
                }
                "/autoframe" | "/auto-frame" => {
                    use crate::core::{AutoFrameSpec, StructuralSystemKind};
                    let parts: Vec<&str> = arg.split_whitespace().collect();
                    let system = match parts.first().map(|s| s.to_ascii_lowercase()).as_deref() {
                        Some("core") | Some("shearwall") | Some("wall") => {
                            StructuralSystemKind::RcShearWallCore
                        }
                        Some("steel") | Some("portal") => StructuralSystemKind::SteelPortal,
                        Some("clt") | Some("timber") => StructuralSystemKind::MassTimberClt,
                        _ => StructuralSystemKind::RcMomentFrame,
                    };
                    let stories = parts
                        .get(1)
                        .and_then(|s| s.parse::<usize>().ok())
                        .unwrap_or(4)
                        .clamp(1, 30);
                    let bay_m = parts
                        .get(2)
                        .and_then(|s| s.parse::<f64>().ok())
                        .unwrap_or(7.0)
                        .clamp(3.0, 15.0);
                    let spec = AutoFrameSpec {
                        system,
                        stories,
                        target_bay_mm: bay_m * 1000.0,
                        ..AutoFrameSpec::default()
                    };
                    let span_x = (bay_m * 3.0) * 1000.0;
                    let span_y = (bay_m * 2.0) * 1000.0;
                    let poly = [
                        crate::core::geom::P2(0.0, 0.0),
                        crate::core::geom::P2(span_x, 0.0),
                        crate::core::geom::P2(span_x, span_y),
                        crate::core::geom::P2(0.0, span_y),
                    ];
                    let prev = build_view.bim_bus.commit_auto_frame_delta(&poly, &spec);
                    universal_canvas.fluid_authoring.auto_frame_spec = spec;
                    universal_canvas.fluid_authoring.last_stair_spec = prev.stair;
                    universal_canvas.fluid_authoring.last_auto_frame_preview = Some(prev.clone());
                    universal_canvas.fluid_authoring.dirty_tracker.mark_full_rebuild();
                    actions.sync_fem_and_earth = true;
                    self.push_trace(
                        format!(
                            "Auto-Frame [Δ]: {:?} {}F ({} cols, {} beams, {} walls, {} slabs, est DCR {:.2})",
                            system,
                            stories,
                            prev.estimated_columns,
                            prev.estimated_beams,
                            prev.estimated_core_walls,
                            prev.estimated_slabs,
                            prev.estimated_dcr
                        ),
                        true,
                    );
                }
                "/walkthrough" | "/walk" => {
                    let wt = &mut universal_canvas.fluid_authoring.walkthrough;
                    wt.active = match arg.trim().to_ascii_lowercase().as_str() {
                        "on" | "1" | "true" => true,
                        "off" | "0" | "false" => false,
                        _ => !wt.active,
                    };
                    self.push_trace(
                        format!(
                            "WASD Walkthrough -> {} (eye {:.2}m)",
                            if wt.active { "ON" } else { "OFF" },
                            wt.eye_height_mm * 1e-3
                        ),
                        true,
                    );
                }
                "/fluid" => {
                    use crate::core::FluidDrawMode;
                    let fa = &mut universal_canvas.fluid_authoring;
                    match arg.trim().to_ascii_lowercase().as_str() {
                        "" => {
                            fa.active = !fa.active;
                            if !fa.active {
                                fa.cancel_stroke();
                            }
                            self.push_trace(
                                format!("Fluid BIM -> {} ({})", if fa.active { "ON" } else { "OFF" }, fa.draw_mode.label()),
                                true,
                            );
                        }
                        "off" | "stop" => {
                            fa.active = false;
                            fa.cancel_stroke();
                            self.push_trace("Fluid BIM -> OFF", true);
                        }
                        "straight" | "line" => {
                            fa.active = true;
                            fa.draw_mode = FluidDrawMode::Straight;
                            self.push_trace("Fluid BIM -> Straight", true);
                        }
                        "arc" | "curve" => {
                            fa.active = true;
                            fa.draw_mode = FluidDrawMode::SimpleCurve;
                            self.push_trace("Fluid BIM -> Simple Curve (3-pt arc)", true);
                        }
                        "bezier" | "spline" => {
                            fa.active = true;
                            fa.draw_mode = FluidDrawMode::ComplexBezier;
                            self.push_trace("Fluid BIM -> Complex Bezier", true);
                        }
                        "chain" => {
                            fa.active = true;
                            fa.draw_mode = FluidDrawMode::ContinuousChain;
                            self.push_trace("Fluid BIM -> Continuous Chain", true);
                        }
                        "bay" | "grid" => {
                            fa.active = true;
                            fa.draw_mode = FluidDrawMode::GridBayFill;
                            self.push_trace("Fluid BIM -> Grid Bay Fill", true);
                        }
                        "upgrade" | "replace" => {
                            fa.active = true;
                            fa.draw_mode = FluidDrawMode::UpgradeReplace;
                            self.push_trace("Fluid BIM -> Upgrade / Replace Brush", true);
                        }
                        _ => {
                            self.push_trace(
                                "Usage: /fluid [straight|arc|bezier|chain|bay|upgrade|off]",
                                false,
                            );
                        }
                    }
                }
                "/stair" => {
                    let h_m = arg
                        .trim()
                        .trim_end_matches('m')
                        .parse::<f64>()
                        .unwrap_or(3.8)
                        .clamp(2.2, 9.0);
                    let st = crate::core::compute_adaptive_stair(h_m * 1000.0);
                    universal_canvas.fluid_authoring.last_stair_spec = Some(st);
                    self.push_trace(
                        format!(
                            "Blondel Stair ({:.2}m): {} risers @ {:.0}mm, tread {:.0}mm, run {:.2}m",
                            h_m, st.risers, st.riser_height_mm, st.tread_depth_mm, st.total_run_m
                        ),
                        true,
                    );
                }
                "/perf-cache" | "/mesh-cache" => {
                    let badge = universal_canvas
                        .webgpu_earth
                        .bim_dirty_cache
                        .telemetry
                        .format_badge();
                    let sched = &universal_canvas.fluid_authoring.reconcile_scheduler;
                    self.push_trace(
                        format!(
                            "{badge} | Physics[{}] reconciles={}",
                            sched.last_status, sched.total_reconciles
                        ),
                        true,
                    );
                }
                "/launchpad" | "/welcome" | "/quickstart" => {
                    self.toggle_exclusive_drawer("launchpad");
                    self.push_trace(
                        if self.launchpad.open {
                            "Welcome opened in Dynamic Island"
                        } else {
                            "Welcome closed"
                        },
                        true,
                    );
                }
                "/template" | "/starter" => {
                    use crate::core::{all_starter_templates, StarterTemplateId};
                    let key = arg.trim().to_ascii_lowercase();
                    if key.is_empty() || key == "list" {
                        let list = all_starter_templates()
                            .iter()
                            .map(|t| format!("{} ({})", t.id.as_key(), t.title))
                            .collect::<Vec<_>>()
                            .join(" · ");
                        self.push_trace(format!("Templates: {list}"), true);
                    } else if let Some(id) = StarterTemplateId::from_key(&key) {
                        actions.load_starter_template = Some(id);
                        self.launchpad.selected_template = id;
                        self.launchpad.open = false;
                        self.push_trace(
                            format!("Loading starter template: {} ({})", id.spec().title, id.spec().code),
                            true,
                        );
                    } else {
                        self.push_trace(
                            "Unknown template. Usage: /template [res2|office6|tower15|steel|curved|list]",
                            false,
                        );
                    }
                }
                "/vault-health" | "/quota" => {
                    let q = crate::core::web_bridge::storage_quota_snapshot(&self.vault_recovery);
                    let (valid, total) = self.vault_recovery.verify_all_checkpoints();
                    let warn = if q.is_near_quota() { " [NEAR QUOTA]" } else { "" };
                    self.push_trace(
                        format!(
                            "{} · Integrity {valid}/{total} OK{warn}",
                            q.format_badge()
                        ),
                        valid == total && !q.is_near_quota(),
                    );
                }
                "/checkpoints" | "/recovery" => {
                    if self.vault_recovery.checkpoints.is_empty() {
                        self.push_trace("No rolling recovery checkpoints stored yet.", true);
                    } else {
                        let summary = self
                            .vault_recovery
                            .checkpoints
                            .iter()
                            .rev()
                            .map(|r| {
                                let ok = if r.verify_integrity() { "OK" } else { "TAMPER" };
                                let state = if r.meta.clean_shutdown { "clean" } else { "unclean" };
                                format!(
                                    "#{} {} ({}e, {:.1}KB, {}, {state}, {ok})",
                                    r.meta.slot_id,
                                    r.meta.project_name,
                                    r.meta.element_count,
                                    r.meta.size_bytes as f64 / 1024.0,
                                    r.meta.sha256_prefix
                                )
                            })
                            .collect::<Vec<_>>()
                            .join(" | ");
                        self.push_trace(format!("Checkpoints: {summary}"), true);
                    }
                }
                "/restore-slot" | "/checkpoint-restore" => {
                    let slot = if arg.trim().is_empty() {
                        self.vault_recovery.checkpoints.last().map(|r| r.meta.slot_id)
                    } else {
                        arg.trim().parse::<u64>().ok()
                    };
                    if let Some(slot_id) = slot {
                        if self.vault_recovery.verify_checkpoint(slot_id) {
                            actions.restore_recovery_slot = Some(slot_id);
                            self.push_trace(
                                format!("Restoring verified checkpoint #{slot_id}..."),
                                true,
                            );
                        } else {
                            self.push_trace(
                                format!("Checkpoint #{slot_id} missing or failed SHA-256 verification."),
                                false,
                            );
                        }
                    } else {
                        self.push_trace("Usage: /restore-slot [slot_id]", false);
                    }
                }
                "/save-direct" | "/bind-save" => {
                    actions.save_direct_disk = true;
                    self.push_trace("Direct disk save triggered (Ctrl/Cmd+S)", true);
                }
                "/gpu-diag" | "/gpu-health" => {
                    let badge = universal_canvas.webgpu_earth.gpu_resilience.format_badge();
                    self.push_trace(badge, true);
                }
                "/gpu-tier" => {
                    use crate::views::webgpu_earth::GpuQualityTier;
                    let key = arg.trim();
                    let next = if key.is_empty() {
                        match universal_canvas.webgpu_earth.gpu_resilience.requested_tier {
                            GpuQualityTier::Auto => GpuQualityTier::Ultra,
                            GpuQualityTier::Ultra => GpuQualityTier::Balanced,
                            GpuQualityTier::Balanced => GpuQualityTier::MobileLowVram,
                            GpuQualityTier::MobileLowVram => GpuQualityTier::Auto,
                        }
                    } else if let Some(parsed) = GpuQualityTier::from_key(key) {
                        parsed
                    } else {
                        self.push_trace(
                            "Usage: /gpu-tier [auto|ultra|balanced|mobile]",
                            false,
                        );
                        universal_canvas.webgpu_earth.gpu_resilience.requested_tier
                    };
                    universal_canvas
                        .webgpu_earth
                        .gpu_resilience
                        .set_quality_tier(next);
                    crate::core::web_bridge::save_gpu_quality_tier_key(next.as_key());
                    self.push_trace(
                        format!(
                            "GPU Quality Tier -> {} (active: {}, {}px shadow)",
                            next.label(),
                            universal_canvas
                                .webgpu_earth
                                .gpu_resilience
                                .active_tier
                                .label(),
                            universal_canvas
                                .webgpu_earth
                                .gpu_resilience
                                .active_tier
                                .shadow_map_size()
                        ),
                        true,
                    );
                }
                "/gpu-recover" => {
                    universal_canvas.webgpu_earth.bim_dirty_cache.invalidate_all();
                    universal_canvas.webgpu_earth.gpu_resilience.mark_recovered();
                    self.push_trace(
                        "WebGPU caches invalidated & recovery state marked healthy.",
                        true,
                    );
                }
                "/titleblock" | "/tb" => {
                    self.push_trace(self.title_block_profile.format_badge(), true);
                }
                "/titleblock-set" => {
                    match self.title_block_profile.apply_kv_updates(arg) {
                        Ok(n) if n > 0 => {
                            crate::core::web_bridge::save_title_block_profile(
                                &self.title_block_profile,
                            );
                            self.push_trace(
                                format!(
                                    "Updated {n} field(s) -> {}",
                                    self.title_block_profile.format_badge()
                                ),
                                true,
                            );
                        }
                        Ok(_) => {
                            self.push_trace(
                                "Usage: /titleblock-set firm=Name; proj=NO; client=Owner; eor=Name; license=SKA; checker=Name",
                                false,
                            );
                        }
                        Err(err) => self.push_trace(err, false),
                    }
                }
                "/titleblock-rev" => {
                    let parts: Vec<&str> = arg.trim().splitn(2, char::is_whitespace).collect();
                    let rev_code = parts.first().copied().unwrap_or("").trim();
                    let desc = parts.get(1).copied().unwrap_or("Revision Issue").trim();
                    if rev_code.is_empty() {
                        self.push_trace(
                            "Usage: /titleblock-rev <Rev B> <Description>",
                            false,
                        );
                    } else {
                        let author = self.title_block_profile.engineer_of_record.clone();
                        self.title_block_profile
                            .push_revision(rev_code, desc, &author);
                        crate::core::web_bridge::save_title_block_profile(
                            &self.title_block_profile,
                        );
                        self.push_trace(
                            format!(
                                "Added revision '{rev_code}' -> {}",
                                self.title_block_profile.format_badge()
                            ),
                            true,
                        );
                    }
                }
                "/preview-sheet" | "/sheet-preview" | "/preview" => {
                    let key = arg.trim().to_ascii_lowercase().replace('-', "");
                    let idx = match key.as_str() {
                        "s200" | "0" | "floor" => 0,
                        "s201" | "1" | "framing" => 1,
                        "s202" | "2" | "column" | "columns" => 2,
                        "s203" | "3" | "foundation" | "footing" => 3,
                        "s204" | "4" | "section" | "sections" => 4,
                        "s205" | "5" | "bbs" | "schedule" => 5,
                        _ => self.sheet_preview.active_sheet_idx.min(5),
                    };
                    self.toggle_exclusive_drawer("sheet_preview");
                    self.sheet_preview.active_sheet_idx = idx;
                    self.sheet_preview.open = true;
                    self.sheet_preview.reset_view();
                    self.launchpad.checklist.step_sheet_exported = true;
                    self.push_trace(
                        format!("Opened A3 pure-vector previewer on Sheet S-{}", 200 + idx),
                        true,
                    );
                }
                "/export-boq" | "/boq-csv" | "/rab-csv" => {
                    if arg.trim().eq_ignore_ascii_case("json") {
                        actions.export_boq_rab_json = true;
                        self.push_trace("5D BOQ / RAB JSON export queued", true);
                    } else {
                        actions.export_boq_rab_csv = true;
                        self.push_trace("5D BOQ / RAB RFC-4180 CSV export queued", true);
                    }
                }
                "/export-members" => {
                    if arg.trim().eq_ignore_ascii_case("json") {
                        actions.export_member_summary_json = true;
                        self.push_trace("Member Design Summary JSON export queued", true);
                    } else {
                        actions.export_member_summary_csv = true;
                        self.push_trace("Member Design Summary RFC-4180 CSV export queued", true);
                    }
                }
                "/export-bcf" => {
                    if arg.trim().eq_ignore_ascii_case("json") {
                        actions.export_bcf_register_json = true;
                        self.push_trace("3D BCF Issue Register JSON export queued", true);
                    } else {
                        actions.export_bcf_register_csv = true;
                        self.push_trace("3D BCF Issue Register RFC-4180 CSV export queued", true);
                    }
                }
                "/pin" => {
                    use crate::core::IfcxReviewPinSeverity;
                    let parts: Vec<&str> = arg.trim().splitn(2, char::is_whitespace).collect();
                    let sub = parts.first().map(|s| s.to_ascii_lowercase()).unwrap_or_default();
                    let rest = parts.get(1).copied().unwrap_or("").trim();
                    let anchor_enu = if let Some((k, id)) = universal_canvas.highlighted_bim_element {
                        universal_canvas
                            .selected_bim_anchor_mm_and_z_m(&build_view.bim_bus.project, k, id)
                            .map(|([x, y], z, _)| [(x * 1e-3) as f32, (y * 1e-3) as f32, z as f32])
                            .unwrap_or([0.0, 0.0, 4.0])
                    } else {
                        [0.0, 0.0, 4.0]
                    };
                    let linked = universal_canvas
                        .highlighted_bim_element
                        .map(|(k, id)| format!("{k:?} #{id}"));
                    match sub.as_str() {
                        "" | "list" => {
                            if universal_canvas.review_pins_bcf.is_empty() {
                                self.push_trace(
                                    "No 3D BCF Review Pins yet — use `/pin add <title>`",
                                    true,
                                );
                            } else {
                                let msg = universal_canvas
                                    .review_pins_bcf
                                    .iter()
                                    .map(|p| format!("#{} [{}] {}", p.id, p.status.label(), p.title))
                                    .collect::<Vec<_>>()
                                    .join(" | ");
                                self.push_trace(format!("3D BCF Pins: {msg}"), true);
                            }
                        }
                        "add" | "new" => {
                            let title = if rest.is_empty() { "Structural Review Issue" } else { rest };
                            let pin = universal_canvas.add_review_pin(
                                title,
                                "Anchored in 3D Earth ENU coordinates",
                                anchor_enu,
                                IfcxReviewPinSeverity::Warning,
                                linked,
                            );
                            self.push_trace(
                                format!("Added 3D BCF Pin #{} '{}' at ({:.1}, {:.1}, {:.1})m", pin.id, pin.title, pin.pos_enu_m[0], pin.pos_enu_m[1], pin.pos_enu_m[2]),
                                true,
                            );
                        }
                        "critical" | "crit" => {
                            let title = if rest.is_empty() { "Critical Structural Finding" } else { rest };
                            let pin = universal_canvas.add_review_pin(
                                title,
                                "Critical BCF coordination issue",
                                anchor_enu,
                                IfcxReviewPinSeverity::Critical,
                                linked,
                            );
                            self.push_trace(
                                format!("Added Critical 3D BCF Pin #{} '{}'", pin.id, pin.title),
                                true,
                            );
                        }
                        "resolve" | "close" => {
                            let id = rest.parse::<u64>().unwrap_or(1);
                            if universal_canvas.resolve_review_pin(id) {
                                self.push_trace(format!("Resolved 3D BCF Pin #{id}"), true);
                            } else {
                                self.push_trace(format!("3D BCF Pin #{id} not found"), false);
                            }
                        }
                        "clear" => {
                            let cnt = universal_canvas.review_pins_bcf.len();
                            universal_canvas.review_pins_bcf.clear();
                            self.push_trace(format!("Cleared {cnt} 3D BCF Review Pin(s)"), true);
                        }
                        "on" | "show" => {
                            universal_canvas.show_review_pins_overlay = true;
                            self.push_trace("3D BCF Review Pins overlay ON", true);
                        }
                        "off" | "hide" => {
                            universal_canvas.show_review_pins_overlay = false;
                            self.push_trace("3D BCF Review Pins overlay OFF", true);
                        }
                        "ifcx" | "export" => {
                            actions.export_review_pins_ifcx = true;
                            self.push_trace(
                                format!(
                                    "Exporting {} 3D BCF Review Pin(s) -> .ifcx",
                                    universal_canvas.review_pins_bcf.len()
                                ),
                                true,
                            );
                        }
                        _ => {
                            let full = arg.trim();
                            let pin = universal_canvas.add_review_pin(
                                full,
                                "Anchored in 3D Earth ENU coordinates",
                                anchor_enu,
                                IfcxReviewPinSeverity::Warning,
                                linked,
                            );
                            self.push_trace(
                                format!("Added 3D BCF Pin #{} '{}'", pin.id, pin.title),
                                true,
                            );
                        }
                    }
                }
                "/fusion" => {
                    let arg_low = arg.trim().to_ascii_lowercase();
                    let auto_ret = matches!(arg_low.as_str(), "auto" | "retrofit" | "fix" | "converge");
                    let force_nl = arg_low.contains("full") || !auto_ret;
                    let cfg = crate::core::eigen_fusion::EigenFusionConfig {
                        auto_retrofit: auto_ret,
                        force_nonlinear: force_nl,
                        capture_ifcx_delta: true,
                        ..Default::default()
                    };
                    match universal_canvas.run_eigen_fusion_studio(&mut build_view.bim_bus, &cfg) {
                        Ok(rep) => {
                            if rep.total_retrofit_steps > 0 {
                                actions.sync_fem_and_earth = true;
                            }
                            self.open_eigenflow_drawer(3);
                            self.command_bar_expanded = true;
                            ai_assistant.chat_history.push(crate::models::ChatMessage {
                                is_user: false,
                                message: format!(
                                    "[Eigen-Fusion 4-Pillar Pipeline]\n• Verdict: {}\n• Baseline SHA-256: `{}` -> Final: `{}`\n• Compute Savings: {:.1}% | Iterations: {}",
                                    rep.summary_verdict,
                                    rep.baseline_ifcx_sha256_prefix,
                                    rep.final_ifcx_sha256_prefix,
                                    rep.compute_savings_pct,
                                    rep.iterations.len()
                                ),
                                time: crate::core::web_bridge::unix_timestamp_label(),
                            });
                            self.push_trace(rep.summary_verdict, rep.converged);
                        }
                        Err(err) => {
                            self.push_trace(format!("Eigen-Fusion error: {err}"), false);
                        }
                    }
                }
                "/iso" | "/3d" | "/bim" => {
                    self.apply_camera_preset(build_view, universal_canvas, "iso");
                    actions.fit_camera = true;
                }
                "/top" | "/2d" | "/plan" => {
                    self.apply_camera_preset(build_view, universal_canvas, "top");
                    actions.fit_camera = true;
                }
                "/fit" | "/zoom" => {
                    actions.fit_camera = true;
                    self.push_trace("Fitted Earth 3D camera to active model", true);
                }
                "/classic" | "/sidebar" => {
                    actions.switch_to_classic_ui = true;
                    self.push_trace("Switched to Classic 15-Pillar UI", true);
                }
                "/portal" | "/frame" | "/box" | "/grid" | "/col" | "/rebar" | "/clear" => {
                    let nl_cmd = trimmed.trim_start_matches('/');
                    match build_view.bim_bus.execute_natural_language(nl_cmd) {
                        Ok(msg) => {
                            if nl_cmd == "clear" {
                                self.selected_target = None;
                                universal_canvas.highlighted_bim_element = None;
                            } else {
                                self.active_canvas_mode = SpatialCanvasMode::EarthGlobe;
                                universal_canvas.globe_mode = true;
                                universal_canvas.ground_origin_anchored = true;
                            }
                            actions.sync_fem_and_earth = true;
                            actions.fit_camera = true;
                            self.push_trace(msg.clone(), true);
                            ai_assistant.chat_history.push(crate::models::ChatMessage {
                                is_user: false,
                                message: format!("[Spatial Command]: {msg}"),
                                time: crate::core::web_bridge::unix_timestamp_label(),
                            });
                        }
                        Err(err) => {
                            self.push_trace(err.clone(), false);
                        }
                    }
                }
                "/column" => {
                    let _ = SpatialManualTool::Column.apply(self, universal_canvas, build_view);
                }
                "/beam" => {
                    let _ = SpatialManualTool::Beam.apply(self, universal_canvas, build_view);
                }
                "/wall" => {
                    let _ = SpatialManualTool::Wall.apply(self, universal_canvas, build_view);
                }
                "/footing" => {
                    let _ = SpatialManualTool::Footing.apply(self, universal_canvas, build_view);
                }
                "/line" => {
                    let _ = SpatialManualTool::Line2D.apply(self, universal_canvas, build_view);
                }
                "/measure" => {
                    use crate::views::universal_canvas::SpatialMeasureMode;
                    let trimmed_arg = arg.trim();
                    let mut parts = trimmed_arg.split_whitespace();
                    let head = parts.next().unwrap_or("").to_ascii_lowercase();
                    match head.as_str() {
                        "" => {
                            let next = !(universal_canvas.measure_3d.active
                                || universal_canvas.measure_active);
                            universal_canvas.measure_3d.active = next;
                            universal_canvas.measure_active = next;
                            if !next {
                                universal_canvas.measure_3d.clear_pending();
                            }
                            self.push_trace(
                                if next {
                                    format!(
                                        "3D Measure ON ({})",
                                        universal_canvas.measure_3d.mode.label()
                                    )
                                } else {
                                    "3D Measure OFF".to_string()
                                },
                                true,
                            );
                        }
                        "dist" | "distance" | "3d" | "on" | "height" | "clear-height"
                        | "clearheight" | "elev" | "elevation" | "z" | "area" | "poly"
                        | "polygon" => {
                            let mode = if matches!(head.as_str(), "on") {
                                universal_canvas.measure_3d.mode
                            } else {
                                SpatialMeasureMode::parse(&head).unwrap_or(SpatialMeasureMode::Distance3D)
                            };
                            universal_canvas.measure_3d.active = true;
                            universal_canvas.measure_active = true;
                            universal_canvas.measure_3d.mode = mode;
                            universal_canvas.measure_3d.clear_pending();
                            self.push_trace(
                                format!("3D Measure -> {} (click points / BIM vertices)", mode.label()),
                                true,
                            );
                        }
                        "geodesic" | "earth" => {
                            universal_canvas.measure_3d.active = false;
                            universal_canvas.measure_active = true;
                            universal_canvas.measure_3d.clear_pending();
                            self.push_trace("Geodesic Earth Measure ON", true);
                        }
                        "snap" => {
                            let next = match parts.next().map(|s| s.to_ascii_lowercase()).as_deref() {
                                Some("on" | "true") => true,
                                Some("off" | "false") => false,
                                _ => !universal_canvas.measure_3d.snap_to_bim_vertices,
                            };
                            universal_canvas.measure_3d.snap_to_bim_vertices = next;
                            self.push_trace(
                                format!(
                                    "3D Measure BIM Vertex Snap: {}",
                                    if next { "ON" } else { "OFF" }
                                ),
                                true,
                            );
                        }
                        "show" => {
                            universal_canvas.measure_3d.show_annotations = true;
                            self.push_trace("3D Measurement pins visible", true);
                        }
                        "hide" => {
                            universal_canvas.measure_3d.show_annotations = false;
                            self.push_trace("3D Measurement pins hidden", true);
                        }
                        "finish" | "close" => {
                            if let Some(id) = universal_canvas.measure_3d.finish_pending_polygon("") {
                                let lbl = universal_canvas
                                    .measure_3d
                                    .pinned
                                    .iter()
                                    .find(|a| a.id == id)
                                    .map(|a| a.label.clone())
                                    .unwrap_or_default();
                                self.push_trace(format!("Pinned #{id}: {lbl}"), true);
                            } else {
                                self.push_trace(
                                    "Need >=3 pending points to finish 3D polygon measurement",
                                    false,
                                );
                            }
                        }
                        "undo" => {
                            if universal_canvas.measure_3d.undo_last_point_or_pin() {
                                self.push_trace("Undid last 3D measurement point/pin", true);
                            } else {
                                self.push_trace("No 3D measurement point/pin to undo", false);
                            }
                        }
                        "clear" | "reset" => {
                            universal_canvas.clear_measure();
                            self.push_trace("Cleared all 3D & geodesic measurements", true);
                        }
                        "off" => {
                            universal_canvas.measure_3d.active = false;
                            universal_canvas.measure_active = false;
                            universal_canvas.measure_3d.clear_pending();
                            self.push_trace("3D & Geodesic Measure OFF", true);
                        }
                        "note" => {
                            let rest: Vec<&str> = parts.collect();
                            let note_txt = rest.join(" ");
                            if universal_canvas.measure_3d.set_latest_note(&note_txt) {
                                self.push_trace(format!("Updated measurement note -> {note_txt}"), true);
                            } else {
                                self.push_trace("No pinned 3D measurement to annotate", false);
                            }
                        }
                        "export" | "ifcx" => {
                            actions.export_measurements_3d_ifcx = true;
                            self.push_trace(
                                format!(
                                    "Exporting {} pinned 3D measurement(s) -> .ifcx",
                                    universal_canvas.measure_3d.pinned.len()
                                ),
                                true,
                            );
                        }
                        "p2p" => {
                            let nums: Vec<f32> = parts
                                .filter_map(|t| t.replace(',', "").parse::<f32>().ok())
                                .collect();
                            if nums.len() >= 6 {
                                let p0 = [nums[0], nums[1], nums[2]];
                                let p1 = [nums[3], nums[4], nums[5]];
                                if let Some(id) = universal_canvas.measure_3d.add_pinned_annotation(
                                    SpatialMeasureMode::Distance3D,
                                    vec![p0, p1],
                                    String::new(),
                                ) {
                                    let lbl = universal_canvas
                                        .measure_3d
                                        .pinned
                                        .iter()
                                        .find(|a| a.id == id)
                                        .map(|a| a.label.clone())
                                        .unwrap_or_default();
                                    self.push_trace(format!("Pinned #{id}: {lbl}"), true);
                                }
                            } else {
                                self.push_trace(
                                    "Usage: /measure p2p <x1> <y1> <z1> <x2> <y2> <z2>",
                                    false,
                                );
                            }
                        }
                        _ => {
                            universal_canvas.measure_3d.active = true;
                            universal_canvas.measure_active = true;
                            self.push_trace(
                                "Usage: /measure [dist|height|area|geodesic|snap|show|hide|finish|undo|clear|off|note <text>|p2p <6 coords>]",
                                false,
                            );
                        }
                    }
                }
                "/lens" => {
                    let arg_l = arg.to_lowercase();
                    let next_lens = if arg_l.contains("dcr") || arg_l.contains("util") {
                        SpatialLens::DcrHeatmap
                    } else if arg_l.contains("eigengate") || arg_l.contains("ari") || arg_l.contains("red") {
                        SpatialLens::EigenGateRedundancy
                    } else if arg_l.contains("mom") || arg_l.contains("bmd") {
                        SpatialLens::BendingMoment
                    } else if arg_l.contains("shear") || arg_l.contains("sfd") {
                        SpatialLens::ShearForce
                    } else if arg_l.contains("ax") || arg_l.contains("nfd") {
                        SpatialLens::AxialForce
                    } else if arg_l.contains("def") || arg_l.contains("drift") || arg_l.contains("sway") {
                        SpatialLens::DeformedShape
                    } else if arg_l.contains("mod") || arg_l.contains("eig") || arg_l.contains("vib") {
                        SpatialLens::ModalVibration
                    } else if arg_l.contains("eq") || arg_l.contains("rep") || arg_l.contains("tha") {
                        SpatialLens::TimeHistoryReplay
                    } else if arg_l.contains("shm")
                        || arg_l.contains("atc")
                        || arg_l.contains("placard")
                        || arg_l.contains("sensor")
                    {
                        SpatialLens::ShmDigitalTwin
                    } else if arg_l.contains("4d") || arg_l.contains("time") {
                        SpatialLens::Erection4D
                    } else {
                        SpatialLens::Clean
                    };
                    self.apply_lens_to_views(next_lens, build_view, universal_canvas);
                    self.push_trace(format!("Earth 3D Lens: {}", next_lens.label()), true);
                }
                "/deform" | "/deflection" => {
                    if let Ok(scale) = arg.trim_end_matches('x').trim().parse::<f64>() {
                        if scale.is_finite() {
                            universal_canvas.earth_bim_author.deform_scale = scale.clamp(1.0, 150.0);
                        }
                    }
                    self.apply_lens_to_views(SpatialLens::DeformedShape, build_view, universal_canvas);
                    self.push_trace(
                        format!(
                            "Earth 3D 6-DOF Deformed Shape ({:.0}x, Δmax={:.1}mm)",
                            universal_canvas.earth_bim_author.deform_scale,
                            universal_canvas.earth_fem_cache.max_disp_mm
                        ),
                        true,
                    );
                }
                "/drift" => {
                    use crate::core::DriftRiskCategory;
                    let parts: Vec<&str> = arg.split_whitespace().collect();
                    let sub = parts.first().map(|s| s.to_ascii_lowercase()).unwrap_or_default();
                    match sub.as_str() {
                        "off" => {
                            universal_canvas.show_story_drift_overlay = false;
                            self.story_drift_drawer_open = false;
                            self.push_trace("Story Drift 3D Overlay & Drawer OFF".to_string(), true);
                            return actions;
                        }
                        "overlay" => {
                            universal_canvas.show_story_drift_overlay =
                                !universal_canvas.show_story_drift_overlay;
                        }
                        "cat2" | "cat1" | "cat12" => {
                            universal_canvas.story_drift_config.risk_category =
                                DriftRiskCategory::CatI_II;
                            universal_canvas.show_story_drift_overlay = true;
                            self.open_story_drift_drawer();
                        }
                        "cat3" => {
                            universal_canvas.story_drift_config.risk_category =
                                DriftRiskCategory::CatIII;
                            universal_canvas.show_story_drift_overlay = true;
                            self.open_story_drift_drawer();
                        }
                        "cat4" => {
                            universal_canvas.story_drift_config.risk_category =
                                DriftRiskCategory::CatIV;
                            universal_canvas.show_story_drift_overlay = true;
                            self.open_story_drift_drawer();
                        }
                        "cd" => {
                            if let Some(val) = parts.get(1).and_then(|s| s.parse::<f64>().ok()) {
                                if val.is_finite() {
                                    universal_canvas.story_drift_config.cd_factor =
                                        val.clamp(1.5, 8.0);
                                }
                            }
                            universal_canvas.show_story_drift_overlay = true;
                            self.open_story_drift_drawer();
                        }
                        "" | "on" => {
                            universal_canvas.show_story_drift_overlay = true;
                            self.open_story_drift_drawer();
                        }
                        _ => {
                            self.push_trace(
                                "Usage: /drift [on|off|overlay|cat2|cat3|cat4|cd <val>]".to_string(),
                                false,
                            );
                            return actions;
                        }
                    }
                    if let Some(rep) = universal_canvas
                        .ensure_story_drift_report(&build_view.bim_bus.project)
                        .cloned()
                    {
                        self.push_trace(rep.summary_line, rep.overall_pass);
                    } else {
                        self.push_trace(
                            "Story Drift Audit ON (create >= 2 elevated levels to compute drift)"
                                .to_string(),
                            true,
                        );
                    }
                }
                "/slab-audit" => {
                    use crate::core::SlabContourMetric;
                    let parts: Vec<&str> = arg.split_whitespace().collect();
                    let sub = parts.first().map(|s| s.to_ascii_lowercase()).unwrap_or_default();
                    match sub.as_str() {
                        "off" | "hide" => {
                            universal_canvas.show_slab_audit_overlay = false;
                            self.slab_audit_drawer_open = false;
                            self.push_trace("3D Slab Deflection & Punching Contour Overlay OFF", true);
                            return actions;
                        }
                        "deflection" | "defl" => {
                            universal_canvas.slab_audit_config.metric = SlabContourMetric::Deflection;
                            universal_canvas.show_slab_audit_overlay = true;
                            self.open_slab_audit_drawer();
                        }
                        "crack" | "wk" => {
                            universal_canvas.slab_audit_config.metric = SlabContourMetric::CrackWidth;
                            universal_canvas.show_slab_audit_overlay = true;
                            self.open_slab_audit_drawer();
                        }
                        "punching" | "b0" => {
                            universal_canvas.slab_audit_config.metric = SlabContourMetric::PunchingShear;
                            universal_canvas.show_slab_audit_overlay = true;
                            self.open_slab_audit_drawer();
                        }
                        "l240" => {
                            universal_canvas.slab_audit_config.deflection_limit_ratio = 240.0;
                            universal_canvas.show_slab_audit_overlay = true;
                            self.open_slab_audit_drawer();
                        }
                        "l360" => {
                            universal_canvas.slab_audit_config.deflection_limit_ratio = 360.0;
                            universal_canvas.show_slab_audit_overlay = true;
                            self.open_slab_audit_drawer();
                        }
                        "fc" => {
                            if let Some(val) = parts.get(1).and_then(|s| s.parse::<f64>().ok()) {
                                if val.is_finite() {
                                    universal_canvas.slab_audit_config.fc_mpa = val.clamp(17.0, 90.0);
                                }
                            }
                            universal_canvas.show_slab_audit_overlay = true;
                            self.open_slab_audit_drawer();
                        }
                        "" | "on" => {
                            universal_canvas.show_slab_audit_overlay = true;
                            self.open_slab_audit_drawer();
                        }
                        _ => {
                            self.push_trace(
                                "Usage: /slab-audit [on|off|deflection|crack|punching|l240|l360|fc <mpa>]".to_string(),
                                false,
                            );
                            return actions;
                        }
                    }
                    if let Some(rep) = universal_canvas
                        .ensure_slab_audit_report(&build_view.bim_bus.project)
                        .cloned()
                    {
                        self.push_trace(
                            format!(
                                "Slab Audit [{} | f'c {:.0} MPa]: Max δ={:.1} mm · wk={:.2} mm · b0 DCR={:.2}",
                                rep.governing_status.label(),
                                rep.config.fc_mpa,
                                rep.max_deflection_mm,
                                rep.max_crack_width_mm,
                                rep.max_punching_dcr
                            ),
                            rep.fail_count == 0,
                        );
                    } else {
                        self.push_trace("Slab Audit ON (add slabs/footings to evaluate contours)", true);
                    }
                }
                "/datum" => {
                    use crate::core::{BimCommand, P2};
                    let parts: Vec<&str> = arg.split_whitespace().collect();
                    let sub = parts.first().map(|s| s.to_ascii_lowercase()).unwrap_or_default();
                    let (mut min_x, mut max_x, mut min_y, mut max_y) =
                        (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
                    for g in &build_view.bim_bus.project.grids {
                        min_x = min_x.min(g.start.0).min(g.end.0);
                        max_x = max_x.max(g.start.0).max(g.end.0);
                        min_y = min_y.min(g.start.1).min(g.end.1);
                        max_y = max_y.max(g.start.1).max(g.end.1);
                    }
                    for c in &build_view.bim_bus.project.columns {
                        min_x = min_x.min(c.pos.0);
                        max_x = max_x.max(c.pos.0);
                        min_y = min_y.min(c.pos.1);
                        max_y = max_y.max(c.pos.1);
                    }
                    if !min_x.is_finite() {
                        min_x = -1500.0;
                        max_x = 9000.0;
                        min_y = -1500.0;
                        max_y = 9000.0;
                    }
                    match sub.as_str() {
                        "off" => {
                            universal_canvas.show_3d_datum_overlay = false;
                            self.datum_drawer_open = false;
                            self.push_trace("3D Grid & Level Datum Overlay OFF".to_string(), true);
                        }
                        "" | "on" => {
                            universal_canvas.show_3d_datum_overlay = true;
                            self.open_datum_drawer();
                            self.push_trace(
                                format!(
                                    "3D Structural Datum ON ({} grids, {} levels)",
                                    build_view.bim_bus.project.grids.len(),
                                    build_view.bim_bus.project.levels.len()
                                ),
                                true,
                            );
                        }
                        "add-x" | "add-y" => {
                            let coord_m = parts
                                .get(1)
                                .and_then(|s| s.parse::<f64>().ok())
                                .unwrap_or(12.0);
                            let coord_mm = coord_m * 1000.0;
                            let (lbl, start, end) = if sub == "add-x" {
                                let lbl = format!("{}", build_view.bim_bus.project.grids.len() + 1);
                                (lbl, P2(coord_mm, min_y - 1500.0), P2(coord_mm, max_y + 1500.0))
                            } else {
                                let ch = (b'A'
                                    + (build_view.bim_bus.project.grids.len() % 26) as u8)
                                    as char;
                                (
                                    ch.to_string(),
                                    P2(min_x - 1500.0, coord_mm),
                                    P2(max_x + 1500.0, coord_mm),
                                )
                            };
                            match build_view.bim_bus.execute(BimCommand::AddGridLine {
                                label: lbl,
                                start,
                                end,
                            }) {
                                Ok(msg) => {
                                    universal_canvas.show_3d_datum_overlay = true;
                                    actions.sync_fem_and_earth = true;
                                    self.push_trace(msg, true);
                                }
                                Err(e) => self.push_trace(e, false),
                            }
                        }
                        "move" => {
                            let target_lbl = parts.get(1).copied().unwrap_or("");
                            let delta_m = parts
                                .get(2)
                                .and_then(|s| s.parse::<f64>().ok())
                                .unwrap_or(0.5);
                            if let Some(gid) = build_view
                                .bim_bus
                                .project
                                .grids
                                .iter()
                                .find(|g| g.label.eq_ignore_ascii_case(target_lbl))
                                .map(|g| g.id)
                            {
                                match build_view.bim_bus.execute(BimCommand::MoveGridLine {
                                    grid_id: gid,
                                    delta_mm: delta_m * 1000.0,
                                    sync_hosted_elements: true,
                                }) {
                                    Ok(msg) => {
                                        universal_canvas.show_3d_datum_overlay = true;
                                        actions.sync_fem_and_earth = true;
                                        self.push_trace(msg, true);
                                    }
                                    Err(e) => self.push_trace(e, false),
                                }
                            } else {
                                self.push_trace(
                                    format!("Grid '{target_lbl}' not found"),
                                    false,
                                );
                            }
                        }
                        _ => {
                            self.push_trace(
                                "Usage: /datum [on|off|add-x <m>|add-y <m>|move <label> <delta_m>]"
                                    .to_string(),
                                false,
                            );
                        }
                    }
                }
                "/level" => {
                    use crate::core::BimCommand;
                    let parts: Vec<&str> = arg.split_whitespace().collect();
                    let sub = parts.first().map(|s| s.to_ascii_lowercase()).unwrap_or_default();
                    match sub.as_str() {
                        "" => {
                            universal_canvas.show_3d_datum_overlay = true;
                            self.open_datum_drawer();
                            self.push_trace(
                                format!(
                                    "Opened Level Elevation Editor ({} levels)",
                                    build_view.bim_bus.project.levels.len()
                                ),
                                true,
                            );
                        }
                        "add" => {
                            let h_m = parts
                                .get(1)
                                .and_then(|s| s.parse::<f64>().ok())
                                .unwrap_or(3.5)
                                .clamp(2.0, 12.0);
                            let top_mm = build_view
                                .bim_bus
                                .project
                                .levels
                                .iter()
                                .map(|l| l.elevation_mm)
                                .fold(0.0_f64, f64::max);
                            let next_mm = top_mm + h_m * 1000.0;
                            let next_idx = build_view.bim_bus.project.levels.len() + 1;
                            match build_view.bim_bus.execute(BimCommand::AddLevel {
                                name: format!("Level {next_idx} ({:+.2}m)", next_mm * 1e-3),
                                elevation_mm: next_mm,
                            }) {
                                Ok(msg) => {
                                    universal_canvas.show_3d_datum_overlay = true;
                                    actions.sync_fem_and_earth = true;
                                    self.push_trace(msg, true);
                                }
                                Err(e) => self.push_trace(e, false),
                            }
                        }
                        "set" | "shift" => {
                            let idx1 = parts
                                .get(1)
                                .and_then(|s| s.parse::<usize>().ok())
                                .unwrap_or(2);
                            let val_m = parts
                                .get(2)
                                .and_then(|s| s.parse::<f64>().ok())
                                .unwrap_or(0.5);
                            if let Some(lvl) = build_view
                                .bim_bus
                                .project
                                .levels
                                .get(idx1.saturating_sub(1))
                                .cloned()
                            {
                                let new_elev_mm = if sub == "set" {
                                    val_m * 1000.0
                                } else {
                                    lvl.elevation_mm + val_m * 1000.0
                                };
                                match build_view.bim_bus.execute(
                                    BimCommand::ShiftLevelStoryHeight {
                                        level_id: lvl.id,
                                        new_elevation_mm: new_elev_mm,
                                        cascade_upper_levels: true,
                                    },
                                ) {
                                    Ok(msg) => {
                                        universal_canvas.show_3d_datum_overlay = true;
                                        actions.sync_fem_and_earth = true;
                                        self.push_trace(msg, true);
                                    }
                                    Err(e) => self.push_trace(e, false),
                                }
                            } else {
                                self.push_trace(format!("Level #{idx1} not found"), false);
                            }
                        }
                        _ => {
                            self.push_trace(
                                "Usage: /level [add [h_m]|set <idx> <elev_m>|shift <idx> <delta_m>]"
                                    .to_string(),
                                false,
                            );
                        }
                    }
                }
                "/modal" | "/eigen" | "/vibrate" => {
                    if let Ok(m_num) = arg.trim().parse::<usize>() {
                        universal_canvas.earth_bim_author.active_modal_mode =
                            m_num.saturating_sub(1).min(2);
                    }
                    self.apply_lens_to_views(SpatialLens::ModalVibration, build_view, universal_canvas);
                    let m_idx = universal_canvas.earth_bim_author.active_modal_mode;
                    let period_str = universal_canvas
                        .earth_fem_cache
                        .modal_modes
                        .get(m_idx)
                        .map(|m| format!("T={:.2}s f={:.2}Hz", m.period_s, m.frequency_hz))
                        .unwrap_or_else(|| "animating".to_string());
                    self.push_trace(
                        format!("Earth 3D Modal Mode {} ({period_str})", m_idx + 1),
                        true,
                    );
                }
                "/n1" | "/disrupt" => {
                    let target_fid = arg
                        .trim()
                        .parse::<usize>()
                        .ok()
                        .or_else(|| match self.selected_target {
                            Some(SmartSelectionTarget::Column(id)) => {
                                universal_canvas.earth_fem_cache.fem_id(BimElementKind::Column, id)
                            }
                            Some(SmartSelectionTarget::Beam(id)) => {
                                universal_canvas.earth_fem_cache.fem_id(BimElementKind::Run, id)
                            }
                            Some(SmartSelectionTarget::Wall(id)) => {
                                universal_canvas.earth_fem_cache.fem_id(BimElementKind::Wall, id)
                            }
                            _ => None,
                        })
                        .or_else(|| {
                            members
                                .iter()
                                .max_by(|a, b| {
                                    let sa = a.utilization + (1.0 - a.eigengate).max(0.0);
                                    let sb = b.utilization + (1.0 - b.eigengate).max(0.0);
                                    sa.partial_cmp(&sb).unwrap_or(std::cmp::Ordering::Equal)
                                })
                                .map(|m| m.id)
                        });
                    if let Some(fid) = target_fid {
                        actions.toggle_n1_member = Some(fid);
                    } else {
                        self.push_trace("No FEM structural member available for N-1 disruption", false);
                    }
                }
                "/restore" | "/intact" => {
                    actions.restore_n1_simulation = true;
                }
                "/day" => {
                    let lon = universal_canvas.world_map.center_lat_lon.1;
                    universal_canvas.earth_world.camera.set_local_sun_hour(13.5, lon);
                    self.push_trace("Earth Vector lighting set to Daylight (13:30)", true);
                }
                "/dusk" | "/sunset" => {
                    let lon = universal_canvas.world_map.center_lat_lon.1;
                    universal_canvas.earth_world.camera.set_local_sun_hour(17.4, lon);
                    self.push_trace("Earth Vector lighting set to Golden Hour Dusk (17:24)", true);
                }
                "/night" => {
                    let lon = universal_canvas.world_map.center_lat_lon.1;
                    universal_canvas.earth_world.camera.set_local_sun_hour(22.0, lon);
                    self.push_trace("Earth Vector lighting set to Night (22:00, procedural windows)", true);
                }
                "/gpu" => {
                    universal_canvas.webgpu_earth.enabled = true;
                    let mode = if universal_canvas.webgpu_earth.is_active() {
                        "100% Pure WebGPU (WGSL) 3D renderer is always enabled"
                    } else {
                        "100% Pure WebGPU (WGSL) always enabled (headless CPU fallback active)"
                    };
                    self.push_trace(mode, true);
                }
                "/ifcx" => {
                    actions.export_ifcx = true;
                }
                "/earth-ifcx" | "/earth_ifcx" => {
                    actions.export_earth_ifcx = true;
                }
                "/road" => {
                    build_view.ground_author_tool = Ground3DAuthorTool::Orbit;
                    universal_canvas.earth_bim_author.active_tool =
                        crate::views::universal_canvas::EarthBimTool::Road;
                    universal_canvas.earth_bim_author.pending_start_mm = None;
                    universal_canvas.is_frozen = false;
                    self.push_trace(
                        format!(
                            "City-Builder IfcRoad active ({}) — click start & end on Earth 3D",
                            universal_canvas.city_scene.active_road_kind.label()
                        ),
                        true,
                    );
                }
                "/bridge" => {
                    build_view.ground_author_tool = Ground3DAuthorTool::Orbit;
                    universal_canvas.earth_bim_author.active_tool =
                        crate::views::universal_canvas::EarthBimTool::Bridge;
                    universal_canvas.earth_bim_author.pending_start_mm = None;
                    universal_canvas.is_frozen = false;
                    self.push_trace(
                        "City-Builder IfcBridge active (6.5m pier/deck) — click start & end on Earth 3D",
                        true,
                    );
                }
                "/zone" => {
                    build_view.ground_author_tool = Ground3DAuthorTool::Orbit;
                    universal_canvas.earth_bim_author.active_tool =
                        crate::views::universal_canvas::EarthBimTool::Zone;
                    universal_canvas.earth_bim_author.pending_start_mm = None;
                    universal_canvas.is_frozen = false;
                    self.push_trace(
                        format!(
                            "City-Builder IfcSpatialZone active ({}) — click on Earth 3D to zone parcel",
                            universal_canvas.city_scene.active_zone_kind.label()
                        ),
                        true,
                    );
                }
                "/gradepad" | "/grade" => {
                    let tin = universal_canvas.active_site_tin.get_or_insert_with(|| {
                        crate::core::gis::TinSurfaceMesh::generate_from_dem_preset(
                            universal_canvas.site_tin_preset,
                            400.0,
                            400.0,
                            36,
                            36,
                            1.0,
                        )
                    });
                    let pad = universal_canvas
                        .city_scene
                        .auto_grade_building_pad(&build_view.bim_bus.project, tin);
                    universal_canvas.show_terrain_contours = true;
                    self.push_trace(
                        format!(
                            "Graded {} ({:.0}x{:.0}m @ {:.1}m): Cut {:.0} m3 | Fill {:.0} m3",
                            pad.name,
                            pad.width_m,
                            pad.depth_m,
                            pad.target_elev_m,
                            pad.cut_volume_m3,
                            pad.fill_volume_m3
                        ),
                        true,
                    );
                }
                "/seismic" | "/wave" => {
                    let next = !universal_canvas.district_hazard.seismic_wave_active;
                    universal_canvas.district_hazard.seismic_wave_active = next;
                    if next {
                        universal_canvas.district_hazard.pounding_overlay_active = true;
                        universal_canvas.show_neighborhood_hazards = true;
                        let c = universal_canvas.active_site_coupling();
                        universal_canvas.district_hazard.seismic_pga_g =
                            f64::from(c.seismic_pga_ss_g).clamp(0.15, 1.5);
                    }
                    actions.run_district_hazard_audit = true;
                    self.push_trace(
                        format!(
                            "District Seismic Wave + Pounding: {}",
                            if next { "ON" } else { "OFF" }
                        ),
                        true,
                    );
                }
                "/wind" | "/venturi" => {
                    let next = !universal_canvas.district_hazard.venturi_wind_active;
                    universal_canvas.district_hazard.venturi_wind_active = next;
                    if next {
                        let c = universal_canvas.active_site_coupling();
                        universal_canvas.district_hazard.base_wind_ms =
                            f64::from(c.design_wind_ms).clamp(18.0, 65.0);
                    }
                    actions.run_district_hazard_audit = true;
                    self.push_trace(
                        format!(
                            "Venturi Urban Wind Streamlines: {}",
                            if next { "ON" } else { "OFF" }
                        ),
                        true,
                    );
                }
                "/flood" => {
                    let wl_opt = arg
                        .trim_end_matches('m')
                        .trim()
                        .parse::<f64>()
                        .ok()
                        .filter(|v| v.is_finite());
                    if let Some(wl) = wl_opt {
                        universal_canvas.district_hazard.flood_water_level_m =
                            wl.clamp(-5.0, 25.0);
                        universal_canvas.district_hazard.flood_plane_active = true;
                    } else {
                        universal_canvas.district_hazard.flood_plane_active =
                            !universal_canvas.district_hazard.flood_plane_active;
                    }
                    if universal_canvas.district_hazard.flood_plane_active {
                        universal_canvas.ensure_site_tin_generated();
                        universal_canvas.show_terrain_contours = true;
                    }
                    actions.run_district_hazard_audit = true;
                    self.push_trace(
                        format!(
                            "3D Flood Plane ({:+.1}m MSL): {}",
                            universal_canvas.district_hazard.flood_water_level_m,
                            if universal_canvas.district_hazard.flood_plane_active {
                                "ON"
                            } else {
                                "OFF"
                            }
                        ),
                        true,
                    );
                }
                "/hazard" | "/multihazard" => {
                    universal_canvas.ensure_site_tin_generated();
                    universal_canvas.show_terrain_contours = true;
                    universal_canvas.show_neighborhood_hazards = true;
                    universal_canvas.district_hazard.seismic_wave_active = true;
                    universal_canvas.district_hazard.pounding_overlay_active = true;
                    universal_canvas.district_hazard.venturi_wind_active = true;
                    universal_canvas.district_hazard.flood_plane_active = true;
                    actions.run_district_hazard_audit = true;
                }
                "/ai-capture" | "/aicapture" | "/scan-ifcx" => {
                    actions.ingest_ai_real_building_capture = true;
                }
                "/retrofit" => {
                    let strat = if arg.trim().is_empty() {
                        universal_canvas.retrofit_strategy
                    } else {
                        crate::core::retrofit::RetrofitStrategy::from_arg(arg)
                    };
                    universal_canvas.retrofit_strategy = strat;
                    actions.run_structural_retrofit = Some(strat);
                }
                "/brb" => {
                    let strat = crate::core::retrofit::RetrofitStrategy::BrbBracingOnly;
                    universal_canvas.retrofit_strategy = strat;
                    actions.run_structural_retrofit = Some(strat);
                }
                "/jacket" | "/jacketing" => {
                    let strat = crate::core::retrofit::RetrofitStrategy::RcJacketingOnly;
                    universal_canvas.retrofit_strategy = strat;
                    actions.run_structural_retrofit = Some(strat);
                }
                "/retrofit-ifcx" | "/delta-ifcx" => {
                    actions.export_retrofit_delta_ifcx = true;
                }
                "/before-after" | "/compare-retrofit" => {
                    actions.toggle_retrofit_before_after = true;
                }
                "/cascade" | "/collapse" => {
                    let daf = arg
                        .trim()
                        .trim_end_matches('x')
                        .trim()
                        .parse::<f64>()
                        .ok()
                        .filter(|v| v.is_finite())
                        .unwrap_or(universal_canvas.cascade_daf)
                        .clamp(1.0, 2.5);
                    universal_canvas.cascade_daf = daf;
                    actions.run_crc_cascade_screening = Some(daf);
                }
                "/crc" | "/structgnn" => {
                    actions.run_crc_cascade_screening = Some(universal_canvas.cascade_daf);
                }
                "/cascade-ifcx" | "/crc-ifcx" => {
                    actions.export_crc_cascade_ifcx = true;
                }
                "/ssi" | "/winkler" => {
                    let sub = arg.trim().to_ascii_lowercase();
                    if sub == "off" || sub == "fixed" {
                        universal_canvas.subsurface_ssi.ssi_coupling_enabled = false;
                    } else if sub == "on" {
                        universal_canvas.subsurface_ssi.ssi_coupling_enabled = true;
                        universal_canvas.subsurface_ssi.xray_subsurface_visible = true;
                    } else if !sub.is_empty() {
                        universal_canvas.subsurface_ssi.borehole_preset =
                            crate::core::geotech::BoreholePreset::from_arg(arg);
                        universal_canvas.subsurface_ssi.ssi_coupling_enabled = true;
                        universal_canvas.subsurface_ssi.xray_subsurface_visible = true;
                    } else {
                        let next = !universal_canvas.subsurface_ssi.ssi_coupling_enabled;
                        universal_canvas.subsurface_ssi.ssi_coupling_enabled = next;
                        if next {
                            universal_canvas.subsurface_ssi.xray_subsurface_visible = true;
                        }
                    }
                    actions.run_subsurface_ssi_sync = true;
                }
                "/borehole" | "/soil" | "/strata" => {
                    universal_canvas.subsurface_ssi.borehole_preset = if arg.trim().is_empty() {
                        universal_canvas.subsurface_ssi.borehole_preset.cycle_next()
                    } else {
                        crate::core::geotech::BoreholePreset::from_arg(arg)
                    };
                    universal_canvas.subsurface_ssi.xray_subsurface_visible = true;
                    universal_canvas.subsurface_ssi.ssi_coupling_enabled = true;
                    actions.run_subsurface_ssi_sync = true;
                }
                "/liquefaction" | "/liquefy" => {
                    let sub = arg.trim().to_ascii_lowercase();
                    let next = if sub == "off" || sub == "false" {
                        false
                    } else if sub == "on" || sub == "true" {
                        true
                    } else {
                        !universal_canvas.subsurface_ssi.liquefaction_trigger_active
                    };
                    universal_canvas.subsurface_ssi.liquefaction_trigger_active = next;
                    if next {
                        universal_canvas.subsurface_ssi.xray_subsurface_visible = true;
                        universal_canvas.subsurface_ssi.ssi_coupling_enabled = true;
                    }
                    actions.run_subsurface_ssi_sync = true;
                }
                "/subsurface" | "/xray" => {
                    let sub = arg.trim().to_ascii_lowercase();
                    universal_canvas.subsurface_ssi.xray_subsurface_visible =
                        if sub == "off" || sub == "false" {
                            false
                        } else if sub == "on" || sub == "true" {
                            true
                        } else {
                            !universal_canvas.subsurface_ssi.xray_subsurface_visible
                        };
                    actions.run_subsurface_ssi_sync = true;
                }
                "/ssi-ifcx" | "/geotech-ifcx" => {
                    actions.export_subsurface_ssi_ifcx = true;
                }
                "/snapshot" | "/ifcx-baseline" => {
                    actions.capture_ifcx_baseline = true;
                }
                "/diff" | "/ifcx-diff" => {
                    let sub = arg.trim().to_ascii_lowercase();
                    if sub == "off" || sub == "close" {
                        self.ifcx_diff_drawer_open = false;
                        universal_canvas.ifcx_diff_overlay_active = false;
                    } else {
                        if !sub.is_empty() {
                            universal_canvas.ifcx_diff_filter =
                                crate::core::ifcx::IfcxDiffLayerFilter::from_arg(arg);
                        }
                        self.vault_drawer_open = false;
                        self.vault_path_popover_open = false;
                        self.context_picker_open = false;
                        self.history_popover_open = false;
                        self.api_key_popover_open = false;
                        self.portfolio_drawer_open = false;
                        self.ground_motion_drawer_open = false;
                        self.ifcx_diff_drawer_open = true;
                        universal_canvas.ifcx_diff_overlay_active = true;
                    }
                    actions.run_ifcx_visual_diff = true;
                }
                "/diff-ifcx" => {
                    actions.export_ifcx_diff_manifest = true;
                }
                "/dossier" | "/dossier-svg" | "/vector-dossier" => {
                    actions.export_vector_dossier_svg = true;
                }
                "/portfolio" | "/district-retrofit" => {
                    let sub = arg.trim().to_ascii_lowercase();
                    if sub == "off" || sub == "close" {
                        self.portfolio_drawer_open = false;
                        universal_canvas.portfolio_retrofit_config.overlay_visible = false;
                        actions.run_portfolio_retrofit = true;
                    } else if sub == "fly" || sub == "next" || sub == "jump" || sub == "world" {
                        self.attach_context(AiContextAttachment::WorldPortfolio);
                        let sum = universal_canvas.world_index.portfolio_summary();
                        if sum.critical_count > 0 {
                            actions.fly_to_next_world_building =
                                Some(crate::core::gis::WorldPortfolioFilter::CriticalRisk);
                        } else if sum.unlocated_count > 0 {
                            actions.fly_to_next_world_building =
                                Some(crate::core::gis::WorldPortfolioFilter::UnlocatedStaging);
                        }
                        self.push_trace(
                            format!(
                                "World Portfolio fly-to: {} total ({} unlocated, {} critical)",
                                sum.total_buildings, sum.unlocated_count, sum.critical_count
                            ),
                            true,
                        );
                    } else {
                        if !sub.is_empty() {
                            universal_canvas.portfolio_retrofit_config.objective =
                                crate::core::portfolio_retrofit::PortfolioOptimizationObjective::from_arg(arg);
                        }
                        self.attach_context(AiContextAttachment::WorldPortfolio);
                        self.vault_drawer_open = false;
                        self.vault_path_popover_open = false;
                        self.context_picker_open = false;
                        self.history_popover_open = false;
                        self.api_key_popover_open = false;
                        self.ifcx_diff_drawer_open = false;
                        self.ground_motion_drawer_open = false;
                        self.portfolio_drawer_open = true;
                        universal_canvas.portfolio_retrofit_config.overlay_visible = true;
                        actions.run_portfolio_retrofit = true;
                    }
                }
                "/pareto" => {
                    self.vault_drawer_open = false;
                    self.vault_path_popover_open = false;
                    self.context_picker_open = false;
                    self.history_popover_open = false;
                    self.api_key_popover_open = false;
                    self.ifcx_diff_drawer_open = false;
                    self.portfolio_drawer_open = true;
                    universal_canvas.portfolio_retrofit_config.overlay_visible = true;
                    actions.run_portfolio_retrofit = true;
                }
                "/budget" => {
                    let raw = arg
                        .trim()
                        .trim_start_matches('$')
                        .trim()
                        .to_ascii_lowercase();
                    let mult = if raw.ends_with('m') {
                        1_000_000.0
                    } else if raw.ends_with('k') {
                        1_000.0
                    } else {
                        1.0
                    };
                    let num_str = raw.trim_end_matches(&['k', 'm'][..]).trim();
                    if let Ok(v) = num_str.parse::<f64>() {
                        if v.is_finite() && v > 0.0 {
                            let scaled = if mult == 1.0 && v < 5_000.0 {
                                v * 1_000.0
                            } else {
                                v * mult
                            };
                            universal_canvas.portfolio_retrofit_config.budget_cap_usd =
                                scaled.clamp(25_000.0, 50_000_000.0);
                        }
                    }
                    self.vault_drawer_open = false;
                    self.vault_path_popover_open = false;
                    self.context_picker_open = false;
                    self.history_popover_open = false;
                    self.api_key_popover_open = false;
                    self.ifcx_diff_drawer_open = false;
                    self.portfolio_drawer_open = true;
                    universal_canvas.portfolio_retrofit_config.overlay_visible = true;
                    actions.run_portfolio_retrofit = true;
                }
                "/portfolio-ifcx" => {
                    actions.export_portfolio_retrofit_ifcx = true;
                }
                "/replay" | "/eq" | "/tha" | "/time-history" => {
                    let sub = arg.trim().to_ascii_lowercase();
                    if sub == "off" || sub == "close" {
                        self.ground_motion_drawer_open = false;
                        self.apply_lens_to_views(SpatialLens::Clean, build_view, universal_canvas);
                    } else {
                        if let Some(rec) = crate::core::ground_motion_replay::GroundMotionReplayConfig::record_from_arg(&sub) {
                            universal_canvas.ground_motion_replay_config.record = rec;
                        }
                        self.vault_drawer_open = false;
                        self.vault_path_popover_open = false;
                        self.context_picker_open = false;
                        self.history_popover_open = false;
                        self.api_key_popover_open = false;
                        self.ifcx_diff_drawer_open = false;
                        self.portfolio_drawer_open = false;
                        self.ground_motion_drawer_open = true;
                        universal_canvas.replay_anim_playing = true;
                        self.apply_lens_to_views(
                            SpatialLens::TimeHistoryReplay,
                            build_view,
                            universal_canvas,
                        );
                        actions.run_async_ground_motion_replay = true;
                    }
                }
                "/record" => {
                    let next_rec = if let Some(rec) =
                        crate::core::ground_motion_replay::GroundMotionReplayConfig::record_from_arg(arg)
                    {
                        rec
                    } else {
                        crate::core::ground_motion_replay::GroundMotionReplayConfig::next_record(
                            universal_canvas.ground_motion_replay_config.record,
                        )
                    };
                    universal_canvas.ground_motion_replay_config.record = next_rec;
                    self.vault_drawer_open = false;
                    self.vault_path_popover_open = false;
                    self.context_picker_open = false;
                    self.history_popover_open = false;
                    self.api_key_popover_open = false;
                    self.ifcx_diff_drawer_open = false;
                    self.portfolio_drawer_open = false;
                    self.ground_motion_drawer_open = true;
                    self.apply_lens_to_views(
                        SpatialLens::TimeHistoryReplay,
                        build_view,
                        universal_canvas,
                    );
                    actions.run_async_ground_motion_replay = true;
                    self.push_trace(
                        format!(
                            "Ground motion set to {} ({:.2}g) — running async...",
                            crate::core::ground_motion_replay::GroundMotionReplayConfig::record_short_label(next_rec),
                            next_rec.pga_g() * universal_canvas.ground_motion_replay_config.scale_factor
                        ),
                        true,
                    );
                }
                "/hinges" | "/plastic-hinges" => {
                    universal_canvas.ground_motion_replay_config.show_plastic_hinges =
                        !universal_canvas.ground_motion_replay_config.show_plastic_hinges;
                    self.apply_lens_to_views(
                        SpatialLens::TimeHistoryReplay,
                        build_view,
                        universal_canvas,
                    );
                    if let Some(ref rep) = universal_canvas.last_ground_motion_replay_report {
                        universal_canvas.replay_cursor_time_s = rep.peak_time_s;
                        universal_canvas.replay_anim_playing = false;
                    } else {
                        actions.run_async_ground_motion_replay = true;
                    }
                    self.push_trace(
                        format!(
                            "ASCE 41-17 3D Plastic Hinges {}",
                            if universal_canvas.ground_motion_replay_config.show_plastic_hinges {
                                "ON (jumped to peak drift)"
                            } else {
                                "OFF"
                            }
                        ),
                        true,
                    );
                }
                "/replay-ifcx" => {
                    actions.export_ground_motion_replay_ifcx = true;
                }
                "/at2" | "/accelerogram" => {
                    let sub = arg.trim().to_ascii_lowercase();
                    if sub == "clear" || sub == "off" || sub == "reset" {
                        universal_canvas.ground_motion_replay_config.custom_accelerogram = None;
                        self.open_ground_motion_drawer();
                        self.apply_lens_to_views(
                            SpatialLens::TimeHistoryReplay,
                            build_view,
                            universal_canvas,
                        );
                        actions.run_async_ground_motion_replay = true;
                        self.push_trace(
                            "Cleared custom accelerogram; reverted to built-in benchmark suite",
                            true,
                        );
                    } else if sub == "sample" || sub == "demo" || sub == "peer" {
                        match crate::core::time_history::parse_custom_accelerogram(
                            crate::core::time_history::sample_peer_at2_text(),
                            "PEER_Sample_Northridge_Sylmar.at2",
                        ) {
                            Ok(acc) => {
                                let label = format!(
                                    "{} (PGA={:.2}g, dt={:.3}s)",
                                    acc.name, acc.pga_x_g, acc.dt_s
                                );
                                universal_canvas
                                    .ground_motion_replay_config
                                    .custom_accelerogram = Some(acc);
                                self.open_ground_motion_drawer();
                                self.apply_lens_to_views(
                                    SpatialLens::TimeHistoryReplay,
                                    build_view,
                                    universal_canvas,
                                );
                                actions.run_async_ground_motion_replay = true;
                                self.push_trace(format!("Loaded sample PEER .at2: {label}"), true);
                            }
                            Err(err) => self.push_trace(err, false),
                        }
                    } else {
                        self.open_ground_motion_drawer();
                        actions.open_accelerogram_file_picker = true;
                    }
                }
                "/tridir" | "/3axis" => {
                    use crate::core::ground_motion_replay::TriDirectionalMode;
                    let sub = arg.trim().to_ascii_lowercase();
                    let next = match sub.as_str() {
                        "x" | "1d" | "uniaxial" => TriDirectionalMode::UniaxialX,
                        "xy" | "2d" | "biaxial" => TriDirectionalMode::BiaxialXY,
                        "xyz" | "3d" | "tridirectional" => TriDirectionalMode::TriDirectionalXYZ,
                        _ => universal_canvas
                            .ground_motion_replay_config
                            .tridirectional_mode
                            .next(),
                    };
                    universal_canvas.ground_motion_replay_config.tridirectional_mode = next;
                    self.open_ground_motion_drawer();
                    self.apply_lens_to_views(
                        SpatialLens::TimeHistoryReplay,
                        build_view,
                        universal_canvas,
                    );
                    actions.run_async_ground_motion_replay = true;
                    self.push_trace(
                        format!("Tri-Directional seismic coupling: {}", next.short_label()),
                        true,
                    );
                }
                "/match-sa" => {
                    let sub = arg.trim().to_ascii_lowercase();
                    let next = match sub.as_str() {
                        "on" | "1" | "true" => true,
                        "off" | "0" | "false" => false,
                        _ => !universal_canvas.ground_motion_replay_config.auto_match_sa_t1,
                    };
                    universal_canvas.ground_motion_replay_config.auto_match_sa_t1 = next;
                    self.ground_motion_drawer_tab = 1;
                    self.open_ground_motion_drawer();
                    self.apply_lens_to_views(
                        SpatialLens::TimeHistoryReplay,
                        build_view,
                        universal_canvas,
                    );
                    actions.run_async_ground_motion_replay = true;
                    self.push_trace(
                        format!(
                            "Auto Match SNI 1726 Sa(T1) spectrum scaling: {}",
                            if next { "ON" } else { "OFF" }
                        ),
                        true,
                    );
                }
                "/fragility" | "/p58" => {
                    let sub = arg.trim().to_ascii_lowercase();
                    if sub == "off" || sub == "hide" {
                        universal_canvas
                            .ground_motion_replay_config
                            .show_fragility_loss_overlay = false;
                        self.push_trace("FEMA P-58 3D story-loss halo overlay OFF", true);
                    } else {
                        universal_canvas
                            .ground_motion_replay_config
                            .show_fragility_loss_overlay = true;
                        self.ground_motion_drawer_tab = 1;
                        self.open_ground_motion_drawer();
                        self.apply_lens_to_views(
                            SpatialLens::TimeHistoryReplay,
                            build_view,
                            universal_canvas,
                        );
                        if universal_canvas.last_ground_motion_replay_report.is_none() {
                            actions.run_async_ground_motion_replay = true;
                        }
                        self.push_trace(
                            "Opened FEMA P-58 Fragility & Spectrum tab with 3D story-loss halo",
                            true,
                        );
                    }
                }
                "/fragility-ifcx" => {
                    actions.export_fragility_loss_ifcx = true;
                }
                "/shm" => {
                    self.shm_drawer_tab = 0;
                    self.open_shm_drawer();
                    self.apply_lens_to_views(
                        SpatialLens::ShmDigitalTwin,
                        build_view,
                        universal_canvas,
                    );
                    actions.run_shm_digital_twin = true;
                }
                "/sensors" => {
                    let sub = arg.trim().to_ascii_lowercase();
                    if sub.contains("sample") {
                        let csv = crate::core::sample_shm_telemetry_csv();
                        if let Ok(log) = crate::core::parse_shm_telemetry_log(&csv, "sample_shm.csv") {
                            universal_canvas.shm_twin_config.custom_telemetry = Some(log);
                            universal_canvas.shm_twin_config.fault_scenario =
                                crate::core::ShmFaultScenario::CustomTelemetryStream;
                            self.shm_drawer_tab = 0;
                            self.open_shm_drawer();
                            self.apply_lens_to_views(
                                SpatialLens::ShmDigitalTwin,
                                build_view,
                                universal_canvas,
                            );
                            actions.run_shm_digital_twin = true;
                            self.push_trace("Loaded sample 3-story SHM sensor stream (CSV)", true);
                        }
                    } else if sub == "clear" || sub == "reset" {
                        universal_canvas.shm_twin_config.custom_telemetry = None;
                        universal_canvas.shm_twin_config.fault_scenario =
                            crate::core::ShmFaultScenario::NominalIntact;
                        self.shm_drawer_tab = 0;
                        self.open_shm_drawer();
                        self.apply_lens_to_views(
                            SpatialLens::ShmDigitalTwin,
                            build_view,
                            universal_canvas,
                        );
                        actions.run_shm_digital_twin = true;
                        self.push_trace("Cleared custom SHM telemetry stream; reset to Nominal Intact", true);
                    } else if sub.contains("upload") || sub.contains("import") {
                        self.shm_drawer_tab = 0;
                        self.open_shm_drawer();
                        actions.open_shm_telemetry_picker = true;
                    } else {
                        self.shm_drawer_tab = 0;
                        self.open_shm_drawer();
                        self.apply_lens_to_views(
                            SpatialLens::ShmDigitalTwin,
                            build_view,
                            universal_canvas,
                        );
                        actions.run_shm_digital_twin = true;
                    }
                }
                "/placard" | "/atc20" => {
                    self.shm_drawer_tab = 1;
                    self.open_shm_drawer();
                    self.apply_lens_to_views(
                        SpatialLens::ShmDigitalTwin,
                        build_view,
                        universal_canvas,
                    );
                    actions.run_shm_digital_twin = true;
                }
                "/shm-fault" => {
                    let parts: Vec<&str> = arg.split_whitespace().collect();
                    let scen = parts
                        .first()
                        .and_then(|s| crate::core::ShmFaultScenario::from_keyword(s))
                        .unwrap_or(crate::core::ShmFaultScenario::SoftStoryFirstFloor);
                    let sev = parts
                        .get(1)
                        .and_then(|s| s.trim_end_matches('%').parse::<f64>().ok())
                        .unwrap_or(75.0)
                        .clamp(0.0, 100.0);
                    let story = parts
                        .get(2)
                        .and_then(|s| s.parse::<usize>().ok())
                        .unwrap_or(1)
                        .max(1);
                    universal_canvas.shm_twin_config.fault_scenario = scen;
                    universal_canvas.shm_twin_config.severity_pct = sev;
                    universal_canvas.shm_twin_config.target_story = story;
                    self.shm_drawer_tab = 0;
                    self.open_shm_drawer();
                    self.apply_lens_to_views(
                        SpatialLens::ShmDigitalTwin,
                        build_view,
                        universal_canvas,
                    );
                    actions.run_shm_digital_twin = true;
                    self.push_trace(
                        format!("SHM Fault: {} ({sev:.0}% @ L{story})", scen.short_label()),
                        true,
                    );
                }
                "/shm-ifcx" => {
                    actions.export_shm_atc20_ifcx = true;
                }
                "/evac" | "/lifelines" => {
                    universal_canvas.evacuation_config.overlay_visible = true;
                    self.open_evacuation_drawer();
                    actions.run_evacuation_routing = true;
                }
                "/safezone" => {
                    if !universal_canvas
                        .city_scene
                        .zones
                        .iter()
                        .any(|z| z.kind == crate::core::IfcxZoneKind::Park)
                    {
                        universal_canvas.city_scene.add_zone(
                            [65.0, 55.0],
                            32.0,
                            24.0,
                            0.0,
                            crate::core::IfcxZoneKind::Park,
                        );
                    }
                    universal_canvas.evacuation_config.overlay_visible = true;
                    self.open_evacuation_drawer();
                    actions.run_evacuation_routing = true;
                    self.push_trace(
                        "Added Safe Assembly Park Zone & recomputed evacuation lifelines",
                        true,
                    );
                }
                "/evac-ifcx" => {
                    actions.export_evacuation_ifcx = true;
                }
                "/watchdog" => {
                    self.shm_drawer_tab = 2;
                    self.open_shm_drawer();
                    self.apply_lens_to_views(
                        SpatialLens::ShmDigitalTwin,
                        build_view,
                        universal_canvas,
                    );
                    if universal_canvas.last_shm_twin_report.is_none() {
                        actions.run_shm_digital_twin = true;
                    }
                    self.push_trace("Opened Live WebSocket SHM Watchdog", true);
                }
                "/ws" => {
                    let url = if arg.trim().is_empty() {
                        universal_canvas.shm_watchdog.config.ws_url.clone()
                    } else {
                        arg.trim().to_string()
                    };
                    self.shm_drawer_tab = 2;
                    self.open_shm_drawer();
                    actions.connect_shm_ws = Some(url);
                }
                "/ws-stop" => {
                    actions.disconnect_shm_ws = true;
                }
                "/ws-sim" => {
                    let mode = crate::core::WatchdogSimMode::from_keyword(arg)
                        .unwrap_or(crate::core::WatchdogSimMode::AftershockPulse);
                    universal_canvas.shm_watchdog.start_simulator(mode);
                    self.shm_drawer_tab = 2;
                    self.open_shm_drawer();
                    self.apply_lens_to_views(
                        SpatialLens::ShmDigitalTwin,
                        build_view,
                        universal_canvas,
                    );
                    self.push_trace(format!("Watchdog Simulator: {}", mode.label()), true);
                }
                "/watchdog-ifcx" => {
                    actions.export_watchdog_ifcx = true;
                }
                "/gpu-compute" => {
                    self.ground_motion_drawer_tab = 2;
                    self.toggle_exclusive_drawer("ground_motion");
                    if universal_canvas.last_monte_carlo_report.is_none() {
                        actions.run_gpu_monte_carlo =
                            Some(universal_canvas.monte_carlo_config.normalized_sample_count());
                    }
                    self.push_trace("Opened WebGPU @compute Particles & Monte Carlo drawer", true);
                }
                "/mc" => {
                    let n = arg
                        .trim()
                        .parse::<u32>()
                        .ok()
                        .unwrap_or_else(|| universal_canvas.monte_carlo_config.normalized_sample_count())
                        .clamp(256, 16_384);
                    universal_canvas.monte_carlo_config.sample_count = n;
                    self.ground_motion_drawer_tab = 2;
                    if !self.ground_motion_drawer_open {
                        self.toggle_exclusive_drawer("ground_motion");
                    }
                    actions.run_gpu_monte_carlo = Some(n);
                    self.push_trace(
                        format!("Running FEMA P-58 Monte Carlo ({n} realizations)..."),
                        true,
                    );
                }
                "/particles" => {
                    if let Ok(cnt) = arg.trim().parse::<u32>() {
                        universal_canvas.monte_carlo_config.gpu_particle_count =
                            cnt.clamp(128, 4096);
                        universal_canvas.monte_carlo_config.gpu_particles_enabled = true;
                    } else {
                        universal_canvas.monte_carlo_config.gpu_particles_enabled =
                            !universal_canvas.monte_carlo_config.gpu_particles_enabled;
                    }
                    let on = universal_canvas.monte_carlo_config.gpu_particles_enabled;
                    if on && !universal_canvas.district_hazard.any_active() {
                        universal_canvas.district_hazard.seismic_wave_active = true;
                        universal_canvas.district_hazard.venturi_wind_active = true;
                    }
                    self.push_trace(
                        if on {
                            format!(
                                "GPU @compute Particles ON ({} @ 60 FPS)",
                                universal_canvas.monte_carlo_config.normalized_particle_count()
                            )
                        } else {
                            "GPU @compute Particles OFF".to_string()
                        },
                        true,
                    );
                }
                "/mc-ifcx" => {
                    actions.export_monte_carlo_ifcx = true;
                }
                "/checkpoint" => {
                    let lbl = if arg.trim().is_empty() {
                        universal_canvas.collab_state.checkpoint_label_draft.clone()
                    } else {
                        arg.trim().to_string()
                    };
                    self.open_collab_drawer(0);
                    actions.create_checkpoint_label = Some(lbl.clone());
                    self.push_trace(format!("Capturing signed IFCX checkpoint '{lbl}'..."), true);
                }
                "/approve" => {
                    self.open_collab_drawer(0);
                    actions.approve_checkpoint = true;
                    self.push_trace("Signing off active IFCX governance checkpoint...", true);
                }
                "/merge-ifcx" => {
                    self.open_collab_drawer(0);
                    actions.run_ifcx_three_way_merge = true;
                    self.push_trace("Running deterministic 3-way IFCX peer merge...", true);
                }
                "/risk-map" => {
                    let low = arg.trim().to_ascii_lowercase();
                    if low.contains("pml") || low.contains("mc") || low.contains("loss") {
                        universal_canvas.collab_state.config.risk_metric =
                            crate::core::ifcx_collab::DistrictRiskMetric::McPml90Loss;
                        universal_canvas.collab_state.config.risk_heatmap_visible = true;
                    } else if low.contains("eigengate") || low.contains("dcr") {
                        universal_canvas.collab_state.config.risk_metric =
                            crate::core::ifcx_collab::DistrictRiskMetric::StructuralEigenGate;
                        universal_canvas.collab_state.config.risk_heatmap_visible = true;
                    } else if low.contains("iso") || low.contains("evac") {
                        universal_canvas.collab_state.config.risk_metric =
                            crate::core::ifcx_collab::DistrictRiskMetric::EvacuationIsolation;
                        universal_canvas.collab_state.config.risk_heatmap_visible = true;
                    } else if low.contains("comp") {
                        universal_canvas.collab_state.config.risk_metric =
                            crate::core::ifcx_collab::DistrictRiskMetric::CompositeRisk;
                        universal_canvas.collab_state.config.risk_heatmap_visible = true;
                    } else if low == "off" {
                        universal_canvas.collab_state.config.risk_heatmap_visible = false;
                    } else {
                        universal_canvas.collab_state.config.risk_heatmap_visible = true;
                    }
                    self.open_collab_drawer(1);
                    actions.refresh_district_risk_field = true;
                    self.push_trace(
                        format!(
                            "District Risk Heatmap ({}) {}",
                            universal_canvas.collab_state.config.risk_metric.short_label(),
                            if universal_canvas.collab_state.config.risk_heatmap_visible {
                                "ON"
                            } else {
                                "OFF"
                            }
                        ),
                        true,
                    );
                }
                "/collab-ifcx" => {
                    self.open_collab_drawer(0);
                    actions.export_collab_bundle_ifcx = true;
                }
                "/trade-study" => {
                    let low = arg.trim().to_ascii_lowercase();
                    let obj = if low.contains("safe") || low.contains("eigengate") {
                        crate::core::trade_study::TradeStudyObjective::MaxSafetyEigenGate
                    } else if low.contains("cost") {
                        crate::core::trade_study::TradeStudyObjective::MinCost
                    } else if low.contains("carb") || low.contains("co2") {
                        crate::core::trade_study::TradeStudyObjective::MinCarbon
                    } else if low.contains("bal") {
                        crate::core::trade_study::TradeStudyObjective::Balanced
                    } else {
                        universal_canvas.trade_study_config.objective
                    };
                    universal_canvas.trade_study_config.objective = obj;
                    self.open_collab_drawer(2);
                    actions.run_trade_study = Some(obj);
                    actions.run_permit_compliance = true;
                    self.push_trace(
                        format!("Running 6-scenario Trade-Study ({})...", obj.short_label()),
                        true,
                    );
                }
                "/permit-check" => {
                    self.open_collab_drawer(2);
                    actions.run_permit_compliance = true;
                    self.push_trace("Auditing 10-clause SNI/ASCE/UFC Permit Matrix...", true);
                }
                "/permit-svg" => {
                    self.open_collab_drawer(2);
                    actions.export_permit_annex_svg = true;
                }
                "/relay" => {
                    let trimmed_arg = arg.trim();
                    self.open_collab_drawer(0);
                    if trimmed_arg.eq_ignore_ascii_case("off")
                        || trimmed_arg.eq_ignore_ascii_case("stop")
                    {
                        actions.disconnect_collab_relay = true;
                    } else {
                        let url = if trimmed_arg.is_empty() {
                            universal_canvas.collab_state.relay_url_draft.clone()
                        } else {
                            universal_canvas.collab_state.relay_url_draft = trimmed_arg.to_string();
                            trimmed_arg.to_string()
                        };
                        actions.connect_collab_relay = Some(url);
                    }
                }
                "/sync-peer" => {
                    self.open_collab_drawer(0);
                    actions.sync_peer_relay_delta = true;
                    self.push_trace("Syncing peer IFCX delta via Relay + 3-Way Merge...", true);
                }
                "/bbs" | "/cutlist" => {
                    let stock_m = if arg.trim().contains('6') { 6.0 } else { 12.0 };
                    universal_canvas.field_fab_config.stock_length_m = stock_m;
                    self.open_field_qaqc_drawer(0);
                    actions.run_field_fabrication = Some(stock_m);
                    self.push_trace(format!("Optimizing 1D Rebar BBS Cut-List ({stock_m:.0}m stock)..."), true);
                }
                "/qaqc-3d" => {
                    self.open_field_qaqc_drawer(1);
                    actions.toggle_field_qaqc_3d = true;
                }
                "/waypoint" => {
                    self.open_field_qaqc_drawer(1);
                    let total = universal_canvas
                        .last_field_fab_report
                        .as_ref()
                        .map(|r| r.waypoints.len())
                        .unwrap_or_else(|| {
                            let lp = &universal_canvas.field_qaqc_ledger;
                            lp.itps.len() + lp.ncrs.len()
                        })
                        .max(1);
                    let next_idx = if let Ok(one_based) = arg.trim().parse::<usize>() {
                        one_based.saturating_sub(1) % total
                    } else {
                        (universal_canvas.active_waypoint_idx + 1) % total
                    };
                    actions.fly_to_waypoint_idx = Some(next_idx);
                }
                "/shop-svg" => {
                    self.open_field_qaqc_drawer(0);
                    actions.export_shop_drawing_svg = true;
                }
                "/clonestory" | "/clone" => {
                    match self.clone_active_story_upward(build_view) {
                        Ok(_) => {
                            actions.sync_fem_and_earth = true;
                            actions.fit_camera = true;
                        }
                        Err(e) => self.push_trace(e, false),
                    }
                }
                "/footings" | "/foundations" => {
                    match self.auto_generate_missing_footings(build_view) {
                        Ok(_) => {
                            actions.sync_fem_and_earth = true;
                        }
                        Err(e) => self.push_trace(e, false),
                    }
                }
                "/fly" | "/go" | "/loc" => {
                    if let Some((label, lat, lon, zoom)) =
                        crate::core::gis::SlippyMapState::resolve_location_query(arg)
                    {
                        universal_canvas.ortho_2d.mode =
                            crate::views::universal_canvas::Ortho2DViewMode::Earth3D;
                        self.active_canvas_mode = SpatialCanvasMode::EarthGlobe;
                        universal_canvas.globe_mode = true;
                        universal_canvas.earth_osm_cache.clear_selection();
                        universal_canvas
                            .earth_world
                            .start_fly_to(&universal_canvas.world_map, lat, lon, zoom, &label);
                        universal_canvas.ground_origin_lat_lon = (lat, lon);
                        universal_canvas.ground_origin_anchored = true;
                        self.selected_target = Some(SmartSelectionTarget::EarthSite { lat, lon });
                        self.push_trace(format!("Flying Earth -> {label}"), true);
                    } else if !arg.trim().is_empty() {
                        let q_trim = arg.trim();
                        let q_low = q_trim.to_ascii_lowercase();
                        let local_hit = crate::core::gis::search_offline_city_catalog(q_trim)
                            .into_iter()
                            .next()
                            .or_else(|| {
                                self.geo_search_hits
                                    .iter()
                                    .find(|h| h.display_name.to_ascii_lowercase().contains(&q_low))
                                    .cloned()
                            });
                        if let Some(hit) = local_hit {
                            universal_canvas.ortho_2d.mode =
                                crate::views::universal_canvas::Ortho2DViewMode::Earth3D;
                            self.active_canvas_mode = SpatialCanvasMode::EarthGlobe;
                            universal_canvas.globe_mode = true;
                            universal_canvas.earth_osm_cache.clear_selection();
                            universal_canvas.earth_world.start_fly_to(
                                &universal_canvas.world_map,
                                hit.lat,
                                hit.lon,
                                15.5,
                                &hit.display_name,
                            );
                            universal_canvas.ground_origin_lat_lon = (hit.lat, hit.lon);
                            universal_canvas.ground_origin_anchored = true;
                            self.selected_target = Some(SmartSelectionTarget::EarthSite {
                                lat: hit.lat,
                                lon: hit.lon,
                            });
                            self.push_trace(format!("Flying Earth -> {}", hit.display_name), true);
                        } else {
                            self.geo_stream_busy = true;
                            self.pending_fly_on_geocode = true;
                            self.fly_geocode_last_query = q_low;
                            let _ = crate::core::web_bridge::geo_stream_geocode(q_trim);
                            self.push_trace(
                                format!("Searching '{q_trim}' via OpenStreetMap Nominatim..."),
                                true,
                            );
                        }
                    } else {
                        self.push_trace("Usage: /fly <city, address, or lat, lon>", false);
                    }
                }
                "/repair" => {
                    actions.run_auto_repair = true;
                    self.command_bar_expanded = true;
                    self.push_trace("Executed Closed-Loop AI Repair", true);
                }
                "/svd" | "/eigengate" | "/ari" => {
                    self.command_bar_expanded = true;
                    ai_assistant.execute_prompt(
                        "check svd mechanism and screen eigengate",
                        NavigationPillar::AnalysisSimulation,
                        members,
                        projects,
                        db_components,
                    );
                    self.push_trace("Ran SVD Kinematic Guard & EigenGate Linear Screening", true);
                }
                "/eigenflow" | "/woodbury" => {
                    self.command_bar_expanded = true;
                    self.open_eigenflow_drawer(0);
                    let target_id = arg.trim().parse::<usize>().ok();
                    if target_id.is_some() {
                        actions.eigenflow_select_element = target_id;
                    }
                    actions.run_eigenflow_studio = true;
                    let rep = universal_canvas.run_eigenflow_studio(&build_view.bim_bus.project);
                    let wb = &rep.woodbury;
                    ai_assistant.chat_history.push(crate::models::ChatMessage {
                        is_user: false,
                        message: format!(
                            "[EigenFlow Woodbury Non-Linear (Element #{})]: m_s={:.3}, ΔN={:.1} kN -> P2={} members, RRR={:.2}, μ={:.2} | {}",
                            wb.disrupted_element_id,
                            wb.stability_margin_ms,
                            wb.total_shed_force_kn,
                            wb.redistributed_p2.len(),
                            wb.residual_reserve_ratio_rrr,
                            wb.max_ductility_mu,
                            wb.prescriptive_recommendation,
                        ),
                        time: crate::core::web_bridge::unix_timestamp_label(),
                    });
                    self.push_trace("Ran Branch 2 EigenFlow Woodbury Non-Linear Screening", true);
                }
                "/eigenflow-studio" => {
                    self.open_eigenflow_drawer(0);
                    actions.run_eigenflow_studio = true;
                }
                "/pushover" => {
                    self.open_eigenflow_drawer(1);
                    let lower = arg.to_ascii_lowercase();
                    let pat = if lower.contains("uni") {
                        crate::core::pushover::LateralLoadPattern::UniformMass
                    } else if lower.contains("tri") {
                        crate::core::pushover::LateralLoadPattern::InvertedTriangular
                    } else {
                        crate::core::pushover::LateralLoadPattern::FirstModeModal
                    };
                    actions.eigenflow_set_pattern = Some(pat);
                }
                "/adrs" => {
                    self.open_eigenflow_drawer(1);
                    actions.run_eigenflow_studio = true;
                }
                "/eigenflow-3d" => {
                    self.open_eigenflow_drawer(0);
                    actions.toggle_eigenflow_3d = true;
                }
                "/eigenflow-ifcx" => {
                    actions.export_eigenflow_ifcx = true;
                }
                "/eigenflow-svg" => {
                    actions.export_eigenflow_svg = true;
                }
                "/eigenflow-cascade" | "/retrofit-advisor" => {
                    self.open_eigenflow_drawer(2);
                    actions.run_eigenflow_studio = true;
                    let rep = universal_canvas.run_eigenflow_studio(&build_view.bim_bus.project);
                    universal_canvas.eigenflow_active_cascade_wave =
                        rep.cascade.waves.len().saturating_sub(1);
                    universal_canvas.eigenflow_overlay_visible = true;
                    self.push_trace(rep.cascade.summary_verdict.clone(), true);
                }
                "/extreme" => {
                    self.open_extreme_events_drawer(0);
                    actions.run_extreme_events = true;
                }
                "/blast" => {
                    let nums: Vec<f64> = arg
                        .split_whitespace()
                        .filter_map(|s| s.trim_end_matches("kg").trim_end_matches('m').parse::<f64>().ok())
                        .collect();
                    if let Some(&mass) = nums.first() {
                        universal_canvas.extreme_events_config.explosive_mass_kg = mass.clamp(10.0, 5_000.0);
                    }
                    if let Some(&standoff) = nums.get(1) {
                        universal_canvas.extreme_events_config.standoff_distance_m = standoff.clamp(3.0, 120.0);
                    }
                    universal_canvas.extreme_events_config.mode =
                        crate::core::extreme_events::ExtremeEventMode::Blast;
                    self.open_extreme_events_drawer(0);
                    actions.run_extreme_events = true;
                }
                "/fire" => {
                    if let Ok(mins) = arg.trim().trim_end_matches("min").trim_end_matches('m').parse::<f64>() {
                        universal_canvas.extreme_events_config.exposure_minutes = mins.clamp(0.0, 180.0);
                    }
                    universal_canvas.extreme_events_config.mode =
                        crate::core::extreme_events::ExtremeEventMode::StructuralFire;
                    self.open_extreme_events_drawer(1);
                    actions.run_extreme_events = true;
                }
                "/fire-story" => {
                    if let Ok(story_1b) = arg.trim().trim_start_matches('L').parse::<usize>() {
                        universal_canvas.extreme_events_config.fire_story_idx = story_1b.saturating_sub(1);
                    }
                    universal_canvas.extreme_events_config.mode =
                        crate::core::extreme_events::ExtremeEventMode::StructuralFire;
                    self.open_extreme_events_drawer(1);
                    actions.run_extreme_events = true;
                }
                "/extreme-3d" => {
                    self.open_extreme_events_drawer(0);
                    actions.toggle_extreme_events_3d = true;
                }
                "/extreme-ifcx" => {
                    actions.export_extreme_events_ifcx = true;
                }
                "/extreme-svg" => {
                    actions.export_extreme_events_svg = true;
                }
                "/isolation" | "/lrb" | "/fps" | "/fvd" => {
                    let iso = if cmd == "/fps" || arg.to_ascii_lowercase().contains("fps") {
                        crate::core::isolation::IsolatorType::FrictionPendulum
                    } else if cmd == "/fvd" || arg.to_ascii_lowercase().contains("fvd") {
                        crate::core::isolation::IsolatorType::FluidViscousDamper
                    } else if arg.to_ascii_lowercase().contains("hdrb") {
                        crate::core::isolation::IsolatorType::HighDampingRubberBearing
                    } else {
                        crate::core::isolation::IsolatorType::LeadRubberBearing
                    };
                    universal_canvas.isolation_studio_config.isolator_type = iso;
                    self.open_isolation_drawer(0);
                    actions.run_isolation_studio = true;
                }
                "/isolation-3d" => {
                    self.open_isolation_drawer(0);
                    actions.toggle_isolation_3d = true;
                }
                "/isolation-ifcx" => {
                    actions.export_isolation_ifcx = true;
                }
                "/isolation-svg" => {
                    actions.export_isolation_svg = true;
                }
                "/wind-studio" | "/aero" | "/cladding" => {
                    self.open_wind_drawer(0);
                    actions.run_wind_studio = true;
                }
                "/wind-dir" => {
                    let nums: Vec<f64> = arg
                        .split_whitespace()
                        .filter_map(|t| t.trim_end_matches("deg").parse::<f64>().ok())
                        .collect();
                    if let Some(&v) = nums.first() {
                        if nums.len() >= 2 {
                            universal_canvas.wind_studio_config.basic_wind_speed_ms =
                                v.clamp(20.0, 90.0);
                            universal_canvas.wind_studio_config.wind_azimuth_deg =
                                nums[1].rem_euclid(360.0);
                        } else if v > 90.0 {
                            universal_canvas.wind_studio_config.wind_azimuth_deg =
                                v.rem_euclid(360.0);
                        } else {
                            universal_canvas.wind_studio_config.basic_wind_speed_ms =
                                v.clamp(20.0, 90.0);
                        }
                    }
                    self.open_wind_drawer(0);
                    actions.run_wind_studio = true;
                }
                "/wind-exposure" => {
                    let lo = arg.to_ascii_lowercase();
                    let exp = if lo.contains('b') {
                        crate::core::wind::ExposureCategory::ExposureB
                    } else if lo.contains('d') {
                        crate::core::wind::ExposureCategory::ExposureD
                    } else {
                        crate::core::wind::ExposureCategory::ExposureC
                    };
                    universal_canvas.wind_studio_config.exposure = exp;
                    self.open_wind_drawer(0);
                    actions.run_wind_studio = true;
                }
                "/wind-3d" => {
                    self.open_wind_drawer(0);
                    actions.toggle_wind_3d = true;
                }
                "/wind-ifcx" => {
                    actions.export_wind_ifcx = true;
                }
                "/wind-svg" => {
                    actions.export_wind_svg = true;
                }
                "/shear-wall" | "/sbe" => {
                    let nums: Vec<f64> = arg
                        .split_whitespace()
                        .filter_map(|t| t.parse::<f64>().ok())
                        .collect();
                    if let Some(&tw) = nums.first() {
                        universal_canvas.shear_wall_studio_config.wall_thickness_mm =
                            tw.clamp(200.0, 800.0);
                    }
                    if let Some(&fc) = nums.get(1) {
                        universal_canvas.shear_wall_studio_config.fc_mpa = fc.clamp(25.0, 70.0);
                    }
                    self.open_shear_wall_drawer(0);
                    actions.run_shear_wall_studio = true;
                }
                "/coupling-beam" => {
                    let nums: Vec<f64> = arg
                        .split_whitespace()
                        .filter_map(|t| t.parse::<f64>().ok())
                        .collect();
                    if let Some(&ln) = nums.first() {
                        universal_canvas.shear_wall_studio_config.cb_clear_span_m =
                            ln.clamp(0.8, 4.5);
                    }
                    if let Some(&h) = nums.get(1) {
                        universal_canvas.shear_wall_studio_config.cb_depth_m =
                            h.clamp(0.45, 1.8);
                    }
                    self.open_shear_wall_drawer(1);
                    actions.run_shear_wall_studio = true;
                }
                "/shear-wall-3d" => {
                    self.open_shear_wall_drawer(0);
                    actions.toggle_shear_wall_3d = true;
                }
                "/shear-wall-ifcx" => {
                    actions.export_shear_wall_ifcx = true;
                }
                "/shear-wall-svg" => {
                    actions.export_shear_wall_svg = true;
                }
                "/connection" | "/endplate" | "/shear-tab" => {
                    if cmd == "/shear-tab" {
                        universal_canvas.connection_studio_config.connection_type =
                            crate::core::connection::ConnectionType::ShearTabSinglePlate;
                    } else if cmd == "/endplate" {
                        universal_canvas.connection_studio_config.connection_type =
                            crate::core::connection::ConnectionType::ExtendedEndPlate4E;
                    }
                    let nums: Vec<f64> = arg
                        .split_whitespace()
                        .filter_map(|t| t.parse::<f64>().ok())
                        .collect();
                    if let Some(&db) = nums.first() {
                        universal_canvas.connection_studio_config.bolt_diameter_mm =
                            db.clamp(16.0, 36.0);
                    }
                    if let Some(&tp) = nums.get(1) {
                        universal_canvas.connection_studio_config.plate_thickness_mm =
                            tp.clamp(10.0, 50.0);
                    }
                    self.open_connection_drawer(0);
                    actions.run_connection_studio = true;
                }
                "/connection-3d" => {
                    self.open_connection_drawer(0);
                    actions.toggle_connection_3d = true;
                }
                "/connection-ifcx" => {
                    actions.export_connection_ifcx = true;
                }
                "/connection-svg" => {
                    actions.export_connection_svg = true;
                }
                "/prestress" | "/tendon" | "/pt-losses" => {
                    let lo = arg.to_ascii_lowercase();
                    if lo.contains("harp") {
                        universal_canvas.prestress_studio_config.profile_kind =
                            crate::core::prestressed_concrete::TendonProfileKind::HarpedTwoPoint;
                    } else if lo.contains("straight") {
                        universal_canvas.prestress_studio_config.profile_kind =
                            crate::core::prestressed_concrete::TendonProfileKind::StraightEccentric;
                    } else if lo.contains("para") {
                        universal_canvas.prestress_studio_config.profile_kind =
                            crate::core::prestressed_concrete::TendonProfileKind::Parabolic;
                    }
                    if let Some(ns) = arg
                        .split_whitespace()
                        .filter_map(|t| t.parse::<usize>().ok())
                        .next()
                    {
                        universal_canvas.prestress_studio_config.num_strands = ns.clamp(4, 64);
                    }
                    self.open_prestress_drawer(if cmd == "/pt-losses" { 1 } else { 0 });
                    actions.run_prestress_studio = true;
                }
                "/prestress-3d" => {
                    self.open_prestress_drawer(0);
                    actions.toggle_prestress_3d = true;
                }
                "/prestress-ifcx" => {
                    actions.export_prestress_ifcx = true;
                }
                "/prestress-svg" => {
                    actions.export_prestress_svg = true;
                }
                "/composite" | "/studs" | "/floor-vib" => {
                    let lo = arg.to_ascii_lowercase();
                    if lo.contains("para") {
                        universal_canvas.composite_studio_config.deck_orientation =
                            crate::core::composite::DeckOrientation::Parallel;
                    } else if lo.contains("perp") {
                        universal_canvas.composite_studio_config.deck_orientation =
                            crate::core::composite::DeckOrientation::Perpendicular;
                    }
                    if let Some(st) = arg
                        .split_whitespace()
                        .filter_map(|t| t.parse::<usize>().ok())
                        .next()
                    {
                        universal_canvas.composite_studio_config.studs_provided = st.clamp(12, 160);
                    }
                    self.open_composite_drawer(if cmd == "/floor-vib" { 1 } else { 0 });
                    actions.run_composite_studio = true;
                }
                "/composite-3d" => {
                    self.open_composite_drawer(0);
                    actions.toggle_composite_3d = true;
                }
                "/composite-ifcx" => {
                    actions.export_composite_ifcx = true;
                }
                "/composite-svg" => {
                    actions.export_composite_svg = true;
                }
                "/reliability" | "/form" | "/sorm" | "/beta-fragility" => {
                    let lo = arg.to_ascii_lowercase();
                    if cmd == "/form" || lo.contains("form") {
                        universal_canvas.reliability_studio_config.method =
                            crate::core::reliability_studio::ReliabilityMethod::FormHasoferLind;
                    } else if cmd == "/sorm" || lo.contains("sorm") {
                        universal_canvas.reliability_studio_config.method =
                            crate::core::reliability_studio::ReliabilityMethod::SormBreitung;
                    } else if lo.contains("fosm") {
                        universal_canvas.reliability_studio_config.method =
                            crate::core::reliability_studio::ReliabilityMethod::FosmLogNormal;
                    }
                    if lo.contains("drift") {
                        universal_canvas.reliability_studio_config.limit_state =
                            crate::core::reliability_studio::LimitStateKind::InterstoryDrift;
                    } else if lo.contains("col") || lo.contains("axial") {
                        universal_canvas.reliability_studio_config.limit_state =
                            crate::core::reliability_studio::LimitStateKind::AxialColumn;
                    } else if lo.contains("shear") {
                        universal_canvas.reliability_studio_config.limit_state =
                            crate::core::reliability_studio::LimitStateKind::ShearBrittle;
                    } else if lo.contains("flex") {
                        universal_canvas.reliability_studio_config.limit_state =
                            crate::core::reliability_studio::LimitStateKind::FlexurePlastic;
                    }
                    if let Some(tb) = arg
                        .split_whitespace()
                        .filter_map(|t| t.parse::<f64>().ok())
                        .next()
                    {
                        universal_canvas.reliability_studio_config.target_beta =
                            tb.clamp(2.0, 5.5);
                    }
                    self.open_reliability_drawer(if cmd == "/beta-fragility" { 1 } else { 0 });
                    actions.run_reliability_studio = true;
                }
                "/reliability-3d" => {
                    self.open_reliability_drawer(0);
                    actions.toggle_reliability_3d = true;
                }
                "/reliability-ifcx" => {
                    actions.export_reliability_ifcx = true;
                }
                "/reliability-svg" => {
                    actions.export_reliability_svg = true;
                }
                "/foundation" | "/pile-group" | "/punching" | "/winkler-cap" => {
                    let lo = arg.to_ascii_lowercase();
                    if lo.contains("soft") {
                        universal_canvas.foundation_studio_config.soil_type =
                            crate::core::geotech::SoilType::SoftClay;
                    } else if lo.contains("stiff") {
                        universal_canvas.foundation_studio_config.soil_type =
                            crate::core::geotech::SoilType::StiffClay;
                    } else if lo.contains("loose") {
                        universal_canvas.foundation_studio_config.soil_type =
                            crate::core::geotech::SoilType::LooseSand;
                    } else if lo.contains("dense") {
                        universal_canvas.foundation_studio_config.soil_type =
                            crate::core::geotech::SoilType::DenseSand;
                    } else if lo.contains("rock") || lo.contains("bed") {
                        universal_canvas.foundation_studio_config.soil_type =
                            crate::core::geotech::SoilType::Bedrock;
                    }
                    for tok in lo.split_whitespace() {
                        if let Some((lx, ly)) = tok.split_once('x') {
                            if let (Ok(nx), Ok(ny)) = (lx.parse::<usize>(), ly.parse::<usize>()) {
                                universal_canvas.foundation_studio_config.piles_x = nx.clamp(1, 5);
                                universal_canvas.foundation_studio_config.piles_y = ny.clamp(1, 5);
                            }
                        } else if let Ok(len_m) = tok.trim_end_matches('m').parse::<f64>() {
                            universal_canvas.foundation_studio_config.pile_length_m =
                                len_m.clamp(6.0, 48.0);
                        }
                    }
                    self.open_foundation_drawer(if cmd == "/punching" || cmd == "/winkler-cap" {
                        1
                    } else {
                        0
                    });
                    actions.run_foundation_studio = true;
                }
                "/foundation-3d" => {
                    self.open_foundation_drawer(0);
                    actions.toggle_foundation_3d = true;
                }
                "/foundation-ifcx" => {
                    actions.export_foundation_ifcx = true;
                }
                "/foundation-svg" => {
                    actions.export_foundation_svg = true;
                }
                "/4d-studio" | "/sequence" | "/scurve" | "/lca" => {
                    let lo = arg.to_ascii_lowercase();
                    if lo.contains("dri") || lo.contains("h2") {
                        universal_canvas.construction_lca_config.steel_route =
                            crate::core::construction_lca_studio::SteelSmeltingRoute::GreenHydrogenDri;
                    } else if lo.contains("eaf") {
                        universal_canvas.construction_lca_config.steel_route =
                            crate::core::construction_lca_studio::SteelSmeltingRoute::EafRecycled;
                    } else if lo.contains("bof") {
                        universal_canvas.construction_lca_config.steel_route =
                            crate::core::construction_lca_studio::SteelSmeltingRoute::BfBofStandard;
                    }
                    if lo.contains("geo") {
                        universal_canvas.construction_lca_config.concrete_mix =
                            crate::core::construction_lca_studio::ConcreteMixGrade::GeopolymerGreen;
                    } else if lo.contains("ggbs") {
                        universal_canvas.construction_lca_config.concrete_mix =
                            crate::core::construction_lca_studio::ConcreteMixGrade::Ggbs30LowCarbon;
                    } else if lo.contains("opc") {
                        universal_canvas.construction_lca_config.concrete_mix =
                            crate::core::construction_lca_studio::ConcreteMixGrade::OpcStandard;
                    }
                    if let Some(day) = lo
                        .split_whitespace()
                        .filter_map(|t| t.trim_start_matches("day").parse::<usize>().ok())
                        .next()
                    {
                        universal_canvas.construction_lca_config.active_day = day.min(540);
                    }
                    self.open_construction_lca_drawer(if cmd == "/lca" { 1 } else { 0 });
                    actions.run_construction_lca_studio = true;
                }
                "/4d-3d" => {
                    self.open_construction_lca_drawer(0);
                    actions.toggle_construction_3d = true;
                }
                "/4d-ifcx" => {
                    actions.export_construction_ifcx = true;
                }
                "/4d-svg" => {
                    actions.export_construction_svg = true;
                }
                "/master-dossier" | "/dossier-index" => {
                    actions.export_master_dossier_svg = true;
                }
                "/zoning" | "/far" | "/kdb" | "/klb" | "/sunpath" => {
                    let lo = arg.to_ascii_lowercase();
                    if lo.contains("cbd") || lo.contains("comm") {
                        universal_canvas
                            .zoning_config
                            .apply_preset(crate::core::zoning_agent::ZoningDistrictPreset::CommercialCbd);
                    } else if lo.contains("mix") {
                        universal_canvas
                            .zoning_config
                            .apply_preset(crate::core::zoning_agent::ZoningDistrictPreset::MixedUseUrban);
                    } else if lo.contains("res") {
                        universal_canvas
                            .zoning_config
                            .apply_preset(crate::core::zoning_agent::ZoningDistrictPreset::ResidentialHighDensity);
                    } else if lo.contains("inst") {
                        universal_canvas
                            .zoning_config
                            .apply_preset(crate::core::zoning_agent::ZoningDistrictPreset::MidRiseInstitutional);
                    } else if lo.contains("sub") || lo.contains("low") {
                        universal_canvas
                            .zoning_config
                            .apply_preset(crate::core::zoning_agent::ZoningDistrictPreset::LowRiseSuburban);
                    }
                    if cmd == "/far" || cmd == "/klb" {
                        if let Some(val) = lo
                            .split_whitespace()
                            .filter_map(|t| t.parse::<f64>().ok())
                            .next()
                        {
                            universal_canvas.zoning_config.klb_far = val.clamp(0.4, 24.0);
                        }
                    } else if cmd == "/kdb" {
                        if let Some(val) = lo
                            .split_whitespace()
                            .filter_map(|t| t.parse::<f64>().ok())
                            .next()
                        {
                            universal_canvas.zoning_config.kdb_bcr_pct = val.clamp(10.0, 90.0);
                        }
                    }
                    self.open_zoning_drawer(if cmd == "/sunpath" { 1 } else { 0 });
                    actions.run_zoning_agent = true;
                }
                "/envelope" | "/zoning-3d" => {
                    self.open_zoning_drawer(0);
                    actions.toggle_zoning_3d = true;
                }
                "/zoning-ifcx" => {
                    actions.export_zoning_ifcx = true;
                }
                "/program" | "/stack" | "/pack" | "/adjacency" => {
                    let lo = arg.to_ascii_lowercase();
                    if lo.contains("mix") {
                        universal_canvas.program_config.apply_typology(
                            crate::core::program_agent::BuildingTypologyPreset::MixedUseTower,
                        );
                    } else if lo.contains("off") {
                        universal_canvas.program_config.apply_typology(
                            crate::core::program_agent::BuildingTypologyPreset::OfficeHeadquarters,
                        );
                    } else if lo.contains("res") || lo.contains("apt") {
                        universal_canvas.program_config.apply_typology(
                            crate::core::program_agent::BuildingTypologyPreset::ResidentialApartment,
                        );
                    } else if lo.contains("hosp") || lo.contains("clin") {
                        universal_canvas.program_config.apply_typology(
                            crate::core::program_agent::BuildingTypologyPreset::HealthcareHospital,
                        );
                    } else if lo.contains("camp") || lo.contains("univ") {
                        universal_canvas.program_config.apply_typology(
                            crate::core::program_agent::BuildingTypologyPreset::UniversityCampus,
                        );
                    }
                    self.open_program_drawer(if cmd == "/adjacency" { 1 } else { 0 });
                    actions.run_spatial_program = true;
                }
                "/program-3d" => {
                    self.open_program_drawer(0);
                    actions.toggle_program_3d = true;
                }
                "/program-ifcx" => {
                    actions.export_program_ifcx = true;
                }
                "/massing" => {
                    let lo = arg.to_ascii_lowercase();
                    if lo.contains("court") {
                        universal_canvas.massing_config.selected_archetype =
                            crate::core::massing_agent::MassingArchetype::CourtyardBlock;
                    } else if lo.contains("bar") || lo.contains("slab") {
                        universal_canvas.massing_config.selected_archetype =
                            crate::core::massing_agent::MassingArchetype::LinearSlabBar;
                    } else if lo.contains("step") || lo.contains("terrace") {
                        universal_canvas.massing_config.selected_archetype =
                            crate::core::massing_agent::MassingArchetype::SteppedTerrace;
                    } else if lo.contains("podium") || lo.contains("tower") {
                        universal_canvas.massing_config.selected_archetype =
                            crate::core::massing_agent::MassingArchetype::PodiumTower;
                    }
                    universal_canvas.massing_overlay_visible = true;
                    self.open_massing_drawer(0);
                    actions.run_massing_study = true;
                }
                "/mass-to-bim" => {
                    let idx = crate::core::massing_agent::MassingArchetype::ALL
                        .iter()
                        .position(|&a| a == universal_canvas.massing_config.selected_archetype)
                        .unwrap_or(0);
                    self.open_massing_drawer(0);
                    actions.adopt_massing_to_bim = Some(idx);
                }
                "/massing-3d" => {
                    self.open_massing_drawer(0);
                    actions.toggle_massing_3d = true;
                }
                "/massing-ifcx" => {
                    actions.export_massing_ifcx = true;
                }
                "/design" | "/rfp" | "/brief" | "/feasibility" => {
                    let brief = arg.trim();
                    self.open_design_agent_drawer();
                    if !brief.is_empty() {
                        self.design_agent_brief_draft = brief.to_string();
                        actions.run_design_pipeline = Some(brief.to_string());
                    } else {
                        self.push_trace(
                            "AI Design Agent ready — enter RFP brief or click Run 6-Stage Pipeline",
                            true,
                        );
                    }
                }
                "/sheet-s115" => {
                    actions.export_feasibility_s115 = true;
                }
                "/sheet-s116" => {
                    actions.export_mep_s116 = true;
                }
                "/sheet-s117" => {
                    actions.export_clash_s117 = true;
                }
                "/sheet-s118" => {
                    actions.export_city_infra_s118 = true;
                }
                "/design-ifcx" => {
                    actions.export_design_ifcx = true;
                }
                "/solar" | "/ottv" | "/shadow" => {
                    let lo = arg.to_ascii_lowercase();
                    if lo.contains("clear") {
                        universal_canvas.solar_envelope_config.apply_glazing(
                            crate::core::solar_envelope::GlazingPerformancePreset::ClearSingle,
                        );
                    } else if lo.contains("tint") {
                        universal_canvas.solar_envelope_config.apply_glazing(
                            crate::core::solar_envelope::GlazingPerformancePreset::TintedDouble,
                        );
                    } else if lo.contains("low") {
                        universal_canvas.solar_envelope_config.apply_glazing(
                            crate::core::solar_envelope::GlazingPerformancePreset::LowESpectrallySelective,
                        );
                    } else if lo.contains("triple") {
                        universal_canvas.solar_envelope_config.apply_glazing(
                            crate::core::solar_envelope::GlazingPerformancePreset::TripleHighPerf,
                        );
                    }
                    if lo.contains("overhang") {
                        universal_canvas.solar_envelope_config.shading_strategy =
                            crate::core::solar_envelope::SolarShadingStrategy::HorizontalOverhang;
                    } else if lo.contains("fin") {
                        universal_canvas.solar_envelope_config.shading_strategy =
                            crate::core::solar_envelope::SolarShadingStrategy::VerticalFins;
                    } else if lo.contains("louver") || lo.contains("egg") {
                        universal_canvas.solar_envelope_config.shading_strategy =
                            crate::core::solar_envelope::SolarShadingStrategy::EggCrateLouvers;
                    } else if lo.contains("none") || lo.contains("unshaded") {
                        universal_canvas.solar_envelope_config.shading_strategy =
                            crate::core::solar_envelope::SolarShadingStrategy::None;
                    }
                    universal_canvas.solar_overlay_visible = true;
                    self.open_solar_drawer(if cmd == "/ottv" { 1 } else { 0 });
                    actions.run_solar_envelope = true;
                }
                "/solar-3d" => {
                    self.open_solar_drawer(0);
                    actions.toggle_solar_3d = true;
                }
                "/solar-ifcx" => {
                    actions.export_solar_ifcx = true;
                }
                "/daylight" | "/lux" | "/sda" => {
                    let lo = arg.to_ascii_lowercase();
                    if lo.contains("timber") || lo.contains("exec") {
                        universal_canvas.daylight_config.finish_palette =
                            crate::core::daylight_interior::InteriorFinishPalette::ExecutiveWarmTimber;
                    } else if lo.contains("concrete") || lo.contains("loft") {
                        universal_canvas.daylight_config.finish_palette =
                            crate::core::daylight_interior::InteriorFinishPalette::IndustrialExposedConcrete;
                    } else if lo.contains("clean") || lo.contains("health") {
                        universal_canvas.daylight_config.finish_palette =
                            crate::core::daylight_interior::InteriorFinishPalette::HealthcareCleanroom;
                    } else if lo.contains("minimal") {
                        universal_canvas.daylight_config.finish_palette =
                            crate::core::daylight_interior::InteriorFinishPalette::MinimalistDaylight;
                    }
                    if lo.contains("class") {
                        universal_canvas.daylight_config.space_typology =
                            crate::core::daylight_interior::InteriorSpaceTypology::Classroom;
                    } else if lo.contains("ward") || lo.contains("hosp") {
                        universal_canvas.daylight_config.space_typology =
                            crate::core::daylight_interior::InteriorSpaceTypology::HealthcareWard;
                    } else if lo.contains("retail") {
                        universal_canvas.daylight_config.space_typology =
                            crate::core::daylight_interior::InteriorSpaceTypology::RetailShowroom;
                    } else if lo.contains("res") {
                        universal_canvas.daylight_config.space_typology =
                            crate::core::daylight_interior::InteriorSpaceTypology::ResidentialSuite;
                    }
                    universal_canvas.daylight_overlay_visible = true;
                    self.open_daylight_drawer(if cmd == "/lux" { 1 } else { 0 });
                    actions.run_daylight_interior = true;
                }
                "/daylight-3d" => {
                    self.open_daylight_drawer(0);
                    actions.toggle_daylight_3d = true;
                }
                "/daylight-ifcx" => {
                    actions.export_daylight_ifcx = true;
                }
                "/undo" => {
                    if let Some(msg) = build_view.bim_bus.undo() {
                        actions.sync_fem_and_earth = true;
                        self.push_trace(msg, true);
                    } else if universal_canvas.undo() {
                        self.push_trace("Undid canvas stroke", true);
                    } else {
                        self.push_trace("Nothing to undo", false);
                    }
                }
                "/redo" => {
                    if let Some(msg) = build_view.bim_bus.redo() {
                        actions.sync_fem_and_earth = true;
                        self.push_trace(msg, true);
                    } else if universal_canvas.redo() {
                        self.push_trace("Redid canvas stroke", true);
                    } else {
                        self.push_trace("Nothing to redo", false);
                    }
                }
                "/browser" => {
                    self.open_project_browser_drawer(0);
                    self.push_trace("Opened Project Browser (Model Tree)", true);
                }
                "/layers" | "/vg" => {
                    self.open_project_browser_drawer(1);
                    self.push_trace("Opened Layers / Visibility Graphics (VG)", true);
                }
                "/properties" => {
                    self.open_properties_drawer();
                    self.push_trace("Opened Live Properties Inspector", true);
                }
                "/save" | "/export" => {
                    actions.export_archive = true;
                    self.push_trace("Exported .eigen.json workspace", true);
                }
                "/export-drafting-ifcx" | "/drafting-ifcx" => {
                    actions.export_drafting_ifcx = true;
                    self.push_trace("Exported IFCX 2D drafting layers & sketch (.ifcx)", true);
                }
                "/export-vg-ifcx" | "/vg-ifcx" => {
                    actions.export_vg_filtered_ifcx = true;
                    self.push_trace("Exported VG-filtered IFCX view (.ifcx)", true);
                }
                "/ifcx-stack" | "/layers-stack" => {
                    universal_canvas.sync_ifcx_base_layer(&build_view.bim_bus.project);
                    self.open_project_browser_drawer(2);
                    self.push_trace("Opened IFCX Multi-Layer Stage Stack", true);
                }
                "/delta-layer" | "/layer-delta" => {
                    let (lid, n) = universal_canvas
                        .capture_ifcx_delta_layer(&build_view.bim_bus.project, None);
                    self.open_project_browser_drawer(2);
                    self.push_trace(
                        format!("Captured IFCX delta layer '{lid}' ({n} changed nodes)"),
                        true,
                    );
                }
                "/flatten-ifcx" => {
                    actions.export_flattened_ifcx = true;
                    self.push_trace("Exported flattened composed IFCX stage (.ifcx)", true);
                }
                "/stage-delta-ifcx" | "/stack-delta-ifcx" => {
                    actions.export_delta_ifcx = true;
                    self.push_trace("Exported active IFCX stage layer / delta (.ifcx)", true);
                }
                "/variants" | "/variant-sets" => {
                    universal_canvas.ensure_ifcx_variant_baseline(&build_view.bim_bus.project);
                    self.ifcx_stack_subtab = 1;
                    self.open_project_browser_drawer(2);
                    self.push_trace("Opened IFCX Variant Sets & Research Matrix", true);
                }
                "/variant-suite" => {
                    let n = universal_canvas
                        .generate_research_variant_suite(&build_view.bim_bus.project);
                    self.ifcx_stack_subtab = 1;
                    self.open_project_browser_drawer(2);
                    self.push_trace(
                        format!("Generated {n}-option IFCX Research Variant Suite"),
                        true,
                    );
                }
                "/variant-capture" => {
                    let vname = if arg.trim().is_empty() {
                        "Custom Option"
                    } else {
                        arg.trim()
                    };
                    let vid = universal_canvas.capture_ifcx_variant(
                        &build_view.bim_bus.project,
                        vname,
                        "Captured from active BIM state",
                    );
                    self.ifcx_stack_subtab = 1;
                    self.open_project_browser_drawer(2);
                    self.push_trace(format!("Captured IFCX variant '{vid}'"), true);
                }
                "/variant-ifcx" => {
                    actions.export_variant_set_ifcx = true;
                    self.push_trace("Exported multi-variant IFCX document (.ifcx)", true);
                }
                "/variant-csv" => {
                    actions.export_variant_csv = true;
                    self.push_trace("Exported IFCX Variant Set research CSV (.csv)", true);
                }
                "/variant-latex" => {
                    actions.export_variant_latex = true;
                    self.push_trace("Exported IFCX Variant Set LaTeX table (.tex)", true);
                }
                "/apply-retrofit" => {
                    if universal_canvas.last_eigengate_sensitivity.is_none() {
                        universal_canvas.last_eigengate_sensitivity =
                            crate::core::EigenGateEngine::evaluate_sensitivity_and_retrofit_advisor(
                                &build_view.bim_bus.project.to_structural_model(),
                            )
                            .ok();
                    }
                    let (mid, strat) = universal_canvas
                        .last_eigengate_sensitivity
                        .as_ref()
                        .and_then(|s| s.candidates.first())
                        .map(|c| (c.member_id, c.strategy))
                        .unwrap_or((1, crate::core::RetrofitStrategyKind::SectionUpgrade25Pct));
                    actions.apply_eigengate_retrofit_candidate = Some((mid, strat));
                    self.open_eigenflow_drawer(2);
                    self.push_trace(
                        format!(
                            "Applying EigenGate retrofit candidate #{mid} ({}) as Delta .ifcx",
                            strat.label()
                        ),
                        true,
                    );
                }
                "/export-tab" | "/export-hub" => {
                    self.active_ribbon_tab = RibbonCategoryTab::Export;
                    self.close_focus_layer_return_to_ribbon();
                    self.mobile_deck_pinned = true;
                    self.push_trace("Switched to unified Export Ribbon tab", true);
                }
                "/sweep" | "/experiment-sweep" => {
                    let rep = universal_canvas.run_experiment_sweep(&build_view.bim_bus.project);
                    self.ifcx_stack_subtab = 2;
                    self.open_project_browser_drawer(2);
                    self.push_trace(rep.summary, true);
                }
                "/sweep-ifcx" => {
                    actions.export_sweep_ifcx = true;
                    self.push_trace("Exported Parametric Experiment Sweep (.ifcx)", true);
                }
                "/sweep-csv" => {
                    actions.export_sweep_csv = true;
                    self.push_trace("Exported Parametric Experiment Sweep (.csv)", true);
                }
                "/sweep-latex" => {
                    actions.export_sweep_latex = true;
                    self.push_trace("Exported Parametric Experiment Sweep LaTeX (.tex)", true);
                }
                "/sweep-svg" => {
                    actions.export_sweep_svg = true;
                    self.push_trace("Exported Experiment Sweep pure-vector chart (.svg)", true);
                }
                "/ifcxql" | "/query-ifcx" => {
                    if universal_canvas.ifcx_stage_stack.is_empty() {
                        universal_canvas.sync_ifcx_base_layer(&build_view.bim_bus.project);
                    }
                    let expr = if arg.trim().is_empty() {
                        self.ifcxql_query_input.clone()
                    } else {
                        arg.trim().to_string()
                    };
                    self.ifcxql_query_input = expr.clone();
                    let doc = universal_canvas
                        .ifcx_stage_stack
                        .export_flattened_document("composed_stage");
                    let filter = crate::core::parse_ifcxql_expression(&expr);
                    let res = doc.query_graph(&filter, &expr);
                    let summary = res.to_summary();
                    self.last_ifcxql_result = Some(res);
                    self.ifcx_stack_subtab = 3;
                    self.open_project_browser_drawer(2);
                    self.push_trace(summary, true);
                }
                "/island-height" | "/compact-island" => {
                    self.island_height_expanded = !self.island_height_expanded;
                    self.push_trace(
                        format!(
                            "Dynamic Island height -> {}",
                            if self.island_height_expanded {
                                "Tall Reading Mode"
                            } else {
                                "Low-Profile Horizontal Slide"
                            }
                        ),
                        true,
                    );
                }
                "/bylayer" => {
                    universal_canvas.visibility_graphics.color_by_layer =
                        !universal_canvas.visibility_graphics.color_by_layer;
                    self.push_trace(
                        format!(
                            "CAD ByLayer color override -> {}",
                            if universal_canvas.visibility_graphics.color_by_layer {
                                "ON"
                            } else {
                                "OFF"
                            }
                        ),
                        true,
                    );
                }
                "/preset-aia" => {
                    let added = universal_canvas.visibility_graphics.apply_standard_preset(
                        crate::views::universal_canvas::CadLayerStandardPreset::AiaStructural,
                    );
                    self.open_project_browser_drawer(1);
                    self.push_trace(format!("Applied AIA layer preset (+{added} layers)"), true);
                }
                "/preset-iso" | "/preset-iso13567" => {
                    let added = universal_canvas.visibility_graphics.apply_standard_preset(
                        crate::views::universal_canvas::CadLayerStandardPreset::Iso13567,
                    );
                    self.open_project_browser_drawer(1);
                    self.push_trace(
                        format!("Applied ISO 13567 layer preset (+{added} layers)"),
                        true,
                    );
                }
                "/theme" => {
                    actions.toggle_theme = true;
                    self.push_trace("Toggled Pro Dark / Engineering Daylight", true);
                }
                "/settings" => {
                    actions.open_settings = true;
                    self.push_trace("Opened Settings", true);
                }
                "/vault" => self.open_module_overlay(NavigationPillar::MyLibrary),
                "/add-folder" | "/vault-folder" => {
                    actions.add_vault_folder = true;
                    self.vault_drawer_open = true;
                    self.push_trace("Choose local folder as Engineering Vault", true);
                }
                "/context" | "/add-context" => {
                    self.context_picker_open = true;
                    self.push_trace("Opened @ Add Context picker", true);
                }
                "/ref-image" | "/upload-image" | "/photo" => {
                    actions.pick_reference_image = true;
                    self.context_picker_open = false;
                    self.push_trace("Select reference photo (.jpg/.png/.webp) for EigenThink", true);
                }
                "/world-portfolio" => {
                    self.attach_context(AiContextAttachment::WorldPortfolio);
                    let sum = universal_canvas.world_index.portfolio_summary();
                    if sum.critical_count > 0 {
                        actions.fly_to_next_world_building =
                            Some(crate::core::gis::WorldPortfolioFilter::CriticalRisk);
                    } else if sum.unlocated_count > 0 {
                        actions.fly_to_next_world_building =
                            Some(crate::core::gis::WorldPortfolioFilter::UnlocatedStaging);
                    }
                    self.push_trace(
                        format!(
                            "Portfolio: {} total ({} unlocated, {} critical)",
                            sum.total_buildings, sum.unlocated_count, sum.critical_count
                        ),
                        true,
                    );
                }
                "/agent" => self.open_module_overlay(NavigationPillar::AiAgent),
                "/planning" => self.open_module_overlay(NavigationPillar::ResearchConcept),
                "/drafting" => self.open_module_overlay(NavigationPillar::ParametricDED),
                "/geometry" => self.open_module_overlay(NavigationPillar::GeometryAssembly),
                "/analysis" => self.open_module_overlay(NavigationPillar::AnalysisSimulation),
                "/schedule" => self.open_module_overlay(NavigationPillar::TimeScheduling),
                "/cost" | "/boq" | "/rab" => self.open_module_overlay(NavigationPillar::CostBudgeting),
                "/sustainability" | "/carbon" => {
                    self.open_module_overlay(NavigationPillar::SustainabilityEnergy)
                }
                "/facility" => self.open_module_overlay(NavigationPillar::FacilityManagement),
                "/safety" => self.open_module_overlay(NavigationPillar::SafetyHealth),
                "/construction" | "/lean" | "/qaqc" => {
                    self.open_module_overlay(NavigationPillar::LeanConstruction)
                }
                "/automation" | "/ifc" | "/dfma" => {
                    self.open_module_overlay(NavigationPillar::IndustrializedAutomation)
                }
                "/prediction" => self.open_module_overlay(NavigationPillar::Prediction),
                "/report" | "/pbg" => self.open_module_overlay(NavigationPillar::ReportPublishing),
                _ => {
                    // Fallback: treat unknown `/...` as natural language query
                    self.command_bar_expanded = true;
                    ai_assistant.execute_prompt(
                        trimmed.trim_start_matches('/'),
                        NavigationPillar::GeometryAssembly,
                        members,
                        projects,
                        db_components,
                    );
                    self.push_trace(format!("Ran AI prompt '{cmd}'"), true);
                }
            }
            return actions;
        }

        // 1b. Smart Local Imperative Routing when offline or explicit workspace imperatives are requested
        if lower == "undo" {
            actions.undo = true;
            return actions;
        } else if lower == "redo" {
            actions.redo = true;
            return actions;
        } else if lower == "focus 3d" || lower == "open 3d" || lower == "bim 3d" || lower == "earth 3d" {
            self.active_canvas_mode = SpatialCanvasMode::EarthGlobe;
            universal_canvas.globe_mode = true;
            actions.fit_camera = true;
            self.push_trace("Focused Earth 3D Canvas", true);
            return actions;
        } else if lower == "iso view" || lower == "isometric view" {
            self.apply_camera_preset(build_view, universal_canvas, "iso");
            actions.fit_camera = true;
            return actions;
        } else if lower == "top view" || lower == "plan view" {
            self.apply_camera_preset(build_view, universal_canvas, "top");
            actions.fit_camera = true;
            return actions;
        } else if lower == "front view" || lower == "elevation view" {
            self.apply_camera_preset(build_view, universal_canvas, "front");
            actions.fit_camera = true;
            return actions;
        } else if lower == "add story" || lower == "add level" || lower == "new story" {
            if self.add_story_above_top(build_view).is_ok() {
                actions.sync_fem_and_earth = true;
                actions.fit_camera = true;
            }
            return actions;
        } else if lower == "add slab" || lower == "create slab" {
            if self.add_slab_at_active_story(build_view).is_ok() {
                actions.sync_fem_and_earth = true;
                actions.fit_camera = true;
            }
            return actions;
        } else if lower == "next critical" || lower == "fly critical" {
            actions.fly_to_next_world_building = Some(crate::core::gis::WorldPortfolioFilter::CriticalRisk);
            return actions;
        } else if lower == "next unlocated" || lower == "next staging" {
            actions.fly_to_next_world_building = Some(crate::core::gis::WorldPortfolioFilter::UnlocatedStaging);
            return actions;
        } else if lower.contains("pounding") || lower.contains("neighborhood") || lower.contains("tetangga") {
            let sub = self.apply_proposal_actions(
                &[PlannedProposalAction::AuditNeighborhood],
                universal_canvas,
                build_view,
                ai_assistant,
            );
            actions.merge(sub);
            self.command_bar_expanded = true;
            return actions;
        } else if lower.contains("progressive collapse")
            || lower.contains("structgnn")
            || lower.contains("crc screening")
            || lower.contains("cascade")
        {
            actions.run_crc_cascade_screening = Some(universal_canvas.cascade_daf);
            self.push_trace(
                format!(
                    "Queued Two-Stage EigenGate + StructGNN-CRC Cascade (DAF {:.2}x)",
                    universal_canvas.cascade_daf
                ),
                true,
            );
            return actions;
        } else if lower == "pure vector" || lower == "vector earth" {
            let sub = self.apply_proposal_actions(
                &[PlannedProposalAction::SwitchPureVector],
                universal_canvas,
                build_view,
                ai_assistant,
            );
            actions.merge(sub);
            return actions;
        } else if lower.contains("portfolio") && (lower.contains("audit") || lower.contains("summary") || lower.contains("ringkas")) {
            let sum = universal_canvas.world_index.portfolio_summary();
            let msg = format!(
                "Planetary Portfolio Audit: {} indexed Vault models (GPS Verified: {}, City Hint: {}, User Pinned: {}, Unlocated Staging: {}, Critical Risk DCR>=90%/EigenGate<0.70: {}). Top Regions: {}",
                sum.total_buildings,
                sum.gps_verified_count,
                sum.city_hint_count,
                sum.user_pinned_count,
                sum.unlocated_count,
                sum.critical_count,
                sum.top_regions.iter().map(|(r, c)| format!("{r}:{c}")).collect::<Vec<_>>().join(", "),
            );
            ai_assistant.chat_history.push(crate::models::ChatMessage {
                is_user: false,
                message: msg,
                time: crate::core::web_bridge::unix_timestamp_label(),
            });
            self.command_bar_expanded = true;
            self.push_trace("Completed World Portfolio Audit", true);
            return actions;
        } else if let Some(target_sheet) = lower.strip_prefix("open ") {
            let pillar_opt = if target_sheet.contains("analysis") || target_sheet.contains("fem") {
                Some(NavigationPillar::AnalysisSimulation)
            } else if target_sheet.contains("sched") || target_sheet.contains("4d") {
                Some(NavigationPillar::TimeScheduling)
            } else if target_sheet.contains("budget") || target_sheet.contains("cost") || target_sheet.contains("boq") {
                Some(NavigationPillar::CostBudgeting)
            } else if target_sheet.contains("sustain") || target_sheet.contains("carbon") || target_sheet.contains("6d") {
                Some(NavigationPillar::SustainabilityEnergy)
            } else if target_sheet.contains("safety") || target_sheet.contains("8d") {
                Some(NavigationPillar::SafetyHealth)
            } else if target_sheet.contains("report") || target_sheet.contains("pbg") {
                Some(NavigationPillar::ReportPublishing)
            } else if target_sheet.contains("vault") {
                Some(NavigationPillar::MyLibrary)
            } else {
                None
            };
            if let Some(p) = pillar_opt {
                if self.agent_mode == AgentExecutionMode::Planning && self.agent_model != AgentModelChoice::EigenAiProFem {
                    self.queue_planning_proposal(
                        format!("Open {} Sheet", p.clean_name()),
                        "Review sheet navigation request before opening floating panel.",
                        format!("OPEN_SHEET({})", p.clean_name()),
                        vec![PlannedProposalAction::OpenSheet(p)],
                    );
                } else {
                    self.open_module_overlay(p);
                }
                return actions;
            }
        }

        // 2. Direct Earth Place Navigation if query matches a city or lat,lon cleanly
        if !lower.contains("portal")
            && !lower.contains("frame")
            && !lower.contains("col")
            && !lower.contains("beam")
            && !lower.contains("repair")
            && !lower.contains("eigengate")
            && !lower.contains("svd")
            && !lower.contains("cost")
        {
            if let Some((label, lat, lon, zoom)) =
                crate::core::gis::SlippyMapState::resolve_location_query(trimmed)
            {
                self.active_canvas_mode = SpatialCanvasMode::EarthGlobe;
                universal_canvas.globe_mode = true;
                universal_canvas
                    .earth_world
                    .start_fly_to(&universal_canvas.world_map, lat, lon, zoom, &label);
                universal_canvas.ground_origin_lat_lon = (lat, lon);
                universal_canvas.ground_origin_anchored = true;
                self.selected_target = Some(SmartSelectionTarget::EarthSite { lat, lon });
                self.push_trace(format!("Earth Fly-To -> {label}"), true);
                return actions;
            }
        }

        // 3. Natural Language BIM Synthesis or Selected-Element Context Prompt
        if lower.contains("build portal")
            || lower.contains("create portal")
            || lower.starts_with("portal ")
            || lower.starts_with("frame ")
            || lower.starts_with("box ")
        {
            let norm = trimmed
                .replace("build ", "")
                .replace("create ", "")
                .replace("stories", "floors")
                .replace("story", "floors");
            if self.agent_mode == AgentExecutionMode::Planning {
                let (lat, lon) = universal_canvas.ground_origin_lat_lon;
                let site = compute_site_environmental_coupling(lat, lon, &universal_canvas.earth_world);
                self.queue_planning_proposal(
                    "Synthesize Parametric Structural Frame",
                    format!(
                        "Planning Mode pre-check at Earth Site ({lat:.3}°, {lon:.3}°): Ss={:.2}g, Wind={:.0} m/s. Click Apply Changes to execute BIM synthesis.",
                        site.seismic_pga_ss_g, site.design_wind_ms
                    ),
                    format!("BIM Command: {norm}"),
                    vec![PlannedProposalAction::ExecuteBimNl(norm)],
                );
                ai_assistant.chat_history.push(crate::models::ChatMessage {
                    is_user: true,
                    message: trimmed.to_string(),
                    time: crate::core::web_bridge::unix_timestamp_label(),
                });
                ai_assistant.chat_history.push(crate::models::ChatMessage {
                    is_user: false,
                    message: "[Planning Mode]: Prepared structural frame proposal below. Click Apply Changes to build or Reject to cancel.".to_string(),
                    time: crate::core::web_bridge::unix_timestamp_label(),
                });
                self.sessions_dirty = true;
                return actions;
            }
            match build_view.bim_bus.execute_natural_language(&norm) {
                Ok(msg) => {
                    self.active_canvas_mode = SpatialCanvasMode::EarthGlobe;
                    universal_canvas.globe_mode = true;
                    universal_canvas.ground_origin_anchored = true;
                    actions.sync_fem_and_earth = true;
                    actions.fit_camera = true;
                    self.push_trace(msg.clone(), true);
                    ai_assistant.chat_history.push(crate::models::ChatMessage {
                        is_user: true,
                        message: trimmed.to_string(),
                        time: crate::core::web_bridge::unix_timestamp_label(),
                    });
                    ai_assistant.chat_history.push(crate::models::ChatMessage {
                        is_user: false,
                        message: format!("[Antigravity BIM Agent]: {msg}"),
                        time: crate::core::web_bridge::unix_timestamp_label(),
                    });
                    self.sessions_dirty = true;
                    return actions;
                }
                Err(_) => {}
            }
        }

        // 3b. Chained 6-Stage Concept-to-Engineered-BIM Brief Interception
        if crate::core::looks_like_building_design_brief(trimmed) {
            let brief_str = trimmed.to_string();
            if self.agent_mode == AgentExecutionMode::Planning {
                self.queue_planning_proposal(
                    "Chained 6-Stage AI Building Design Pipeline",
                    "Planning Mode detected architectural/structural building brief. Click Apply Changes to execute Zoning -> Spatial Program -> Massing Explorer -> 1-Click Mass-to-BIM -> Live EigenGate Audit.",
                    format!("Brief: {brief_str}"),
                    vec![PlannedProposalAction::RunDesignPipeline {
                        prompt: brief_str.clone(),
                    }],
                );
                ai_assistant.chat_history.push(crate::models::ChatMessage {
                    is_user: true,
                    message: trimmed.to_string(),
                    time: crate::core::web_bridge::unix_timestamp_label(),
                });
                ai_assistant.chat_history.push(crate::models::ChatMessage {
                    is_user: false,
                    message: "[Planning Mode]: Prepared 6-stage Concept-to-BIM design proposal below. Click Apply Changes to execute or Reject to cancel.".to_string(),
                    time: crate::core::web_bridge::unix_timestamp_label(),
                });
                self.sessions_dirty = true;
                return actions;
            }
            self.design_agent_brief_draft = brief_str.clone();
            self.open_design_agent_drawer();
            actions.run_design_pipeline = Some(brief_str);
            return actions;
        }

        // Collect Antigravity attached context chips + optional selected element context
        let (mut chip_labels, mut step_traces, ctx_markdown) =
            self.build_enriched_context_payload(&build_view.bim_bus.project, members, universal_canvas);

        let selected_extra = self.format_selected_context_summary(
            &build_view.bim_bus.project,
            members,
            universal_canvas,
        );
        let include_selected = selected_extra.is_some()
            && !self
                .attached_contexts
                .contains(&AiContextAttachment::SelectedElement)
            && (trimmed.contains('@')
                || lower.contains("this column")
                || lower.contains("this element")
                || lower.contains("selected"));
        if include_selected {
            if let Some(m) = self.active_context_mention(&build_view.bim_bus.project) {
                chip_labels.push(m);
            }
            step_traces.push("Read @Selected Element".to_string());
        }

        let mut prompt_sections = Vec::new();
        if !ctx_markdown.is_empty() {
            prompt_sections.push(ctx_markdown);
        }
        if include_selected {
            if let Some(ref s) = selected_extra {
                prompt_sections.push(format!("[Active Spatial Selection]: {s}"));
            }
        }
        let enriched_prompt = if prompt_sections.is_empty() {
            trimmed.to_string()
        } else {
            format!("{trimmed}\n\n{}", prompt_sections.join("\n"))
        };

        if self.conversation_title == "EigenAI Spatial Agent"
            || self.conversation_title == "New Spatial Thread"
        {
            let short_title: String = trimmed.chars().take(32).collect();
            self.conversation_title = if trimmed.chars().count() > 32 {
                format!("{short_title}...")
            } else {
                short_title
            };
        }

        let (target_lat, target_lon) = match self.selected_target {
            Some(SmartSelectionTarget::EarthSite { lat, lon }) => (lat, lon),
            _ => universal_canvas.ground_origin_lat_lon,
        };
        let attached_ref_images: Vec<(String, String, u32, u32, String)> = self
            .attached_contexts
            .iter()
            .filter_map(|att| match att {
                AiContextAttachment::ReferenceImage {
                    filename,
                    mime_type,
                    width_px,
                    height_px,
                    data_url,
                    ..
                } => Some((
                    filename.clone(),
                    mime_type.clone(),
                    *width_px,
                    *height_px,
                    data_url.clone(),
                )),
                _ => None,
            })
            .collect();

        // 4. Live Google Gemini REST Client when Gemini model + API Key are configured
        if self.is_live_gemini_armed() {
            let sys_prompt = self.build_gemini_copilot_system_prompt(
                universal_canvas,
                &build_view.bim_bus.project,
                members,
            );
            let mut contents: Vec<serde_json::Value> = ai_assistant
                .chat_history
                .iter()
                .rev()
                .take(8)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .filter(|m| !m.message.trim().is_empty())
                .map(|m| {
                    serde_json::json!({
                        "role": if m.is_user { "user" } else { "model" },
                        "parts": [{ "text": m.message.trim() }]
                    })
                })
                .collect();
            let mut user_parts = vec![serde_json::json!({ "text": enriched_prompt.clone() })];
            for (_, mime, _, _, url) in &attached_ref_images {
                if let Some((_, b64)) = url.split_once(";base64,") {
                    if !b64.is_empty() {
                        user_parts.push(serde_json::json!({
                            "inline_data": {
                                "mime_type": mime,
                                "data": b64,
                            }
                        }));
                    }
                }
            }
            contents.push(serde_json::json!({
                "role": "user",
                "parts": user_parts
            }));

            self.gemini_tool_loop_contents = contents.clone();
            self.gemini_tool_loop_system_prompt = sys_prompt.clone();
            self.gemini_tool_loop_depth = 0;

            let model_id = self.active_gemini_model_id();
            let model_lbl = self.active_model_display_label();
            let tools_opt = self
                .gemini_native_tools_enabled
                .then(crate::core::agent_tools::gemini_function_declarations);
            if let Ok(req_id) = crate::core::web_bridge::gemini_send_raw_contents(
                &self.gemini_api_key_draft,
                &model_id,
                &sys_prompt,
                &contents,
                tools_opt.as_ref(),
            ) {
                let user_idx = ai_assistant.chat_history.len();
                ai_assistant.chat_history.push(crate::models::ChatMessage {
                    is_user: true,
                    message: trimmed.to_string(),
                    time: crate::core::web_bridge::unix_timestamp_label(),
                });
                if !chip_labels.is_empty() || !step_traces.is_empty() {
                    self.turn_metadata.push(AntigravityTurnMeta {
                        msg_index: user_idx,
                        mode_label: self.agent_mode.label().to_string(),
                        model_label: model_lbl.clone(),
                        context_chips: chip_labels,
                        trace_steps: step_traces,
                    });
                }
                self.gemini_inflight_req_id = Some(req_id);
                self.command_bar_expanded = true;
                self.context_picker_open = false;
                self.sessions_dirty = true;
                self.push_trace(format!("Querying {model_lbl}..."), true);
                return actions;
            }
        }

        // 4b. Local WebGPU EigenThink zero-config dispatch: show live download progress & auto-run when ready (never divert to EigenAI Copilot)
        let snap = crate::core::web_bridge::webllm_state_snapshot();
        if !self.is_live_gemini_armed()
            && (self.is_webllm_armed() || (!self.webllm_user_overrode_model && snap.supported))
        {
            if snap.supported {
                self.agent_model = AgentModelChoice::WebLlmLocal;
                let sys_prompt = self.build_webllm_geobim_system_prompt(
                    universal_canvas,
                    &build_view.bim_bus.project,
                    members,
                );
                let mut msgs: Vec<serde_json::Value> = ai_assistant
                    .chat_history
                    .iter()
                    .rev()
                    .take(6)
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
                    .filter(|m| !m.message.trim().is_empty())
                    .map(|m| {
                        serde_json::json!({
                            "role": if m.is_user { "user" } else { "assistant" },
                            "content": m.message.trim()
                        })
                    })
                    .collect();
                let latest_user_msg = if let Some((_, _, _, _, data_url)) =
                    attached_ref_images.iter().find(|(_, _, _, _, url)| !url.is_empty())
                {
                    serde_json::json!({
                        "role": "user",
                        "content": [
                            { "type": "text", "text": enriched_prompt.clone() },
                            { "type": "image_url", "image_url": { "url": data_url } }
                        ]
                    })
                } else {
                    serde_json::json!({
                        "role": "user",
                        "content": enriched_prompt.clone()
                    })
                };
                msgs.push(latest_user_msg);

                self.webllm_tool_loop_messages = msgs.clone();
                self.webllm_tool_loop_system_prompt = sys_prompt.clone();
                self.webllm_tool_loop_depth = 0;
                self.webllm_last_tool_signature = None;
                self.webllm_self_repair_attempts = 0;

                let model_lbl = self.active_model_display_label();
                self.eigenthink_tool_timeline = Some(EigenThinkToolTimeline::begin(
                    trimmed,
                    &model_lbl,
                    !snap.ready,
                    Self::WEBLLM_MAX_TOOL_LOOP_DEPTH,
                ));
                self.eigenthink_timeline_card_visible = true;
                self.eigenthink_timeline_expanded = true;

                let user_idx = ai_assistant.chat_history.len();
                ai_assistant.chat_history.push(crate::models::ChatMessage {
                    is_user: true,
                    message: trimmed.to_string(),
                    time: crate::core::web_bridge::unix_timestamp_label(),
                });
                if !chip_labels.is_empty() || !step_traces.is_empty() {
                    self.turn_metadata.push(AntigravityTurnMeta {
                        msg_index: user_idx,
                        mode_label: self.agent_mode.label().to_string(),
                        model_label: model_lbl.clone(),
                        context_chips: chip_labels.clone(),
                        trace_steps: step_traces.clone(),
                    });
                }
                self.command_bar_expanded = true;
                self.context_picker_open = false;
                self.sessions_dirty = true;

                if snap.ready {
                    match crate::core::web_bridge::webllm_send_messages(
                        crate::core::web_bridge::EIGENTHINK_MODEL_ID,
                        &sys_prompt,
                        &msgs,
                    ) {
                        Ok(req_id) => {
                            self.webllm_inflight_req_id = Some(req_id);
                            self.push_trace(format!("Querying {model_lbl}..."), true);
                            return actions;
                        }
                        Err(err) => {
                            crate::core::web_bridge::webllm_load_eigenthink();
                            self.webllm_pending_prompt = Some((sys_prompt, msgs));
                            self.webllm_pending_user_text = Some(trimmed.to_string());
                            if let Some(tl) = self.eigenthink_tool_timeline.as_mut() {
                                tl.status = EigenThinkTimelineRunStatus::Queued;
                            }
                            self.push_trace(
                                format!("Reconnecting EigenThink ({err}) — prompt queued..."),
                                true,
                            );
                            return actions;
                        }
                    }
                } else {
                    if snap.status != "loading" && !snap.busy {
                        crate::core::web_bridge::webllm_load_eigenthink();
                    }
                    self.webllm_pending_prompt = Some((sys_prompt, msgs));
                    self.webllm_pending_user_text = Some(trimmed.to_string());
                    self.push_trace("Downloading EigenThink (Qwen 3.5 4B) — prompt queued...", true);
                    return actions;
                }
            } else {
                #[cfg(target_arch = "wasm32")]
                {
                    ai_assistant.chat_history.push(crate::models::ChatMessage {
                        is_user: true,
                        message: trimmed.to_string(),
                        time: crate::core::web_bridge::unix_timestamp_label(),
                    });
                    ai_assistant.chat_history.push(crate::models::ChatMessage {
                        is_user: false,
                        message: "[EigenThink]: WebGPU is not available on this browser/GPU adapter. Enable WebGPU hardware acceleration to download and run EigenThink.".to_string(),
                        time: crate::core::web_bridge::unix_timestamp_label(),
                    });
                    self.command_bar_expanded = true;
                    self.context_picker_open = false;
                    self.sessions_dirty = true;
                    self.push_trace("WebGPU unavailable for EigenThink", false);
                    return actions;
                }
                #[cfg(not(target_arch = "wasm32"))]
                self.push_trace("Answered via built-in EigenAI Pro solver", true);
            }
        }

        if crate::core::eigen_pipeline::is_autonomous_pipeline_intent(
            trimmed,
            !attached_ref_images.is_empty(),
        ) {
            if self
                .run_autonomous_pipeline_from_brief(
                    trimmed,
                    universal_canvas,
                    build_view,
                    ai_assistant,
                    &mut actions,
                )
                .is_ok()
            {
                return actions;
            }
        }

        // Offline / non-WebGPU reference-image-to-BIM deterministic synthesis when a photo is attached
        if let Some((img_name, _, img_w, img_h, _)) = attached_ref_images.first() {
            let asks_to_draw = lower.contains("gambar")
                || lower.contains("buat")
                || lower.contains("bangun")
                || lower.contains("desain")
                || lower.contains("model")
                || lower.contains("draw")
                || lower.contains("build")
                || lower.contains("create")
                || lower.contains("reconstruct")
                || lower.contains("rumah")
                || lower.contains("gedung")
                || lower.contains("lokasi");
            if asks_to_draw {
                let combined_name = format!("{img_name} {lower}");
                let hints = crate::core::web_bridge::analyze_reference_image_metadata(
                    &combined_name,
                    *img_w,
                    *img_h,
                    None,
                );
                let shape = crate::core::bim::BuildingPlanShape::from_str_lossy(&hints.suggested_plan_shape);
                let mut detailed = crate::core::bim::DetailedBuildingSpec::for_typology_and_shape(
                    &hints.suggested_typology,
                    shape,
                );
                detailed.base.project_name = format!("Ref: {img_name}");
                detailed.base.bays_x = hints.suggested_bays_x;
                detailed.base.bays_y = hints.suggested_bays_y;
                detailed.base.span_x_m = hints.suggested_span_x_m;
                detailed.base.span_y_m = hints.suggested_span_y_m;
                detailed.base.stories = hints.suggested_stories;
                detailed.base.roof_slope_deg = hints.suggested_roof_slope_deg;
                detailed.base.structural_system = hints.suggested_structural_system;
                detailed.windows_per_bay = hints.suggested_windows_per_bay;
                detailed.include_balcony_canopy = hints.suggested_balcony_canopy;

                if let Ok(rep) = build_view.bim_bus.create_detailed_building(&detailed) {
                    universal_canvas.world_map.set_center(target_lat, target_lon);
                    universal_canvas.world_map.zoom_level = universal_canvas.world_map.zoom_level.max(18.2);
                    universal_canvas.ground_origin_lat_lon = (target_lat, target_lon);
                    universal_canvas.ground_origin_anchored = true;
                    self.active_canvas_mode = SpatialCanvasMode::EarthGlobe;
                    universal_canvas.globe_mode = true;
                    actions.sync_fem_and_earth = true;
                    actions.fit_camera = true;

                    let user_idx = ai_assistant.chat_history.len();
                    ai_assistant.chat_history.push(crate::models::ChatMessage {
                        is_user: true,
                        message: trimmed.to_string(),
                        time: crate::core::web_bridge::unix_timestamp_label(),
                    });
                    ai_assistant.chat_history.push(crate::models::ChatMessage {
                        is_user: false,
                        message: format!(
                            "[EigenAI Reference-Image Visual-to-BIM -> Earth ({target_lat:.5}°, {target_lon:.5}°)]:\n• Source Photo: `{img_name}` ({img_w}x{img_h})\n• Visual Analysis: {}\n• Constructed: {}",
                            hints.visual_summary,
                            rep.summary
                        ),
                        time: crate::core::web_bridge::unix_timestamp_label(),
                    });
                    if !chip_labels.is_empty() || !step_traces.is_empty() {
                        self.turn_metadata.push(AntigravityTurnMeta {
                            msg_index: user_idx,
                            mode_label: self.agent_mode.label().to_string(),
                            model_label: "EigenAI Visual-to-BIM".to_string(),
                            context_chips: chip_labels,
                            trace_steps: step_traces,
                        });
                    }
                    self.command_bar_expanded = true;
                    self.context_picker_open = false;
                    self.sessions_dirty = true;
                    self.push_trace(rep.summary, true);
                    return actions;
                }
            }
        }

        let user_idx = ai_assistant.chat_history.len();
        self.command_bar_expanded = true;
        self.context_picker_open = false;
        ai_assistant.execute_prompt(
            &enriched_prompt,
            self.active_overlay_pillar
                .unwrap_or(NavigationPillar::GeometryAssembly),
            members,
            projects,
            db_components,
        );
        let asst_idx = ai_assistant.chat_history.len().saturating_sub(1);

        if !chip_labels.is_empty() {
            self.turn_metadata.push(AntigravityTurnMeta {
                msg_index: user_idx,
                mode_label: self.agent_mode.label().to_string(),
                model_label: self.agent_model.short_label().to_string(),
                context_chips: chip_labels,
                trace_steps: Vec::new(),
            });
        }

        if asst_idx > user_idx {
            if self.agent_mode == AgentExecutionMode::Planning {
                step_traces.insert(0, "Planning Check".to_string());
            } else {
                step_traces.insert(0, "Fast Execution".to_string());
            }
            if !prompt_sections.is_empty() {
                if let Some(last_msg) = ai_assistant.chat_history.get_mut(asst_idx) {
                    if !last_msg.message.contains("[Attached") && !prompt_sections.is_empty() {
                        last_msg.message = format!(
                            "{}\n\nContext Applied:\n{}",
                            last_msg.message,
                            prompt_sections.join("\n")
                        );
                    }
                }
            }
            self.turn_metadata.push(AntigravityTurnMeta {
                msg_index: asst_idx,
                mode_label: self.agent_mode.label().to_string(),
                model_label: self.agent_model.short_label().to_string(),
                context_chips: Vec::new(),
                trace_steps: step_traces,
            });
        }

        if ai_assistant.pending_bim_nl_command.as_deref() == Some("__repair_critical__") {
            ai_assistant.pending_bim_nl_command = None;
            if self.agent_mode == AgentExecutionMode::Planning {
                self.queue_planning_proposal(
                    "Auto-Repair Critical EigenGate Members",
                    "Planning Mode detected repair request. Click Apply Changes to upgrade low-redundancy / overstressed elements cleanly via undoable BimCommand.",
                    "BimCommand::AutoRepairCritical",
                    vec![PlannedProposalAction::AutoRepair],
                );
            } else {
                actions.run_auto_repair = true;
            }
        } else if let Some(cmd) = ai_assistant.pending_bim_nl_command.take() {
            if self.agent_mode == AgentExecutionMode::Planning {
                self.queue_planning_proposal(
                    "Apply Proposed BIM Synthesis",
                    "Review BIM natural-language synthesis before updating the active workspace.",
                    format!("BIM Command: {cmd}"),
                    vec![PlannedProposalAction::ExecuteBimNl(cmd)],
                );
            } else if let Ok(msg) = build_view.bim_bus.execute_natural_language(&cmd) {
                self.active_canvas_mode = SpatialCanvasMode::EarthGlobe;
                universal_canvas.globe_mode = true;
                universal_canvas.ground_origin_anchored = true;
                actions.sync_fem_and_earth = true;
                actions.fit_camera = true;
                self.push_trace(msg, true);
            }
        } else {
            self.push_trace(
                format!("{} responded", self.agent_model.short_label()),
                true,
            );
        }
        self.sessions_dirty = true;

        actions
    }

    pub(super) fn open_module_overlay(&mut self, pillar: NavigationPillar) {
        self.active_overlay_pillar = Some(pillar);
        self.command_bar_expanded = false;
        self.push_trace(format!("Opened {} sheet", pillar.clean_name()), true);
    }

    pub(super) fn format_selected_context_summary(
        &self,
        project: &BimProject,
        members: &[StructuralMember],
        universal_canvas: &UniversalCanvasState,
    ) -> Option<String> {
        match self.selected_target? {
            SmartSelectionTarget::Column(id) => {
                let col = project.columns.iter().find(|c| c.id == id)?;
                let fem_m = universal_canvas
                    .earth_fem_cache
                    .member_for_bim(BimElementKind::Column, id, members)
                    .or_else(|| {
                        project
                            .fem_id_for_bim_element(BimElementKind::Column, id)
                            .and_then(|fid| members.iter().find(|m| m.id == fid))
                    });
                let dcr = fem_m.map(|m| m.utilization * 100.0).unwrap_or(42.0);
                let eigengate = fem_m.map(|m| m.eigengate).unwrap_or(0.89);
                Some(format!(
                    "Column {} ({:.0}x{:.0}mm, {}), DCR={:.1}%, EigenGate={:.3}",
                    col.name, col.width_mm, col.depth_mm, col.profile_name, dcr, eigengate
                ))
            }
            SmartSelectionTarget::Beam(id) => {
                let r = project.runs.iter().find(|r| r.id == id)?;
                let fem_m = universal_canvas
                    .earth_fem_cache
                    .member_for_bim(BimElementKind::Run, id, members)
                    .or_else(|| {
                        project
                            .fem_id_for_bim_element(BimElementKind::Run, id)
                            .and_then(|fid| members.iter().find(|m| m.id == fid))
                    });
                let dcr = fem_m.map(|m| m.utilization * 100.0).unwrap_or(45.0);
                let eigengate = fem_m.map(|m| m.eigengate).unwrap_or(0.87);
                Some(format!(
                    "Beam {} ({:.0}x{:.0}mm), DCR={:.1}%, EigenGate={:.3}",
                    r.name, r.width_mm, r.depth_mm, dcr, eigengate
                ))
            }
            SmartSelectionTarget::Wall(id) => {
                let w = project.walls.iter().find(|w| w.id == id)?;
                Some(format!(
                    "Wall {} (L={:.0}mm, t={:.0}mm, structural={})",
                    w.name,
                    w.length_mm(),
                    w.thickness_mm,
                    w.is_structural
                ))
            }
            SmartSelectionTarget::Footing(id) => {
                let f = project.footings.iter().find(|f| f.id == id)?;
                Some(format!(
                    "Footing {} ({:.0}x{:.0}x{:.0}mm)",
                    f.name, f.width_mm, f.length_mm, f.thickness_mm
                ))
            }
            SmartSelectionTarget::Slab(id) => {
                let s = project.slabs.iter().find(|s| s.id == id)?;
                Some(format!(
                    "Slab {} (t={:.0}mm, level=#{}, openings={})",
                    s.name, s.thickness_mm, s.level_id, s.openings.len()
                ))
            }
            SmartSelectionTarget::EarthSite { lat, lon } => {
                let site = compute_site_environmental_coupling(lat, lon, &universal_canvas.earth_world);
                Some(format!(
                    "Earth Site ({:.3}°, {:.3}°), Elev {:.0}m, PGA Ss={:.2}g, Wind {:.0}m/s",
                    lat, lon, site.elevation_m, site.seismic_pga_ss_g, site.design_wind_ms
                ))
            }
            SmartSelectionTarget::SketchEntity(id) => Some(format!("CAD Entity #{id}")),
        }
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
                 • 9-step site-to-code audit & Auto-Size: <tool_call>{{\"name\":\"run_site_code_audit\",\"arguments\":{{\"auto_size_to_pass\":true,\"open_calc_trace\":true,\"export_sheet_s123\":true}}}}</tool_call>.\n\
                 • Export S-123 / binder / CSV / JSON: <tool_call>{{\"name\":\"export_site_deliverables\",\"arguments\":{{\"kind\":\"audit_csv\"}}}}</tool_call>.\n\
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
