//! views/universal_canvas.rs — Unified Synchronized 15-Pillar Drawing Canvas & Single-File Project Archive.
//! Provides a canvas-first interactive 2D drafting & domain-overlay workspace across all 15 sidebar
//! navigation modules, featuring a Freeze Canvas guard for uninterrupted vertical page scrolling,
//! a floating collapsible domain inspector, and tamper-evident single-file `.eigen.json` sync.

use egui::{Align2, Color32, CornerRadius, Frame, Margin, Pos2, Rect, Sense, Stroke, Ui, Vec2};

use crate::core::gis::earth_globe::{GlobeScreenTransform, PlanetaryWorldState};
use crate::core::gis::SlippyMapState;
use crate::core::{
    BimProject, DiskExporter, LifecycleOpsState, SiteEnvironmentalCoupling,
};
use crate::models::{NavigationPillar, ParametricVariable, StructuralMember};
use crate::theme::MacTheme;
use crate::ui_kit;


mod cad_ops;
mod interaction;
pub mod ortho_2d_view;
mod render_layers;
mod toolbars;
mod types;
pub use interaction::{
    hit_test_viewcube, project_viewcube_faces, ProjectedViewCubeFace, ViewCubeFace,
    ViewCubeHitTarget,
};
pub use ortho_2d_view::{
    pick_bim_element_in_ortho_2d, project_bim_elevation_or_section,
    project_bim_elevation_or_section_aligned, quick_resize_bim_element_mm,
    render_ortho_2d_sheet_pack_html, render_ortho_2d_sheet_svg, resolve_ortho_alignment_frame,
    set_bim_element_dimensions_mm, sheet_uv_to_world_xy, world_xy_to_sheet_uv, Ortho2DViewMode,
    Ortho2DViewState, OrthoProjectedDatumLine, OrthoProjectedGridAxis, OrthoProjectedRect,
    OrthoSectionProjection,
};
pub use types::*;

/// Shared interactive drawing canvas state synchronized across all 15 sidebar navigation modules.
pub struct UniversalCanvasState {
    pub pan: Vec2,
    pub zoom: f32,
    pub is_frozen: bool,
    pub active_tool: UniversalCanvasTool,
    pub active_color_idx: usize,
    pub stroke_width: f32,
    pub show_grid: bool,
    pub snap_to_grid: bool,
    pub osnap_enabled: bool,
    pub last_osnap_kind: OsnapKind,
    pub last_osnap_radius_mm: f64,
    pub ortho_mode: bool,
    pub grid_spacing_mm: f64,
    pub show_bim_base_layer: bool,
    pub show_domain_overlay: bool,
    pub sync_all_layers: bool,
    pub inspector_open: bool,
    pub canvas_height_ratio: f32,
    pub callout_draft: String,
    pub entities: Vec<CanvasEntity>,
    pub next_entity_id: usize,
    pub undo_stack: Vec<Vec<CanvasEntity>>,
    pub redo_stack: Vec<Vec<CanvasEntity>>,
    pub selected_entity_id: Option<usize>,
    pub selected_entity_ids: Vec<usize>,
    pending_start_mm: Option<[f64; 2]>,
    pub active_arc_end_mm: Option<[f64; 2]>,
    pub active_angle_arm1_mm: Option<[f64; 2]>,
    pub active_chain_pts_mm: Vec<[f64; 2]>,
    pub active_polygon_sides: u8,
    pub active_hatch_pattern: HatchPattern,
    pub active_spot_elev_m: f64,
    pub active_slope_pct: f64,
    pub active_fillet_radius_mm: f64,
    pub active_room_area_m2: f64,
    pub active_room_counter: usize,
    pub active_section_counter: usize,
    pub active_detail_counter: usize,
    pub pinned_entity_ids: Vec<usize>,
    marquee_anchor_mm: Option<[f64; 2]>,
    marquee_current_mm: Option<[f64; 2]>,
    active_freehand_mm: Vec<[f64; 2]>,
    pub cursor_world_mm: [f64; 2],
    pub cursor_lat_lon: (f64, f64),
    pub world_map: crate::core::gis::SlippyMapState,
    pub ground_origin_lat_lon: (f64, f64),
    pub ground_origin_anchored: bool,
    pub earth_search_query: String,
    pub measure_active: bool,
    pub measure_area_mode: bool,
    pub measure_points_lat_lon: Vec<(f64, f64)>,
    pub measure_3d: SpatialMeasure3DState,
    last_canvas_rect: Option<Rect>,
    last_inspector_rect: Option<Rect>,
    pub status_message: Option<String>,
    pub import_json_open: bool,
    pub import_json_buffer: String,
    pub pending_imported_settings: Option<WorkspaceCanvasSettings>,
    pub request_scroll_to_workbench: bool,
    // Phase 41: Precision CAD input, transforms & bottom-toolbar Quick-Jump / Shortcuts
    pub cad_step_mm: f64,
    pub cad_rotate_deg: f64,
    pub cad_cmd_input: String,
    pub shortcuts_modal_open: bool,
    pub quick_jump_query: String,
    // Phase 43: Default 3D Google Earth Globe & Planetary Terraform / Megaproject Sandbox Game
    pub globe_mode: bool,
    pub earth_world: PlanetaryWorldState,
    pub last_globe_xform: Option<GlobeScreenTransform>,
    pub pending_earth_arc_start: Option<(f64, f64)>,
    // Phase 45: Persisted MEP sizing, Commercial Procurement/VO, Site Diary, QA/QC & Earth Site Coupling
    pub lifecycle_ops: LifecycleOpsState,
    // Phase 46: Spatial Canvas Smart Picking & Highlight Sync
    pub last_picked_bim_element: Option<(crate::core::BimElementKind, usize)>,
    pub last_picked_earth_lat_lon: Option<(f64, f64)>,
    pub highlighted_bim_element: Option<(crate::core::BimElementKind, usize)>,
    pub spatial_pick_seq: u64,
    // Update v0.9.1.7 (7/10 -> v0.9.2): Interactive 3D Direct Manipulation, Halo & XYZ Gizmo
    pub hovered_bim_element: Option<(crate::core::BimElementKind, usize)>,
    // Update v0.9.3.3 (3/10 -> v0.9.4): Multi-Element 3D Selection & Marquee Box-Select
    pub selected_bim_elements: Vec<(crate::core::BimElementKind, usize)>,
    pub box_select_mode: bool,
    pub marquee_start_screen: Option<Pos2>,
    pub marquee_current_screen: Option<Pos2>,
    // Update v0.9.3.4 (4/10 -> v0.9.4): Interactive 3D Section-Box Face Handles
    pub section_box_hovered_face: SectionBoxFaceHandle,
    pub section_box_active_face: SectionBoxFaceHandle,
    pub section_box_drag_start_screen: Option<Pos2>,
    pub section_box_drag_start_bounds: ([f32; 3], [f32; 3]),
    pub gizmo_enabled: bool,
    pub gizmo_active_axis: crate::views::webgpu_earth::GizmoAxis,
    pub gizmo_hovered_axis: crate::views::webgpu_earth::GizmoAxis,
    pub gizmo_drag_start_screen: Option<Pos2>,
    pub gizmo_drag_delta_mm: [f64; 3],
    pub gizmo_drag_angle_deg: f64,
    pub gizmo_snap_step_mm: f64,
    // Fluid BIM Stage 2 (v1.0.1): CS2-grade direct-manipulation state, ghost preview & cursor pill
    pub fluid_authoring: crate::core::FluidAuthoringState,
    // Update v0.9.1.8 (8/10 -> v0.9.2): 3D SNI 2847 Rebar Cages & Concrete X-Ray Mode
    pub rebar_3d_visible: bool,
    pub concrete_xray_mode: bool,
    // Update v0.9.3.1 (1/10 -> v0.9.4): 3D WebGPU Structural Force Diagrams & Load Combinations
    pub force_diagram_mode: crate::core::ForceDiagramKind,
    pub force_diagram_combo: crate::core::LoadCombinationPreset,
    pub force_diagram_scale: f32,
    pub cached_force_diagram_snapshot: Option<crate::core::StructuralForceDiagramSnapshot>,
    cached_force_diagram_key: (u64, crate::core::LoadCombinationPreset),
    // Update v0.9.5 (1/10): Interactive 3D Force Station Inspector & 3D Load Arrows Overlay
    pub show_load_arrows: bool,
    pub force_station_ratio: f32,
    pub hovered_force_station: Option<(usize, f32)>,
    // Update v0.9.5 (2/10): 3D Story Drift, Torsional Irregularity & Soft-Story Check
    pub show_story_drift_overlay: bool,
    pub story_drift_config: crate::core::StoryDriftConfig,
    pub cached_story_drift_report: Option<crate::core::StoryDriftAuditReport>,
    cached_story_drift_key: (u64, crate::core::DriftRiskCategory, u64, crate::core::LoadCombinationPreset),
    // Update v0.9.5 (3/10): Interactive 3D Structural Grid Bubbles & Level Elevation Handles
    pub show_3d_datum_overlay: bool,
    pub active_datum_story_idx: usize,
    // Update v0.9.5 (5/10): 3D Slab Deflection, Crack-Width & Punching-Shear Perimeter Contours
    pub show_slab_audit_overlay: bool,
    pub slab_audit_config: crate::core::SlabAuditConfig,
    pub cached_slab_audit_report: Option<crate::core::SlabAuditReport>,
    cached_slab_audit_key: (u64, crate::core::SlabContourMetric, u64, u64),
    // Update v0.9.5 (7/10): 3D Review Pins (BCF/IFCX)
    pub review_pins_bcf: Vec<crate::core::IfcxReviewPinBcf>,
    pub show_review_pins_overlay: bool,
    // Update v0.9.3.2 (2/10 -> v0.9.4): Hardware 2048px Depth Shadow Mapping + 9-Tap PCF Self-Shadows
    pub hardware_shadows_enabled: bool,
    // Update v0.9.3.9 (9/10 -> v0.9.4): Saved Camera Presets / Viewpoint Bookmarks Sync
    pub saved_camera_presets: Vec<SavedCameraPreset>,
    pub active_saved_camera_id: Option<usize>,
    // Update v0.9.5 (6/10): Smooth Camera Flythrough Tour across Saved Presets
    pub camera_tour_playing: bool,
    pub camera_tour_segment_idx: usize,
    pub camera_tour_segment_t: f32,
    pub camera_tour_leg_secs: f32,
    // Phase 55: Direct BIM authoring & command emission straight onto Earth 3D
    pub earth_bim_author: EarthBimAuthorConfig,
    pub pending_earth_bim_commands: Vec<crate::core::BimCommand>,
    // Phase 57: Planetary Digital Twin Multi-Building World Registry, HLOD & Unlocated Placement
    pub world_index: crate::core::gis::WorldSpatialIndex,
    pub active_world_project_rel_path: Option<String>,
    pub placing_unlocated_rel_path: Option<String>,
    pub placing_heading_deg: f64,
    pub placing_hover_lat_lon: Option<(f64, f64)>,
    pub clicked_world_building_rel_path: Option<String>,
    pub pending_world_pin_event: Option<(String, f64, f64, f64)>,
    // Phase 58: 3D TIN Relief Overlay & Neighbor Hover Telemetry
    pub active_site_tin: Option<crate::core::gis::TinSurfaceMesh>,
    pub site_tin_preset: crate::core::gis::DemTerrainPreset,
    pub show_terrain_contours: bool,
    // Update v0.8.6.5 (5/10 -> v0.8.7): Realistic Biome Terrain & Coastal Ocean Shader Controls
    pub realistic_landscape_enabled: bool,
    pub sea_level_m: f32,
    pub show_water_surface: bool,
    // Update v0.8.6.6 (6/10 -> v0.8.7): Interactive 3D Terrain & Water Sculpting (`IfcSite` Live Terraform)
    pub terrain_sculpt: crate::core::gis::TerrainSculptConfig,
    pub terrain_sculpt_undo_stack: Vec<Vec<f32>>,
    pub terrain_sculpt_hover_enu: Option<[f32; 2]>,
    pub hovered_world_building_rel_path: Option<String>,
    // Phase 59 & 64: Offline Pure-Vector Site Layer, OpenBIM IFC Site TIN & Neighborhood Physics
    pub urban_vectors: crate::core::gis::UrbanVectorLayerCache,
    pub site_tin_from_ifc: bool,
    pub neighborhood_report: crate::core::gis::NeighborhoodAuditReport,
    pub show_neighborhood_hazards: bool,
    pub active_vector_snap_az_deg: Option<f64>,
    // Phase 63: O(1) Cached BIM-FEM Lookup, True 6-DOF Displacements, Modal Eigenmodes & N-1 Disruption
    pub earth_fem_cache: EarthStructuralRenderCache,
    // Phase 65 / 75: 100% Pure WebGPU (`wgpu` + WGSL) 3D Vector Earth Renderer (0% Raster Pixels, 0% WebGL)
    pub webgpu_earth: crate::views::webgpu_earth::WebGpuEarthState,
    // Phase 67: IFCX City-Builder Authoring (`IfcRoad`, `IfcBridge`, `IfcSpatialZone`, Auto Cut/Fill Pads)
    pub city_scene: crate::core::gis::IfcxCityScene,
    // Phase 68: District-Scale Multi-Hazard & AI Real-Building Frame Inference Telemetry
    pub district_hazard: crate::core::gis::DistrictHazardConfig,
    pub district_hazard_report: crate::core::gis::DistrictMultiHazardReport,
    pub last_ai_capture_report: Option<crate::core::ifcx::AiBuildingFrameInferenceReport>,
    // Phase 69: Automated Structural Retrofit & Non-Destructive `.ifcx` Strengthening State
    pub retrofit_strategy: crate::core::retrofit::RetrofitStrategy,
    pub last_retrofit_report: Option<crate::core::retrofit::StructuralRetrofitReport>,
    pub pre_retrofit_baseline: Option<BimProject>,
    pub viewing_pre_retrofit_baseline: bool,
    // Phase 70: Two-Stage `EigenGate + StructGNN-CRC` Screening & Animated Progressive Collapse Cascade
    pub last_crc_cascade_report: Option<crate::core::cascade::TwoStageCrcCascadeReport>,
    pub active_cascade_step: usize,
    pub cascade_daf: f64,
    // Phase 71: 3D Subsurface Geotechnical Stratigraphy, Liquefaction & Coupled 6-DOF Winkler SSI
    pub subsurface_ssi: crate::core::geotech::SubsurfaceSsiConfig,
    pub last_subsurface_ssi_report: Option<crate::core::geotech::SubsurfaceSsiAnalysisReport>,
    // Phase 72: Multi-Layer IFCX Visual Diffing & Pure-Vector Engineering Dossier Exporter
    pub ifcx_baseline_snapshot: Option<crate::core::ifcx::IfcxDocument>,
    pub ifcx_baseline_label: String,
    pub last_ifcx_visual_diff: Option<crate::core::ifcx::IfcxVisualDiffReport>,
    pub ifcx_diff_overlay_active: bool,
    pub ifcx_diff_filter: crate::core::ifcx::IfcxDiffLayerFilter,
    pub last_vector_dossier_seal: Option<String>,
    // Phase 73: Autonomous Portfolio-Scale `EigenGate` Retrofit Optimization & Pareto Overlay
    pub portfolio_retrofit_config: crate::core::portfolio_retrofit::PortfolioRetrofitConfig,
    pub last_portfolio_retrofit_report: Option<crate::core::portfolio_retrofit::DistrictPortfolioRetrofitReport>,
    // Phase 74: Real-Time Async `StructGNN-CRC` & Live 60 FPS Earthquake Ground-Motion Replay
    pub ground_motion_replay_config: crate::core::ground_motion_replay::GroundMotionReplayConfig,
    pub last_ground_motion_replay_report: Option<crate::core::ground_motion_replay::GroundMotionReplayReport>,
    pub replay_async_manager: crate::core::ground_motion_replay::AsyncReplayJobManager,
    pub replay_anim_playing: bool,
    pub replay_cursor_time_s: f64,
    // Phase 76: Live SHM Digital Twin & Automated Post-Earthquake ATC-20 Placard Triage
    pub shm_twin_config: crate::core::shm_twin::ShmDigitalTwinConfig,
    pub last_shm_twin_report: Option<crate::core::shm_twin::ShmDigitalTwinReport>,
    // Phase 77: Autonomous Multi-Hazard Evacuation Routing & Emergency Lifelines
    pub evacuation_config: crate::core::evacuation_routing::EvacuationRoutingConfig,
    pub last_evacuation_report: Option<crate::core::evacuation_routing::EvacuationLifelineReport>,
    // Phase 78: Live WebSocket SHM Telemetry Streaming & Rolling-Window Watchdog
    pub shm_watchdog: crate::core::shm_watchdog::ShmWatchdogState,
    // Phase 79: WebGPU Compute Shaders (`@compute` WGSL) & FEMA P-58 Monte Carlo Accelerator
    pub monte_carlo_config: crate::core::gpu_fragility_mc::MonteCarloFragilityConfig,
    pub last_monte_carlo_report: Option<crate::core::gpu_fragility_mc::MonteCarloFragilityReport>,
    // Phase 80: Collaborative Multi-Layer IFCX Governance, Signed Checkpoints & 3D Risk Field
    pub collab_state: crate::core::ifcx_collab::IfcxCollabState,
    pub last_risk_field_report: Option<crate::core::ifcx_collab::DistrictRiskFieldReport>,
    // Phase 81: Parametric Trade-Study Matrix & Automated SNI/ASCE Permit Compliance Annex
    pub trade_study_config: crate::core::trade_study::TradeStudyConfig,
    pub last_trade_study_report: Option<crate::core::trade_study::TradeStudyReport>,
    pub last_permit_report: Option<crate::core::trade_study::PermitComplianceReport>,
    // Phase 82: Field Construction QA/QC Spatial Waypoints, Pour-Strip Tracker & 1D Rebar BBS Cut-List
    pub field_qaqc_overlay_visible: bool,
    pub field_fab_config: crate::core::field_fabrication::FieldFabricationConfig,
    pub field_qaqc_ledger: crate::core::lifecycle_ops::FieldQualityControlLedger,
    pub last_field_fab_report: Option<crate::core::field_fabrication::FieldFabricationReport>,
    pub active_waypoint_idx: usize,
    // Phase 83: EigenFlow Non-Linear Studio (Woodbury P1 -> P2 & Pushover ADRS)
    pub eigenflow_overlay_visible: bool,
    pub eigenflow_config: crate::core::eigenflow::EigenFlowConfig,
    pub last_eigenflow_report: Option<crate::core::eigenflow::EigenFlowStudioReport>,
    pub eigenflow_active_cascade_wave: usize,
    pub last_eigengate_sensitivity: Option<crate::core::eigengate::EigenGateSensitivityReport>,
    pub eigen_fusion_overlay_visible: bool,
    pub last_eigen_fusion_report: Option<crate::core::eigen_fusion::EigenFusionReport>,
    pub eigenflow_pushover_playing: bool,
    pub eigenflow_play_accum_sec: f32,
    // Phase 84: Extreme Events Studio (Blast UFC 3-340-02 & Structural Fire ISO 834/EC)
    pub extreme_events_overlay_visible: bool,
    pub extreme_events_config: crate::core::extreme_events::ExtremeEventsConfig,
    pub last_extreme_events_report: Option<crate::core::extreme_events::ExtremeEventsReport>,
    pub fire_sim_playing: bool,
    pub fire_play_accum_sec: f32,
    // Update v0.8.4.1 (1/10 -> v0.8.5): Seismic Base Isolation & Damper 3D Studio
    pub isolation_overlay_visible: bool,
    pub isolation_studio_config: crate::core::base_isolation_studio::IsolationStudioConfig,
    pub last_isolation_report: Option<crate::core::base_isolation_studio::IsolationStudioReport>,
    // Update v0.8.4.2 (2/10 -> v0.8.5): Wind Aeroelasticity, Facade Pressure & ISO 10137 Comfort
    pub wind_overlay_visible: bool,
    pub wind_studio_config: crate::core::wind_studio::WindStudioConfig,
    pub last_wind_report: Option<crate::core::wind_studio::WindStudioReport>,
    // Update v0.8.4.3 (3/10 -> v0.8.5): Special RC Shear Wall, SBE & Diagonal Coupling Beam
    pub shear_wall_overlay_visible: bool,
    pub shear_wall_studio_config: crate::core::shear_wall_studio::ShearWallStudioConfig,
    pub last_shear_wall_report: Option<crate::core::shear_wall_studio::ShearWallStudioReport>,
    // Update v0.8.4.4 (4/10 -> v0.8.5): Steel Seismic Connection, Bolts & Panel Zone
    pub connection_overlay_visible: bool,
    pub connection_studio_config: crate::core::connection_studio::ConnectionStudioConfig,
    pub last_connection_report: Option<crate::core::connection_studio::ConnectionStudioReport>,
    // Update v0.8.4.5 (5/10 -> v0.8.5): Post-Tensioned Tendon Drape & Losses
    pub prestress_overlay_visible: bool,
    pub prestress_studio_config: crate::core::prestress_studio::PrestressStudioConfig,
    pub last_prestress_report: Option<crate::core::prestress_studio::PrestressStudioReport>,
    // Update v0.8.4.6 (6/10 -> v0.8.5): Composite Deck, Shear Studs & AISC DG11 Vibration
    pub composite_overlay_visible: bool,
    pub composite_studio_config: crate::core::composite_studio::CompositeStudioConfig,
    pub last_composite_report: Option<crate::core::composite_studio::CompositeStudioReport>,
    // Update v0.8.4.7 (7/10 -> v0.8.5): Structural Reliability FORM/SORM & FEMA P-58 Fragility
    pub reliability_overlay_visible: bool,
    pub reliability_studio_config: crate::core::reliability_studio::ReliabilityStudioConfig,
    pub last_reliability_report: Option<crate::core::reliability_studio::ReliabilityStudioReport>,
    // Update v0.8.4.8 (8/10 -> v0.8.5): Deep Foundation Pile Group, Winkler Springs & Punching Shear
    pub foundation_overlay_visible: bool,
    pub foundation_studio_config: crate::core::foundation_studio::FoundationStudioConfig,
    pub last_foundation_report: Option<crate::core::foundation_studio::FoundationStudioReport>,
    // Update v0.8.4.9 (9/10 -> v0.8.5): 4D/5D/6D Construction Sequence, Cost S-Curve & Embodied Carbon LCA
    pub construction_lca_overlay_visible: bool,
    pub construction_lca_config: crate::core::construction_lca_studio::ConstructionLcaConfig,
    pub last_construction_lca_report:
        Option<crate::core::construction_lca_studio::ConstructionLcaStudioReport>,
    // Update v0.8.5.6 (6/10 -> v0.8.6): Site Zoning & 3D Buildable Envelope + Sun Path
    pub zoning_overlay_visible: bool,
    pub zoning_config: crate::core::zoning_agent::SiteZoningConfig,
    pub last_zoning_report: Option<crate::core::zoning_agent::SiteZoningReport>,
    // Update v0.8.5.7 (7/10 -> v0.8.6): Spatial Programming, Adjacency & 3D Stack/Pack
    pub program_overlay_visible: bool,
    pub program_config: crate::core::program_agent::SpatialProgramConfig,
    pub last_program_report: Option<crate::core::program_agent::SpatialProgramReport>,
    // Update v0.8.5.8 (8/10 -> v0.8.6): Multi-Option Massing Explorer & 1-Click Mass-to-Engineered-BIM
    pub massing_overlay_visible: bool,
    pub massing_config: crate::core::massing_agent::MassingStudyConfig,
    pub last_massing_report: Option<crate::core::massing_agent::MassingStudyReport>,
    // Update v0.8.5.9 (9/10 -> v0.8.6): Chained 6-Stage AI Building Design Pipeline
    pub last_design_pipeline_report: Option<crate::core::design_agent::DesignPipelineReport>,
    // Update v0.8.6.1 (1/10 -> v0.8.7): 3D Solar Irradiation, Cast Shadow & SNI 6389 OTTV Engine
    pub solar_overlay_visible: bool,
    pub solar_envelope_config: crate::core::solar_envelope::SolarEnvelopeConfig,
    pub last_solar_envelope_report: Option<crate::core::solar_envelope::SolarEnvelopeReport>,
    // Update v0.8.6.4 (4/10 -> v0.8.7): Interior Daylight Autonomy (sDA/ASE/DGP) & Room Finishes
    pub daylight_overlay_visible: bool,
    pub daylight_config: crate::core::daylight_interior::DaylightInteriorConfig,
    pub last_daylight_report: Option<crate::core::daylight_interior::DaylightInteriorReport>,
    // Update v0.8.7.3 (3/10 -> v0.8.8): Real-Time WebGPU 3D Section Box & Active Level Cut Plane
    pub section_box: SectionBoxConfig,
    // Update v0.8.7.5 (5/10 -> v0.8.8): Building MEP Systems Engine (HVAC, Plumbing, Electrical, Fire)
    pub mep_overlay_visible: bool,
    pub mep_config: crate::core::mep_engine::MepSystemsConfig,
    pub last_mep_report: Option<crate::core::mep_engine::MepSystemsReport>,
    // Update v0.8.7.6 (6/10 -> v0.8.8): Unified 3D Clash Detection & BCF Coordination Guardrail
    pub clash_overlay_visible: bool,
    pub clash_config: crate::core::clash_engine::SpatialClashConfig,
    pub last_clash_report: Option<crate::core::clash_engine::SpatialClashReport>,
    // Update v0.8.7.7 (7/10 -> v0.8.8): Subsurface Urban Utilities Network & Underground X-Ray
    pub urban_utilities_overlay_visible: bool,
    pub urban_utilities_config: crate::core::gis::UrbanUtilitiesConfig,
    pub last_urban_utilities_report: Option<crate::core::gis::UrbanUtilitiesReport>,
    // Update v0.8.7.8 (8/10 -> v0.8.8): Interactive City-to-BIM Promotion & Smart Road Intersections
    pub intersection_config: crate::core::gis::CityIntersectionConfig,
    pub last_intersection_report: Option<crate::core::gis::CityIntersectionNetworkReport>,
    pub last_promotion_summary: Option<crate::core::gis::CityToBimPromotionSummary>,
    // Update v0.8.8.1 (1/10 -> v0.8.9): Unified Visibility/Graphics (VG) & 2D CAD Layers
    pub visibility_graphics: VisibilityGraphicsState,
    // Update v0.8.9.4 (4/10 -> v0.9.0): Interactive USD-Style IFCX Multi-Layer Stage Stack
    pub ifcx_stage_stack: crate::core::ifcx::IfcxStageStack,
    // Update v0.8.9.5 (5/10 -> v0.9.0): IFCX Variant Sets & Comparative Research Matrix
    pub ifcx_variant_set: crate::core::ifcx::IfcxVariantSet,
    // Update v0.8.9.6 (6/10 -> v0.9.0): Last EigenGate -> EigenFlow Retrofit Delta Validation
    pub last_retrofit_delta_validation: Option<crate::core::RetrofitDeltaValidationReport>,
    // Update v0.8.9.7 (7/10 -> v0.9.0): Parametric Experiment Sweep Runner
    pub experiment_sweep_config: crate::core::ExperimentSweepConfig,
    pub last_experiment_sweep: Option<crate::core::ExperimentSweepReport>,
    // Update v0.9.0.5 (5/10 -> v0.9.1): Real-World Earth Streamer Telemetry
    pub last_real_world_site_summary: Option<String>,
    pub last_real_world_bundle_meta: Option<(f64, f64, String, usize, usize, f32, f32)>,
    // Update v0.9.1.4 (4/10 -> v0.9.2): Real-World Earth v2 Semantics & Auto-Coupled Site Hazard Profile
    pub last_real_world_semantics: Vec<crate::core::gis::OsmBuildingSemantics>,
    pub last_real_world_hazard: Option<crate::core::gis::RealWorldSiteHazardProfile>,
    // Update v1.0.5 (1/10): Hybrid Real Earth WebGPU Tile Streaming Basemap & LRU Atlas
    pub real_earth_basemap: crate::core::gis::RealEarthBasemapMode,
    pub earth_tile_atlas: crate::core::gis::EarthTileAtlasCache,
    // Update v1.0.5 (2/10): Automatic Global 3D DEM Terrain Streaming & Live Cursor Elevation
    pub earth_dem_cache: crate::core::gis::EarthDemTileCache,
    pub cursor_dem_elev_m: Option<f32>,
    pub cursor_dem_slope_deg: Option<f32>,
    // Update v1.0.5 (3/10): Automatic Viewport-Driven 3D OSM Context Cache
    pub earth_osm_cache: crate::core::gis::EarthOsmContextCache,
    last_osm_cam_state: (f64, f64, f32),
    // Update v1.0.5 (4/10): Interactive Site Parcel Selection, Auto-Anchor & Cut/Fill Pad Grading
    pub parcel_pick_active: bool,
    pub parcel_draft_lat_lon: Vec<(f64, f64)>,
    pub active_site_parcel: Option<crate::core::gis::SiteParcelBoundary>,
    pub parcel_setback_m: f64,
    pub parcel_auto_grade_pad: bool,
    pub parcel_auto_clear_osm: bool,
    // Update v1.0.5 (6/10): Dedicated Pure-Vector 2D Plan / Elevation / Section Views
    pub ortho_2d: Ortho2DViewState,
    // Update v1.0.5 (7/10): Live parcel GSB setback violation warning on 3D BIM placement
    pub last_parcel_setback_warning: Option<String>,
    // Update v1.0.5 (8/10): Editable Structural Design Overrides & End-to-End Calculation Trace Report
    pub design_overrides: crate::core::StructuralDesignOverrides,
    pub last_e2e_audit: Option<crate::core::EndToEndStructuralAuditReport>,
    // Update v1.0.6 (3/10): Live DEM Topographic Contours, SNI 8460 Slope Hazard Lens & Cut/Fill Profile
    pub live_dem_contours_enabled: bool,
    pub live_dem_contour_interval_m: f32,
    pub live_slope_hazard_enabled: bool,
    pub terrain_profile_enabled: bool,
    pub cached_live_contours: Option<crate::core::gis::LiveContourSet>,
    pub cached_slope_hazard: Option<crate::core::gis::SlopeHazardGridReport>,
    pub active_terrain_profile: Option<crate::core::gis::TerrainElevationProfile>,
    pub terrain_analysis_cache_hash: u64,
    // Update v1.0.6 (4/10): Parcel-aligned rotated & irregular-lot framing config + report
    pub site_frame_config: crate::core::gis::SiteFrameConfig,
    pub last_site_frame_report: Option<crate::core::gis::SiteFrameGenerationReport>,
    // Update v1.0.6 (5/10): Closed-loop Auto-Size to PASS before/after summary
    pub last_auto_size_report: Option<crate::core::AutoSizeToPassReport>,
    // Update v1.0.7 (3/10): 3-variant Pareto value-engineering study report
    pub last_pareto_report: Option<crate::core::ParetoValueEngineeringReport>,
    // Update v1.0.7 (7/10): 3D ViewCube hover state, D8 DEM drainage flow & borehole markers
    pub viewcube_hovered_target: Option<ViewCubeHitTarget>,
    pub show_drainage_overlay: bool,
    pub drainage_rainfall_mm_hr: f64,
    pub cached_drainage_report: Option<crate::core::gis::SiteDrainageReport>,
    pub show_borehole_markers: bool,
}

/// Result of clicking a planetary cluster beacon or 3D neighbor building on Earth 3D.
#[derive(Debug, Clone, PartialEq)]
pub enum WorldPickOutcome {
    FlyToCluster { lat: f64, lon: f64, label: String },
    HydrateBuilding(String),
}

impl Default for UniversalCanvasState {
    fn default() -> Self {
        Self {
            pan: Vec2::ZERO,
            zoom: 1.0,
            // Phase 35: Frozen by default so vertical page scroll never zooms unintentionally; unfreeze to orbit/draw on 3D Earth
            is_frozen: true,
            active_tool: UniversalCanvasTool::SelectPan,
            active_color_idx: 0,
            stroke_width: 2.2,
            show_grid: true,
            snap_to_grid: true,
            osnap_enabled: true,
            last_osnap_kind: OsnapKind::None,
            last_osnap_radius_mm: 450.0,
            ortho_mode: false,
            grid_spacing_mm: 500.0,
            show_bim_base_layer: true,
            show_domain_overlay: true,
            sync_all_layers: true,
            inspector_open: false,
            canvas_height_ratio: 0.82,
            callout_draft: "Note".to_string(),
            entities: Vec::new(),
            next_entity_id: 1,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            selected_entity_id: None,
            selected_entity_ids: Vec::new(),
            pending_start_mm: None,
            active_arc_end_mm: None,
            active_angle_arm1_mm: None,
            active_chain_pts_mm: Vec::new(),
            active_polygon_sides: 6,
            active_hatch_pattern: HatchPattern::Diagonal45,
            active_spot_elev_m: 0.0,
            active_slope_pct: 2.0,
            active_fillet_radius_mm: 500.0,
            active_room_area_m2: 16.0,
            active_room_counter: 1,
            active_section_counter: 0,
            active_detail_counter: 1,
            pinned_entity_ids: Vec::new(),
            marquee_anchor_mm: None,
            marquee_current_mm: None,
            active_freehand_mm: Vec::new(),
            cursor_world_mm: [0.0, 0.0],
            cursor_lat_lon: (5.0, 98.0),
            world_map: crate::core::gis::SlippyMapState::default(),
            ground_origin_lat_lon: (0.0, 0.0),
            ground_origin_anchored: false,
            earth_search_query: String::new(),
            measure_active: false,
            measure_area_mode: false,
            measure_points_lat_lon: Vec::new(),
            measure_3d: SpatialMeasure3DState::default(),
            last_canvas_rect: None,
            last_inspector_rect: None,
            status_message: None,
            import_json_open: false,
            import_json_buffer: String::new(),
            pending_imported_settings: None,
            request_scroll_to_workbench: false,
            cad_step_mm: 1000.0,
            cad_rotate_deg: 90.0,
            cad_cmd_input: String::new(),
            shortcuts_modal_open: false,
            quick_jump_query: String::new(),
            globe_mode: true,
            earth_world: PlanetaryWorldState::default(),
            last_globe_xform: None,
            pending_earth_arc_start: None,
            lifecycle_ops: LifecycleOpsState::default(),
            last_picked_bim_element: None,
            last_picked_earth_lat_lon: None,
            highlighted_bim_element: None,
            spatial_pick_seq: 0,
            hovered_bim_element: None,
            selected_bim_elements: Vec::new(),
            box_select_mode: false,
            marquee_start_screen: None,
            marquee_current_screen: None,
            section_box_hovered_face: SectionBoxFaceHandle::None,
            section_box_active_face: SectionBoxFaceHandle::None,
            section_box_drag_start_screen: None,
            section_box_drag_start_bounds: ([-30.0, -30.0, -10.0], [30.0, 30.0, 24.0]),
            gizmo_enabled: true,
            gizmo_active_axis: crate::views::webgpu_earth::GizmoAxis::None,
            gizmo_hovered_axis: crate::views::webgpu_earth::GizmoAxis::None,
            gizmo_drag_start_screen: None,
            gizmo_drag_delta_mm: [0.0; 3],
            gizmo_drag_angle_deg: 0.0,
            gizmo_snap_step_mm: 250.0,
            fluid_authoring: crate::core::FluidAuthoringState::default(),
            rebar_3d_visible: false,
            concrete_xray_mode: false,
            force_diagram_mode: crate::core::ForceDiagramKind::Off,
            force_diagram_combo: crate::core::LoadCombinationPreset::EnvelopeMax,
            force_diagram_scale: 1.0,
            cached_force_diagram_snapshot: None,
            cached_force_diagram_key: (0, crate::core::LoadCombinationPreset::EnvelopeMax),
            show_load_arrows: false,
            force_station_ratio: 0.5,
            hovered_force_station: None,
            show_story_drift_overlay: false,
            story_drift_config: crate::core::StoryDriftConfig::default(),
            cached_story_drift_report: None,
            cached_story_drift_key: (
                0,
                crate::core::DriftRiskCategory::CatI_II,
                5.5_f64.to_bits(),
                crate::core::LoadCombinationPreset::Lc4_12D10E10L,
            ),
            show_3d_datum_overlay: false,
            active_datum_story_idx: 0,
            show_slab_audit_overlay: false,
            slab_audit_config: crate::core::SlabAuditConfig::default(),
            cached_slab_audit_report: None,
            cached_slab_audit_key: (
                0,
                crate::core::SlabContourMetric::Deflection,
                30.0_f64.to_bits(),
                240.0_f64.to_bits(),
            ),
            review_pins_bcf: Vec::new(),
            show_review_pins_overlay: true,
            hardware_shadows_enabled: true,
            saved_camera_presets: Vec::new(),
            active_saved_camera_id: None,
            camera_tour_playing: false,
            camera_tour_segment_idx: 0,
            camera_tour_segment_t: 0.0,
            camera_tour_leg_secs: 4.0,
            earth_bim_author: EarthBimAuthorConfig::default(),
            pending_earth_bim_commands: Vec::new(),
            world_index: crate::core::gis::WorldSpatialIndex::default(),
            active_world_project_rel_path: None,
            placing_unlocated_rel_path: None,
            placing_heading_deg: 0.0,
            placing_hover_lat_lon: None,
            clicked_world_building_rel_path: None,
            pending_world_pin_event: None,
            active_site_tin: None,
            site_tin_preset: crate::core::gis::DemTerrainPreset::TerracedCutFillPad,
            show_terrain_contours: false,
            realistic_landscape_enabled: true,
            sea_level_m: 0.0,
            show_water_surface: true,
            terrain_sculpt: crate::core::gis::TerrainSculptConfig::default(),
            terrain_sculpt_undo_stack: Vec::new(),
            terrain_sculpt_hover_enu: None,
            hovered_world_building_rel_path: None,
            urban_vectors: crate::core::gis::UrbanVectorLayerCache::default(),
            site_tin_from_ifc: false,
            neighborhood_report: crate::core::gis::NeighborhoodAuditReport::default(),
            show_neighborhood_hazards: true,
            active_vector_snap_az_deg: None,
            earth_fem_cache: EarthStructuralRenderCache::default(),
            webgpu_earth: crate::views::webgpu_earth::WebGpuEarthState::default(),
            city_scene: crate::core::gis::IfcxCityScene::default(),
            district_hazard: crate::core::gis::DistrictHazardConfig::default(),
            district_hazard_report: crate::core::gis::DistrictMultiHazardReport::default(),
            last_ai_capture_report: None,
            retrofit_strategy: crate::core::retrofit::RetrofitStrategy::default(),
            last_retrofit_report: None,
            pre_retrofit_baseline: None,
            viewing_pre_retrofit_baseline: false,
            last_crc_cascade_report: None,
            active_cascade_step: 1,
            cascade_daf: 1.50,
            subsurface_ssi: crate::core::geotech::SubsurfaceSsiConfig::default(),
            last_subsurface_ssi_report: None,
            ifcx_baseline_snapshot: None,
            ifcx_baseline_label: "Baseline Snapshot".to_string(),
            last_ifcx_visual_diff: None,
            ifcx_diff_overlay_active: false,
            ifcx_diff_filter: crate::core::ifcx::IfcxDiffLayerFilter::default(),
            last_vector_dossier_seal: None,
            portfolio_retrofit_config: crate::core::portfolio_retrofit::PortfolioRetrofitConfig::default(),
            last_portfolio_retrofit_report: None,
            ground_motion_replay_config: crate::core::ground_motion_replay::GroundMotionReplayConfig::default(),
            last_ground_motion_replay_report: None,
            replay_async_manager: crate::core::ground_motion_replay::AsyncReplayJobManager::default(),
            replay_anim_playing: true,
            replay_cursor_time_s: 0.0,
            shm_twin_config: crate::core::shm_twin::ShmDigitalTwinConfig::default(),
            last_shm_twin_report: None,
            evacuation_config: crate::core::evacuation_routing::EvacuationRoutingConfig::default(),
            last_evacuation_report: None,
            shm_watchdog: crate::core::shm_watchdog::ShmWatchdogState::default(),
            monte_carlo_config: crate::core::gpu_fragility_mc::MonteCarloFragilityConfig::default(),
            last_monte_carlo_report: None,
            collab_state: crate::core::ifcx_collab::IfcxCollabState::default(),
            last_risk_field_report: None,
            trade_study_config: crate::core::trade_study::TradeStudyConfig::default(),
            last_trade_study_report: None,
            last_permit_report: None,
            field_qaqc_overlay_visible: false,
            field_fab_config: crate::core::field_fabrication::FieldFabricationConfig::default(),
            field_qaqc_ledger: crate::core::lifecycle_ops::FieldQualityControlLedger::default(),
            last_field_fab_report: None,
            active_waypoint_idx: 0,
            eigenflow_overlay_visible: false,
            eigenflow_config: crate::core::eigenflow::EigenFlowConfig::default(),
            last_eigenflow_report: None,
            eigenflow_active_cascade_wave: 0,
            last_eigengate_sensitivity: None,
            eigen_fusion_overlay_visible: false,
            last_eigen_fusion_report: None,
            eigenflow_pushover_playing: false,
            eigenflow_play_accum_sec: 0.0,
            extreme_events_overlay_visible: false,
            extreme_events_config: crate::core::extreme_events::ExtremeEventsConfig::default(),
            last_extreme_events_report: None,
            fire_sim_playing: false,
            fire_play_accum_sec: 0.0,
            isolation_overlay_visible: false,
            isolation_studio_config: crate::core::base_isolation_studio::IsolationStudioConfig::default(),
            last_isolation_report: None,
            wind_overlay_visible: false,
            wind_studio_config: crate::core::wind_studio::WindStudioConfig::default(),
            last_wind_report: None,
            shear_wall_overlay_visible: false,
            shear_wall_studio_config: crate::core::shear_wall_studio::ShearWallStudioConfig::default(),
            last_shear_wall_report: None,
            connection_overlay_visible: false,
            connection_studio_config: crate::core::connection_studio::ConnectionStudioConfig::default(),
            last_connection_report: None,
            prestress_overlay_visible: false,
            prestress_studio_config: crate::core::prestress_studio::PrestressStudioConfig::default(),
            last_prestress_report: None,
            composite_overlay_visible: false,
            composite_studio_config: crate::core::composite_studio::CompositeStudioConfig::default(),
            last_composite_report: None,
            reliability_overlay_visible: false,
            reliability_studio_config: crate::core::reliability_studio::ReliabilityStudioConfig::default(),
            last_reliability_report: None,
            foundation_overlay_visible: false,
            foundation_studio_config: crate::core::foundation_studio::FoundationStudioConfig::default(),
            last_foundation_report: None,
            construction_lca_overlay_visible: false,
            construction_lca_config: crate::core::construction_lca_studio::ConstructionLcaConfig::default(),
            last_construction_lca_report: None,
            zoning_overlay_visible: false,
            zoning_config: crate::core::zoning_agent::SiteZoningConfig::default(),
            last_zoning_report: None,
            program_overlay_visible: false,
            program_config: crate::core::program_agent::SpatialProgramConfig::default(),
            last_program_report: None,
            massing_overlay_visible: false,
            massing_config: crate::core::massing_agent::MassingStudyConfig::default(),
            last_massing_report: None,
            last_design_pipeline_report: None,
            solar_overlay_visible: false,
            solar_envelope_config: crate::core::solar_envelope::SolarEnvelopeConfig::default(),
            last_solar_envelope_report: None,
            daylight_overlay_visible: false,
            daylight_config: crate::core::daylight_interior::DaylightInteriorConfig::default(),
            last_daylight_report: None,
            section_box: SectionBoxConfig::default(),
            mep_overlay_visible: false,
            mep_config: crate::core::mep_engine::MepSystemsConfig::default(),
            last_mep_report: None,
            clash_overlay_visible: false,
            clash_config: crate::core::clash_engine::SpatialClashConfig::default(),
            last_clash_report: None,
            urban_utilities_overlay_visible: false,
            urban_utilities_config: crate::core::gis::UrbanUtilitiesConfig::default(),
            last_urban_utilities_report: None,
            intersection_config: crate::core::gis::CityIntersectionConfig::default(),
            last_intersection_report: None,
            last_promotion_summary: None,
            visibility_graphics: VisibilityGraphicsState::default(),
            ifcx_stage_stack: crate::core::ifcx::IfcxStageStack::default(),
            ifcx_variant_set: crate::core::ifcx::IfcxVariantSet::default(),
            last_retrofit_delta_validation: None,
            experiment_sweep_config: crate::core::ExperimentSweepConfig::default(),
            last_experiment_sweep: None,
            last_real_world_site_summary: None,
            last_real_world_bundle_meta: None,
            last_real_world_semantics: Vec::new(),
            last_real_world_hazard: None,
            real_earth_basemap: crate::core::gis::RealEarthBasemapMode::default(),
            earth_tile_atlas: crate::core::gis::EarthTileAtlasCache::default(),
            earth_dem_cache: crate::core::gis::EarthDemTileCache::default(),
            cursor_dem_elev_m: None,
            cursor_dem_slope_deg: None,
            earth_osm_cache: crate::core::gis::EarthOsmContextCache::default(),
            last_osm_cam_state: (0.0, 0.0, 0.0),
            parcel_pick_active: false,
            parcel_draft_lat_lon: Vec::new(),
            active_site_parcel: None,
            parcel_setback_m: 3.0,
            parcel_auto_grade_pad: true,
            parcel_auto_clear_osm: true,
            ortho_2d: Ortho2DViewState::default(),
            last_parcel_setback_warning: None,
            design_overrides: crate::core::StructuralDesignOverrides::default(),
            last_e2e_audit: None,
            live_dem_contours_enabled: false,
            live_dem_contour_interval_m: 2.0,
            live_slope_hazard_enabled: false,
            terrain_profile_enabled: false,
            cached_live_contours: None,
            cached_slope_hazard: None,
            active_terrain_profile: None,
            terrain_analysis_cache_hash: 0,
            site_frame_config: crate::core::gis::SiteFrameConfig::default(),
            last_site_frame_report: None,
            last_auto_size_report: None,
            last_pareto_report: None,
            viewcube_hovered_target: None,
            show_drainage_overlay: false,
            drainage_rainfall_mm_hr: 120.0,
            cached_drainage_report: None,
            show_borehole_markers: true,
        }
    }
}

impl UniversalCanvasState {
    /// Recomputes Real Earth `D8` surface drainage flow paths, ponding sinks & peak runoff.
    pub fn refresh_site_drainage(&mut self) -> crate::core::gis::SiteDrainageReport {
        if self.active_site_tin.is_none() {
            self.active_site_tin = Some(crate::core::gis::TinSurfaceMesh::generate_from_dem_preset(
                self.site_tin_preset,
                300.0,
                300.0,
                32,
                32,
                1.0,
            ));
        }
        let parcel_enu = self
            .active_site_parcel
            .as_ref()
            .map(|p| p.local_enu_m.as_slice());
        let rep = self
            .active_site_tin
            .as_ref()
            .expect("active_site_tin initialized")
            .compute_d8_drainage(self.drainage_rainfall_mm_hr, 0.65, parcel_enu);
        self.status_message = Some(rep.summary.clone());
        self.cached_drainage_report = Some(rep.clone());
        self.show_drainage_overlay = true;
        rep
    }

    /// Places a geotechnical borehole (`BH-k`) in local ENU meters feeding Step 7 spatial IDW `q_a`.
    pub fn add_site_borehole(
        &mut self,
        east_m: f64,
        north_m: f64,
        preset: crate::core::geotech::BoreholePreset,
        qa_override: Option<f64>,
        gwt_override: Option<f64>,
    ) -> crate::core::geotech::SiteBoreholePoint {
        let next_id = self
            .subsurface_ssi
            .site_boreholes
            .iter()
            .map(|b| b.id)
            .max()
            .unwrap_or(0)
            + 1;
        let gwt = gwt_override.unwrap_or(self.subsurface_ssi.groundwater_depth_m);
        let mut bh = crate::core::geotech::SiteBoreholePoint::from_preset(
            next_id,
            [east_m, north_m],
            preset,
            gwt,
        );
        if let Some(qa) = qa_override {
            bh.allowable_bearing_kpa = qa.clamp(40.0, 1200.0);
        }
        self.subsurface_ssi.site_boreholes.push(bh.clone());
        self.subsurface_ssi.ssi_coupling_enabled = true;
        self.show_borehole_markers = true;
        bh
    }

    /// Seeds 4 boreholes at the active site parcel's corners (or `±10 m` fallback corners).
    pub fn seed_parcel_corner_boreholes(&mut self) -> usize {
        let pts: Vec<[f64; 2]> = if let Some(ref p) = self.active_site_parcel {
            if p.local_enu_m.len() >= 3 {
                p.local_enu_m.iter().copied().take(4).collect()
            } else {
                vec![[-10.0, -10.0], [10.0, -10.0], [10.0, 10.0], [-10.0, 10.0]]
            }
        } else {
            vec![[-10.0, -10.0], [10.0, -10.0], [10.0, 10.0], [-10.0, 10.0]]
        };
        let preset = self.subsurface_ssi.borehole_preset;
        let gwt = self.subsurface_ssi.groundwater_depth_m;
        let mut count = 0usize;
        for pt in pts {
            let _ = self.add_site_borehole(pt[0], pt[1], preset, None, Some(gwt));
            count += 1;
        }
        count
    }

    /// Fits the active orthographic 2D sheet camera to the current BIM & site parcel extents.
    pub fn fit_active_ortho_2d_view(&mut self, bim_project: &BimProject) {
        let fit_rect = self
            .last_canvas_rect
            .unwrap_or_else(|| Rect::from_min_size(Pos2::ZERO, Vec2::new(1200.0, 760.0)));
        self.ortho_2d
            .fit_to_bim(bim_project, self.active_site_parcel.as_ref(), fit_rect);
    }

    /// Switches cleanly between 3D Real Earth and dedicated orthographic 2D Plan/Elevation/Section views.
    pub fn set_ortho_2d_view(&mut self, mode: Ortho2DViewMode, bim_project: &BimProject) {
        self.ortho_2d.mode = mode;
        if mode.is_section() {
            self.ortho_2d.section_line_axis = mode;
        }
        if mode.is_active() {
            self.globe_mode = false;
            self.parcel_pick_active = false;
            self.parcel_draft_lat_lon.clear();
            self.measure_active = false;
            self.measure_3d.active = false;
            self.last_globe_xform = None;
            let fit_rect = self
                .last_canvas_rect
                .unwrap_or_else(|| Rect::from_min_size(Pos2::ZERO, Vec2::new(1200.0, 760.0)));
            self.ortho_2d
                .fit_to_bim(bim_project, self.active_site_parcel.as_ref(), fit_rect);
            self.status_message = Some(format!("Switched to {}", mode.display_name()));
        } else {
            self.globe_mode = true;
            self.status_message = Some("Returned to 3D Real Earth".to_string());
        }
    }

    /// Enters interactive click-to-trace polygon parcel picking mode on Real Earth.
    pub fn start_site_parcel_pick(&mut self) {
        self.parcel_pick_active = true;
        self.parcel_draft_lat_lon.clear();
        self.measure_active = false;
        self.measure_3d.active = false;
        self.globe_mode = true;
        self.status_message = Some(
            "Site Parcel Pick Active: Click corners on Earth (click P1 / Enter / Right-click to close)"
                .to_string(),
        );
    }

    /// Commits a normalized site parcel: restores prior cleared OSM IDs, anchors `IfcSite`,
    /// suppresses overlapping OSM footprints *only* inside the parcel, and grades a local pad.
    pub fn commit_site_parcel(
        &mut self,
        mut parcel: crate::core::gis::SiteParcelBoundary,
    ) -> String {
        if let Some(prev) = self.active_site_parcel.take() {
            if !prev.cleared_osm_way_ids.is_empty() {
                self.earth_osm_cache
                    .restore_suppressed_way_ids(&prev.cleared_osm_way_ids);
            }
        }

        self.ground_origin_lat_lon = parcel.anchor_lat_lon;
        self.ground_origin_anchored = true;

        let mut cleared_ids = Vec::new();
        if self.parcel_auto_clear_osm {
            cleared_ids = self
                .earth_osm_cache
                .suppress_buildings_inside_polygon_returning_ids(&parcel.polygon_lat_lon);
            if let Some(src_id) = parcel.source_osm_way_id {
                let _ = self.earth_osm_cache.suppress_way_ids(&[src_id]);
                if !cleared_ids.contains(&src_id) {
                    cleared_ids.push(src_id);
                }
            }
            cleared_ids.sort_unstable();
            cleared_ids.dedup();
        }
        parcel.cleared_osm_way_ids = cleared_ids;

        if self.parcel_auto_grade_pad {
            let had_dem = self.extract_site_tin_from_live_dem(260.0).is_some();
            if !had_dem {
                self.ensure_site_tin_generated();
            }
            if let Some(ref mut tin) = self.active_site_tin {
                parcel.grading_report =
                    crate::core::gis::grade_tin_to_site_parcel(tin, &parcel, None, 10.0);
            }
        }

        let summary = if let Some(ref g) = parcel.grading_report {
            format!(
                "Anchored {} • {:.0} m² • Cleared {} OSM • Pad {:+.1} m (Cut {:.0} / Fill {:.0} m³)",
                parcel.name,
                parcel.area_m2,
                parcel.cleared_osm_way_ids.len(),
                g.pad_elevation_m,
                g.cut_volume_m3,
                g.fill_volume_m3
            )
        } else {
            format!(
                "Anchored {} • {:.0} m² • Cleared {} OSM",
                parcel.name,
                parcel.area_m2,
                parcel.cleared_osm_way_ids.len()
            )
        };

        self.parcel_pick_active = false;
        self.parcel_draft_lat_lon.clear();
        self.active_site_parcel = Some(parcel);
        self.lifecycle_ops.site_coupling = self.active_site_coupling();
        self.status_message = Some(summary.clone());
        summary
    }

    /// Commits the current click-traced draft parcel polygon if at least 3 vertices exist.
    pub fn commit_draft_site_parcel(&mut self) -> Option<String> {
        if self.parcel_draft_lat_lon.len() < 3 {
            return None;
        }
        let draft = std::mem::take(&mut self.parcel_draft_lat_lon);
        let parcel = crate::core::gis::build_site_parcel_from_lat_lon(
            "",
            &draft,
            self.parcel_setback_m,
            None,
        )?;
        Some(self.commit_site_parcel(parcel))
    }

    /// Creates and commits a rectangular parcel centered at the current view or anchored origin.
    pub fn create_quick_rect_site_parcel(
        &mut self,
        width_m: f64,
        depth_m: f64,
        azimuth_deg: f64,
    ) -> Option<String> {
        let center = if self.globe_mode {
            self.world_map.center_lat_lon
        } else if self.ground_origin_anchored {
            self.ground_origin_lat_lon
        } else {
            self.world_map.center_lat_lon
        };
        let label = format!("Project Lot ({width_m:.0}×{depth_m:.0} m)");
        let parcel = crate::core::gis::build_rectangular_site_parcel(
            &label,
            center,
            width_m,
            depth_m,
            azimuth_deg,
            self.parcel_setback_m,
        )?;
        Some(self.commit_site_parcel(parcel))
    }

    /// Picks the cached real-world OSM building at `(lat, lon)` as a redevelopment parcel.
    pub fn pick_osm_building_as_redevelopment_parcel(
        &mut self,
        lat: f64,
        lon: f64,
    ) -> Option<String> {
        let bldg = self.earth_osm_cache.pick_building_at_lat_lon(lat, lon)?;
        let parcel = crate::core::gis::build_parcel_from_osm_building(&bldg, self.parcel_setback_m)?;
        Some(self.commit_site_parcel(parcel))
    }

    /// Promotes the currently highlighted 3D OSM building into an active redevelopment parcel,
    /// suppressing only that building while preserving surrounding neighborhood context.
    pub fn redevelop_selected_osm_building(&mut self, setback_m: f64) -> Option<String> {
        let way_id = self.earth_osm_cache.selected_way_id?;
        let bldg = self.earth_osm_cache.building_by_way_id(way_id)?;
        let parcel = crate::core::gis::build_parcel_from_osm_building(&bldg, setback_m)?;
        let anchor = parcel.anchor_lat_lon;
        self.earth_osm_cache.clear_selection();
        let msg = self.commit_site_parcel(parcel);
        self.earth_world.start_fly_to(
            &self.world_map,
            anchor.0,
            anchor.1,
            self.world_map.zoom_level.max(17.5),
            "Redevelop Lot",
        );
        Some(msg)
    }

    /// Clears all in-memory and persistent IndexedDB Real Earth tile caches (Imagery, DEM, OSM).
    /// Returns the `(imagery, dem, osm)` in-memory tile counts cleared.
    pub fn clear_all_earth_tile_caches(&mut self) -> (usize, usize, usize) {
        let img = self.earth_tile_atlas.loaded_tile_count();
        let dem = self.earth_dem_cache.loaded_tile_count();
        let osm = self.earth_osm_cache.loaded_tile_count();
        self.earth_tile_atlas.clear_cache();
        self.earth_dem_cache.clear_cache();
        self.earth_osm_cache.clear_cache();
        let _ = crate::core::web_bridge::earth_tile_clear_persistent_cache();
        self.status_message = Some(format!(
            "Cleared Real Earth caches ({img} imagery, {dem} DEM, {osm} OSM tiles + persistent storage)"
        ));
        (img, dem, osm)
    }

    /// Re-grades the active site parcel pad to a balanced mean or explicit elevation (m MSL).
    pub fn regrade_active_site_parcel(&mut self, target_elev_m: Option<f32>) -> Option<String> {
        let parcel = self.active_site_parcel.clone()?;
        if self.active_site_tin.is_none() {
            if self.extract_site_tin_from_live_dem(260.0).is_none() {
                self.ensure_site_tin_generated();
            }
        }
        let report = if let Some(ref mut tin) = self.active_site_tin {
            crate::core::gis::grade_tin_to_site_parcel(tin, &parcel, target_elev_m, 10.0)
        } else {
            None
        }?;
        let msg = format!(
            "Graded pad {:+.1} m MSL (Cut {:.0} m³ / Fill {:.0} m³ / Net {:+.0} m³)",
            report.pad_elevation_m,
            report.cut_volume_m3,
            report.fill_volume_m3,
            report.net_earthwork_m3
        );
        if let Some(ref mut active) = self.active_site_parcel {
            active.grading_report = Some(report);
        }
        self.status_message = Some(msg.clone());
        Some(msg)
    }

    /// Clears the active site parcel and restores any OSM buildings suppressed solely for that lot.
    pub fn clear_active_site_parcel(&mut self) -> usize {
        self.parcel_pick_active = false;
        self.parcel_draft_lat_lon.clear();
        self.last_parcel_setback_warning = None;
        let restored = if let Some(prev) = self.active_site_parcel.take() {
            self.earth_osm_cache
                .restore_suppressed_way_ids(&prev.cleared_osm_way_ids)
        } else {
            0
        };
        self.status_message = Some(format!(
            "Cleared active site parcel (restored {restored} OSM building(s))"
        ));
        restored
    }

    /// Recomputes cached live DEM contours, SNI 8460 slope hazard cells, and cut/fill terrain
    /// section profile whenever camera region, zoom tier, DEM revision, TIN, or parcel state changes.
    pub fn refresh_live_terrain_analysis_if_needed(&mut self) {
        if !self.live_dem_contours_enabled
            && !self.live_slope_hazard_enabled
            && !self.terrain_profile_enabled
        {
            return;
        }
        let origin = if self.ground_origin_anchored {
            self.ground_origin_lat_lon
        } else {
            self.world_map.center_lat_lon
        };
        let zoom = self.world_map.zoom_level;
        let radius_m: f64 = if zoom >= 16.5 {
            160.0
        } else if zoom >= 14.5 {
            380.0
        } else if zoom >= 12.5 {
            950.0
        } else {
            1_800.0
        };

        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        let mix = |acc: &mut u64, v: u64| {
            *acc ^= v;
            *acc = acc.wrapping_mul(0x0100_0000_01b3);
        };
        mix(&mut h, (origin.0 * 20_000.0).round() as i64 as u64);
        mix(&mut h, (origin.1 * 20_000.0).round() as i64 as u64);
        mix(&mut h, radius_m.to_bits());
        mix(&mut h, self.earth_dem_cache.revision());
        mix(&mut h, self.earth_dem_cache.loaded_tile_count() as u64);
        if let Some(ref tin) = self.active_site_tin {
            mix(&mut h, tin.revision);
            mix(&mut h, tin.points.len() as u64);
        }
        mix(&mut h, u64::from(self.live_dem_contours_enabled));
        mix(&mut h, self.live_dem_contour_interval_m.to_bits() as u64);
        mix(&mut h, u64::from(self.live_slope_hazard_enabled) << 1);
        mix(&mut h, u64::from(self.terrain_profile_enabled) << 2);
        if let Some(ref p) = self.active_site_parcel {
            mix(&mut h, p.area_m2.to_bits());
            if let Some(ref g) = p.grading_report {
                mix(&mut h, g.pad_elevation_m.to_bits() as u64);
            }
        }
        if h == self.terrain_analysis_cache_hash {
            return;
        }
        self.terrain_analysis_cache_hash = h;

        let dem_opt = Some(&self.earth_dem_cache);
        let tin_opt = self.active_site_tin.as_ref();
        if self.live_dem_contours_enabled {
            self.cached_live_contours = Some(crate::core::gis::extract_live_dem_contours(
                origin,
                radius_m,
                25,
                self.live_dem_contour_interval_m,
                dem_opt,
                tin_opt,
            ));
        }
        if self.live_slope_hazard_enabled {
            self.cached_slope_hazard = Some(crate::core::gis::evaluate_live_slope_hazard_grid(
                origin, radius_m, 16, dem_opt, tin_opt,
            ));
        }
        if self.terrain_profile_enabled {
            let (lbl, s_ll, e_ll) = crate::core::gis::compute_parcel_profile_transect(
                origin,
                self.active_site_parcel.as_ref(),
                radius_m * 1.4,
            );
            self.active_terrain_profile = Some(crate::core::gis::sample_terrain_elevation_profile(
                &lbl,
                s_ll,
                e_ll,
                49,
                dem_opt,
                tin_opt,
                self.active_site_parcel.as_ref(),
            ));
        }
    }

    /// Runs closed-loop Auto-Size to PASS across columns, beams, slabs & footings.
    pub fn run_auto_size_to_pass(
        &mut self,
        project: &mut BimProject,
    ) -> crate::core::AutoSizeToPassReport {
        let site = self.active_site_coupling();
        let rep = crate::core::auto_size_bim_to_pass(
            project,
            &site,
            self.ground_origin_anchored,
            Some(&self.subsurface_ssi),
            &self.design_overrides,
            4,
        );
        self.last_e2e_audit = Some(rep.final_audit.clone());
        self.last_auto_size_report = Some(rep.clone());
        self.status_message = Some(rep.summary.clone());
        rep
    }

    /// Evaluates 3 Pareto value-engineering variants (`Min Cost`, `Min Carbon`, `Max Safety Margin`).
    pub fn run_pareto_value_engineering(
        &mut self,
        project: &BimProject,
    ) -> crate::core::ParetoValueEngineeringReport {
        let site = self.active_site_coupling();
        let rep = crate::core::evaluate_pareto_value_engineering(
            project,
            &site,
            self.ground_origin_anchored,
            Some(&self.subsurface_ssi),
            &self.design_overrides,
        );
        self.last_pareto_report = Some(rep.clone());
        self.status_message = Some(rep.summary.clone());
        rep
    }

    /// Applies a selected Pareto design variant directly onto `project`, overrides, and active audit.
    pub fn apply_pareto_variant(
        &mut self,
        project: &mut BimProject,
        objective: crate::core::ParetoObjective,
    ) -> Option<String> {
        let variant = self
            .last_pareto_report
            .as_ref()?
            .variants
            .iter()
            .find(|v| v.objective == objective)?
            .clone();
        *project = variant.project;
        self.design_overrides = variant.overrides;
        self.last_e2e_audit = Some(variant.audit.clone());
        self.last_auto_size_report = None;
        let msg = format!(
            "Applied Pareto {} • DCR {:.1}% • Cost IDR {:.1}M ({:+.1}%) • Carbon {:.1} tCO2e ({:+.1}%)",
            variant.label,
            variant.audit.max_dcr * 100.0,
            variant.audit.total_cost_idr * 1e-6,
            variant.cost_delta_pct,
            variant.audit.total_carbon_kgco2e * 1e-3,
            variant.carbon_delta_pct,
        );
        self.status_message = Some(msg.clone());
        Some(msg)
    }

    /// Generates (or updates) the active cut/fill terrain elevation section profile.
    pub fn generate_terrain_profile(
        &mut self,
        length_m: Option<f64>,
    ) -> crate::core::gis::TerrainElevationProfile {
        self.terrain_profile_enabled = true;
        let origin = if self.ground_origin_anchored {
            self.ground_origin_lat_lon
        } else {
            self.world_map.center_lat_lon
        };
        let (lbl, s_ll, e_ll) = if let Some(len) = length_m {
            crate::core::gis::compute_parcel_profile_transect(origin, None, len)
        } else {
            crate::core::gis::compute_parcel_profile_transect(
                origin,
                self.active_site_parcel.as_ref(),
                240.0,
            )
        };
        let prof = crate::core::gis::sample_terrain_elevation_profile(
            &lbl,
            s_ll,
            e_ll,
            49,
            Some(&self.earth_dem_cache),
            self.active_site_tin.as_ref(),
            self.active_site_parcel.as_ref(),
        );
        self.active_terrain_profile = Some(prof.clone());
        self.terrain_analysis_cache_hash = 0;
        prof
    }

    /// Extracts a local editable `TinSurfaceMesh` from cached live 3D DEM tiles around the active site.
    pub fn extract_site_tin_from_live_dem(&mut self, radius_m: f64) -> Option<(f32, f32)> {
        let origin = if self.ground_origin_anchored {
            self.ground_origin_lat_lon
        } else {
            self.world_map.center_lat_lon
        };
        let tin = self
            .earth_dem_cache
            .extract_local_site_tin(origin.0, origin.1, radius_m.clamp(80.0, 1200.0), 13)?;
        let min_e = tin.min_elevation;
        let max_e = tin.max_elevation;
        self.ground_origin_lat_lon = origin;
        self.ground_origin_anchored = true;
        self.active_site_tin = Some(tin);
        self.show_terrain_contours = true;
        self.terrain_sculpt_undo_stack.clear();
        self.status_message = Some(format!(
            "Extracted live 3D DEM site TIN ({min_e:.1}..{max_e:.1} m MSL)"
        ));
        Some((min_e, max_e))
    }

    /// Returns true when the equipped tool is a 2D CAD drafting/annotation tool (not navigation or Earth terraforming).
    pub fn is_2d_drafting_tool_active(&self) -> bool {
        !matches!(
            self.active_tool,
            UniversalCanvasTool::SelectPan | UniversalCanvasTool::BoxSelect
        ) && !self.active_tool.is_earth_tool()
    }

    /// Gates the 2D CAD drafting grid so exploring Real Earth never shows a floating drawing grid.
    pub fn should_paint_2d_cad_grid(&self) -> bool {
        if !self.show_grid || self.world_map.zoom_level < 15.5 {
            return false;
        }
        if !self.globe_mode {
            return true;
        }
        self.ground_origin_anchored && self.is_2d_drafting_tool_active()
    }

    /// Clears all analytical, hazard, MEP, clash, utilities, and conceptual 3D overlays back to core BIM + Earth.
    pub fn hide_all_engineering_overlays(&mut self) {
        self.district_hazard.seismic_wave_active = false;
        self.district_hazard.pounding_overlay_active = false;
        self.district_hazard.venturi_wind_active = false;
        self.district_hazard.flood_plane_active = false;
        self.subsurface_ssi.xray_subsurface_visible = false;
        self.portfolio_retrofit_config.overlay_visible = false;
        self.ground_motion_replay_config.show_plastic_hinges = false;
        self.ground_motion_replay_config.show_fragility_loss_overlay = false;
        self.evacuation_config.overlay_visible = false;
        self.collab_state.config.risk_heatmap_visible = false;
        self.ifcx_diff_overlay_active = false;
        self.field_qaqc_overlay_visible = false;
        self.eigenflow_overlay_visible = false;
        self.eigen_fusion_overlay_visible = false;
        self.extreme_events_overlay_visible = false;
        self.isolation_overlay_visible = false;
        self.wind_overlay_visible = false;
        self.shear_wall_overlay_visible = false;
        self.connection_overlay_visible = false;
        self.prestress_overlay_visible = false;
        self.composite_overlay_visible = false;
        self.reliability_overlay_visible = false;
        self.foundation_overlay_visible = false;
        self.construction_lca_overlay_visible = false;
        self.zoning_overlay_visible = false;
        self.program_overlay_visible = false;
        self.massing_overlay_visible = false;
        self.solar_overlay_visible = false;
        self.daylight_overlay_visible = false;
        self.mep_overlay_visible = false;
        self.clash_overlay_visible = false;
        self.urban_utilities_overlay_visible = false;
        self.rebar_3d_visible = false;
        self.concrete_xray_mode = false;
        self.force_diagram_mode = crate::core::ForceDiagramKind::Off;
        self.cached_force_diagram_snapshot = None;
        self.show_load_arrows = false;
        self.hovered_force_station = None;
        self.show_story_drift_overlay = false;
        self.cached_story_drift_report = None;
        self.show_3d_datum_overlay = false;
        self.active_datum_story_idx = 0;
        self.selected_bim_elements.clear();
        self.box_select_mode = false;
        self.marquee_start_screen = None;
        self.marquee_current_screen = None;
        self.section_box_hovered_face = SectionBoxFaceHandle::None;
        self.section_box_active_face = SectionBoxFaceHandle::None;
        self.section_box_drag_start_screen = None;
        self.section_box.enabled = false;
        self.measure_3d.active = false;
        self.measure_3d.clear_pending();
    }

    /// Computes or returns the O(1)-cached 3D structural force diagram snapshot (`BMD`/`SFD`/`AFD`
    /// and nodal support reactions) for the active `force_diagram_combo`.
    pub fn ensure_force_diagram_snapshot(
        &mut self,
        bim_project: &BimProject,
    ) -> Option<&crate::core::StructuralForceDiagramSnapshot> {
        let rev = bim_project.content_revision_hash();
        let key = (rev, self.force_diagram_combo);
        if self.cached_force_diagram_key == key && self.cached_force_diagram_snapshot.is_some() {
            return self.cached_force_diagram_snapshot.as_ref();
        }
        let fem_owned;
        let fem_ref = if let Some(ref cached) = self.earth_fem_cache.cached_fem_model {
            if self.earth_fem_cache.bim_revision_hash == rev && !cached.elements.is_empty() {
                cached
            } else {
                fem_owned = bim_project.to_structural_model();
                &fem_owned
            }
        } else {
            fem_owned = bim_project.to_structural_model();
            &fem_owned
        };
        if fem_ref.elements.is_empty() {
            self.cached_force_diagram_snapshot = None;
            return None;
        }
        if let Ok(snap) = crate::core::FemSolver::solve_force_diagrams_for_combination(
            fem_ref,
            self.force_diagram_combo,
        ) {
            self.cached_force_diagram_snapshot = Some(snap);
            self.cached_force_diagram_key = key;
        }
        self.cached_force_diagram_snapshot.as_ref()
    }

    /// Computes or returns the O(1)-cached SNI 1726 / ASCE 7 story drift, torsional irregularity,
    /// soft-story stiffness, and P-Delta audit report for `story_drift_config`.
    pub fn ensure_story_drift_report(
        &mut self,
        bim_project: &BimProject,
    ) -> Option<&crate::core::StoryDriftAuditReport> {
        let rev = bim_project.content_revision_hash();
        let key = (
            rev,
            self.story_drift_config.risk_category,
            self.story_drift_config.cd_factor.to_bits(),
            self.story_drift_config.load_combo,
        );
        if self.cached_story_drift_key == key && self.cached_story_drift_report.is_some() {
            return self.cached_story_drift_report.as_ref();
        }
        let fem_owned;
        let fem_ref = if let Some(ref cached) = self.earth_fem_cache.cached_fem_model {
            if self.earth_fem_cache.bim_revision_hash == rev && !cached.elements.is_empty() {
                cached
            } else {
                fem_owned = bim_project.to_structural_model();
                &fem_owned
            }
        } else {
            fem_owned = bim_project.to_structural_model();
            &fem_owned
        };
        if fem_ref.elements.is_empty() {
            self.cached_story_drift_report = None;
            return None;
        }
        if let Ok(rep) = crate::core::evaluate_story_drift_and_irregularity(
            fem_ref,
            Some(bim_project),
            self.story_drift_config,
        ) {
            self.cached_story_drift_report = Some(rep);
            self.cached_story_drift_key = key;
        }
        self.cached_story_drift_report.as_ref()
    }

    /// Computes or returns the O(1)-cached SNI 2847 / ACI 318 3D slab deflection,
    /// crack-width, and two-way punching-shear (`b0`) audit report for `slab_audit_config`.
    pub fn ensure_slab_audit_report(
        &mut self,
        bim_project: &BimProject,
    ) -> Option<&crate::core::SlabAuditReport> {
        let rev = bim_project.content_revision_hash();
        let key = (
            rev,
            self.slab_audit_config.metric,
            self.slab_audit_config.fc_mpa.to_bits(),
            self.slab_audit_config.deflection_limit_ratio.to_bits(),
        );
        if self.cached_slab_audit_key == key && self.cached_slab_audit_report.is_some() {
            return self.cached_slab_audit_report.as_ref();
        }
        if bim_project.slabs.is_empty() && bim_project.footings.is_empty() {
            self.cached_slab_audit_report = None;
            return None;
        }
        let rep = crate::core::evaluate_slab_audit(bim_project, self.slab_audit_config);
        self.cached_slab_audit_report = Some(rep);
        self.cached_slab_audit_key = key;
        self.cached_slab_audit_report.as_ref()
    }
    /// Initializes native Pure WebGPU (`wgpu` + WGSL) 3D Vector Earth pipelines from `egui_wgpu::RenderState`.
    pub fn init_webgpu_earth(&mut self, render_state: &egui_wgpu::RenderState) {
        self.webgpu_earth.init_wgpu(render_state);
    }
    /// Computes crisp directional sun-lighting depth shading for 3D extruded Earth faces
    /// against an SE solar azimuth `(0.707, -0.707)`.
    pub fn directional_face_shade(base: Color32, p0: Pos2, p1: Pos2, is_top_cap: bool) -> Color32 {
        if is_top_cap {
            return base.gamma_multiply(0.82);
        }
        let dx = p1.x - p0.x;
        let dy = p1.y - p0.y;
        let len = dx.hypot(dy);
        if len < 1e-3 {
            return base.gamma_multiply(0.46);
        }
        let nx = dy / len;
        let ny = -dx / len;
        let sun_dot = nx * 0.707 + ny * -0.707;
        let factor = if sun_dot > 0.25 {
            0.64
        } else if sun_dot < -0.25 {
            0.30
        } else {
            0.46
        };
        base.gamma_multiply(factor)
    }

    /// Computes coupled geotechnical, seismic, wind, flood, and site logistics telemetry
    /// from the currently anchored Earth coordinate (or viewport focus), prioritizing real
    /// graded-pad / active TIN / live DEM elevation over baseline planetary relief.
    pub fn active_site_coupling(&self) -> SiteEnvironmentalCoupling {
        let (lat, lon) = if self.ground_origin_anchored {
            self.ground_origin_lat_lon
        } else {
            self.world_map.center_lat_lon
        };
        let real_elev_m = self
            .active_site_parcel
            .as_ref()
            .and_then(|p| p.grading_report.as_ref())
            .map(|g| g.pad_elevation_m)
            .or_else(|| {
                self.active_site_tin
                    .as_ref()
                    .filter(|t| !t.points.is_empty())
                    .map(|t| t.sample_elevation_and_slope(0.0, 0.0).0)
            })
            .or_else(|| {
                self.earth_dem_cache
                    .sample_elevation_m(lat, lon, crate::core::gis::DEM_MAX_ZOOM)
            });
        let site_name = self.active_site_parcel.as_ref().map(|p| p.name.as_str());
        crate::core::compute_site_environmental_coupling_with_elevation(
            lat,
            lon,
            real_elev_m,
            site_name,
            &self.earth_world,
        )
    }

    /// Runs the 1-click end-to-end Site → Frame → Solve → Code Audit → Calculation Trace pipeline.
    pub fn run_end_to_end_audit(
        &mut self,
        bim_project: &BimProject,
    ) -> crate::core::EndToEndStructuralAuditReport {
        let site = self.active_site_coupling();
        let report = crate::core::run_end_to_end_structural_audit(
            bim_project,
            &site,
            self.ground_origin_anchored,
            Some(&self.subsurface_ssi),
            &self.design_overrides,
        );
        self.status_message = Some(report.summary_verdict.clone());
        self.last_e2e_audit = Some(report.clone());
        report
    }

    /// Builds a pure-vector `DedSiteContext` from the anchored site, parcel, GSB setback,
    /// SNI 1726 spectrum, live nearby OSM building footprints, and latest audit verdict.
    pub fn build_ded_site_context(&self) -> Option<crate::core::DedSiteContext> {
        if !self.ground_origin_anchored && self.active_site_parcel.is_none() {
            return None;
        }
        let coupling = self.active_site_coupling();
        let spec = self.active_sni1726_spectrum();
        let origin = (coupling.lat_deg, coupling.lon_deg);

        let (parcel_enu_m, buildable_enu_m, parcel_area_m2) =
            if let Some(ref parcel) = self.active_site_parcel {
                let build_enu: Vec<[f64; 2]> = parcel
                    .buildable_polygon_lat_lon
                    .iter()
                    .map(|&(la, lo)| {
                        let mm = SlippyMapState::lat_lon_to_world_mm(parcel.anchor_lat_lon, la, lo);
                        [mm[0] * 0.001, mm[1] * 0.001]
                    })
                    .collect();
                (parcel.local_enu_m.clone(), build_enu, parcel.area_m2)
            } else {
                (Vec::new(), Vec::new(), 0.0)
            };

        let (osm_bldgs, _, _) = self.earth_osm_cache.collect_visible_features(origin, 80.0);
        let neighbor_footprints = osm_bldgs
            .into_iter()
            .take(24)
            .map(|b| {
                let poly: Vec<[f64; 2]> = b
                    .footprint_lat_lon
                    .iter()
                    .map(|&(la, lo)| {
                        let mm = SlippyMapState::lat_lon_to_world_mm(origin, la, lo);
                        [mm[0] * 0.001, mm[1] * 0.001]
                    })
                    .collect();
                crate::core::DedNeighborFootprint {
                    name: b.name.clone(),
                    polygon_enu_m: poly,
                    height_m: b.height_m,
                }
            })
            .collect();

        Some(crate::core::DedSiteContext {
            site_label: coupling.site_label,
            origin_lat_lon: origin,
            pad_elevation_m: coupling.elevation_m,
            true_north_deg: 0.0,
            parcel_enu_m,
            buildable_enu_m,
            parcel_area_m2,
            neighbor_footprints,
            sds_g: spec.sds_g,
            sd1_g: spec.sd1_g,
            sdc: spec.sdc,
            site_class: spec.site_class_code,
            audit_verdict: self
                .last_e2e_audit
                .as_ref()
                .map(|r| r.summary_verdict.clone()),
        })
    }

    /// Evaluates SNI 1726:2019 Tables 6 & 7 site-amplified seismic spectrum for the active site.
    pub fn active_sni1726_spectrum(&self) -> crate::core::Sni1726SiteSpectrum {
        crate::core::evaluate_sni1726_site_spectrum(&self.active_site_coupling())
    }

    /// Generates `active_site_tin` on demand using pure-Rust procedural `site_tin_preset`
    /// when no OpenBIM IFC `IfcSite` or local XYZ survey TIN has been loaded yet.
    pub fn ensure_site_tin_generated(&mut self) {
        if self.active_site_tin.is_none() {
            let (extent_m, grid_n) = if self.site_tin_preset.has_coastal_water() {
                (680.0_f32, 46usize)
            } else {
                (400.0_f32, 28usize)
            };
            self.active_site_tin = Some(crate::core::gis::TinSurfaceMesh::generate_from_dem_preset(
                self.site_tin_preset,
                extent_m,
                extent_m,
                grid_n,
                grid_n,
                1.0,
            ));
            self.site_tin_from_ifc = false;
        }
    }

    /// Applies a streamed or offline-synthesized Real-World Earth bundle (DEM TIN terrain,
    /// OSM existing buildings as promotable `IfcxSpatialZone`s, and `IfcRoad` network) to the canvas.
    pub fn apply_real_world_site_bundle(&mut self, bundle: crate::core::gis::RealWorldSiteBundle) {
        self.ground_origin_lat_lon = (bundle.origin_lat, bundle.origin_lon);
        self.world_map.set_center(bundle.origin_lat, bundle.origin_lon);
        self.world_map.zoom_level = 16.5;
        self.world_map.show_elevation_contours = true;
        self.globe_mode = true;
        self.earth_world.camera.tilt_deg = 45.0;
        self.show_terrain_contours = true;
        self.realistic_landscape_enabled = true;
        self.show_water_surface = bundle.min_elev_m <= 4.0;
        self.site_tin_from_ifc = false;
        self.active_site_tin = Some(bundle.tin);
        self.urban_vectors.replace_features(bundle.urban_features);

        let max_id = bundle
            .city_roads
            .iter()
            .map(|r| r.id)
            .chain(bundle.city_zones.iter().map(|z| z.id))
            .max()
            .unwrap_or(0);
        self.city_scene.roads = bundle.city_roads;
        self.city_scene.zones = bundle.city_zones;
        self.city_scene.promoted_zone_id = None;
        self.city_scene.next_id = max_id + 1;

        let pitched_cnt = bundle
            .building_semantics
            .iter()
            .filter(|s| s.roof_slope_deg > 1.0)
            .count();
        let summary = format!(
            "{} ({:.4}, {:.4}) | DEM {:.1}..{:.1} m (relief {:.1} m) | {} buildings ({} pitched), {} roads | {} [{}]",
            bundle.place_label,
            bundle.origin_lat,
            bundle.origin_lon,
            bundle.min_elev_m,
            bundle.max_elev_m,
            bundle.relief_m,
            bundle.building_count,
            pitched_cnt,
            bundle.road_count,
            bundle.site_hazard_profile.advisory_summary,
            bundle.source_label,
        );
        self.last_real_world_semantics = bundle.building_semantics;
        self.last_real_world_hazard = Some(bundle.site_hazard_profile);
        self.last_real_world_bundle_meta = Some((
            bundle.origin_lat,
            bundle.origin_lon,
            bundle.place_label,
            bundle.building_count,
            bundle.road_count,
            bundle.min_elev_m,
            bundle.max_elev_m,
        ));
        self.last_real_world_site_summary = Some(summary.clone());
        self.status_message = Some(summary);
    }

    /// Switches to a realistic landscape morphology preset (mountains, valleys, and coastal sea),
    /// enabling procedural biome shading and coastal ocean surface waves cleanly in one click.
    pub fn apply_landscape_preset(&mut self, preset: crate::core::gis::DemTerrainPreset) {
        self.site_tin_preset = preset;
        self.show_terrain_contours = true;
        self.realistic_landscape_enabled = true;
        self.show_water_surface = preset.has_coastal_water();
        self.terrain_sculpt_undo_stack.clear();
        self.terrain_sculpt.total_cut_m3 = 0.0;
        self.terrain_sculpt.total_fill_m3 = 0.0;
        self.terrain_sculpt.stroke_count = 0;
        self.active_site_tin = None;
        self.ensure_site_tin_generated();
    }

    /// Equips or clears an interactive 3D terrain sculpting brush (`IfcSite` Live Terraform).
    pub fn set_terrain_sculpt_brush(
        &mut self,
        brush: Option<crate::core::gis::TerrainSculptBrush>,
    ) {
        self.terrain_sculpt.active_brush = brush;
        if let Some(b) = brush {
            self.globe_mode = true;
            self.show_terrain_contours = true;
            self.realistic_landscape_enabled = true;
            self.ensure_site_tin_generated();
            if b == crate::core::gis::TerrainSculptBrush::CarveWater {
                self.show_water_surface = true;
            }
            self.status_message = Some(format!(
                "Terraform Brush: {} (R={:.0}m • Left-drag sculpts terrain, Right-drag orbits)",
                b.label(),
                self.terrain_sculpt.brush_radius_m
            ));
        } else {
            self.terrain_sculpt_hover_enu = None;
        }
    }

    /// Reverts the most recent terrain sculpt stroke using stored elevation snapshots.
    pub fn undo_terrain_sculpt(&mut self) -> bool {
        let Some(prev) = self.terrain_sculpt_undo_stack.pop() else {
            self.status_message = Some("No terrain sculpt steps left to undo".to_string());
            return false;
        };
        if let Some(ref mut tin) = self.active_site_tin {
            if tin.restore_elevations_snapshot(&prev) {
                self.status_message = Some(format!(
                    "Reverted terrain sculpt stroke (TIN rev {}, {} undo steps remaining)",
                    tin.revision,
                    self.terrain_sculpt_undo_stack.len()
                ));
                return true;
            }
        }
        false
    }

    /// Exports non-destructive `IfcSite` sculpted topography + cut/fill quantities into an `.ifcx` file.
    pub fn export_site_terraform_ifcx(&mut self, bim_project: &BimProject) -> Result<String, String> {
        self.ensure_site_tin_generated();
        let tin = self
            .active_site_tin
            .as_ref()
            .ok_or_else(|| "No active IfcSite TIN mesh".to_string())?;
        let overlay = tin.export_ifcx_site_terraform_overlay(
            self.sea_level_m,
            self.terrain_sculpt.total_cut_m3,
            self.terrain_sculpt.total_fill_m3,
            self.terrain_sculpt.stroke_count,
        );
        let base = crate::core::ifcx::IfcxDocument::from_bim_project(
            bim_project,
            Some((self.ground_origin_lat_lon.0, self.ground_origin_lat_lon.1, 0.0)),
            0.0,
            None,
            None,
            None,
        );
        let composed =
            crate::core::ifcx::IfcxStage::compose_with_site_terraform_overlay(&base, &overlay);
        let json = serde_json::to_string_pretty(&composed).map_err(|e| e.to_string())?;
        let dest = DiskExporter::write_export_file("EigenGraph_Site_Terraform.ifcx", &json)?;
        self.status_message = Some(format!(
            "Exported IfcSite Terraform IFCX (Cut {:.0} m³ / Fill {:.0} m³, rev {}) -> {dest}",
            overlay.total_cut_m3, overlay.total_fill_m3, overlay.revision
        ));
        Ok(dest)
    }

    fn paint_terrain_sculpt_brush_ring(
        &self,
        painter: &egui::Painter,
        xform: &crate::core::gis::GlobeScreenTransform,
    ) {
        let Some(brush) = self.terrain_sculpt.active_brush else {
            return;
        };
        let Some([cx_m, cy_m]) = self.terrain_sculpt_hover_enu else {
            return;
        };
        let (center_z, ref_z) = if let Some(ref tin) = self.active_site_tin {
            (
                tin.sample_elevation_and_slope(cx_m, cy_m).0,
                tin.sample_elevation_and_slope(0.0, 0.0).0,
            )
        } else {
            (0.0, 0.0)
        };
        let accent = match brush {
            crate::core::gis::TerrainSculptBrush::Raise => Color32::from_rgb(245, 165, 62),
            crate::core::gis::TerrainSculptBrush::Lower => Color32::from_rgb(235, 92, 82),
            crate::core::gis::TerrainSculptBrush::Flatten => Color32::from_rgb(92, 206, 134),
            crate::core::gis::TerrainSculptBrush::Smooth => Color32::from_rgb(172, 136, 245),
            crate::core::gis::TerrainSculptBrush::CarveWater => Color32::from_rgb(56, 198, 245),
        };
        for (rad_scale, alpha) in [(1.0_f32, 220_u8), (0.50, 120)] {
            let rad = self.terrain_sculpt.brush_radius_m.clamp(8.0, 240.0) * rad_scale;
            let mut pts = Vec::with_capacity(33);
            for i in 0..=32 {
                let ang = (i as f32 / 32.0) * std::f32::consts::TAU;
                let px = cx_m + rad * ang.cos();
                let py = cy_m + rad * ang.sin();
                let pz = if let Some(ref tin) = self.active_site_tin {
                    tin.sample_elevation_and_slope(px, py).0 - ref_z + 0.35
                } else {
                    0.35
                };
                let ll = crate::core::gis::SlippyMapState::world_mm_to_lat_lon(
                    self.ground_origin_lat_lon,
                    [px as f64 * 1000.0, py as f64 * 1000.0],
                );
                if let Some((sp, _, true)) = xform.project_lat_lon_elev(ll.0, ll.1, pz as f64) {
                    pts.push(sp);
                }
            }
            if pts.len() >= 3 {
                painter.add(egui::Shape::line(
                    pts,
                    Stroke::new(if rad_scale > 0.7 { 2.2 } else { 1.3 }, accent.gamma_multiply(alpha as f32 / 255.0)),
                ));
            }
        }
        let center_ll = crate::core::gis::SlippyMapState::world_mm_to_lat_lon(
            self.ground_origin_lat_lon,
            [cx_m as f64 * 1000.0, cy_m as f64 * 1000.0],
        );
        if let Some((cp, _, true)) =
            xform.project_lat_lon_elev(center_ll.0, center_ll.1, (center_z - ref_z + 0.5) as f64)
        {
            painter.circle_filled(cp, 3.5, accent);
            let tag = format!(
                "{} • R={:.0}m • Z={:+.1}m",
                brush.short_label(),
                self.terrain_sculpt.brush_radius_m,
                center_z
            );
            painter.text(
                cp + egui::vec2(10.0, -14.0),
                egui::Align2::LEFT_BOTTOM,
                tag,
                egui::FontId::proportional(11.0),
                Color32::WHITE,
            );
        }
    }

    /// Toggles the 3D WebGPU Section Box, auto-fitting bounds to `project` when activated.
    pub fn toggle_section_box(&mut self, project: &BimProject) -> bool {
        if self.section_box.enabled && !self.section_box.level_cut_mode {
            self.section_box.enabled = false;
            self.status_message = Some("3D Section Box disabled".to_string());
        } else {
            self.section_box.fit_to_bim_project(project, 2.5);
            self.section_box.enabled = true;
            self.section_box.level_cut_mode = false;
            self.status_message = Some(
                "3D Section Box enabled — adjust X/Y/Z bounds in the Ribbon bar".to_string(),
            );
        }
        self.section_box.enabled
    }

    /// Toggles the horizontal Active Level Cut Plane at `story_idx` above the story datum.
    pub fn toggle_level_cut(&mut self, project: &BimProject, story_idx: usize) -> bool {
        if self.section_box.enabled && self.section_box.level_cut_mode {
            self.section_box.enabled = false;
            self.section_box.level_cut_mode = false;
            self.status_message = Some("Active Level Cut Plane disabled".to_string());
        } else {
            self.section_box.apply_level_cut(project, story_idx);
            self.status_message = Some(format!(
                "Active Level Cut Plane -> Z <= {:+.2} m",
                self.section_box.max_enu_m[2]
            ));
        }
        self.section_box.enabled
    }

    /// Projects and draws the 3D Section Box wireframe cage & top cut perimeter over Earth 3D.
    pub fn paint_section_box_wireframe_overlay(
        &self,
        painter: &egui::Painter,
        xform: &crate::core::gis::GlobeScreenTransform,
    ) {
        if !self.section_box.enabled || !self.section_box.show_wireframe {
            return;
        }
        let (bmin, bmax) = self.section_box.normalized_bounds();
        let corners_enu = [
            [bmin[0], bmin[1], bmin[2]],
            [bmax[0], bmin[1], bmin[2]],
            [bmax[0], bmax[1], bmin[2]],
            [bmin[0], bmax[1], bmin[2]],
            [bmin[0], bmin[1], bmax[2]],
            [bmax[0], bmin[1], bmax[2]],
            [bmax[0], bmax[1], bmax[2]],
            [bmin[0], bmax[1], bmax[2]],
        ];
        let mut projected: [Option<Pos2>; 8] = [None; 8];
        for (i, c) in corners_enu.iter().enumerate() {
            let ll = crate::core::gis::SlippyMapState::world_mm_to_lat_lon(
                self.ground_origin_lat_lon,
                [c[0] as f64 * 1000.0, c[1] as f64 * 1000.0],
            );
            if let Some((sp, _, true)) = xform.project_lat_lon_elev(ll.0, ll.1, c[2] as f64) {
                projected[i] = Some(sp);
            }
        }
        let wire_col = Color32::from_rgba_unmultiplied(56, 224, 245, 185);
        let cut_col = Color32::from_rgba_unmultiplied(96, 242, 255, 235);
        let base_and_vert_edges = [
            (0, 1),
            (1, 2),
            (2, 3),
            (3, 0),
            (0, 4),
            (1, 5),
            (2, 6),
            (3, 7),
        ];
        for (a, b) in base_and_vert_edges {
            if let (Some(pa), Some(pb)) = (projected[a], projected[b]) {
                painter.line_segment([pa, pb], Stroke::new(1.3, wire_col));
            }
        }
        for (a, b) in [(4, 5), (5, 6), (6, 7), (7, 4)] {
            if let (Some(pa), Some(pb)) = (projected[a], projected[b]) {
                painter.line_segment([pa, pb], Stroke::new(2.0, cut_col));
            }
        }
        if let Some(anchor) = projected.iter().skip(4).flatten().min_by(|a, b| a.y.total_cmp(&b.y)) {
            let badge = if self.section_box.level_cut_mode {
                format!("Level Cut Z: {:+.1}m", bmax[2])
            } else {
                format!(
                    "Section Box: {:.0}×{:.0}×{:.0} m",
                    bmax[0] - bmin[0],
                    bmax[1] - bmin[1],
                    bmax[2] - bmin[2]
                )
            };
            let bg = Color32::from_rgba_unmultiplied(11, 20, 39, 205);
            let galley = painter.layout_no_wrap(badge, egui::FontId::proportional(10.0), cut_col);
            let rect = Rect::from_min_size(
                *anchor + egui::vec2(8.0, -22.0),
                galley.size() + egui::vec2(12.0, 6.0),
            );
            painter.rect(
                rect,
                CornerRadius::same(5),
                bg,
                Stroke::new(0.9, cut_col.gamma_multiply(0.7)),
                egui::StrokeKind::Inside,
            );
            painter.galley(rect.min + egui::vec2(6.0, 3.0), galley, cut_col);
        }
    }

    /// Returns the screen-space [`GlobeScreenTransform`] for `rect`, reusing `last_globe_xform` if identical.
    pub fn globe_screen_transform_for_rect(&self, rect: Rect) -> GlobeScreenTransform {
        self.last_globe_xform
            .as_ref()
            .filter(|x| x.rect == rect)
            .cloned()
            .unwrap_or_else(|| {
                GlobeScreenTransform::from_view(
                    rect,
                    self.world_map.center_lat_lon.0,
                    self.world_map.center_lat_lon.1,
                    self.world_map.zoom_level,
                    &self.earth_world.camera,
                )
            })
    }

    /// Resolves local BIM anchor `([x_mm, y_mm], elev_m, label)` for 3D selection badges & XYZ gizmos.
    pub fn selected_bim_anchor_mm_and_z_m(
        &self,
        bim_project: &BimProject,
        kind: crate::core::BimElementKind,
        id: usize,
    ) -> Option<([f64; 2], f64, String)> {
        match kind {
            crate::core::BimElementKind::Column => bim_project
                .columns
                .iter()
                .find(|c| c.id == id)
                .map(|c| {
                    let z_m = bim_project.level_elevation(c.top_level_id) * 0.001;
                    (
                        [c.pos.0, c.pos.1],
                        z_m,
                        format!("{} {:.0}×{:.0} mm", c.name, c.width_mm, c.depth_mm),
                    )
                }),
            crate::core::BimElementKind::Run => bim_project
                .runs
                .iter()
                .find(|r| r.id == id)
                .map(|r| {
                    let mid = [0.5 * (r.start.0 + r.end.0), 0.5 * (r.start.1 + r.end.1)];
                    let z_m = bim_project.level_elevation(r.level_id) * 0.001;
                    let span_m = ((r.end.0 - r.start.0).hypot(r.end.1 - r.start.1)) * 0.001;
                    (
                        mid,
                        z_m,
                        format!(
                            "{} {:.0}×{:.0} ({:.1}m)",
                            r.name, r.width_mm, r.depth_mm, span_m
                        ),
                    )
                }),
            crate::core::BimElementKind::Wall => bim_project
                .walls
                .iter()
                .find(|w| w.id == id)
                .map(|w| {
                    let mid = [0.5 * (w.start.0 + w.end.0), 0.5 * (w.start.1 + w.end.1)];
                    let z_m = w
                        .top_level_id
                        .map(|tid| bim_project.level_elevation(tid))
                        .unwrap_or_else(|| {
                            bim_project.level_elevation(w.base_level_id) + w.unconnected_height_mm
                        })
                        * 0.001;
                    let len_m = ((w.end.0 - w.start.0).hypot(w.end.1 - w.start.1)) * 0.001;
                    (
                        mid,
                        z_m,
                        format!("{} t={:.0}mm ({:.1}m)", w.name, w.thickness_mm, len_m),
                    )
                }),
            crate::core::BimElementKind::Slab => bim_project
                .slabs
                .iter()
                .find(|s| s.id == id)
                .map(|s| {
                    let n = s.boundary.len().max(1) as f64;
                    let centroid = s
                        .boundary
                        .iter()
                        .fold((0.0, 0.0), |acc, p| (acc.0 + p.0, acc.1 + p.1));
                    let z_m = bim_project.level_elevation(s.level_id) * 0.001;
                    (
                        [centroid.0 / n, centroid.1 / n],
                        z_m,
                        format!("{} t={:.0}mm", s.name, s.thickness_mm),
                    )
                }),
            crate::core::BimElementKind::Footing => bim_project
                .footings
                .iter()
                .find(|f| f.id == id)
                .map(|f| {
                    let z_m = bim_project.level_elevation(f.level_id) * 0.001;
                    (
                        [f.pos.0, f.pos.1],
                        z_m,
                        format!(
                            "{} {:.0}×{:.0}×{:.0} mm",
                            f.name, f.width_mm, f.length_mm, f.thickness_mm
                        ),
                    )
                }),
        }
    }

    fn point_to_segment_dist_px(p: Pos2, a: Pos2, b: Pos2) -> f32 {
        let ab = b - a;
        let len2 = ab.length_sq();
        if len2 <= 1e-4 {
            return p.distance(a);
        }
        let t = ((p - a).dot(ab) / len2).clamp(0.0, 1.0);
        p.distance(a + ab * t)
    }

    /// Hit-tests the active element's 3D XYZ gizmo handles (`PlaneXY`, `AxisX`, `AxisY`, `AxisZ`).
    pub fn hit_test_3d_gizmo_axis(
        &self,
        screen_pos: Pos2,
        rect: Rect,
        bim_project: &BimProject,
    ) -> crate::views::webgpu_earth::GizmoAxis {
        use crate::views::webgpu_earth::GizmoAxis;
        if !self.gizmo_enabled || !self.globe_mode {
            return GizmoAxis::None;
        }
        let Some((kind, id)) = self.highlighted_bim_element else {
            return GizmoAxis::None;
        };
        if !self.visibility_graphics.bim.is_bim_kind_visible(kind)
            || self.visibility_graphics.bim.is_bim_kind_locked(kind)
        {
            return GizmoAxis::None;
        }
        let Some(([ax_mm, ay_mm], az_m, _)) =
            self.selected_bim_anchor_mm_and_z_m(bim_project, kind, id)
        else {
            return GizmoAxis::None;
        };
        let lift_scale = if self.world_map.zoom_level < 14.5 {
            8.0
        } else {
            1.0
        };
        let xf = self.globe_screen_transform_for_rect(rect);
        let Some(p0) = self.project_active_bim_mm(&xf, ax_mm, ay_mm, az_m, lift_scale) else {
            return GizmoAxis::None;
        };
        if p0.distance(screen_pos) <= 12.0 {
            return GizmoAxis::PlaneXY;
        }

        let candidates = [
            (
                GizmoAxis::AxisX,
                self.project_active_bim_mm(&xf, ax_mm + 1650.0, ay_mm, az_m, lift_scale),
            ),
            (
                GizmoAxis::AxisY,
                self.project_active_bim_mm(&xf, ax_mm, ay_mm + 1650.0, az_m, lift_scale),
            ),
            (
                GizmoAxis::AxisZ,
                self.project_active_bim_mm(&xf, ax_mm, ay_mm, az_m + 1.65, lift_scale),
            ),
        ];
        let mut best_axis = GizmoAxis::None;
        let mut best_dist = 14.0_f32;
        for (ax, tip_opt) in candidates {
            if let Some(tip) = tip_opt {
                let d = Self::point_to_segment_dist_px(screen_pos, p0, tip);
                if d <= best_dist {
                    best_dist = d;
                    best_axis = ax;
                }
            }
        }
        if best_axis == GizmoAxis::None {
            let ring_r_mm = 1250.0_f64;
            let segs = 24usize;
            for i in 0..segs {
                let a0 = (i as f64) * std::f64::consts::TAU / (segs as f64);
                let a1 = ((i + 1) as f64) * std::f64::consts::TAU / (segs as f64);
                let pa = self.project_active_bim_mm(
                    &xf,
                    ax_mm + ring_r_mm * a0.cos(),
                    ay_mm + ring_r_mm * a0.sin(),
                    az_m,
                    lift_scale,
                );
                let pb = self.project_active_bim_mm(
                    &xf,
                    ax_mm + ring_r_mm * a1.cos(),
                    ay_mm + ring_r_mm * a1.sin(),
                    az_m,
                    lift_scale,
                );
                if let (Some(sa), Some(sb)) = (pa, pb) {
                    if Self::point_to_segment_dist_px(screen_pos, sa, sb) <= 12.0 {
                        return GizmoAxis::RotZ;
                    }
                }
            }
        }
        best_axis
    }

    /// Computes snapped Z-axis rotation angle in degrees from screen drag around the active element pivot.
    pub fn compute_gizmo_rotate_angle_deg(
        &self,
        start_pos: Pos2,
        cur_pos: Pos2,
        rect: Rect,
        bim_project: &BimProject,
        fine_snap: bool,
    ) -> f64 {
        let Some((kind, id)) = self.highlighted_bim_element else {
            return 0.0;
        };
        let Some(([ax_mm, ay_mm], az_m, _)) =
            self.selected_bim_anchor_mm_and_z_m(bim_project, kind, id)
        else {
            return 0.0;
        };
        let lift_scale = if self.world_map.zoom_level < 14.5 {
            8.0
        } else {
            1.0
        };
        let xf = self.globe_screen_transform_for_rect(rect);
        let Some(p0) = self.project_active_bim_mm(&xf, ax_mm, ay_mm, az_m, lift_scale) else {
            return 0.0;
        };
        let a0 = (start_pos.y - p0.y).atan2(start_pos.x - p0.x) as f64;
        let a1 = (cur_pos.y - p0.y).atan2(cur_pos.x - p0.x) as f64;
        let mut delta = (a1 - a0).to_degrees();
        while delta > 180.0 {
            delta -= 360.0;
        }
        while delta < -180.0 {
            delta += 360.0;
        }
        // Invert screen-space Y-down angle so dragging CCW produces positive rotation in BIM plan
        let deg_raw = -delta;
        let step = if fine_snap { 5.0 } else { 15.0 };
        (deg_raw / step).round() * step
    }

    /// Converts screen-space pointer drag delta into snapped local BIM millimeter delta `[dx, dy, dz]`.
    pub fn compute_gizmo_drag_delta_mm(
        &self,
        axis: crate::views::webgpu_earth::GizmoAxis,
        drag_px: Vec2,
        rect: Rect,
        bim_project: &BimProject,
    ) -> [f64; 3] {
        use crate::views::webgpu_earth::GizmoAxis;
        let Some((kind, id)) = self.highlighted_bim_element else {
            return [0.0; 3];
        };
        let Some(([ax_mm, ay_mm], az_m, _)) =
            self.selected_bim_anchor_mm_and_z_m(bim_project, kind, id)
        else {
            return [0.0; 3];
        };
        let lift_scale = if self.world_map.zoom_level < 14.5 {
            8.0
        } else {
            1.0
        };
        let xf = self.globe_screen_transform_for_rect(rect);
        let Some(p0) = self.project_active_bim_mm(&xf, ax_mm, ay_mm, az_m, lift_scale) else {
            return [0.0; 3];
        };

        let step = if self.snap_to_grid {
            self.gizmo_snap_step_mm.clamp(50.0, 2000.0)
        } else {
            50.0
        };
        let snap_mm = |val_mm: f64| -> f64 { (val_mm / step).round() * step };

        let vx = self
            .project_active_bim_mm(&xf, ax_mm + 1000.0, ay_mm, az_m, lift_scale)
            .map(|p| p - p0)
            .unwrap_or(Vec2::new(24.0, 0.0));
        let vy = self
            .project_active_bim_mm(&xf, ax_mm, ay_mm + 1000.0, az_m, lift_scale)
            .map(|p| p - p0)
            .unwrap_or(Vec2::new(0.0, -24.0));
        let vz = self
            .project_active_bim_mm(&xf, ax_mm, ay_mm, az_m + 1.0, lift_scale)
            .map(|p| p - p0)
            .unwrap_or(Vec2::new(0.0, -28.0));

        match axis {
            GizmoAxis::None => [0.0; 3],
            GizmoAxis::AxisX => {
                let t_m = drag_px.dot(vx) as f64 / vx.length_sq().max(16.0) as f64;
                [snap_mm(t_m * 1000.0), 0.0, 0.0]
            }
            GizmoAxis::AxisY => {
                let t_m = drag_px.dot(vy) as f64 / vy.length_sq().max(16.0) as f64;
                [0.0, snap_mm(t_m * 1000.0), 0.0]
            }
            GizmoAxis::AxisZ => {
                let t_m = drag_px.dot(vz) as f64 / vz.length_sq().max(16.0) as f64;
                [0.0, 0.0, snap_mm(t_m * 1000.0)]
            }
            GizmoAxis::PlaneXY => {
                let det = vx.x * vy.y - vy.x * vx.y;
                if det.abs() > 1e-2 {
                    let tx = (drag_px.x * vy.y - vy.x * drag_px.y) as f64 / det as f64;
                    let ty = (vx.x * drag_px.y - drag_px.x * vx.y) as f64 / det as f64;
                    [snap_mm(tx * 1000.0), snap_mm(ty * 1000.0), 0.0]
                } else {
                    let tx = drag_px.dot(vx) as f64 / vx.length_sq().max(16.0) as f64;
                    let ty = drag_px.dot(vy) as f64 / vy.length_sq().max(16.0) as f64;
                    [snap_mm(tx * 1000.0), snap_mm(ty * 1000.0), 0.0]
                }
            }
            GizmoAxis::RotZ => [0.0; 3],
        }
    }

    /// Sets a single primary BIM selection (replacing any prior multi-selection).
    pub fn set_single_bim_selection(&mut self, item: Option<(crate::core::BimElementKind, usize)>) {
        self.highlighted_bim_element = item;
        self.last_picked_bim_element = item;
        self.selected_bim_elements.clear();
        if let Some(pair) = item {
            self.selected_bim_elements.push(pair);
        }
    }

    /// Toggles an element in or out of the active multi-selection (`Shift+Click` behavior).
    pub fn toggle_bim_selection(&mut self, item: (crate::core::BimElementKind, usize)) {
        if let Some(pos) = self.selected_bim_elements.iter().position(|&x| x == item) {
            self.selected_bim_elements.remove(pos);
        } else {
            self.selected_bim_elements.push(item);
        }
        let primary = self.selected_bim_elements.last().copied();
        self.highlighted_bim_element = primary;
        self.last_picked_bim_element = primary;
    }

    /// Clears all selected 3D BIM elements.
    pub fn clear_bim_selection(&mut self) {
        self.selected_bim_elements.clear();
        self.highlighted_bim_element = None;
        self.last_picked_bim_element = None;
    }

    /// Returns all currently selected BIM elements (including fallback to `highlighted_bim_element`).
    pub fn active_bim_selection_list(&self) -> Vec<(crate::core::BimElementKind, usize)> {
        if !self.selected_bim_elements.is_empty() {
            self.selected_bim_elements.clone()
        } else {
            self.highlighted_bim_element.into_iter().collect()
        }
    }

    /// Selects all visible BIM elements whose projected 3D/plan anchors lie inside `sel_rect`.
    pub fn select_bim_elements_in_screen_rect(
        &mut self,
        sel_rect: Rect,
        canvas_rect: Rect,
        bim_project: &BimProject,
        additive: bool,
    ) -> usize {
        use crate::core::BimElementKind;

        if !additive {
            self.selected_bim_elements.clear();
        }
        let lift_scale = if self.world_map.zoom_level < 14.5 {
            8.0
        } else {
            1.0
        };
        let isolate = self.earth_bim_author.isolate_active_story;
        let active_lvl_id = self.earth_bim_author.base_level_id.max(1);
        let active_top_id = self.earth_bim_author.top_level_id.max(active_lvl_id);

        let project_pt = |x_mm: f64, y_mm: f64, z_m: f64| -> Option<Pos2> {
            if self.globe_mode && self.ground_origin_anchored {
                self.last_globe_xform
                    .as_ref()
                    .and_then(|xf| self.project_active_bim_mm(xf, x_mm, y_mm, z_m, lift_scale))
            } else {
                Some(self.world_to_screen(canvas_rect, [x_mm, y_mm]))
            }
        };

        let mut picked_in_rect: Vec<(BimElementKind, usize)> = Vec::new();
        let mut push_if_inside = |kind: BimElementKind, id: usize, x_mm: f64, y_mm: f64, z_m: f64| {
            if !self.visibility_graphics.bim.is_bim_kind_visible(kind) {
                return;
            }
            if let Some(sp) = project_pt(x_mm, y_mm, z_m) {
                if sel_rect.contains(sp) && !picked_in_rect.contains(&(kind, id)) {
                    picked_in_rect.push((kind, id));
                }
            }
        };

        for c in &bim_project.columns {
            if isolate && c.base_level_id != active_lvl_id && c.top_level_id != active_lvl_id {
                continue;
            }
            let z_mid = 0.5
                * (bim_project.level_elevation(c.base_level_id)
                    + bim_project.level_elevation(c.top_level_id))
                * 0.001;
            push_if_inside(BimElementKind::Column, c.id, c.pos.0, c.pos.1, z_mid);
        }
        for r in &bim_project.runs {
            if isolate && r.level_id != active_lvl_id && r.level_id != active_top_id {
                continue;
            }
            let z_m = bim_project.level_elevation(r.level_id) * 0.001;
            let mx = 0.5 * (r.start.0 + r.end.0);
            let my = 0.5 * (r.start.1 + r.end.1);
            push_if_inside(BimElementKind::Run, r.id, mx, my, z_m);
        }
        for w in &bim_project.walls {
            if isolate && w.base_level_id != active_lvl_id {
                continue;
            }
            let z0 = bim_project.level_elevation(w.base_level_id) * 0.001;
            let z1 = w
                .top_level_id
                .map(|tid| bim_project.level_elevation(tid) * 0.001)
                .unwrap_or(z0 + w.unconnected_height_mm * 0.001);
            let mx = 0.5 * (w.start.0 + w.end.0);
            let my = 0.5 * (w.start.1 + w.end.1);
            push_if_inside(BimElementKind::Wall, w.id, mx, my, 0.5 * (z0 + z1));
        }
        for f in &bim_project.footings {
            if isolate && active_lvl_id > 1 && f.level_id != active_lvl_id {
                continue;
            }
            let z_m = bim_project.level_elevation(f.level_id) * 0.001;
            push_if_inside(BimElementKind::Footing, f.id, f.pos.0, f.pos.1, z_m);
        }
        for s in &bim_project.slabs {
            if isolate && s.level_id != active_lvl_id && s.level_id != active_top_id {
                continue;
            }
            if !s.boundary.is_empty() {
                let n = s.boundary.len() as f64;
                let cx = s.boundary.iter().map(|p| p.0).sum::<f64>() / n;
                let cy = s.boundary.iter().map(|p| p.1).sum::<f64>() / n;
                let z_m = bim_project.level_elevation(s.level_id) * 0.001;
                push_if_inside(BimElementKind::Slab, s.id, cx, cy, z_m);
            }
        }

        for pair in picked_in_rect {
            if !self.selected_bim_elements.contains(&pair) {
                self.selected_bim_elements.push(pair);
            }
        }

        let primary = self.selected_bim_elements.last().copied();
        self.highlighted_bim_element = primary;
        self.last_picked_bim_element = primary;
        let cnt = self.selected_bim_elements.len();
        if cnt > 0 {
            self.status_message = Some(format!("Box-selected {cnt} BIM elements"));
        }
        cnt
    }

    /// Selects BIM elements programmatically by category filter (`all`, `columns`, `beams`, `walls`, `footings`, `slabs`, `clear`).
    pub fn select_bim_elements_by_filter(
        &mut self,
        filter: &str,
        bim_project: &BimProject,
    ) -> usize {
        use crate::core::BimElementKind;

        let low = filter.trim().to_ascii_lowercase();
        if matches!(low.as_str(), "clear" | "none" | "off") {
            self.clear_bim_selection();
            return 0;
        }
        self.selected_bim_elements.clear();
        let all = matches!(low.as_str(), "all" | "*");
        if all || matches!(low.as_str(), "col" | "cols" | "column" | "columns") {
            for c in &bim_project.columns {
                self.selected_bim_elements.push((BimElementKind::Column, c.id));
            }
        }
        if all || matches!(low.as_str(), "beam" | "beams" | "run" | "runs") {
            for r in &bim_project.runs {
                self.selected_bim_elements.push((BimElementKind::Run, r.id));
            }
        }
        if all || matches!(low.as_str(), "wall" | "walls") {
            for w in &bim_project.walls {
                self.selected_bim_elements.push((BimElementKind::Wall, w.id));
            }
        }
        if all || matches!(low.as_str(), "footing" | "footings") {
            for f in &bim_project.footings {
                self.selected_bim_elements.push((BimElementKind::Footing, f.id));
            }
        }
        if all || matches!(low.as_str(), "slab" | "slabs" | "roof" | "roofs") {
            for s in &bim_project.slabs {
                self.selected_bim_elements.push((BimElementKind::Slab, s.id));
            }
        }
        let primary = self.selected_bim_elements.last().copied();
        self.highlighted_bim_element = primary;
        self.last_picked_bim_element = primary;
        self.selected_bim_elements.len()
    }

    /// Commits any snapped 3D gizmo drag delta into undoable [`BimCommand`] operations.
    pub fn commit_gizmo_drag_to_bim_commands(&mut self, bim_project: &BimProject) -> Option<String> {
        let Some((kind, id)) = self.highlighted_bim_element else {
            return None;
        };
        if self.visibility_graphics.bim.is_bim_kind_locked(kind) {
            return None;
        }
        let targets: Vec<(crate::core::BimElementKind, usize)> = self
            .active_bim_selection_list()
            .into_iter()
            .filter(|&(k, _)| !self.visibility_graphics.bim.is_bim_kind_locked(k))
            .collect();
        if self.gizmo_active_axis == crate::views::webgpu_earth::GizmoAxis::RotZ
            && self.gizmo_drag_angle_deg.abs() >= 1.0
            && !targets.is_empty()
        {
            let n = targets.len();
            let ang = self.gizmo_drag_angle_deg;
            self.pending_earth_bim_commands
                .push(crate::core::BimCommand::RotateElementsBatch {
                    targets,
                    angle_deg: ang,
                    pivot_mm: None,
                });
            let msg = format!("3D Rotate Gizmo rotated {n} element(s) by {ang:+.0}°");
            self.status_message = Some(msg.clone());
            return Some(msg);
        }
        let [dx, dy, dz] = self.gizmo_drag_delta_mm;
        if dx.abs() >= 1.0 || dy.abs() >= 1.0 {
            if targets.len() > 1 {
                let n = targets.len();
                self.pending_earth_bim_commands
                    .push(crate::core::BimCommand::MoveElementsBatch {
                        targets,
                        delta: crate::core::P2(dx, dy),
                    });
                let msg = format!(
                    "3D Gizmo moved {n} selected BIM elements by ({dx:+.0}, {dy:+.0}) mm"
                );
                self.status_message = Some(msg.clone());
                return Some(msg);
            }
            self.pending_earth_bim_commands
                .push(crate::core::BimCommand::MoveElement {
                    element_id: id,
                    delta: crate::core::P2(dx, dy),
                });
            let msg = format!(
                "3D Gizmo moved {:?} #{id} by ({dx:+.0}, {dy:+.0}) mm",
                kind
            );
            self.status_message = Some(msg.clone());
            return Some(msg);
        }
        if dz.abs() >= 50.0 {
            let level_id = match kind {
                crate::core::BimElementKind::Column => bim_project
                    .columns
                    .iter()
                    .find(|c| c.id == id)
                    .map(|c| c.top_level_id),
                crate::core::BimElementKind::Run => bim_project
                    .runs
                    .iter()
                    .find(|r| r.id == id)
                    .map(|r| r.level_id),
                crate::core::BimElementKind::Wall => bim_project
                    .walls
                    .iter()
                    .find(|w| w.id == id)
                    .and_then(|w| w.top_level_id.or(Some(w.base_level_id))),
                crate::core::BimElementKind::Slab => bim_project
                    .slabs
                    .iter()
                    .find(|s| s.id == id)
                    .map(|s| s.level_id),
                crate::core::BimElementKind::Footing => bim_project
                    .footings
                    .iter()
                    .find(|f| f.id == id)
                    .map(|f| f.level_id),
            };
            if let Some(lid) = level_id {
                let cur_elev = bim_project.level_elevation(lid);
                let next_elev = (cur_elev + dz).clamp(0.0, 200_000.0);
                self.pending_earth_bim_commands
                    .push(crate::core::BimCommand::SetLevelElevation {
                        level_id: lid,
                        elevation_mm: next_elev,
                    });
                let msg = format!(
                    "3D Gizmo adjusted Level #{lid} elevation -> {:.0} mm ({dz:+.0} mm)",
                    next_elev
                );
                self.status_message = Some(msg.clone());
                return Some(msg);
            }
        }
        None
    }

    /// Update `v0.8.8.4` (`4/10` -> `v0.8.9`) & `v0.9.1.7` (`7/10` -> `v0.9.2`): Projects and draws
    /// hover indicators, active 3D selected BIM badge, and screen-space XYZ gizmo handles + live snap delta.
    pub fn paint_selected_element_badge_overlay(
        &self,
        painter: &egui::Painter,
        xform: &crate::core::gis::GlobeScreenTransform,
        bim_project: &BimProject,
    ) {
        let lift_scale = if self.world_map.zoom_level < 14.5 {
            8.0
        } else {
            1.0
        };
        let clip_painter = painter.with_clip_rect(xform.rect);

        if let Some((hkind, hid)) = self.hovered_bim_element {
            if self.highlighted_bim_element != Some((hkind, hid))
                && self.visibility_graphics.bim.is_bim_kind_visible(hkind)
            {
                if let Some(([hx, hy], hz_m, hlabel)) =
                    self.selected_bim_anchor_mm_and_z_m(bim_project, hkind, hid)
                {
                    if let Some(hanchor) =
                        self.project_active_bim_mm(xform, hx, hy, hz_m, lift_scale)
                    {
                        if xform.rect.expand(48.0).contains(hanchor) {
                            let hcol = Color32::from_rgb(56, 189, 248);
                            let hbg = Color32::from_rgba_unmultiplied(12, 24, 38, 212);
                            let hgal = painter.layout_no_wrap(
                                format!("Hover: {hlabel}"),
                                egui::FontId::proportional(9.8),
                                hcol,
                            );
                            let hsz = hgal.size() + egui::vec2(12.0, 5.0);
                            let hpos = Pos2::new(
                                (hanchor.x - hsz.x * 0.5).clamp(
                                    xform.rect.left() + 6.0,
                                    (xform.rect.right() - hsz.x - 6.0).max(xform.rect.left() + 6.0),
                                ),
                                (hanchor.y - hsz.y - 10.0).clamp(
                                    xform.rect.top() + 6.0,
                                    (xform.rect.bottom() - hsz.y - 6.0).max(xform.rect.top() + 6.0),
                                ),
                            );
                            let hrect = Rect::from_min_size(hpos, hsz);
                            clip_painter.circle_filled(hanchor, 3.0, hcol);
                            clip_painter.rect(
                                hrect,
                                CornerRadius::same(5),
                                hbg,
                                Stroke::new(1.0, hcol.gamma_multiply(0.75)),
                                egui::StrokeKind::Inside,
                            );
                            clip_painter.galley(hrect.min + egui::vec2(6.0, 2.5), hgal, hcol);
                        }
                    }
                }
            }
        }

        let Some((kind, id)) = self.highlighted_bim_element else {
            return;
        };
        if !self.visibility_graphics.bim.is_bim_kind_visible(kind) {
            return;
        }
        let Some((pos_mm, elev_m, mut badge)) =
            self.selected_bim_anchor_mm_and_z_m(bim_project, kind, id)
        else {
            return;
        };
        let Some(anchor) = self.project_active_bim_mm(xform, pos_mm[0], pos_mm[1], elev_m, lift_scale)
        else {
            return;
        };
        if !xform.rect.expand(48.0).contains(anchor) {
            return;
        }
        let locked = self.visibility_graphics.bim.is_bim_kind_locked(kind);
        if self.selected_bim_elements.len() > 1 {
            badge.push_str(&format!(" • {} Selected", self.selected_bim_elements.len()));
        }
        if locked {
            badge.push_str(" · LOCKED");
        }
        let accent = if locked {
            Color32::from_rgb(245, 158, 11)
        } else {
            Color32::from_rgb(244, 129, 32)
        };
        let bg = Color32::from_rgba_unmultiplied(18, 18, 20, 228);
        let galley = painter.layout_no_wrap(badge, egui::FontId::proportional(10.5), accent);
        let pill_sz = galley.size() + egui::vec2(14.0, 6.0);
        let mut pill_min = anchor + egui::vec2(-pill_sz.x * 0.5, -pill_sz.y - 12.0);
        pill_min.x = pill_min
            .x
            .clamp(xform.rect.left() + 6.0, (xform.rect.right() - pill_sz.x - 6.0).max(xform.rect.left() + 6.0));
        pill_min.y = pill_min
            .y
            .clamp(xform.rect.top() + 6.0, (xform.rect.bottom() - pill_sz.y - 6.0).max(xform.rect.top() + 6.0));
        let pill_rect = Rect::from_min_size(pill_min, pill_sz);
        clip_painter.line_segment(
            [anchor, Pos2::new(pill_rect.center().x, pill_rect.bottom())],
            Stroke::new(1.2, accent.gamma_multiply(0.8)),
        );
        clip_painter.circle_filled(anchor, 3.4, accent);
        clip_painter.rect(
            pill_rect,
            CornerRadius::same(6),
            bg,
            Stroke::new(1.1, accent.gamma_multiply(0.85)),
            egui::StrokeKind::Inside,
        );
        clip_painter.galley(pill_rect.min + egui::vec2(7.0, 3.0), galley, accent);

        if self.gizmo_enabled && self.globe_mode && !locked {
            use crate::views::webgpu_earth::GizmoAxis;
            let active_or_hover = if self.gizmo_active_axis != GizmoAxis::None {
                self.gizmo_active_axis
            } else {
                self.gizmo_hovered_axis
            };
            let axes = [
                (
                    GizmoAxis::AxisX,
                    "X",
                    Color32::from_rgb(239, 68, 68),
                    self.project_active_bim_mm(xform, pos_mm[0] + 1850.0, pos_mm[1], elev_m, lift_scale),
                ),
                (
                    GizmoAxis::AxisY,
                    "Y",
                    Color32::from_rgb(34, 197, 94),
                    self.project_active_bim_mm(xform, pos_mm[0], pos_mm[1] + 1850.0, elev_m, lift_scale),
                ),
                (
                    GizmoAxis::AxisZ,
                    "Z",
                    Color32::from_rgb(59, 130, 246),
                    self.project_active_bim_mm(xform, pos_mm[0], pos_mm[1], elev_m + 1.85, lift_scale),
                ),
                (
                    GizmoAxis::RotZ,
                    "Rot",
                    Color32::from_rgb(244, 129, 32),
                    self.project_active_bim_mm(
                        xform,
                        pos_mm[0] + 1250.0,
                        pos_mm[1] - 320.0,
                        elev_m,
                        lift_scale,
                    ),
                ),
            ];
            for (ax, lbl, col, tip_opt) in axes {
                if let Some(tip) = tip_opt {
                    let is_hot = active_or_hover == ax;
                    let ax_col = if is_hot {
                        Color32::from_rgb(250, 204, 21)
                    } else {
                        col
                    };
                    clip_painter.circle_filled(tip, if is_hot { 9.5 } else { 7.5 }, bg);
                    clip_painter.circle_stroke(tip, if is_hot { 9.5 } else { 7.5 }, Stroke::new(1.3, ax_col));
                    clip_painter.text(
                        tip,
                        egui::Align2::CENTER_CENTER,
                        lbl,
                        egui::FontId::proportional(9.5),
                        ax_col,
                    );
                }
            }

            if active_or_hover != GizmoAxis::None {
                let delta_lbl = if active_or_hover == GizmoAxis::RotZ {
                    format!(
                        "Gizmo Rot Z • Δ{:+.0}° • Snap 15° (Shift: 5°)",
                        self.gizmo_drag_angle_deg
                    )
                } else {
                    let [dx, dy, dz] = self.gizmo_drag_delta_mm;
                    let snap_txt = if self.snap_to_grid {
                        format!("Snap {:.0}mm", self.gizmo_snap_step_mm)
                    } else {
                        "Snap 50mm".to_string()
                    };
                    format!(
                        "Gizmo {} • Δ({:+.0}, {:+.0}, {:+.0}) mm • {}",
                        active_or_hover.label(),
                        dx,
                        dy,
                        dz,
                        snap_txt
                    )
                };
                let dcol = Color32::from_rgb(250, 173, 63);
                let dgal = painter.layout_no_wrap(delta_lbl, egui::FontId::proportional(9.8), dcol);
                let dsz = dgal.size() + egui::vec2(12.0, 5.0);
                let dpos = Pos2::new(
                    (anchor.x - dsz.x * 0.5).clamp(
                        xform.rect.left() + 6.0,
                        (xform.rect.right() - dsz.x - 6.0).max(xform.rect.left() + 6.0),
                    ),
                    (anchor.y + 14.0).clamp(
                        xform.rect.top() + 6.0,
                        (xform.rect.bottom() - dsz.y - 6.0).max(xform.rect.top() + 6.0),
                    ),
                );
                let drect = Rect::from_min_size(dpos, dsz);
                clip_painter.rect(
                    drect,
                    CornerRadius::same(6),
                    bg,
                    Stroke::new(1.0, dcol.gamma_multiply(0.8)),
                    egui::StrokeKind::Inside,
                );
                clip_painter.galley(drect.min + egui::vec2(6.0, 2.5), dgal, dcol);
            }
        }
    }

    /// Projects a local RTC ENU meter point `(east_m, north_m, up_m)` into screen coordinates.
    pub fn project_site_enu_m(
        &self,
        xf: &crate::core::gis::GlobeScreenTransform,
        enu_m: [f32; 3],
    ) -> Option<Pos2> {
        let origin = if self.ground_origin_anchored {
            self.ground_origin_lat_lon
        } else {
            self.world_map.center_lat_lon
        };
        let ll = crate::core::gis::SlippyMapState::world_mm_to_lat_lon(
            origin,
            [enu_m[0] as f64 * 1000.0, enu_m[1] as f64 * 1000.0],
        );
        xf.project_lat_lon_elev(ll.0, ll.1, enu_m[2] as f64)
            .and_then(|(p, _, vis)| if vis { Some(p) } else { None })
    }

    /// Hit-tests the 6 interactive 3D Section-Box face handles (`±X / ±Y / ±Z`).
    pub fn hit_test_section_box_face(
        &self,
        screen_pos: Pos2,
        rect: Rect,
    ) -> SectionBoxFaceHandle {
        if !self.globe_mode || !self.section_box.enabled || !self.section_box.show_wireframe {
            return SectionBoxFaceHandle::None;
        }
        let xf = self.globe_screen_transform_for_rect(rect);
        let mut best_face = SectionBoxFaceHandle::None;
        let mut best_dist = 18.0_f32;
        for &face in SectionBoxFaceHandle::ALL_FACES {
            let Some(center) = self.section_box.face_center_enu(face) else {
                continue;
            };
            let n = face.outward_normal();
            let tip = [
                center[0] + n[0] * 0.72,
                center[1] + n[1] * 0.72,
                center[2] + n[2] * 0.72,
            ];
            let d_center = self
                .project_site_enu_m(&xf, center)
                .map_or(f32::INFINITY, |p| p.distance(screen_pos));
            let d_tip = self
                .project_site_enu_m(&xf, tip)
                .map_or(f32::INFINITY, |p| p.distance(screen_pos));
            let d = d_center.min(d_tip);
            if d <= best_dist {
                best_dist = d;
                best_face = face;
            }
        }
        best_face
    }

    /// Converts a screen-space pointer drag delta into signed meters along a Section-Box face's
    /// outward normal axis (`+` expands max faces / contracts min faces inward? No: outward `+t_m`
    /// along `outward_normal`: for Max faces coordinate changes by `+t_m`, for Min faces by `-t_m`).
    pub fn compute_section_box_face_drag_delta_m(
        &self,
        face: SectionBoxFaceHandle,
        drag_px: Vec2,
        rect: Rect,
    ) -> f32 {
        let Some(center) = self.section_box.face_center_enu(face) else {
            return 0.0;
        };
        let n = face.outward_normal();
        let xf = self.globe_screen_transform_for_rect(rect);
        let Some(p0) = self.project_site_enu_m(&xf, center) else {
            return 0.0;
        };
        let p1 = self
            .project_site_enu_m(
                &xf,
                [center[0] + n[0], center[1] + n[1], center[2] + n[2]],
            )
            .unwrap_or(p0 + Vec2::new(n[0] * 18.0, -n[1] * 18.0 - n[2] * 22.0));
        let v_px = p1 - p0;
        let t_outward_m = drag_px.dot(v_px) / v_px.length_sq().max(16.0);
        if face.is_max() {
            t_outward_m
        } else {
            -t_outward_m
        }
    }

    /// Paints screen-space 3D Section-Box face handle pills (`±X / ±Y / ±Z`) and active drag bounds.
    pub fn paint_section_box_handles_overlay(
        &self,
        painter: &egui::Painter,
        xform: &crate::core::gis::GlobeScreenTransform,
    ) {
        if !self.globe_mode || !self.section_box.enabled || !self.section_box.show_wireframe {
            return;
        }
        let clip_painter = painter.with_clip_rect(xform.rect);
        let bg = Color32::from_rgba_unmultiplied(18, 18, 20, 224);
        let hot_face = if self.section_box_active_face != SectionBoxFaceHandle::None {
            self.section_box_active_face
        } else {
            self.section_box_hovered_face
        };
        let (lo, hi) = self.section_box.normalized_bounds();

        for &face in SectionBoxFaceHandle::ALL_FACES {
            let Some(center) = self.section_box.face_center_enu(face) else {
                continue;
            };
            let n = face.outward_normal();
            let tip = [
                center[0] + n[0] * 1.05,
                center[1] + n[1] * 1.05,
                center[2] + n[2] * 1.05,
            ];
            let Some(sp) = self.project_site_enu_m(xform, tip) else {
                continue;
            };
            if !xform.rect.expand(24.0).contains(sp) {
                continue;
            }
            let is_hot = hot_face == face;
            let col = if face == self.section_box_active_face {
                Color32::from_rgb(250, 204, 21)
            } else if is_hot {
                Color32::from_rgb(244, 129, 32)
            } else {
                match face.axis_index() {
                    Some(0) => Color32::from_rgb(239, 68, 68),
                    Some(1) => Color32::from_rgb(34, 197, 94),
                    _ => Color32::from_rgb(56, 189, 248),
                }
            };
            let r = if is_hot { 10.5 } else { 8.5 };
            clip_painter.circle_filled(sp, r, bg);
            clip_painter.circle_stroke(sp, r, Stroke::new(1.3, col));
            clip_painter.text(
                sp,
                egui::Align2::CENTER_CENTER,
                face.label(),
                egui::FontId::proportional(9.0),
                col,
            );
            if is_hot {
                if let Some(ax) = face.axis_index() {
                    let val_m = if face.is_max() { hi[ax] } else { lo[ax] };
                    let tag = format!("Section {} = {:.2} m", face.label(), val_m);
                    let gal = painter.layout_no_wrap(tag, egui::FontId::proportional(9.6), col);
                    let sz = gal.size() + egui::vec2(12.0, 5.0);
                    let pos = Pos2::new(
                        (sp.x - sz.x * 0.5).clamp(
                            xform.rect.left() + 6.0,
                            (xform.rect.right() - sz.x - 6.0).max(xform.rect.left() + 6.0),
                        ),
                        (sp.y - sz.y - 12.0).clamp(
                            xform.rect.top() + 6.0,
                            (xform.rect.bottom() - sz.y - 6.0).max(xform.rect.top() + 6.0),
                        ),
                    );
                    let brect = Rect::from_min_size(pos, sz);
                    clip_painter.rect(
                        brect,
                        CornerRadius::same(6),
                        bg,
                        Stroke::new(1.0, col.gamma_multiply(0.85)),
                        egui::StrokeKind::Inside,
                    );
                    clip_painter.galley(brect.min + egui::vec2(6.0, 2.5), gal, col);
                }
            }
        }
    }

    /// Collects 3D BIM vertex snap candidates `(enu_m, label)` from structural levels,
    /// columns, beams/runs, walls, slabs, and footings in local ENU meters.
    pub fn collect_bim_snap_points_enu_m(bim_project: &BimProject) -> Vec<([f32; 3], String)> {
        let mut pts = Vec::with_capacity(
            bim_project.columns.len() * 2
                + bim_project.runs.len() * 2
                + bim_project.walls.len() * 4
                + bim_project.slabs.len() * 4
                + bim_project.footings.len(),
        );
        for c in &bim_project.columns {
            let z0 = (bim_project.level_elevation(c.base_level_id) * 0.001) as f32;
            let z1 = (bim_project.level_elevation(c.top_level_id) * 0.001) as f32;
            let xm = (c.pos.0 * 0.001) as f32;
            let ym = (c.pos.1 * 0.001) as f32;
            pts.push(([xm, ym, z0], format!("Col #{} Base ({:.2}m)", c.id, z0)));
            pts.push(([xm, ym, z1], format!("Col #{} Top ({:.2}m)", c.id, z1)));
        }
        for r in &bim_project.runs {
            let z_lvl = bim_project.level_elevation(r.level_id);
            let (a, b) = r.centerline_3d(z_lvl);
            let a_enu = [
                (a[0] * 0.001) as f32,
                (a[1] * 0.001) as f32,
                (a[2] * 0.001) as f32,
            ];
            let b_enu = [
                (b[0] * 0.001) as f32,
                (b[1] * 0.001) as f32,
                (b[2] * 0.001) as f32,
            ];
            pts.push((a_enu, format!("Run #{} Start ({:.2}m)", r.id, a_enu[2])));
            pts.push((b_enu, format!("Run #{} End ({:.2}m)", r.id, b_enu[2])));
        }
        for w in &bim_project.walls {
            let z0 = (bim_project.level_elevation(w.base_level_id) * 0.001) as f32;
            let z1 = w
                .top_level_id
                .map(|id| (bim_project.level_elevation(id) * 0.001) as f32)
                .unwrap_or(z0 + (w.unconnected_height_mm * 0.001) as f32);
            let s = [(w.start.0 * 0.001) as f32, (w.start.1 * 0.001) as f32];
            let e = [(w.end.0 * 0.001) as f32, (w.end.1 * 0.001) as f32];
            pts.push(([s[0], s[1], z0], format!("Wall #{} Base", w.id)));
            pts.push(([e[0], e[1], z0], format!("Wall #{} Base", w.id)));
            pts.push(([s[0], s[1], z1], format!("Wall #{} Top ({:.2}m)", w.id, z1)));
            pts.push(([e[0], e[1], z1], format!("Wall #{} Top ({:.2}m)", w.id, z1)));
        }
        for s in &bim_project.slabs {
            let z = (bim_project.level_elevation(s.level_id) * 0.001) as f32;
            let kind_lbl = if s.is_roof { "Roof" } else { "Slab" };
            for p in &s.boundary {
                pts.push((
                    [(p.0 * 0.001) as f32, (p.1 * 0.001) as f32, z],
                    format!("{kind_lbl} #{} Corner ({:.2}m)", s.id, z),
                ));
            }
        }
        for f in &bim_project.footings {
            let z = (bim_project.level_elevation(f.level_id) * 0.001) as f32;
            pts.push((
                [(f.pos.0 * 0.001) as f32, (f.pos.1 * 0.001) as f32, z],
                format!("Footing #{} ({:.2}m)", f.id, z),
            ));
        }
        pts
    }

    /// Picks a 3D ENU coordinate in meters for interactive measurement, preferring nearby BIM
    /// vertices within `16 px` when `snap_to_bim_vertices` is enabled, else falling back to Earth/TIN ground.
    pub fn pick_3d_measure_point_enu(
        &self,
        screen_pos: Pos2,
        rect: Rect,
        bim_project: &BimProject,
    ) -> Option<([f32; 3], Option<String>)> {
        if self.measure_3d.snap_to_bim_vertices {
            if let Some(ref xf) = self.last_globe_xform {
                let mut best: Option<(f32, [f32; 3], String)> = None;
                for (pt, lbl) in Self::collect_bim_snap_points_enu_m(bim_project) {
                    if let Some(sp) = self.project_site_enu_m(xf, pt) {
                        let d = sp.distance(screen_pos);
                        if d <= 16.0 && best.as_ref().is_none_or(|b| d < b.0) {
                            best = Some((d, pt, lbl));
                        }
                    }
                }
                if let Some((_, pt, lbl)) = best {
                    return Some((pt, Some(lbl)));
                }
            }
        }
        let (lat, lon, hit) = self.screen_to_lat_lon_with_hit(screen_pos, rect);
        if !hit {
            return None;
        }
        let origin = if self.ground_origin_anchored {
            self.ground_origin_lat_lon
        } else {
            self.world_map.center_lat_lon
        };
        let mm = crate::core::gis::SlippyMapState::lat_lon_to_world_mm(origin, lat, lon);
        let ex = (mm[0] * 0.001) as f32;
        let ny = (mm[1] * 0.001) as f32;
        let z = self
            .active_site_tin
            .as_ref()
            .map(|tin| tin.sample_elevation_and_slope(ex, ny).0)
            .unwrap_or(0.0);
        Some(([ex, ny, z], Some(format!("Ground (Z {z:.2}m)"))))
    }

    /// Renders screen-space 3D measurement annotation callout pills and live hover snap reticles.
    pub fn paint_3d_measurements_overlay(
        &self,
        painter: &egui::Painter,
        xform: &crate::core::gis::GlobeScreenTransform,
        theme: &MacTheme,
    ) {
        if !self.measure_3d.show_annotations && !self.measure_3d.active {
            return;
        }
        let clip = painter.with_clip_rect(xform.rect);
        let bg = theme.bg_card.gamma_multiply(0.92);

        if self.measure_3d.show_annotations {
            for ann in &self.measure_3d.pinned {
                let anchor_enu = ann.anchor_enu_m();
                let Some(sp) = self.project_site_enu_m(xform, anchor_enu) else {
                    continue;
                };
                if !xform.rect.expand(32.0).contains(sp) {
                    continue;
                }
                let col = match ann.mode {
                    SpatialMeasureMode::Distance3D => Color32::from_rgb(56, 189, 248),
                    SpatialMeasureMode::ClearHeight => Color32::from_rgb(250, 173, 36),
                    SpatialMeasureMode::PolygonArea => Color32::from_rgb(36, 214, 143),
                };
                let text = format!("#{} {}", ann.id, ann.label);
                let gal = painter.layout_no_wrap(text, egui::FontId::monospace(9.8), col);
                let sz = gal.size() + egui::vec2(12.0, 5.0);
                let pos = Pos2::new(
                    (sp.x - sz.x * 0.5).clamp(
                        xform.rect.left() + 6.0,
                        (xform.rect.right() - sz.x - 6.0).max(xform.rect.left() + 6.0),
                    ),
                    (sp.y - sz.y - 10.0).clamp(
                        xform.rect.top() + 6.0,
                        (xform.rect.bottom() - sz.y - 6.0).max(xform.rect.top() + 6.0),
                    ),
                );
                let brect = Rect::from_min_size(pos, sz);
                clip.circle_filled(sp, 3.2, col);
                clip.rect(
                    brect,
                    CornerRadius::same(6),
                    bg,
                    Stroke::new(1.1, col.gamma_multiply(0.85)),
                    egui::StrokeKind::Inside,
                );
                clip.galley(brect.min + egui::vec2(6.0, 2.5), gal, col);
            }
        }

        if self.measure_3d.active {
            let preview_col = Color32::from_rgb(250, 204, 21);
            if let Some(hp) = self.measure_3d.hover_point_enu_m {
                if let Some(sp) = self.project_site_enu_m(xform, hp) {
                    clip.circle_stroke(sp, 7.0, Stroke::new(1.5, preview_col));
                    clip.circle_filled(sp, 2.8, preview_col);
                    if let Some(ref snap_lbl) = self.measure_3d.hover_snap_label {
                        let gal = painter.layout_no_wrap(
                            snap_lbl.clone(),
                            egui::FontId::monospace(9.4),
                            preview_col,
                        );
                        let sz = gal.size() + egui::vec2(10.0, 4.0);
                        let pos = Pos2::new(
                            (sp.x + 10.0).clamp(
                                xform.rect.left() + 6.0,
                                (xform.rect.right() - sz.x - 6.0).max(xform.rect.left() + 6.0),
                            ),
                            (sp.y + 10.0).clamp(
                                xform.rect.top() + 6.0,
                                (xform.rect.bottom() - sz.y - 6.0).max(xform.rect.top() + 6.0),
                            ),
                        );
                        let r = Rect::from_min_size(pos, sz);
                        clip.rect(
                            r,
                            CornerRadius::same(5),
                            bg,
                            Stroke::new(1.0, preview_col.gamma_multiply(0.8)),
                            egui::StrokeKind::Inside,
                        );
                        clip.galley(r.min + egui::vec2(5.0, 2.0), gal, preview_col);
                    }
                }
                if !self.measure_3d.pending_points_enu_m.is_empty() {
                    let mut preview_pts = self.measure_3d.pending_points_enu_m.clone();
                    preview_pts.push(hp);
                    let temp = SpatialMeasurementAnnotation {
                        id: 0,
                        mode: self.measure_3d.mode,
                        points_enu_m: preview_pts,
                        label: String::new(),
                        note: String::new(),
                    };
                    let live_txt = if self.measure_3d.mode == SpatialMeasureMode::PolygonArea
                        && temp.points_enu_m.len() < 3
                    {
                        format!("Edge {:.2} m (click >=3 pts)", temp.distance_3d_m())
                    } else {
                        temp.format_summary()
                    };
                    if let Some(sp) = self.project_site_enu_m(xform, temp.anchor_enu_m()) {
                        let gal =
                            painter.layout_no_wrap(live_txt, egui::FontId::monospace(9.8), preview_col);
                        let sz = gal.size() + egui::vec2(12.0, 5.0);
                        let pos = Pos2::new(
                            (sp.x - sz.x * 0.5).clamp(
                                xform.rect.left() + 6.0,
                                (xform.rect.right() - sz.x - 6.0).max(xform.rect.left() + 6.0),
                            ),
                            (sp.y - sz.y - 12.0).clamp(
                                xform.rect.top() + 6.0,
                                (xform.rect.bottom() - sz.y - 6.0).max(xform.rect.top() + 6.0),
                            ),
                        );
                        let r = Rect::from_min_size(pos, sz);
                        clip.rect(
                            r,
                            CornerRadius::same(6),
                            bg,
                            Stroke::new(1.1, preview_col.gamma_multiply(0.85)),
                            egui::StrokeKind::Inside,
                        );
                        clip.galley(r.min + egui::vec2(6.0, 2.5), gal, preview_col);
                    }
                }
            }
        }
    }

    /// Picks the closest structural member and normalized station ratio `t in [0.0, 1.0]`
    /// along its 3D axis under `cursor` within `22.0 px` when force diagrams are active.
    pub fn pick_force_station_at_screen(&self, cursor: Pos2, rect: Rect) -> Option<(usize, f32)> {
        if !self.force_diagram_mode.is_active() || !rect.contains(cursor) {
            return None;
        }
        let xform = self.last_globe_xform.as_ref()?;
        let snap = self.cached_force_diagram_snapshot.as_ref()?;
        let heading_deg = self
            .active_world_project_rel_path
            .as_deref()
            .and_then(|r| self.world_index.get(r))
            .map(|b| b.heading_deg)
            .unwrap_or(0.0);
        let rad = heading_deg.to_radians();
        let (sr, cr) = (rad.sin(), rad.cos());
        let model_to_enu = |p: [f64; 3]| -> [f32; 3] {
            let ex = p[0] * cr - p[2] * sr;
            let ey = p[0] * sr + p[2] * cr;
            [ex as f32, ey as f32, p[1] as f32]
        };

        let mut best: Option<(f32, usize, f32)> = None;
        for m in &snap.members {
            let Some(sa) = self.project_site_enu_m(xform, model_to_enu(m.start_pos_m)) else {
                continue;
            };
            let Some(sb) = self.project_site_enu_m(xform, model_to_enu(m.end_pos_m)) else {
                continue;
            };
            let dx = sb.x - sa.x;
            let dy = sb.y - sa.y;
            let len_sq = dx * dx + dy * dy;
            if len_sq < 4.0 {
                continue;
            }
            let t = (((cursor.x - sa.x) * dx + (cursor.y - sa.y) * dy) / len_sq).clamp(0.0, 1.0);
            let proj = Pos2::new(sa.x + dx * t, sa.y + dy * t);
            let dist = cursor.distance(proj);
            if dist <= 22.0 && best.is_none_or(|(bd, _, _)| dist < bd) {
                best = Some((dist, m.element_id, t));
            }
        }
        best.map(|(_, eid, t)| (eid, t))
    }

    /// Renders screen-space 3D force station probe reticles/callouts and custom load tags.
    pub fn paint_force_station_callout_overlay(
        &self,
        painter: &egui::Painter,
        xform: &crate::core::gis::GlobeScreenTransform,
        theme: &MacTheme,
        bim_project: &BimProject,
    ) {
        let heading_deg = self
            .active_world_project_rel_path
            .as_deref()
            .and_then(|r| self.world_index.get(r))
            .map(|b| b.heading_deg)
            .unwrap_or(0.0);
        let rad = heading_deg.to_radians();
        let (sr, cr) = (rad.sin(), rad.cos());
        let model_to_enu = |p: [f64; 3]| -> [f32; 3] {
            let ex = p[0] * cr - p[2] * sr;
            let ey = p[0] * sr + p[2] * cr;
            [ex as f32, ey as f32, p[1] as f32]
        };

        let clip = painter.with_clip_rect(xform.rect);
        let bg = theme.bg_card.gamma_multiply(0.92);

        if self.force_diagram_mode.is_active() {
            if let Some(ref snap) = self.cached_force_diagram_snapshot {
                let target_pair = self.hovered_force_station.or_else(|| {
                    self.highlighted_bim_element.and_then(|(k, bid)| {
                        self.earth_fem_cache
                            .fem_id(k, bid)
                            .or_else(|| bim_project.fem_id_for_bim_element(k, bid))
                            .map(|fid| (fid, self.force_station_ratio))
                    })
                });
                if let Some((fid, ratio)) = target_pair {
                    if let Some(member) = snap.members.iter().find(|m| m.element_id == fid) {
                        let st = member.evaluate_station(ratio as f64);
                        if let Some(sp) = self.project_site_enu_m(xform, model_to_enu(st.pos_model_m)) {
                            if xform.rect.expand(24.0).contains(sp) {
                                let accent = Color32::from_rgb(250, 173, 36);
                                clip.circle_stroke(sp, 6.5, Stroke::new(1.8, accent));
                                clip.circle_filled(sp, 3.0, Color32::WHITE);
                                let text = format!(
                                    "{} @ {:.2}m ({:.0}%) | M {:+.1} kN·m · V {:+.1} kN · N {:+.1} kN",
                                    member.element_name,
                                    st.distance_m,
                                    st.ratio * 100.0,
                                    st.moment_knm,
                                    st.shear_kn,
                                    st.axial_kn
                                );
                                let gal = painter.layout_no_wrap(
                                    text,
                                    egui::FontId::monospace(9.8),
                                    theme.text_primary,
                                );
                                let sz = gal.size() + egui::vec2(14.0, 6.0);
                                let pos = Pos2::new(
                                    (sp.x - sz.x * 0.5).clamp(
                                        xform.rect.left() + 8.0,
                                        (xform.rect.right() - sz.x - 8.0)
                                            .max(xform.rect.left() + 8.0),
                                    ),
                                    (sp.y - sz.y - 12.0).clamp(
                                        xform.rect.top() + 8.0,
                                        (xform.rect.bottom() - sz.y - 8.0)
                                            .max(xform.rect.top() + 8.0),
                                    ),
                                );
                                let r = Rect::from_min_size(pos, sz);
                                clip.rect(
                                    r,
                                    CornerRadius::same(7),
                                    bg,
                                    Stroke::new(1.2, accent),
                                    egui::StrokeKind::Inside,
                                );
                                clip.galley(r.min + egui::vec2(7.0, 3.0), gal, theme.text_primary);
                            }
                        }
                    }
                }
            }
        }

        if self.show_load_arrows && !bim_project.custom_loads.is_empty() {
            for cl in &bim_project.custom_loads {
                let elev_m = bim_project.level_elevation(cl.level_id) * 1e-3;
                let mut anchor_model = [cl.pos_mm.0 * 1e-3, elev_m + 1.15, cl.pos_mm.1 * 1e-3];
                if cl.kind == crate::core::BimCustomLoadKind::LineDistributed {
                    if let Some(tid) = cl.target_element_id {
                        if let Some(run) = bim_project.runs.iter().find(|r| r.id == tid) {
                            let r_elev_m = bim_project.level_elevation(run.level_id) * 1e-3;
                            anchor_model = [
                                (run.start.0 + run.end.0) * 0.5 * 1e-3,
                                r_elev_m + 1.15,
                                (run.start.1 + run.end.1) * 0.5 * 1e-3,
                            ];
                        }
                    }
                }
                if let Some(sp) = self.project_site_enu_m(xform, model_to_enu(anchor_model)) {
                    if !xform.rect.expand(20.0).contains(sp) {
                        continue;
                    }
                    let (tag_col, unit) = match cl.kind {
                        crate::core::BimCustomLoadKind::PointNodal => {
                            (Color32::from_rgb(245, 92, 220), "kN")
                        }
                        crate::core::BimCustomLoadKind::LineDistributed => {
                            (Color32::from_rgb(194, 108, 252), "kN/m")
                        }
                        crate::core::BimCustomLoadKind::AreaFloor => {
                            (Color32::from_rgb(245, 184, 46), "kN/m²")
                        }
                    };
                    let text = format!("{}: Fy {:+.1} {unit}", cl.name, cl.fy_kn);
                    let gal = painter.layout_no_wrap(text, egui::FontId::monospace(9.4), tag_col);
                    let sz = gal.size() + egui::vec2(10.0, 4.0);
                    let pos = Pos2::new(
                        (sp.x - sz.x * 0.5).clamp(
                            xform.rect.left() + 6.0,
                            (xform.rect.right() - sz.x - 6.0).max(xform.rect.left() + 6.0),
                        ),
                        (sp.y - sz.y - 6.0).clamp(
                            xform.rect.top() + 6.0,
                            (xform.rect.bottom() - sz.y - 6.0).max(xform.rect.top() + 6.0),
                        ),
                    );
                    let r = Rect::from_min_size(pos, sz);
                    clip.rect(
                        r,
                        CornerRadius::same(5),
                        bg,
                        Stroke::new(1.0, tag_col.gamma_multiply(0.85)),
                        egui::StrokeKind::Inside,
                    );
                    clip.galley(r.min + egui::vec2(5.0, 2.0), gal, tag_col);
                }
            }
        }
    }

    /// Renders screen-space per-story drift, torsion (`ηT`), P-Delta (`θ`), and Pass/Warn/Fail
    /// elevation badges when the 3D story drift overlay is active.
    pub fn paint_story_drift_badges_overlay(
        &self,
        painter: &egui::Painter,
        xform: &crate::core::gis::GlobeScreenTransform,
        theme: &MacTheme,
    ) {
        if !self.show_story_drift_overlay {
            return;
        }
        let Some(ref rep) = self.cached_story_drift_report else {
            return;
        };
        let heading_deg = self
            .active_world_project_rel_path
            .as_deref()
            .and_then(|r| self.world_index.get(r))
            .map(|b| b.heading_deg)
            .unwrap_or(0.0);
        let rad = heading_deg.to_radians();
        let (sr, cr) = (rad.sin(), rad.cos());
        let model_to_enu = |p: [f64; 3]| -> [f32; 3] {
            let ex = p[0] * cr - p[2] * sr;
            let ey = p[0] * sr + p[2] * cr;
            [ex as f32, ey as f32, p[1] as f32]
        };

        let clip = painter.with_clip_rect(xform.rect);
        let bg = theme.bg_card.gamma_multiply(0.92);

        for st in &rep.stories {
            let anchor = model_to_enu([st.max_xz_m[0] + 0.48, st.top_elev_m, st.max_xz_m[1] + 0.48]);
            let Some(sp) = self.project_site_enu_m(xform, anchor) else {
                continue;
            };
            if !xform.rect.expand(24.0).contains(sp) {
                continue;
            }
            let col = match st.status {
                crate::core::StoryComplianceStatus::Pass => Color32::from_rgb(52, 211, 153),
                crate::core::StoryComplianceStatus::Warning => Color32::from_rgb(250, 173, 36),
                crate::core::StoryComplianceStatus::Fail => Color32::from_rgb(244, 63, 94),
            };
            let text = format!(
                "L{} Δ/h {:.2}% · ηT {:.2} · θ {:.3} [{}]",
                st.story_index,
                st.drift_ratio * 100.0,
                st.torsional_ratio,
                st.pdelta_theta,
                st.status.label()
            );
            let gal = painter.layout_no_wrap(text, egui::FontId::monospace(9.5), col);
            let sz = gal.size() + egui::vec2(12.0, 5.0);
            let pos = Pos2::new(
                sp.x.clamp(
                    xform.rect.left() + 6.0,
                    (xform.rect.right() - sz.x - 6.0).max(xform.rect.left() + 6.0),
                ),
                (sp.y - sz.y * 0.5).clamp(
                    xform.rect.top() + 6.0,
                    (xform.rect.bottom() - sz.y - 6.0).max(xform.rect.top() + 6.0),
                ),
            );
            let r = Rect::from_min_size(pos, sz);
            clip.circle_filled(sp, 3.0, col);
            clip.rect(
                r,
                CornerRadius::same(6),
                bg,
                Stroke::new(1.1, col.gamma_multiply(0.88)),
                egui::StrokeKind::Inside,
            );
            clip.galley(r.min + egui::vec2(6.0, 2.5), gal, col);
        }
    }

    /// Renders 3D screen-space punching-shear critical perimeter (`b0`) DCR badges and peak
    /// slab deflection callouts over the WebGPU 3D slab contour overlay.
    pub fn paint_slab_audit_badges_overlay(
        &self,
        painter: &egui::Painter,
        xform: &crate::core::gis::GlobeScreenTransform,
        theme: &MacTheme,
    ) {
        if !self.show_slab_audit_overlay {
            return;
        }
        let Some(ref rep) = self.cached_slab_audit_report else {
            return;
        };
        let heading_deg = self
            .active_world_project_rel_path
            .as_deref()
            .and_then(|r| self.world_index.get(r))
            .map(|b| b.heading_deg)
            .unwrap_or(0.0);
        let rad = heading_deg.to_radians();
        let (sr, cr) = (rad.sin(), rad.cos());
        let enu_of = |x_m: f64, y_m: f64, z_m: f64| -> [f32; 3] {
            [(x_m * cr - y_m * sr) as f32, (x_m * sr + y_m * cr) as f32, z_m as f32]
        };
        let clip = painter.with_clip_rect(xform.rect);
        let bg = theme.bg_card.gamma_multiply(0.92);

        let mut zones = rep.punching_zones.clone();
        zones.sort_by(|a, b| b.dcr.total_cmp(&a.dcr));
        for z in zones.into_iter().take(8) {
            let Some(sp) = self.project_site_enu_m(xform, enu_of(z.center_xy_m[0], z.center_xy_m[1], z.z_m + 0.22)) else {
                continue;
            };
            if !xform.rect.expand(24.0).contains(sp) {
                continue;
            }
            let col = match z.status {
                crate::core::SlabComplianceStatus::Pass => Color32::from_rgb(52, 211, 153),
                crate::core::SlabComplianceStatus::Warning => Color32::from_rgb(250, 173, 36),
                crate::core::SlabComplianceStatus::Fail => Color32::from_rgb(244, 63, 94),
            };
            let text = format!("{} • b0 {:.2} [{}]", z.support_name, z.dcr, z.status.label());
            let gal = painter.layout_no_wrap(text, egui::FontId::monospace(9.2), col);
            let sz = gal.size() + egui::vec2(10.0, 4.0);
            let pos = Pos2::new(
                (sp.x - sz.x * 0.5).clamp(
                    xform.rect.left() + 6.0,
                    (xform.rect.right() - sz.x - 6.0).max(xform.rect.left() + 6.0),
                ),
                (sp.y - sz.y - 4.0).clamp(
                    xform.rect.top() + 6.0,
                    (xform.rect.bottom() - sz.y - 6.0).max(xform.rect.top() + 6.0),
                ),
            );
            let r = Rect::from_min_size(pos, sz);
            clip.circle_filled(sp, 2.8, col);
            clip.rect(
                r,
                CornerRadius::same(5),
                bg,
                Stroke::new(1.0, col.gamma_multiply(0.88)),
                egui::StrokeKind::Inside,
            );
            clip.galley(r.min + egui::vec2(5.0, 2.0), gal, col);
        }

        if let Some(top_panel) = rep.panels.last() {
            if let Some(cell) = rep.cells.iter().find(|c| c.slab_id == top_panel.slab_id) {
                if let Some(sp) = self.project_site_enu_m(xform, enu_of(cell.x_m, cell.y_m, cell.z_m + 0.14)) {
                    if xform.rect.expand(24.0).contains(sp) {
                        let col = Color32::from_rgb(244, 129, 32);
                        let lbl = format!(
                            "{} • δ={:.1}mm (L/{:.0}) • wk={:.2}mm",
                            top_panel.slab_name,
                            top_panel.max_deflection_mm,
                            top_panel.span_over_deflection.min(9999.0),
                            top_panel.max_crack_width_mm
                        );
                        let gal = painter.layout_no_wrap(lbl, egui::FontId::monospace(9.4), col);
                        let sz = gal.size() + egui::vec2(10.0, 4.5);
                        let r = Rect::from_min_size(
                            Pos2::new(
                                sp.x.clamp(xform.rect.left() + 6.0, (xform.rect.right() - sz.x - 6.0).max(xform.rect.left() + 6.0)),
                                sp.y.clamp(xform.rect.top() + 6.0, (xform.rect.bottom() - sz.y - 6.0).max(xform.rect.top() + 6.0)),
                            ),
                            sz,
                        );
                        clip.rect(r, CornerRadius::same(5), bg, Stroke::new(1.0, col), egui::StrokeKind::Inside);
                        clip.galley(r.min + egui::vec2(5.0, 2.2), gal, col);
                    }
                }
            }
        }
    }

    /// Renders crisp 3D screen-space structural grid bubbles (`A, B, 1, 2...`) and
    /// parametric level elevation datum flags (`L0 +0.00m`, `L1 +4.00m`, ...) over the 3D scene.
    pub fn paint_3d_grid_and_level_bubbles_overlay(
        &self,
        painter: &egui::Painter,
        xform: &crate::core::gis::GlobeScreenTransform,
        theme: &MacTheme,
        bim_project: &BimProject,
    ) {
        if !self.show_3d_datum_overlay {
            return;
        }
        let heading_deg = self
            .active_world_project_rel_path
            .as_deref()
            .and_then(|r| self.world_index.get(r))
            .map(|b| b.heading_deg)
            .unwrap_or(0.0);
        let rad = heading_deg.to_radians();
        let (sr, cr) = (rad.sin(), rad.cos());
        let mm_to_enu = |x_mm: f64, y_mm: f64, elev_m: f64| -> [f32; 3] {
            let xm = x_mm * 1e-3;
            let zm = y_mm * 1e-3;
            let ex = xm * cr - zm * sr;
            let ey = xm * sr + zm * cr;
            [ex as f32, ey as f32, elev_m as f32]
        };

        let clip = painter.with_clip_rect(xform.rect);
        let bg = theme.bg_card.gamma_multiply(0.92);

        if self.visibility_graphics.bim.show_grid_and_axes {
            let grid_col = Color32::from_rgb(56, 189, 248);
            for g in &bim_project.grids {
                for pt in [g.start, g.end] {
                    let enu = mm_to_enu(pt.0, pt.1, 0.06);
                    let Some(sp) = self.project_site_enu_m(xform, enu) else {
                        continue;
                    };
                    if !xform.rect.expand(24.0).contains(sp) {
                        continue;
                    }
                    clip.circle_filled(sp, 10.5, bg);
                    clip.circle_stroke(sp, 10.5, Stroke::new(1.4, grid_col));
                    clip.text(
                        sp,
                        egui::Align2::CENTER_CENTER,
                        &g.label,
                        egui::FontId::monospace(9.5),
                        grid_col,
                    );
                }
            }
        }

        let mut max_x = f64::NEG_INFINITY;
        let mut max_y = f64::NEG_INFINITY;
        for g in &bim_project.grids {
            max_x = max_x.max(g.start.0).max(g.end.0);
            max_y = max_y.max(g.start.1).max(g.end.1);
        }
        for c in &bim_project.columns {
            max_x = max_x.max(c.pos.0);
            max_y = max_y.max(c.pos.1);
        }
        for r in &bim_project.runs {
            max_x = max_x.max(r.start.0).max(r.end.0);
            max_y = max_y.max(r.start.1).max(r.end.1);
        }
        for w in &bim_project.walls {
            max_x = max_x.max(w.start.0).max(w.end.0);
            max_y = max_y.max(w.start.1).max(w.end.1);
        }
        if !max_x.is_finite() {
            max_x = 9000.0;
            max_y = 9000.0;
        }

        for (idx, lvl) in bim_project.levels.iter().enumerate() {
            let enu = mm_to_enu(max_x + 2100.0, max_y + 1250.0, lvl.elevation_mm * 1e-3);
            let Some(sp) = self.project_site_enu_m(xform, enu) else {
                continue;
            };
            if !xform.rect.expand(24.0).contains(sp) {
                continue;
            }
            let is_active = idx == self.active_datum_story_idx;
            let col = if is_active {
                Color32::from_rgb(244, 129, 32)
            } else {
                Color32::from_rgb(148, 194, 230)
            };
            let text = format!("L{idx} {:+.2}m", lvl.elevation_mm * 1e-3);
            let gal = painter.layout_no_wrap(text, egui::FontId::monospace(9.2), col);
            let sz = gal.size() + egui::vec2(10.0, 4.0);
            let pos = Pos2::new(
                sp.x.clamp(
                    xform.rect.left() + 6.0,
                    (xform.rect.right() - sz.x - 6.0).max(xform.rect.left() + 6.0),
                ),
                (sp.y - sz.y * 0.5).clamp(
                    xform.rect.top() + 6.0,
                    (xform.rect.bottom() - sz.y - 6.0).max(xform.rect.top() + 6.0),
                ),
            );
            let r = Rect::from_min_size(pos, sz);
            clip.circle_filled(sp, 2.8, col);
            clip.rect(
                r,
                CornerRadius::same(5),
                bg,
                Stroke::new(if is_active { 1.4 } else { 1.0 }, col),
                egui::StrokeKind::Inside,
            );
            clip.galley(r.min + egui::vec2(5.0, 2.0), gal, col);
        }
    }

    /// Exports pinned 3D measurement annotations into a native IFCX `eigengraph::annotation::measurements_3d` payload.
    pub fn export_measurements_3d_ifcx_overlay(&self) -> crate::core::IfcxMeasurementOverlay {
        let origin = if self.ground_origin_anchored {
            self.ground_origin_lat_lon
        } else {
            self.world_map.center_lat_lon
        };
        let annotations = self
            .measure_3d
            .pinned
            .iter()
            .map(|ann| {
                let (mode_str, primary_value, unit) = match ann.mode {
                    SpatialMeasureMode::Distance3D => {
                        ("distance_3d", ann.distance_3d_m() as f64, "m")
                    }
                    SpatialMeasureMode::ClearHeight => {
                        ("clear_height", ann.delta_z_m().abs() as f64, "m")
                    }
                    SpatialMeasureMode::PolygonArea => {
                        ("polygon_area", ann.polygon_area_m2() as f64, "m2")
                    }
                };
                crate::core::IfcxMeasurementAnnotation {
                    id: ann.id,
                    mode: mode_str.to_string(),
                    points_enu_m: ann.points_enu_m.clone(),
                    label: ann.label.clone(),
                    note: ann.note.clone(),
                    primary_value,
                    unit: unit.to_string(),
                }
            })
            .collect();
        crate::core::IfcxMeasurementOverlay {
            schema_version: "eigengraph-measurements-ifcx-v1".to_string(),
            origin_lat_lon: origin,
            annotations,
        }
    }

    /// Adds a 3D ENU-anchored BCF coordination review pin and enables the 3D pins overlay.
    pub fn add_review_pin(
        &mut self,
        title: impl Into<String>,
        comment: impl Into<String>,
        pos_enu_m: [f32; 3],
        severity: crate::core::IfcxReviewPinSeverity,
        linked_element: Option<String>,
    ) -> crate::core::IfcxReviewPinBcf {
        let next_id = self
            .review_pins_bcf
            .iter()
            .map(|p| p.id)
            .max()
            .unwrap_or(0)
            + 1;
        let raw_title = title.into();
        let resolved_title = if raw_title.trim().is_empty() {
            format!("Review Pin #{next_id}")
        } else {
            raw_title.trim().to_string()
        };
        let pin = crate::core::IfcxReviewPinBcf {
            id: next_id,
            title: resolved_title.clone(),
            comment: comment.into(),
            author: if self.collab_state.config.default_author.trim().is_empty() {
                "Structural Lead".to_string()
            } else {
                self.collab_state.config.default_author.clone()
            },
            status: crate::core::IfcxReviewPinStatus::Open,
            severity,
            pos_enu_m,
            linked_element,
            topic_guid: crate::core::deterministic_uuid_v5(&format!(
                "eigengraph:bcf:topic:{next_id}:{resolved_title}"
            )),
            ifcx_uuid: self.highlighted_bim_element.map(|(k, id)| {
                crate::core::IfcxReviewPinBcf::canonical_ifcx_uuid_for_element(k, id)
            }),
            discipline: self
                .collab_state
                .config
                .active_discipline
                .short_label()
                .to_string(),
        };
        self.review_pins_bcf.push(pin.clone());
        self.show_review_pins_overlay = true;
        pin
    }

    /// Marks the specified 3D BCF review pin as `Resolved`.
    pub fn resolve_review_pin(&mut self, pin_id: u64) -> bool {
        if let Some(pin) = self.review_pins_bcf.iter_mut().find(|p| p.id == pin_id) {
            pin.status = crate::core::IfcxReviewPinStatus::Resolved;
            true
        } else {
            false
        }
    }

    /// Reopens a previously resolved 3D BCF review pin back to `Open`.
    pub fn reopen_review_pin(&mut self, pin_id: u64) -> bool {
        if let Some(pin) = self.review_pins_bcf.iter_mut().find(|p| p.id == pin_id) {
            pin.status = crate::core::IfcxReviewPinStatus::Open;
            true
        } else {
            false
        }
    }

    /// Toggles a 3D BCF review pin between `Open` and `Resolved`.
    pub fn toggle_review_pin_status(
        &mut self,
        pin_id: u64,
    ) -> Option<crate::core::IfcxReviewPinStatus> {
        let pin = self.review_pins_bcf.iter_mut().find(|p| p.id == pin_id)?;
        pin.status = if pin.status == crate::core::IfcxReviewPinStatus::Resolved {
            crate::core::IfcxReviewPinStatus::Open
        } else {
            crate::core::IfcxReviewPinStatus::Resolved
        };
        Some(pin.status)
    }

    /// Exports all 3D BCF review pins into a native `eigengraph::annotation::review_pins_bcf` IFCX overlay.
    pub fn export_review_pins_ifcx_overlay(&self) -> crate::core::IfcxReviewPinsOverlay {
        let origin = if self.ground_origin_anchored {
            self.ground_origin_lat_lon
        } else {
            self.world_map.center_lat_lon
        };
        crate::core::IfcxReviewPinsOverlay {
            schema_version: "eigengraph::review_pins_bcf::v1".to_string(),
            origin_lat_lon: origin,
            pins: self.review_pins_bcf.clone(),
        }
    }

    /// Renders crisp 3D ENU-anchored BCF review pins & callout tags on the 3D Earth viewport.
    pub fn paint_review_pins_3d_overlay(
        &self,
        painter: &egui::Painter,
        xform: &crate::core::gis::GlobeScreenTransform,
        theme: &MacTheme,
    ) {
        use crate::core::{IfcxReviewPinSeverity, IfcxReviewPinStatus};
        if !self.show_review_pins_overlay || self.review_pins_bcf.is_empty() {
            return;
        }
        let clip = painter.with_clip_rect(xform.rect);
        let bg = theme.bg_card.gamma_multiply(0.92);
        for pin in &self.review_pins_bcf {
            let base = pin.pos_enu_m;
            let head = [base[0], base[1], base[2] + 1.15];
            let (Some(sb), Some(sh)) = (
                self.project_site_enu_m(xform, base),
                self.project_site_enu_m(xform, head),
            ) else {
                continue;
            };
            if !xform.rect.expand(24.0).contains(sh) {
                continue;
            }
            let col = if pin.status == IfcxReviewPinStatus::Resolved {
                Color32::from_rgb(52, 211, 153)
            } else {
                match pin.severity {
                    IfcxReviewPinSeverity::Info => Color32::from_rgb(56, 189, 248),
                    IfcxReviewPinSeverity::Warning => Color32::from_rgb(244, 129, 32),
                    IfcxReviewPinSeverity::Critical => Color32::from_rgb(244, 63, 94),
                }
            };
            clip.line_segment([sb, sh], Stroke::new(1.8, col));
            clip.circle_filled(sb, 3.0, col);
            let label = format!("#{} [{}] {}", pin.id, pin.status.label(), pin.title);
            let gal = painter.layout_no_wrap(label, egui::FontId::monospace(9.3), col);
            let sz = gal.size() + egui::vec2(10.0, 4.5);
            let pos = Pos2::new(
                (sh.x - sz.x * 0.5).clamp(
                    xform.rect.left() + 6.0,
                    (xform.rect.right() - sz.x - 6.0).max(xform.rect.left() + 6.0),
                ),
                (sh.y - sz.y - 3.0).clamp(
                    xform.rect.top() + 6.0,
                    (xform.rect.bottom() - sz.y - 6.0).max(xform.rect.top() + 6.0),
                ),
            );
            let r = Rect::from_min_size(pos, sz);
            clip.rect(
                r,
                CornerRadius::same(5),
                bg,
                Stroke::new(1.1, col.gamma_multiply(0.9)),
                egui::StrokeKind::Inside,
            );
            clip.galley(r.min + egui::vec2(5.0, 2.2), gal, col);
        }
    }

    /// Imports 3D measurement annotations from a native IFCX `IfcxMeasurementOverlay`, returning the count added.
    pub fn import_measurements_3d_ifcx_overlay(
        &mut self,
        overlay: &crate::core::IfcxMeasurementOverlay,
    ) -> usize {
        let mut count = 0usize;
        for item in &overlay.annotations {
            let mode = match item.mode.trim().to_ascii_lowercase().as_str() {
                "clear_height" => SpatialMeasureMode::ClearHeight,
                "polygon_area" => SpatialMeasureMode::PolygonArea,
                _ => SpatialMeasureMode::Distance3D,
            };
            if self
                .measure_3d
                .add_pinned_annotation(mode, item.points_enu_m.clone(), item.note.clone())
                .is_some()
            {
                count += 1;
            }
        }
        count
    }

    /// Equips Cities: Skylines II road/bridge spline authoring and clears conflicting sculpt brushes.
    pub fn set_road_author_mode(
        &mut self,
        is_bridge: bool,
        mode: crate::core::gis::RoadDrawMode,
    ) {
        self.terrain_sculpt.active_brush = None;
        self.terrain_sculpt_hover_enu = None;
        self.globe_mode = true;
        self.earth_bim_author.active_tool = if is_bridge {
            EarthBimTool::Bridge
        } else {
            EarthBimTool::Road
        };
        self.city_scene.road_draw_mode = mode;
        self.earth_bim_author.pending_start_mm = None;
        self.earth_bim_author.pending_road_control_mm = None;
        self.status_message = Some(format!(
            "Road Tool: {} ({}) • Click Start -> {} -> End",
            self.city_scene.active_road_kind.label(),
            mode.label(),
            if mode == crate::core::gis::RoadDrawMode::CurvedSpline {
                "Bend"
            } else {
                "Next"
            }
        ));
    }

    /// Generates a scenic curved coastal arterial boulevard + cable-stayed bay auto-bridge demo.
    pub fn synthesize_demo_coastal_highway(&mut self) {
        self.globe_mode = true;
        self.show_terrain_contours = true;
        self.realistic_landscape_enabled = true;
        if self.active_site_tin.is_none() || !self.site_tin_preset.has_coastal_water() {
            self.apply_landscape_preset(
                crate::core::gis::DemTerrainPreset::ArchipelagoBayAndVolcano,
            );
        } else {
            self.ensure_site_tin_generated();
        }
        self.show_water_surface = true;
        let tin_clone = self.active_site_tin.clone();
        let sea = self.sea_level_m;
        let mut added = 0usize;
        if self
            .city_scene
            .add_curved_road_with_auto_bridge(
                [-195.0, -185.0],
                Some([15.0, -145.0]),
                [45.0, 25.0],
                crate::core::gis::IfcxRoadKind::Arterial,
                false,
                0.0,
                tin_clone.as_ref(),
                sea,
            )
            .is_some()
        {
            added += 1;
        }
        if self
            .city_scene
            .add_curved_road_with_auto_bridge(
                [45.0, 25.0],
                Some([-25.0, 65.0]),
                [-130.0, 40.0],
                crate::core::gis::IfcxRoadKind::Collector,
                false,
                0.0,
                tin_clone.as_ref(),
                sea,
            )
            .is_some()
        {
            added += 1;
        }
        self.status_message = Some(format!(
            "Synthesized {added} curved coastal IFCX highways & cable-stayed auto-bridge"
        ));
    }

    fn paint_road_spline_preview(
        &self,
        painter: &egui::Painter,
        xform: &crate::core::gis::GlobeScreenTransform,
    ) {
        if !matches!(
            self.earth_bim_author.active_tool,
            EarthBimTool::Road | EarthBimTool::Bridge
        ) {
            return;
        }
        let Some(start_mm) = self.earth_bim_author.pending_start_mm else {
            return;
        };
        let Some(hover_mm) = self.earth_bim_author.hover_snap_mm else {
            return;
        };
        let start_m = [start_mm[0] * 0.001, start_mm[1] * 0.001];
        let hover_m = [hover_mm[0] * 0.001, hover_mm[1] * 0.001];
        let snapped_end = self
            .city_scene
            .snap_road_endpoint(hover_m, 12.0)
            .unwrap_or(hover_m);

        let (ctrl_m, end_m) = if self.city_scene.road_draw_mode
            == crate::core::gis::RoadDrawMode::CurvedSpline
        {
            if let Some(c_mm) = self.earth_bim_author.pending_road_control_mm {
                (Some([c_mm[0] * 0.001, c_mm[1] * 0.001]), snapped_end)
            } else {
                // Before Bend is clicked, preview a gentle straight lead segment to cursor
                (None, snapped_end)
            }
        } else {
            (None, snapped_end)
        };

        let preview = crate::core::gis::IfcxRoadSegment {
            id: 0,
            name: "Preview".to_string(),
            kind: self.city_scene.active_road_kind,
            start_enu_m: start_m,
            end_enu_m: end_m,
            width_m: self.city_scene.active_road_kind.default_width_m(),
            lanes: self.city_scene.active_road_kind.default_lanes(),
            is_bridge: self.earth_bim_author.active_tool == EarthBimTool::Bridge
                || self.earth_bim_author.road_elevation_offset_m > 2.2,
            deck_elev_m: 6.5,
            pier_spacing_m: 18.0,
            control_enu_m: ctrl_m,
            auto_bridge_over_water: self.city_scene.auto_bridge_enabled,
            elevation_offset_m: self.earth_bim_author.road_elevation_offset_m,
        };
        let profile = preview.sample_3d_profile(self.active_site_tin.as_ref(), self.sea_level_m);
        let crosses_water = profile.iter().any(|s| s.over_water);
        let col = if crosses_water || preview.is_bridge {
            Color32::from_rgb(56, 206, 248)
        } else {
            Color32::from_rgb(248, 186, 64)
        };

        let mut pts = Vec::with_capacity(profile.len());
        for s in &profile {
            let ll = crate::core::gis::SlippyMapState::world_mm_to_lat_lon(
                self.ground_origin_lat_lon,
                [s.east_m * 1000.0, s.north_m * 1000.0],
            );
            if let Some((sp, _, true)) =
                xform.project_lat_lon_elev(ll.0, ll.1, s.deck_z_rel_m as f64 + 0.3)
            {
                pts.push(sp);
            }
        }
        if pts.len() >= 2 {
            painter.add(egui::Shape::line(pts.clone(), Stroke::new(3.2, col)));
            if let Some(&last_sp) = pts.last() {
                let len = preview.length_m();
                let badge = if crosses_water && self.city_scene.auto_bridge_enabled {
                    format!("{len:.0} m • AUTO-BRIDGE")
                } else {
                    format!("{len:.0} m • {}", preview.kind.label())
                };
                painter.text(
                    last_sp + egui::vec2(10.0, -12.0),
                    egui::Align2::LEFT_BOTTOM,
                    badge,
                    egui::FontId::proportional(11.0),
                    Color32::WHITE,
                );
            }
        }
        for anchor in [Some(start_m), ctrl_m].into_iter().flatten() {
            let z = self
                .active_site_tin
                .as_ref()
                .map(|t| {
                    t.sample_elevation_and_slope(anchor[0] as f32, anchor[1] as f32)
                        .0
                        - t.sample_elevation_and_slope(0.0, 0.0).0
                })
                .unwrap_or(0.0);
            let ll = crate::core::gis::SlippyMapState::world_mm_to_lat_lon(
                self.ground_origin_lat_lon,
                [anchor[0] * 1000.0, anchor[1] * 1000.0],
            );
            if let Some((ap, _, true)) = xform.project_lat_lon_elev(ll.0, ll.1, z as f64 + 0.4) {
                painter.circle_filled(ap, 4.5, col);
            }
        }
    }

    /// Equips Cities: Skylines II road-snapped parcel zoning brush with chosen kind & density.
    pub fn set_zone_author_mode(
        &mut self,
        kind: crate::core::gis::IfcxZoneKind,
        density: crate::core::gis::ZoneDensityTier,
    ) {
        self.terrain_sculpt.active_brush = None;
        self.terrain_sculpt_hover_enu = None;
        self.globe_mode = true;
        self.earth_bim_author.active_tool = EarthBimTool::Zone;
        self.earth_bim_author.pending_start_mm = None;
        self.earth_bim_author.pending_road_control_mm = None;
        self.city_scene.active_zone_kind = kind;
        self.city_scene.active_zone_density = density;
        self.status_message = Some(format!(
            "Zoning Brush: {} ({}) • Hover near a road to snap parcel & spawn IfcBuilding",
            kind.label(),
            density.label()
        ));
    }

    /// Automatically populates road-snapped parcels and procedural `IfcBuilding` towers along
    /// authored streets (synthesizing the coastal demo boulevard first if no roads exist yet).
    pub fn auto_populate_road_parcels(&mut self) -> usize {
        if self.city_scene.roads.is_empty() {
            self.synthesize_demo_coastal_highway();
        }
        let spawned = self.city_scene.auto_zone_parcels_along_roads(
            self.active_site_tin.as_ref(),
            self.sea_level_m,
            28.0,
            24.0,
        );
        let m = self.city_scene.district_metrics();
        self.status_message = Some(format!(
            "Auto-Zoned +{spawned} lots -> {} IfcBuildings • Pop {} • Jobs {} • GFA {:.0} m²",
            m.building_count, m.total_residents, m.total_jobs, m.total_gfa_m2
        ));
        spawned
    }

    fn paint_zone_parcel_preview(
        &self,
        painter: &egui::Painter,
        xform: &crate::core::gis::GlobeScreenTransform,
    ) {
        if self.earth_bim_author.active_tool != EarthBimTool::Zone {
            return;
        }
        let Some(hover_mm) = self.earth_bim_author.hover_snap_mm else {
            return;
        };
        let raw_m = [hover_mm[0] * 0.001, hover_mm[1] * 0.001];
        let snap_hit = self.city_scene.snap_point_to_road_or_parcel(raw_m, 22.0);
        let center_m = snap_hit.map(|h| h.snapped_enu_m).unwrap_or(raw_m);
        let bearing_deg = snap_hit.map(|h| h.bearing_deg).unwrap_or(0.0);
        let ref_z = self
            .active_site_tin
            .as_ref()
            .map(|t| t.sample_elevation_and_slope(0.0, 0.0).0)
            .unwrap_or(0.0);
        let ground_msl = self
            .active_site_tin
            .as_ref()
            .map(|t| t.sample_elevation_and_slope(center_m[0] as f32, center_m[1] as f32).0)
            .unwrap_or(ref_z);
        let z_rel = (ground_msl - ref_z + 0.35) as f64;
        let submerged = self.active_site_tin.is_some() && ground_msl < self.sea_level_m + 0.3;

        let rgba = if submerged {
            [0.94, 0.28, 0.28, 1.0]
        } else {
            self.city_scene.active_zone_kind.fill_rgba()
        };
        let stroke_col = Color32::from_rgb(
            (rgba[0] * 255.0) as u8,
            (rgba[1] * 255.0) as u8,
            (rgba[2] * 255.0) as u8,
        );
        let hw = 14.0_f64;
        let hd = 12.0_f64;
        let rad = bearing_deg.to_radians();
        let (sr, cr) = (rad.sin(), rad.cos());
        let mut pts = Vec::with_capacity(5);
        for [lx, ly] in [[-hw, -hd], [hw, -hd], [hw, hd], [-hw, hd], [-hw, -hd]] {
            let px = center_m[0] + lx * cr - ly * sr;
            let py = center_m[1] + lx * sr + ly * cr;
            let ll = crate::core::gis::SlippyMapState::world_mm_to_lat_lon(
                self.ground_origin_lat_lon,
                [px * 1000.0, py * 1000.0],
            );
            if let Some((sp, _, true)) = xform.project_lat_lon_elev(ll.0, ll.1, z_rel) {
                pts.push(sp);
            }
        }
        if pts.len() >= 3 {
            painter.add(egui::Shape::line(pts, Stroke::new(2.4, stroke_col)));
        }
        let cll = crate::core::gis::SlippyMapState::world_mm_to_lat_lon(
            self.ground_origin_lat_lon,
            [center_m[0] * 1000.0, center_m[1] * 1000.0],
        );
        if let Some((cp, _, true)) = xform.project_lat_lon_elev(cll.0, cll.1, z_rel + 0.2) {
            let tag = if submerged {
                "SUBMERGED (No Build)".to_string()
            } else {
                format!(
                    "{} ({}) {}",
                    self.city_scene.active_zone_kind.short_label(),
                    self.city_scene.active_zone_density.short_label(),
                    if snap_hit.is_some_and(|h| h.is_road) {
                        "• SNAP"
                    } else {
                        ""
                    }
                )
            };
            painter.text(
                cp + egui::vec2(0.0, -14.0),
                egui::Align2::CENTER_BOTTOM,
                tag,
                egui::FontId::proportional(11.0),
                Color32::WHITE,
            );
        }
    }

    /// One-click Cities: Skylines II coastal metropolis showcase: tropical bay + volcano biome,
    /// cable-stayed coastal bridge + arterial avenues, High-Rise & Residential parcels, hillside forests & traffic.
    pub fn synthesize_full_living_coastal_city(&mut self) {
        self.globe_mode = true;
        self.terrain_sculpt.active_brush = None;
        self.earth_bim_author.active_tool = EarthBimTool::None;
        self.apply_landscape_preset(crate::core::gis::DemTerrainPreset::ArchipelagoBayAndVolcano);
        self.city_scene.roads.clear();
        self.city_scene.zones.clear();
        self.city_scene.ambience.show_procedural_forests = true;
        self.city_scene.ambience.show_dynamic_shadows = true;
        self.city_scene.ambience.show_animated_traffic = true;

        let tin_clone = self.active_site_tin.clone();
        let sea = self.sea_level_m;
        // 1. Coastal bay auto-bridge crossing SW bay into downtown harbor terrace
        let _ = self.city_scene.add_curved_road_with_auto_bridge(
            [-195.0, -185.0],
            Some([15.0, -145.0]),
            [45.0, 25.0],
            crate::core::gis::IfcxRoadKind::Arterial,
            false,
            0.0,
            tin_clone.as_ref(),
            sea,
        );
        // 2. Curved harbor boulevard & inland scenic collector avenue on buildable terrace
        let _ = self.city_scene.add_curved_road_with_auto_bridge(
            [65.0, -5.0],
            Some([20.0, 55.0]),
            [-45.0, 95.0],
            crate::core::gis::IfcxRoadKind::Arterial,
            false,
            0.0,
            tin_clone.as_ref(),
            sea,
        );
        let _ = self.city_scene.add_curved_road_with_auto_bridge(
            [45.0, 25.0],
            Some([90.0, 35.0]),
            [115.0, -45.0],
            crate::core::gis::IfcxRoadKind::Collector,
            false,
            0.0,
            tin_clone.as_ref(),
            sea,
        );

        self.city_scene.active_zone_kind = crate::core::gis::IfcxZoneKind::Commercial;
        self.city_scene.active_zone_density = crate::core::gis::ZoneDensityTier::HighDensity;
        let _ = self
            .city_scene
            .auto_zone_parcels_along_roads(tin_clone.as_ref(), sea, 28.0, 24.0);
        let m = self.city_scene.district_metrics();
        self.status_message = Some(format!(
            "Live Coastal City ready: {} Roads/Bridges • {} IfcBuildings • Pop {} • Jobs {} • Traffic & Forests Active",
            self.city_scene.roads.len(),
            m.building_count,
            m.total_residents,
            m.total_jobs
        ));
    }

    /// Cycles solar time of day (`09:30 Morning -> 13:30 Noon -> 17:30 Golden Dusk -> 21:30 Night Twin`)
    /// so building windows, dynamic shadows & animated vehicle headlights respond vividly.
    pub fn cycle_living_earth_time_of_day(&mut self) -> &'static str {
        let h = self.earth_world.camera.sun_time_of_day.rem_euclid(24.0);
        let (next_h, label, theme) = if h < 11.5 {
            (13.5_f32, "13:30 Noon Day", crate::core::gis::VectorEarthTheme::CityDaylight)
        } else if h < 16.0 {
            (17.6_f32, "17:36 Golden Dusk", crate::core::gis::VectorEarthTheme::Topographic)
        } else if h < 20.0 {
            (21.5_f32, "21:30 Night Twin", crate::core::gis::VectorEarthTheme::NightTwin)
        } else {
            (9.5_f32, "09:30 Coastal Morning", crate::core::gis::VectorEarthTheme::CityDaylight)
        };
        self.earth_world
            .camera
            .set_local_sun_hour(next_h, self.world_map.center_lat_lon.1);
        self.world_map.tile_provider = theme;
        self.status_message = Some(format!("Solar Lighting: {label}"));
        label
    }

    /// Captures the active 3D Earth camera, solar lighting, PBR glazing/sky & section box state as a named preset.
    pub fn capture_camera_preset(&mut self, name: impl Into<String>) -> SavedCameraPreset {
        let next_id = self
            .saved_camera_presets
            .iter()
            .map(|p| p.id)
            .max()
            .unwrap_or(0)
            + 1;
        let raw_name = name.into();
        let trimmed = raw_name.trim();
        let resolved_name = if trimmed.is_empty() {
            format!("View {next_id}")
        } else {
            trimmed.to_string()
        };
        let cam = &self.earth_world.camera;
        let existing_idx = self
            .saved_camera_presets
            .iter()
            .position(|p| p.name.eq_ignore_ascii_case(&resolved_name));
        let assigned_id = existing_idx
            .map(|i| self.saved_camera_presets[i].id)
            .unwrap_or(next_id);
        let preset = SavedCameraPreset {
            id: assigned_id,
            name: resolved_name,
            lat_deg: self.world_map.center_lat_lon.0,
            lon_deg: self.world_map.center_lat_lon.1,
            zoom_level: self.world_map.zoom_level,
            tilt_deg: cam.tilt_deg,
            heading_deg: cam.heading_deg,
            sun_manual_override: cam.sun_manual_override,
            sun_azimuth_deg: cam.sun_azimuth_deg,
            sun_altitude_deg: cam.sun_altitude_deg,
            sun_time_of_day: cam.sun_time_of_day,
            glazing_reflectivity: cam.glazing_reflectivity,
            sky_dome_intensity: cam.sky_dome_intensity,
            section_box_enabled: self.section_box.enabled,
        };
        if let Some(idx) = existing_idx {
            self.saved_camera_presets[idx] = preset.clone();
        } else {
            self.saved_camera_presets.push(preset.clone());
        }
        self.active_saved_camera_id = Some(preset.id);
        preset
    }

    /// Recalls a saved camera viewpoint preset by numeric ID or (case-insensitive) name and initiates smooth fly-to.
    pub fn recall_camera_preset(&mut self, id_or_name: &str) -> Option<SavedCameraPreset> {
        let q = id_or_name.trim();
        if q.is_empty() {
            return None;
        }
        let parsed_id = q.parse::<usize>().ok();
        let q_low = q.to_ascii_lowercase();
        let idx = self
            .saved_camera_presets
            .iter()
            .position(|p| parsed_id == Some(p.id) || p.name.eq_ignore_ascii_case(q))
            .or_else(|| {
                self.saved_camera_presets
                    .iter()
                    .position(|p| p.name.to_ascii_lowercase().contains(&q_low))
            })?;
        let preset = self.saved_camera_presets[idx].clone();
        self.globe_mode = true;
        {
            let cam = &mut self.earth_world.camera;
            cam.tilt_deg = preset.tilt_deg;
            cam.heading_deg = preset.heading_deg;
            if preset.sun_manual_override {
                cam.set_sun_angles(preset.sun_azimuth_deg, preset.sun_altitude_deg);
            } else {
                cam.set_local_sun_hour(preset.sun_time_of_day, preset.lon_deg);
            }
            cam.set_glazing_and_sky(preset.glazing_reflectivity, preset.sky_dome_intensity);
        }
        self.section_box.enabled = preset.section_box_enabled;
        self.earth_world.start_fly_to(
            &self.world_map,
            preset.lat_deg,
            preset.lon_deg,
            preset.zoom_level,
            &preset.name,
        );
        self.active_saved_camera_id = Some(preset.id);
        Some(preset)
    }

    /// Deletes a saved camera viewpoint preset by numeric ID or exact case-insensitive name.
    pub fn delete_camera_preset(&mut self, id_or_name: &str) -> Option<SavedCameraPreset> {
        let q = id_or_name.trim();
        if q.is_empty() {
            return None;
        }
        let parsed_id = q.parse::<usize>().ok();
        let idx = self
            .saved_camera_presets
            .iter()
            .position(|p| parsed_id == Some(p.id) || p.name.eq_ignore_ascii_case(q))?;
        let removed = self.saved_camera_presets.remove(idx);
        if self.active_saved_camera_id == Some(removed.id) {
            self.active_saved_camera_id = None;
        }
        Some(removed)
    }

    /// Starts a continuous smoothstep camera flythrough tour cycling across saved presets
    /// (auto-seeding 3 architectural orbit viewpoints if fewer than 2 presets exist).
    pub fn start_camera_tour(&mut self, leg_secs: Option<f32>) -> String {
        if let Some(secs) = leg_secs {
            self.camera_tour_leg_secs = secs.clamp(1.5, 15.0);
        }
        if self.saved_camera_presets.len() < 2 {
            let (lat, lon) = self.world_map.center_lat_lon;
            let zoom = self.world_map.zoom_level.clamp(12.0, 19.0);
            let cam_refl = self.earth_world.camera.glazing_reflectivity;
            let cam_sky = self.earth_world.camera.sky_dome_intensity;
            let sbox = self.section_box.enabled;
            self.saved_camera_presets.clear();
            for (idx, (name, d_zoom, tilt, hdg, hr)) in [
                ("Hero SE", 0.0_f32, 52.0_f32, 35.0_f32, 9.5_f32),
                ("Aerial NW", -0.4, 62.0, 155.0, 13.5),
                ("Street SW", 0.3, 68.0, 265.0, 16.8),
            ]
            .into_iter()
            .enumerate()
            {
                self.saved_camera_presets.push(SavedCameraPreset {
                    id: idx + 1,
                    name: name.to_string(),
                    lat_deg: lat,
                    lon_deg: lon,
                    zoom_level: (zoom + d_zoom).clamp(1.0, 19.0),
                    tilt_deg: tilt,
                    heading_deg: hdg,
                    sun_manual_override: false,
                    sun_azimuth_deg: 135.0,
                    sun_altitude_deg: 48.0,
                    sun_time_of_day: hr,
                    glazing_reflectivity: cam_refl,
                    sky_dome_intensity: cam_sky,
                    section_box_enabled: sbox,
                });
            }
        }
        self.globe_mode = true;
        self.earth_world.camera.fly_to = None;
        self.camera_tour_playing = true;
        self.camera_tour_segment_idx = 0;
        self.camera_tour_segment_t = 0.0;
        format!(
            "Started 3D Camera Flythrough Tour across {} viewpoints ({:.1}s/leg)",
            self.saved_camera_presets.len(),
            self.camera_tour_leg_secs
        )
    }

    /// Stops any active 3D camera flythrough tour.
    pub fn stop_camera_tour(&mut self) {
        self.camera_tour_playing = false;
    }

    /// Advances active camera flythrough tour by `dt_secs`, smoothly interpolating camera & optics.
    pub fn tick_camera_tour(&mut self, dt_secs: f32) -> bool {
        let n = self.saved_camera_presets.len();
        if !self.camera_tour_playing || n < 2 {
            return false;
        }
        let leg = self.camera_tour_leg_secs.clamp(1.5, 15.0);
        self.camera_tour_segment_t += dt_secs.clamp(0.0, 0.1) / leg;
        while self.camera_tour_segment_t >= 1.0 {
            self.camera_tour_segment_t -= 1.0;
            self.camera_tour_segment_idx = (self.camera_tour_segment_idx + 1) % n;
        }
        let i0 = self.camera_tour_segment_idx % n;
        let i1 = (i0 + 1) % n;
        let t = self.camera_tour_segment_t.clamp(0.0, 1.0);
        let s = t * t * (3.0 - 2.0 * t);

        let a = &self.saved_camera_presets[i0];
        let b = &self.saved_camera_presets[i1];
        let lat = a.lat_deg + (b.lat_deg - a.lat_deg) * s as f64;
        let mut dlon = b.lon_deg - a.lon_deg;
        if dlon > 180.0 {
            dlon -= 360.0;
        } else if dlon < -180.0 {
            dlon += 360.0;
        }
        let lon = a.lon_deg + dlon * s as f64;
        let zoom = a.zoom_level + (b.zoom_level - a.zoom_level) * s;
        let tilt = a.tilt_deg + (b.tilt_deg - a.tilt_deg) * s;
        let mut dhdg = b.heading_deg - a.heading_deg;
        if dhdg > 180.0 {
            dhdg -= 360.0;
        } else if dhdg < -180.0 {
            dhdg += 360.0;
        }
        let hdg = (a.heading_deg + dhdg * s).rem_euclid(360.0);
        let refl = a.glazing_reflectivity + (b.glazing_reflectivity - a.glazing_reflectivity) * s;
        let sky = a.sky_dome_intensity + (b.sky_dome_intensity - a.sky_dome_intensity) * s;
        let hr = a.sun_time_of_day + (b.sun_time_of_day - a.sun_time_of_day) * s;
        let target_id = b.id;

        self.world_map.set_center(lat, lon);
        self.world_map.zoom_level = zoom;
        {
            let cam = &mut self.earth_world.camera;
            cam.tilt_deg = tilt;
            cam.heading_deg = hdg;
            cam.set_glazing_and_sky(refl, sky);
            if !cam.sun_timelapse_playing {
                cam.set_local_sun_hour(hr, lon);
            }
        }
        self.active_saved_camera_id = Some(target_id);
        true
    }

    /// Exports the unified Living Earth City IFCX bundle (`IfcSite` terraform + curved `IfcRoad` +
    /// coastal `IfcBridge` + road-snapped `IfcSpatialZone` + procedural `IfcBuilding` + active BIM)
    /// sealed with a NIST FIPS 180-4 SHA-256 digest.
    pub fn export_living_city_ifcx_bundle(
        &mut self,
        bim_project: &BimProject,
    ) -> Result<String, String> {
        self.ensure_site_tin_generated();
        let base = crate::core::ifcx::IfcxDocument::from_bim_project(
            bim_project,
            Some((self.ground_origin_lat_lon.0, self.ground_origin_lat_lon.1, 0.0)),
            0.0,
            None,
            None,
            None,
        );
        let mut doc = if let Some(ref tin) = self.active_site_tin {
            let overlay = tin.export_ifcx_site_terraform_overlay(
                self.sea_level_m,
                self.terrain_sculpt.total_cut_m3,
                self.terrain_sculpt.total_fill_m3,
                self.terrain_sculpt.stroke_count,
            );
            crate::core::ifcx::IfcxStage::compose_with_site_terraform_overlay(&base, &overlay)
        } else {
            base
        };
        for n in self.city_scene.to_ifcx_nodes("/earth/sites/living_city") {
            doc.add_node(n);
        }
        let json = serde_json::to_string_pretty(&doc).map_err(|e| e.to_string())?;
        let sha = crate::core::Sha256Hasher::digest_hex(json.as_bytes());
        let short_sha = &sha[..sha.len().min(12)];
        let dest = DiskExporter::write_export_file("EigenGraph_Living_City_v087.ifcx", &json)?;
        let m = self.city_scene.district_metrics();
        self.status_message = Some(format!(
            "Exported Living City IFCX ({} nodes, {} Roads/Bridges, {} IfcBuildings, SHA256:{short_sha}) -> {dest}",
            doc.data.len(),
            self.city_scene.roads.len(),
            m.building_count
        ));
        Ok(dest)
    }

    /// Evaluates seismic pounding gaps, urban wind exposure & Venturi channeling, and debris zones
    /// between the active BIM structure and all surrounding neighbors inside `world_index`.
    pub fn refresh_neighborhood_coupling(&mut self, bim_project: &BimProject) {
        if !self.ground_origin_anchored && self.world_index.buildings.is_empty() {
            self.neighborhood_report = crate::core::gis::NeighborhoodAuditReport::default();
            return;
        }
        let (hull, h_m) = crate::core::gis::bim_footprint_hull_m(bim_project);
        let hdg = self
            .active_world_project_rel_path
            .as_deref()
            .and_then(|r| self.world_index.get(r))
            .map(|b| b.heading_deg)
            .unwrap_or(0.0);
        self.neighborhood_report = crate::core::gis::evaluate_neighborhood_coupling(
            self.ground_origin_lat_lon,
            &hull,
            hdg,
            h_m,
            self.active_world_project_rel_path.as_deref(),
            &self.world_index,
        );
    }

    /// Evaluates coupled district multi-hazard metrics (SNI 1726 seismic wave & pounding phase-lag,
    /// ASCE 7 Venturi wind channeling streamlines, 3D flood inundation vs. `IfcSite` TIN contours,
    /// and overall resilience score).
    pub fn refresh_district_hazard(&mut self, bim_project: &BimProject) {
        self.refresh_neighborhood_coupling(bim_project);
        self.district_hazard_report = crate::core::gis::evaluate_district_multi_hazard(
            &self.district_hazard,
            &self.neighborhood_report,
            self.active_site_tin.as_ref(),
            &self.world_index,
            self.ground_origin_lat_lon,
            bim_project,
            &self.city_scene,
        );
    }

    /// Evaluates coupled 3D subsurface stratigraphy, Seed–Idriss liquefaction screening,
    /// 6-DOF Winkler foundation springs, and modal SSI period shift for the active BIM project.
    pub fn refresh_subsurface_ssi(&mut self, bim_project: &BimProject) {
        if bim_project.is_empty() {
            self.last_subsurface_ssi_report = None;
            return;
        }
        let site = self.active_site_coupling();
        match crate::core::geotech::evaluate_coupled_subsurface_ssi_for_bim(
            bim_project,
            &site,
            &self.subsurface_ssi,
        ) {
            Ok(rep) => self.last_subsurface_ssi_report = Some(rep),
            Err(_) => self.last_subsurface_ssi_report = None,
        }
    }

    /// Builds a composed multi-layer `.ifcx` snapshot containing base BIM geometry and active overlays.
    pub fn build_active_layered_ifcx(
        &self,
        bim_project: &BimProject,
        members: &[StructuralMember],
    ) -> crate::core::ifcx::IfcxDocument {
        let site = self.active_site_coupling();
        let heading_deg = self
            .active_world_project_rel_path
            .as_deref()
            .and_then(|r| self.world_index.get(r))
            .map(|b| b.heading_deg)
            .unwrap_or(0.0);
        let hazard_opt = self
            .district_hazard
            .any_active()
            .then_some(&self.district_hazard_report);
        let mut doc = crate::core::ifcx::IfcxDocument::build_layered_snapshot_for_workspace(
            bim_project,
            Some((
                self.ground_origin_lat_lon.0,
                self.ground_origin_lat_lon.1,
                site.elevation_m as f64,
            )),
            heading_deg,
            (!members.is_empty()).then_some(members),
            self.last_retrofit_report.as_ref(),
            self.last_crc_cascade_report.as_ref(),
            self.last_subsurface_ssi_report.as_ref(),
            hazard_opt,
        );
        if let Some(ref replay) = self.last_ground_motion_replay_report {
            doc = crate::core::ifcx::IfcxStage::compose_with_time_history_replay_overlay(
                &doc,
                replay,
            );
            doc = crate::core::ifcx::IfcxStage::compose_with_fragility_loss_overlay(
                &doc,
                replay,
            );
        }
        if let Some(ref shm) = self.last_shm_twin_report {
            doc = crate::core::ifcx::IfcxStage::compose_with_shm_atc20_overlay(&doc, shm);
        }
        if let Some(ref evac) = self.last_evacuation_report {
            doc = crate::core::ifcx::IfcxStage::compose_with_evacuation_lifelines_overlay(
                &doc, evac,
            );
        }
        if self.shm_watchdog.total_packets_ingested > 0 {
            let wd_overlay = self.shm_watchdog.build_ifcx_overlay(bim_project);
            doc = crate::core::ifcx::IfcxStage::compose_with_shm_watchdog_overlay(
                &doc,
                &wd_overlay,
            );
        }
        if let Some(ref mc_rep) = self.last_monte_carlo_report {
            let mc_overlay = mc_rep.build_ifcx_overlay(bim_project);
            doc = crate::core::ifcx::IfcxStage::compose_with_monte_carlo_loss_overlay(
                &doc,
                &mc_overlay,
            );
        }
        if let Some(gov_overlay) = self.collab_state.build_governance_seal_overlay(bim_project) {
            doc = crate::core::ifcx::IfcxStage::compose_with_governance_seal_overlay(
                &doc,
                &gov_overlay,
            );
        }
        if let Some(ref ts_rep) = self.last_trade_study_report {
            let ts_overlay = ts_rep.build_ifcx_overlay(bim_project);
            doc = crate::core::ifcx::IfcxStage::compose_with_trade_study_overlay(&doc, &ts_overlay);
        }
        doc
    }

    /// Captures the current layered `.ifcx` workspace graph as the baseline for visual diffing.
    pub fn capture_ifcx_baseline(
        &mut self,
        bim_project: &BimProject,
        members: &[StructuralMember],
        label: &str,
    ) {
        self.ifcx_baseline_snapshot = Some(self.build_active_layered_ifcx(bim_project, members));
        self.ifcx_baseline_label = label.to_string();
        self.refresh_ifcx_visual_diff(bim_project, members);
    }

    /// Evaluates the multi-layer semantic & geometric diff against the captured baseline snapshot.
    pub fn refresh_ifcx_visual_diff(
        &mut self,
        bim_project: &BimProject,
        members: &[StructuralMember],
    ) {
        if bim_project.is_empty() {
            self.last_ifcx_visual_diff = None;
            return;
        }
        if self.ifcx_baseline_snapshot.is_none() {
            if let Some(ref pre) = self.pre_retrofit_baseline {
                self.ifcx_baseline_snapshot = Some(crate::core::ifcx::IfcxDocument::from_bim_project(
                    pre, None, 0.0, None, None, None,
                ));
                self.ifcx_baseline_label = "Pre-Retrofit Baseline".to_string();
            } else {
                let site = self.active_site_coupling();
                self.ifcx_baseline_snapshot = Some(crate::core::ifcx::IfcxDocument::from_bim_project(
                    bim_project,
                    Some((
                        self.ground_origin_lat_lon.0,
                        self.ground_origin_lat_lon.1,
                        site.elevation_m as f64,
                    )),
                    0.0,
                    None,
                    None,
                    None,
                ));
                self.ifcx_baseline_label = "Base BIM Layer".to_string();
            }
        }
        let target_doc = self.build_active_layered_ifcx(bim_project, members);
        if let Some(ref base_doc) = self.ifcx_baseline_snapshot {
            self.last_ifcx_visual_diff = Some(crate::core::ifcx::IfcxStage::compute_visual_diff(
                base_doc,
                &self.ifcx_baseline_label,
                &target_doc,
                "Active Layered Stage",
            ));
        }
    }

    /// Evaluates autonomous multi-building portfolio `EigenGate` retrofit Pareto optimization.
    pub fn refresh_portfolio_retrofit(
        &mut self,
        bim_project: &BimProject,
        members: &[StructuralMember],
    ) {
        let origin = if self.ground_origin_anchored {
            self.ground_origin_lat_lon
        } else {
            self.world_map.center_lat_lon
        };
        let site = self.active_site_coupling();
        let rep = crate::core::portfolio_retrofit::optimize_district_portfolio_retrofit(
            &self.world_index,
            bim_project,
            self.active_world_project_rel_path.as_deref(),
            members,
            origin,
            &site,
            &self.portfolio_retrofit_config,
        );
        self.portfolio_retrofit_config.active_frontier_index = rep.selected_frontier_idx;
        self.last_portfolio_retrofit_report = Some(rep);
    }

    /// Runs Phase 76 Live SHM Digital Twin, Modal Fingerprint Identification & Automated ATC-20 Placard Triage.
    pub fn run_shm_digital_twin(&mut self, bim_project: &BimProject) -> Result<String, String> {
        let site = self.active_site_coupling();
        let origin = if self.ground_origin_anchored {
            self.ground_origin_lat_lon
        } else {
            self.world_map.center_lat_lon
        };
        let report = crate::core::shm_twin::evaluate_shm_digital_twin_for_bim(
            bim_project,
            &site,
            Some(&self.subsurface_ssi),
            self.last_subsurface_ssi_report.as_ref(),
            self.last_ground_motion_replay_report.as_ref(),
            Some(&self.world_index),
            &self.shm_twin_config,
            origin,
        )?;
        let summary = report.summary.clone();
        self.last_shm_twin_report = Some(report);
        Ok(summary)
    }

    /// Runs Phase 77 Autonomous Multi-Hazard Evacuation Routing & Emergency Lifelines evaluation.
    pub fn run_evacuation_lifeline_routing(
        &mut self,
        bim_project: &BimProject,
    ) -> Result<String, String> {
        let origin = if self.ground_origin_anchored {
            self.ground_origin_lat_lon
        } else {
            self.world_map.center_lat_lon
        };
        self.evacuation_config.overlay_visible = true;
        let report = crate::core::evacuation_routing::evaluate_evacuation_and_lifelines(
            bim_project,
            &self.city_scene,
            self.last_shm_twin_report.as_ref(),
            Some(&self.district_hazard),
            Some(&self.district_hazard_report),
            self.last_subsurface_ssi_report.as_ref(),
            self.active_site_tin.as_ref(),
            Some(&self.world_index),
            &self.evacuation_config,
            origin,
        )?;
        let summary = report.summary.clone();
        self.last_evacuation_report = Some(report);
        Ok(summary)
    }

    /// Steps the Phase 78 Live WebSocket / Simulator SHM Watchdog and triggers closed-loop
    /// ATC-20 placard evaluation + A* evacuation rerouting on structural warning/critical triggers.
    pub fn tick_live_shm_watchdog(
        &mut self,
        dt_s: f64,
        bim_project: &BimProject,
    ) -> crate::core::shm_watchdog::ShmWatchdogTickOutcome {
        let base_f1 = self
            .last_shm_twin_report
            .as_ref()
            .map(|r| r.baseline_freq_1_hz)
            .unwrap_or(2.25);
        let num_stories = bim_project.levels.len().saturating_sub(1).max(1);
        let outcome = self.shm_watchdog.step_live_tick(dt_s, base_f1, num_stories);

        if outcome.should_refresh_shm && !bim_project.is_empty() {
            if let Some(custom_log) = self.shm_watchdog.to_custom_telemetry_log() {
                self.shm_twin_config.custom_telemetry = Some(custom_log);
                self.shm_twin_config.fault_scenario =
                    crate::core::shm_twin::ShmFaultScenario::CustomTelemetryStream;
            }
            if self.run_shm_digital_twin(bim_project).is_ok() {
                let placard = self
                    .last_shm_twin_report
                    .as_ref()
                    .map(|r| r.atc20_placard);
                let mut rerouted = false;
                if outcome.should_reroute_evacuation
                    && placard.is_some_and(|p| p >= crate::core::shm_twin::Atc20Placard::RestrictedYellow)
                    && self.run_evacuation_lifeline_routing(bim_project).is_ok()
                {
                    rerouted = true;
                    self.shm_watchdog.auto_reroute_count += 1;
                }
                if let Some(last_ev) = self.shm_watchdog.events.last_mut() {
                    last_ev.triggered_atc20 = placard;
                    last_ev.triggered_evac_reroute = rerouted;
                }
            }
        }
        outcome
    }

    /// Runs FEMA P-58 Monte Carlo fragility assessment using hardware WebGPU `@compute` when
    /// available on native GPUs, falling back seamlessly to deterministic CPU parity on CI/WASM.
    pub fn run_monte_carlo_fragility_assessment(
        &mut self,
        bim_project: &BimProject,
    ) -> crate::core::gpu_fragility_mc::MonteCarloFragilityReport {
        let replay_opt = self.last_ground_motion_replay_report.as_ref();
        let haz_opt = self
            .district_hazard
            .any_active()
            .then_some(&self.district_hazard_report);
        let ssi_opt = self.last_subsurface_ssi_report.as_ref();
        let report = self
            .webgpu_earth
            .try_run_mc_on_gpu(
                bim_project,
                replay_opt,
                haz_opt,
                ssi_opt,
                &self.monte_carlo_config,
            )
            .unwrap_or_else(|| {
                crate::core::gpu_fragility_mc::run_fema_p58_monte_carlo_cpu(
                    bim_project,
                    replay_opt,
                    haz_opt,
                    ssi_opt,
                    &self.monte_carlo_config,
                )
            });
        self.last_monte_carlo_report = Some(report.clone());
        report
    }

    /// Evaluates the spatial IDW District Risk Field Heatmap draped over `IfcSite` TIN terrain.
    pub fn refresh_district_risk_field(
        &mut self,
        bim_project: &BimProject,
        members: &[StructuralMember],
    ) -> crate::core::ifcx_collab::DistrictRiskFieldReport {
        let origin = if self.ground_origin_anchored {
            self.ground_origin_lat_lon
        } else {
            self.world_map.center_lat_lon
        };
        let rep = crate::core::ifcx_collab::evaluate_district_risk_field(
            &self.collab_state.config,
            origin,
            bim_project,
            members,
            &self.world_index,
            self.active_site_tin.as_ref(),
            self.last_subsurface_ssi_report.as_ref(),
            self.last_shm_twin_report.as_ref(),
            self.last_monte_carlo_report.as_ref(),
            self.last_evacuation_report.as_ref(),
        );
        self.last_risk_field_report = Some(rep.clone());
        rep
    }

    /// Captures a SHA-256 chained IFCX governance checkpoint of all active layers + KPI metrics.
    pub fn create_signed_ifcx_checkpoint(
        &mut self,
        bim_project: &BimProject,
        members: &[StructuralMember],
        label: &str,
    ) -> String {
        let doc = self.build_active_layered_ifcx(bim_project, members);
        let min_eigengate = members.iter().map(|m| m.eigengate).fold(1.0_f64, f64::min);
        let max_dcr_pct = members.iter().map(|m| m.utilization * 100.0).fold(0.0_f64, f64::max);
        let atc20_placard = self
            .last_shm_twin_report
            .as_ref()
            .map(|s| s.atc20_placard.short_label().to_string())
            .unwrap_or_else(|| "GREEN".to_string());
        let mc_pml90_usd = self
            .last_monte_carlo_report
            .as_ref()
            .map(|m| m.p90_loss_usd)
            .unwrap_or(0.0);
        let evacuation_conn_pct = self
            .last_evacuation_report
            .as_ref()
            .map(|e| e.network_connectivity_pct)
            .unwrap_or(100.0);
        let kpi = crate::core::ifcx_collab::IfcxCheckpointKpi {
            min_eigengate,
            max_dcr_pct,
            atc20_placard,
            mc_pml90_usd,
            evacuation_conn_pct,
            node_count: doc.data.len(),
        };
        let disc = self.collab_state.config.active_discipline;
        let cp = self.collab_state.create_checkpoint(label, disc, doc, kpi);
        format!(
            "Created {} '{}' ({}) • Chain SHA-256: {}",
            cp.checkpoint_id,
            cp.label,
            cp.discipline.short_label(),
            cp.short_sha256()
        )
    }

    /// Runs a deterministic Three-Way IFCX Merge between the base checkpoint, current active layer,
    /// and a multi-discipline peer branch revision.
    pub fn run_peer_three_way_ifcx_merge(
        &mut self,
        bim_project: &BimProject,
        members: &[StructuralMember],
    ) -> String {
        let local_doc = self.build_active_layered_ifcx(bim_project, members);
        if self.collab_state.checkpoints.is_empty() {
            let _ = self.create_signed_ifcx_checkpoint(bim_project, members, "Merge Base");
        }
        let (base_doc, base_lbl) = match self.collab_state.checkpoints.first() {
            Some(cp) => (cp.snapshot.clone(), cp.checkpoint_id.clone()),
            None => (local_doc.clone(), "Base".to_string()),
        };
        let peer_disc = self.collab_state.peer_discipline;
        let peer_doc = crate::core::ifcx_collab::synthesize_peer_branch_doc(&base_doc, peer_disc);
        let mut local_edited = local_doc.clone();
        if let Some(node) = local_edited
            .data
            .iter_mut()
            .find(|n| n.attributes.contains_key(crate::core::ifcx::ns::EG_BIM_PROJECT) || n.attributes.contains_key(crate::core::ifcx::ns::BSI_PROP))
        {
            let mut prop = node
                .attributes
                .get(crate::core::ifcx::ns::BSI_PROP)
                .cloned()
                .unwrap_or_else(|| serde_json::json!({}));
            if let Some(obj) = prop.as_object_mut() {
                obj.entry("peer_review_note".to_string())
                    .or_insert_with(|| serde_json::json!("Local Structural: ductile boundary verified"));
                obj.entry("discipline_revision".to_string())
                    .or_insert_with(|| serde_json::json!("STRUCT-R2"));
            }
            node.attributes
                .insert(crate::core::ifcx::ns::BSI_PROP.to_string(), prop);
        }
        let merge = crate::core::ifcx_collab::three_way_merge_ifcx(
            &base_doc,
            &local_edited,
            &peer_doc,
            &base_lbl,
            "Local Structural",
            &self.collab_state.peer_branch_label,
        );
        let msg = merge.summary.clone();
        self.collab_state.last_merge = Some(merge);
        msg
    }

    /// Commits the active resolved 3-way IFCX merge into the SHA-256 checkpoint chain.
    pub fn commit_ifcx_merge_checkpoint(
        &mut self,
        _bim_project: &BimProject,
        members: &[StructuralMember],
        label: Option<&str>,
    ) -> Result<String, String> {
        let node_count = self
            .collab_state
            .last_merge
            .as_ref()
            .map(|m| m.merged_doc.data.len())
            .unwrap_or(0);
        let min_eigengate = members.iter().map(|m| m.eigengate).fold(1.0_f64, f64::min);
        let max_dcr_pct = members
            .iter()
            .map(|m| m.utilization * 100.0)
            .fold(0.0_f64, f64::max);
        let atc20_placard = self
            .last_shm_twin_report
            .as_ref()
            .map(|s| s.atc20_placard.short_label().to_string())
            .unwrap_or_else(|| "GREEN".to_string());
        let mc_pml90_usd = self
            .last_monte_carlo_report
            .as_ref()
            .map(|m| m.p90_loss_usd)
            .unwrap_or(0.0);
        let evacuation_conn_pct = self
            .last_evacuation_report
            .as_ref()
            .map(|e| e.network_connectivity_pct)
            .unwrap_or(100.0);
        let kpi = crate::core::ifcx_collab::IfcxCheckpointKpi {
            min_eigengate,
            max_dcr_pct,
            atc20_placard,
            mc_pml90_usd,
            evacuation_conn_pct,
            node_count,
        };
        self.collab_state
            .commit_last_merge_as_checkpoint(label, kpi)
    }

    /// Evaluates the 6-scenario Parametric Trade-Study Matrix (`EigenGate`, DCR%, Drift, Cost, CO2, PML-90).
    pub fn run_trade_study_analysis(
        &mut self,
        bim_project: &BimProject,
        members: &[StructuralMember],
    ) -> crate::core::trade_study::TradeStudyReport {
        let site = self.active_site_coupling();
        let rep = crate::core::trade_study::run_parametric_trade_study(
            bim_project,
            members,
            &site,
            self.last_subsurface_ssi_report.as_ref(),
            self.last_monte_carlo_report.as_ref(),
            &self.trade_study_config,
        );
        self.last_trade_study_report = Some(rep.clone());
        rep
    }

    /// Evaluates the 10-clause SNI 1726 / SNI 2847 / ASCE 7 / UFC 4-023-03 Permit Compliance Matrix.
    pub fn refresh_permit_compliance(
        &mut self,
        bim_project: &BimProject,
        members: &[StructuralMember],
    ) -> crate::core::trade_study::PermitComplianceReport {
        let site = self.active_site_coupling();
        let haz_opt = self
            .district_hazard
            .any_active()
            .then_some(&self.district_hazard_report);
        let rep = crate::core::trade_study::evaluate_permit_compliance_matrix(
            bim_project,
            members,
            &site,
            self.last_subsurface_ssi_report.as_ref(),
            haz_opt,
            self.last_shm_twin_report.as_ref(),
            self.last_evacuation_report.as_ref(),
            self.last_monte_carlo_report.as_ref(),
            Some(&self.collab_state),
        );
        self.last_permit_report = Some(rep.clone());
        rep
    }

    /// Evaluates Rebar BBS Cut-List Optimization (1D BFD) and Field QA/QC spatial waypoints.
    pub fn run_field_fabrication_audit(
        &mut self,
        bim_project: &BimProject,
    ) -> crate::core::field_fabrication::FieldFabricationReport {
        let rep = crate::core::field_fabrication::evaluate_field_fabrication(
            bim_project,
            &self.field_qaqc_ledger,
            &self.field_fab_config,
        );
        self.last_field_fab_report = Some(rep.clone());
        rep
    }

    /// Evaluates EigenGate Spectral Sensitivity & Optimal Retrofit Advisor for the active BIM model.
    pub fn run_eigengate_sensitivity(
        &mut self,
        bim_project: &BimProject,
    ) -> Option<crate::core::eigengate::EigenGateSensitivityReport> {
        let model = bim_project.to_structural_model();
        if model.elements.len() < 2 || model.nodes.len() < 3 {
            self.last_eigengate_sensitivity = None;
            return None;
        }
        let rep = crate::core::EigenGateEngine::evaluate_sensitivity_and_retrofit_advisor(&model).ok();
        self.last_eigengate_sensitivity = rep.clone();
        rep
    }

    /// Evaluates Branch 2 EigenFlow Non-Linear Woodbury (`P1 -> P2`), Sequential Cascade & Pushover ADRS Capacity Spectrum.
    pub fn run_eigenflow_studio(
        &mut self,
        bim_project: &BimProject,
    ) -> crate::core::eigenflow::EigenFlowStudioReport {
        let site = self.active_site_coupling();
        let rep = crate::core::eigenflow::evaluate_eigenflow_studio(
            bim_project,
            Some(&site),
            &self.eigenflow_config,
        );
        let n_steps = rep.pushover_csm.raw_pushover.steps.len().max(1);
        self.eigenflow_config.active_step_idx =
            self.eigenflow_config.active_step_idx.min(n_steps.saturating_sub(1));
        let n_waves = rep.cascade.waves.len().max(1);
        self.eigenflow_active_cascade_wave =
            self.eigenflow_active_cascade_wave.min(n_waves.saturating_sub(1));
        self.last_eigenflow_report = Some(rep.clone());
        let _ = self.run_eigengate_sensitivity(bim_project);
        rep
    }

    /// Executes the unified 4-pillar closed-loop Eigen-Fusion pipeline and synchronizes
    /// EigenGate sensitivity, EigenFlow cascade overlays, and IFCX stage delta layers.
    pub fn run_eigen_fusion_studio(
        &mut self,
        bim_bus: &mut crate::core::bim::BimCommandBus,
        cfg: &crate::core::eigen_fusion::EigenFusionConfig,
    ) -> Result<crate::core::eigen_fusion::EigenFusionReport, String> {
        let site = self.active_site_coupling();
        let rep = crate::core::eigen_fusion::run_eigen_fusion_pipeline(
            bim_bus,
            &site,
            self.ground_origin_lat_lon,
            cfg,
        )?;
        if let Some(ref ef) = rep.eigenflow_studio {
            self.last_eigenflow_report = Some(ef.clone());
            self.eigenflow_active_cascade_wave = ef.cascade.waves.len().saturating_sub(1);
            self.eigenflow_overlay_visible = true;
        }
        if let Some(ref sens) = rep.sensitivity_report {
            self.last_eigengate_sensitivity = Some(sens.clone());
        } else {
            let _ = self.run_eigengate_sensitivity(&bim_bus.project);
        }
        if cfg.capture_ifcx_delta && rep.total_retrofit_steps > 0 {
            if self.ifcx_stage_stack.is_empty() {
                self.sync_ifcx_base_layer(&bim_bus.project);
            }
            let _ = self.capture_ifcx_delta_layer(
                &bim_bus.project,
                Some("Eigen-Fusion Auto-Retrofit Delta"),
            );
        }
        self.eigen_fusion_overlay_visible = true;
        self.last_eigen_fusion_report = Some(rep.clone());
        Ok(rep)
    }

    /// Evaluates Phase 84 Extreme Events (Blast `UFC 3-340-02` & Fire `ISO 834/EC`) + EigenFlow coupling.
    pub fn run_extreme_events_audit(
        &mut self,
        bim_project: &BimProject,
    ) -> crate::core::extreme_events::ExtremeEventsReport {
        let site = self.active_site_coupling();
        let rep = crate::core::extreme_events::evaluate_extreme_events(
            bim_project,
            Some(&site),
            &self.extreme_events_config,
        );
        self.last_extreme_events_report = Some(rep.clone());
        rep
    }

    /// Evaluates Seismic Base Isolation & Damper (`LRB`, `HDRB`, `FPS`, `FVD`) coupled to active BIM & site.
    pub fn run_isolation_studio(
        &mut self,
        bim_project: &BimProject,
    ) -> crate::core::base_isolation_studio::IsolationStudioReport {
        let site = self.active_site_coupling();
        let rep = crate::core::base_isolation_studio::evaluate_isolation_studio(
            bim_project,
            Some(&site),
            &self.isolation_studio_config,
        );
        self.last_isolation_report = Some(rep.clone());
        rep
    }

    /// Evaluates Wind Aeroelasticity, Facade Cladding Pressure & ISO 10137 Comfort coupled to BIM & site.
    pub fn run_wind_studio(
        &mut self,
        bim_project: &BimProject,
    ) -> crate::core::wind_studio::WindStudioReport {
        let site = self.active_site_coupling();
        let rep = crate::core::wind_studio::evaluate_wind_studio(
            bim_project,
            Some(&site),
            &self.wind_studio_config,
        );
        self.last_wind_report = Some(rep.clone());
        rep
    }

    /// Evaluates Special RC Shear Wall, SBE & Diagonal Coupling Beam coupled to BIM & site.
    pub fn run_shear_wall_studio(
        &mut self,
        bim_project: &BimProject,
    ) -> crate::core::shear_wall_studio::ShearWallStudioReport {
        let site = self.active_site_coupling();
        let rep = crate::core::shear_wall_studio::evaluate_shear_wall_studio(
            bim_project,
            Some(&site),
            &self.shear_wall_studio_config,
        );
        self.last_shear_wall_report = Some(rep.clone());
        rep
    }

    /// Evaluates Steel Seismic Connection, High-Strength Bolts & Panel Zone coupled to BIM & site.
    pub fn run_connection_studio(
        &mut self,
        bim_project: &BimProject,
    ) -> crate::core::connection_studio::ConnectionStudioReport {
        let site = self.active_site_coupling();
        let rep = crate::core::connection_studio::evaluate_connection_studio(
            bim_project,
            Some(&site),
            &self.connection_studio_config,
        );
        self.last_connection_report = Some(rep.clone());
        rep
    }

    /// Evaluates Post-Tensioned / Prestressed Concrete Tendon Drape, Losses & Camber coupled to BIM & site.
    pub fn run_prestress_studio(
        &mut self,
        bim_project: &BimProject,
    ) -> crate::core::prestress_studio::PrestressStudioReport {
        let site = self.active_site_coupling();
        let rep = crate::core::prestress_studio::evaluate_prestress_studio(
            bim_project,
            Some(&site),
            &self.prestress_studio_config,
        );
        self.last_prestress_report = Some(rep.clone());
        rep
    }

    /// Evaluates Composite Deck, Headed Shear Studs & AISC DG11 Vibration coupled to BIM & site.
    pub fn run_composite_studio(
        &mut self,
        bim_project: &BimProject,
    ) -> crate::core::composite_studio::CompositeStudioReport {
        let site = self.active_site_coupling();
        let rep = crate::core::composite_studio::evaluate_composite_studio(
            bim_project,
            Some(&site),
            &self.composite_studio_config,
        );
        self.last_composite_report = Some(rep.clone());
        rep
    }

    /// Evaluates Structural Reliability (`FORM/SORM` beta-index, Sensitivity & FEMA P-58 Fragility) coupled to BIM & site.
    pub fn run_reliability_studio(
        &mut self,
        bim_project: &BimProject,
    ) -> crate::core::reliability_studio::ReliabilityStudioReport {
        let site = self.active_site_coupling();
        let rep = crate::core::reliability_studio::evaluate_reliability_studio(
            bim_project,
            Some(&site),
            &self.reliability_studio_config,
        );
        self.last_reliability_report = Some(rep.clone());
        rep
    }

    /// Evaluates Deep Foundation Pile Group, 6-DOF Winkler Springs & Punching Shear coupled to BIM & site.
    pub fn run_foundation_studio(
        &mut self,
        bim_project: &BimProject,
    ) -> crate::core::foundation_studio::FoundationStudioReport {
        let site = self.active_site_coupling();
        let rep = crate::core::foundation_studio::evaluate_foundation_studio(
            bim_project,
            Some(&site),
            &self.foundation_studio_config,
        );
        self.last_foundation_report = Some(rep.clone());
        rep
    }

    /// Evaluates 4D CPM Sequence, 5D AHSP Cost S-Curve & 6D EN 15978 Carbon LCA coupled to BIM & site.
    pub fn run_construction_lca_studio(
        &mut self,
        bim_project: &BimProject,
    ) -> crate::core::construction_lca_studio::ConstructionLcaStudioReport {
        let site = self.active_site_coupling();
        let rep = crate::core::construction_lca_studio::evaluate_construction_lca_studio(
            bim_project,
            Some(&site),
            &self.construction_lca_config,
        );
        self.last_construction_lca_report = Some(rep.clone());
        rep
    }

    /// Evaluates Site Zoning (`KDB/KLB/KDH/GSB`), 3D Buildable Envelope & Sun Path coupled to BIM & site.
    pub fn run_zoning_agent(
        &mut self,
        bim_project: &BimProject,
    ) -> crate::core::zoning_agent::SiteZoningReport {
        let site = self.active_site_coupling();
        let rep = crate::core::zoning_agent::evaluate_site_zoning(
            bim_project,
            Some(&site),
            &self.zoning_config,
        );
        self.last_zoning_report = Some(rep.clone());
        rep
    }

    /// Evaluates Spatial Programming, Adjacency Matrix & 3D Stack/Pack coupled to Site Zoning envelope.
    pub fn run_spatial_program(
        &mut self,
        bim_project: &BimProject,
    ) -> crate::core::program_agent::SpatialProgramReport {
        if self.last_zoning_report.is_none() {
            let _ = self.run_zoning_agent(bim_project);
        }
        let rep = crate::core::program_agent::evaluate_spatial_program(
            self.last_zoning_report.as_ref(),
            &self.program_config,
        );
        self.last_program_report = Some(rep.clone());
        rep
    }

    /// Evaluates Multi-Option Massing Explorer coupled to Site Zoning, Spatial Program & Earth Hazards.
    pub fn run_massing_study(
        &mut self,
        bim_project: &BimProject,
    ) -> crate::core::massing_agent::MassingStudyReport {
        let zoning = self.run_zoning_agent(bim_project);
        let program = self.run_spatial_program(bim_project);
        let site = self.active_site_coupling();
        let rep = crate::core::massing_agent::evaluate_massing_options(
            &zoning,
            &program,
            &site,
            &self.massing_config,
        );
        self.last_massing_report = Some(rep.clone());
        rep
    }

    /// Executes the chained 6-stage AI Building Design Pipeline from a natural-language brief/RFP.
    pub fn run_design_pipeline(
        &mut self,
        prompt: &str,
        base_bim: &BimProject,
    ) -> (
        crate::core::design_agent::DesignPipelineReport,
        Option<BimProject>,
    ) {
        let site = self.active_site_coupling();
        let (rep, gen_bim) = crate::core::design_agent::execute_chained_design_pipeline(
            prompt,
            base_bim,
            &site,
            &self.zoning_config,
            &self.program_config,
            &self.massing_config,
        );
        self.zoning_config = rep.zoning_config.clone();
        self.program_config = rep.program_config.clone();
        self.massing_config = rep.massing_config.clone();
        self.last_zoning_report = Some(rep.zoning_report.clone());
        self.last_program_report = Some(rep.program_report.clone());
        self.last_massing_report = Some(rep.massing_report.clone());
        self.last_design_pipeline_report = Some(rep.clone());
        (rep, gen_bim)
    }

    /// Evaluates 3D Solar Irradiation, Cast Ground Shadows & SNI 6389 / ASHRAE 90.1 OTTV Envelope.
    pub fn run_solar_envelope(
        &mut self,
        bim_project: &BimProject,
    ) -> crate::core::solar_envelope::SolarEnvelopeReport {
        let site = self.active_site_coupling();
        let rep = crate::core::solar_envelope::evaluate_solar_envelope(
            bim_project,
            Some(&site),
            self.last_massing_report.as_ref(),
            &self.solar_envelope_config,
        );
        self.last_solar_envelope_report = Some(rep.clone());
        rep
    }

    /// Evaluates Interior Daylight Autonomy (`sDA 300/50%`, `ASE 1000,250h`, `DGP`),
    /// LEED v4.1 credits, SNI 6197 lighting energy savings, and room finish / FF&E schedules.
    pub fn run_daylight_interior(
        &mut self,
        bim_project: &BimProject,
    ) -> crate::core::daylight_interior::DaylightInteriorReport {
        let site = self.active_site_coupling();
        let rep = crate::core::daylight_interior::evaluate_daylight_interior(
            bim_project,
            Some(&site),
            self.last_massing_report.as_ref(),
            Some(&self.solar_envelope_config),
            &self.daylight_config,
        );
        self.last_daylight_report = Some(rep.clone());
        rep
    }

    /// Evaluates Building MEP Systems (`HVAC`, `Plumbing`, `Electrical`, `Fire Sprinkler`),
    /// coupling active BIM geometry, site climate & Solar OTTV load into 3D ENU conduits & risers.
    pub fn run_mep_systems(
        &mut self,
        bim_project: &BimProject,
    ) -> crate::core::mep_engine::MepSystemsReport {
        let site = self.active_site_coupling();
        let rep = crate::core::mep_engine::evaluate_mep_systems(
            bim_project,
            Some(&site),
            self.last_solar_envelope_report.as_ref(),
            &self.mep_config,
        );
        self.last_mep_report = Some(rep.clone());
        self.mep_overlay_visible = true;
        self.status_message = Some(rep.summary_verdict.clone());
        rep
    }

    /// Evaluates unified 3D Structure × MEP × Openings clashes and updates BCF issue pins.
    pub fn run_clash_guardrail(
        &mut self,
        bim_project: &BimProject,
    ) -> crate::core::clash_engine::SpatialClashReport {
        if self.last_mep_report.is_none() {
            let _ = self.run_mep_systems(bim_project);
        }
        let mep = self
            .last_mep_report
            .clone()
            .unwrap_or_else(|| self.run_mep_systems(bim_project));
        let rep = crate::core::clash_engine::evaluate_spatial_clashes(
            bim_project,
            &mep,
            &self.clash_config,
        );
        self.last_clash_report = Some(rep.clone());
        self.clash_overlay_visible = true;
        self.status_message = Some(rep.summary_verdict.clone());
        rep
    }

    /// Automatically lowers ceiling plenum drop to clear structural beam soffits and re-audits clashes.
    pub fn auto_resolve_mep_clashes(
        &mut self,
        bim_project: &BimProject,
    ) -> crate::core::clash_engine::SpatialClashReport {
        let initial = self.run_clash_guardrail(bim_project);
        self.mep_config.plenum_drop_below_slab_m = initial.recommended_plenum_drop_m;
        let _ = self.run_mep_systems(bim_project);
        self.run_clash_guardrail(bim_project)
    }

    /// Evaluates road-following Subsurface Urban Utilities (Water, Sewer/Storm, MV Power)
    /// and updates the 3D Underground X-Ray mesh + Demand vs. Supply telemetry.
    pub fn run_urban_utilities(
        &mut self,
        bim_project: &BimProject,
    ) -> crate::core::gis::UrbanUtilitiesReport {
        let site = self.active_site_coupling();
        let rep = crate::core::gis::evaluate_urban_utilities(
            &self.city_scene,
            bim_project,
            self.active_site_tin.as_ref(),
            self.sea_level_m,
            Some(&site),
            &self.urban_utilities_config,
        );
        self.last_urban_utilities_report = Some(rep.clone());
        self.urban_utilities_overlay_visible = true;
        self.status_message = Some(rep.summary_verdict.clone());
        rep
    }

    /// Detects road junctions, updates roundabout/signal geometry, and evaluates HCM Level of Service.
    pub fn run_road_intersections(&mut self) -> crate::core::gis::CityIntersectionNetworkReport {
        self.city_scene.prefer_roundabouts = self.intersection_config.prefer_roundabouts;
        let rep = crate::core::gis::detect_and_evaluate_road_intersections(
            &self.city_scene,
            self.active_site_tin.as_ref(),
            self.sea_level_m,
            &self.intersection_config,
        );
        self.last_intersection_report = Some(rep.clone());
        self.status_message = Some(rep.summary_verdict.clone());
        rep
    }

    /// Promotes a zoned procedural city building (`zone_id_opt`, or highest-GFA zone) into a full
    /// editable 6-DOF OpenBIM `BimProject`, suppressing its shell and recentering the surrounding city.
    pub fn promote_city_zone_to_bim(
        &mut self,
        zone_id_opt: Option<usize>,
    ) -> Option<(crate::core::BimProject, crate::core::gis::CityToBimPromotionSummary)> {
        let target_zone = if let Some(zid) = zone_id_opt {
            self.city_scene.zones.iter().find(|z| z.id == zid).cloned()
        } else {
            self.city_scene
                .zones
                .iter()
                .filter(|z| Some(z.id) != self.city_scene.promoted_zone_id)
                .filter_map(|z| z.synthesize_procedural_building().map(|b| (z, b.gfa_m2)))
                .max_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(z, _)| z.clone())
        }?;

        let (bim, summary) =
            crate::core::gis::promote_city_building_to_bim(&target_zone, self.ground_origin_lat_lon)?;
        self.city_scene.promoted_zone_id = Some(target_zone.id);
        self.city_scene.recenter_origin_enu(target_zone.center_enu_m);
        self.ground_origin_lat_lon = summary.target_lat_lon;
        self.ground_origin_anchored = true;
        self.world_map
            .set_center(summary.target_lat_lon.0, summary.target_lat_lon.1);
        self.last_promotion_summary = Some(summary.clone());
        let _ = self.run_road_intersections();
        self.status_message = Some(summary.summary_line.clone());
        Some((bim, summary))
    }

    /// Replaces an OSM building footprint (`zone_id_opt` or largest unpromoted parcel) with an
    /// Architectural LOD 400 `BimProject`, suppresses its OSM shell, recenters the Earth site,
    /// and auto-grades a flat Cut/Fill foundation pad on the active DEM TIN.
    pub fn replace_osm_footprint_with_lod400_bim(
        &mut self,
        zone_id_opt: Option<usize>,
        bim_bus: &mut crate::core::BimCommandBus,
    ) -> Option<(crate::core::bim::DetailedBuildingReport, crate::core::gis::IfcxGradedPad)> {
        use crate::core::bim::{BuildingPlanShape, DetailedBuildingSpec};
        use crate::core::gis::{OsmBuildingSemantics, OsmRoofShape};

        let sem = if let Some(zid) = zone_id_opt {
            self.last_real_world_semantics
                .iter()
                .find(|s| s.zone_id == zid)
                .cloned()
        } else {
            self.last_real_world_semantics
                .iter()
                .filter(|s| Some(s.zone_id) != self.city_scene.promoted_zone_id)
                .max_by(|a, b| a.footprint_area_m2.total_cmp(&b.footprint_area_m2))
                .cloned()
        }
        .or_else(|| {
            let z = if let Some(zid) = zone_id_opt {
                self.city_scene.zones.iter().find(|z| z.id == zid).cloned()
            } else {
                self.city_scene
                    .zones
                    .iter()
                    .filter(|z| Some(z.id) != self.city_scene.promoted_zone_id)
                    .max_by(|a, b| (a.width_m * a.depth_m).total_cmp(&(b.width_m * b.depth_m)))
                    .cloned()
            }?;
            let typology = match z.kind {
                crate::core::gis::IfcxZoneKind::Commercial => "office",
                crate::core::gis::IfcxZoneKind::Industrial => "warehouse",
                crate::core::gis::IfcxZoneKind::Civic => "commercial",
                _ => "residential",
            };
            let levels = match z.density {
                crate::core::gis::ZoneDensityTier::HighDensity => 6,
                crate::core::gis::ZoneDensityTier::MediumDensity => 3,
                crate::core::gis::ZoneDensityTier::LowDensity => 2,
            };
            let roof_shape = if levels <= 3 {
                OsmRoofShape::Gabled
            } else {
                OsmRoofShape::Flat
            };
            Some(OsmBuildingSemantics {
                way_id: z.id as u64,
                name: z.name.clone(),
                typology: typology.to_string(),
                levels,
                height_m: levels as f32 * 3.5,
                roof_shape,
                roof_slope_deg: roof_shape.default_slope_deg(),
                amenity: String::new(),
                footprint_area_m2: z.width_m * z.depth_m,
                center_enu_m: z.center_enu_m,
                width_m: z.width_m,
                depth_m: z.depth_m,
                rotation_deg: z.rotation_deg,
                zone_id: z.id,
            })
        })?;

        let plan_shape = if sem.footprint_area_m2 >= 480.0 && sem.typology == "office" {
            BuildingPlanShape::LShape
        } else {
            BuildingPlanShape::Rectangular
        };
        let mut spec = DetailedBuildingSpec::for_typology_and_shape(&sem.typology, plan_shape);
        let bays_x = (sem.width_m / 4.8).round().clamp(1.0, 6.0) as usize;
        let bays_y = (sem.depth_m / 4.8).round().clamp(1.0, 6.0) as usize;
        spec.base.project_name = format!("{} (LOD 400)", sem.name);
        spec.base.stories = sem.levels.clamp(1, 10);
        spec.base.bays_x = bays_x;
        spec.base.bays_y = bays_y;
        spec.base.span_x_m = (sem.width_m / bays_x as f64).clamp(3.0, 9.0);
        spec.base.span_y_m = (sem.depth_m / bays_y as f64).clamp(3.0, 9.0);
        spec.base.roof_slope_deg = sem.roof_slope_deg.clamp(0.0, 35.0);
        spec.base.clear_existing = true;
        spec.base.include_roof = true;
        spec.base.include_openings = true;
        spec.include_balcony_canopy = true;
        spec.include_core_stairwell = spec.base.stories >= 2;

        let report = bim_bus.create_detailed_building(&spec).ok()?;
        self.city_scene.promoted_zone_id = Some(sem.zone_id);
        self.city_scene.recenter_origin_enu(sem.center_enu_m);

        let (lat0, lon0) = self.ground_origin_lat_lon;
        let cos_lat = lat0.to_radians().cos().abs().max(0.15);
        let new_lat = (lat0
            + (sem.center_enu_m[1] / crate::core::gis::map_widget::EARTH_RADIUS_METERS).to_degrees())
        .clamp(-85.0, 85.0);
        let new_lon = lon0
            + (sem.center_enu_m[0]
                / (crate::core::gis::map_widget::EARTH_RADIUS_METERS * cos_lat))
                .to_degrees();
        self.ground_origin_lat_lon = (new_lat, new_lon);
        self.ground_origin_anchored = true;
        self.world_map.set_center(new_lat, new_lon);
        self.placing_heading_deg = sem.rotation_deg;
        if let Some(ref rel) = self.active_world_project_rel_path {
            if let Some(proxy) = self
                .world_index
                .buildings
                .iter_mut()
                .find(|b| b.rel_path == *rel)
            {
                proxy.heading_deg = sem.rotation_deg;
                proxy.lat = new_lat;
                proxy.lon = new_lon;
            }
        }

        self.ensure_site_tin_generated();
        let tin = self.active_site_tin.get_or_insert_with(|| {
            crate::core::gis::TinSurfaceMesh::generate_from_dem_preset(
                self.site_tin_preset,
                400.0,
                400.0,
                36,
                36,
                1.0,
            )
        });
        let pad = self.city_scene.auto_grade_building_pad(&bim_bus.project, tin);
        self.show_terrain_contours = true;
        let _ = self.run_road_intersections();
        self.status_message = Some(format!(
            "Replaced OSM '{}' with {}F LOD 400 {} (slope {:.0}°) | Cut {:.0} m³ / Fill {:.0} m³",
            sem.name,
            spec.base.stories,
            sem.typology,
            sem.roof_slope_deg,
            pad.cut_volume_m3,
            pad.fill_volume_m3
        ));
        Some((report, pad))
    }

    /// Synchronizes an incoming peer `.ifcx` delta through the collaborative sync relay buffer
    /// (auto-synthesizing a discipline peer delta if the inbound relay queue is empty).
    pub fn simulate_peer_relay_sync(
        &mut self,
        bim_project: &BimProject,
        members: &[StructuralMember],
    ) -> String {
        let local_doc = self.build_active_layered_ifcx(bim_project, members);
        if self.collab_state.checkpoints.is_empty() {
            let _ = self.create_signed_ifcx_checkpoint(bim_project, members, "Relay Sync Base");
        }
        let base_doc = self
            .collab_state
            .checkpoints
            .first()
            .map(|c| c.snapshot.clone())
            .unwrap_or_else(|| local_doc.clone());

        let mut events = crate::core::web_bridge::collab_relay_poll_events();
        if events.is_empty() {
            let peer_doc = crate::core::ifcx_collab::synthesize_peer_branch_doc(
                &base_doc,
                self.collab_state.peer_discipline,
            );
            crate::core::web_bridge::collab_relay_inject_event(
                crate::core::web_bridge::CollabRelayEvent {
                    peer_author: self.collab_state.peer_branch_label.clone(),
                    discipline: self.collab_state.peer_discipline.short_label().to_string(),
                    checkpoint_id: "RELAY-SYNC".to_string(),
                    payload_json: peer_doc.to_json_pretty(),
                },
            );
            events = crate::core::web_bridge::collab_relay_poll_events();
        }
        let mut last_msg = "No incoming relay deltas.".to_string();
        for ev in events {
            if let Ok(incoming) = crate::core::ifcx::IfcxDocument::parse(&ev.payload_json) {
                last_msg = self.collab_state.ingest_relay_peer_doc(
                    &base_doc,
                    &local_doc,
                    &ev.peer_author,
                    self.collab_state.peer_discipline,
                    &incoming,
                );
            }
        }
        last_msg
    }

    /// Builds frame parameters for the Pure WebGPU `@compute` 60 FPS multi-hazard particle pass.
    pub fn build_hazard_compute_input(
        &self,
        bim_project: &BimProject,
        time_secs: f32,
    ) -> crate::views::webgpu_earth::HazardComputeInput {
        use crate::views::webgpu_earth::{
            HazardComputeInput, HazardComputeParams, HazardObstacleGpu, MAX_GPU_HAZARD_OBSTACLES,
        };
        let enabled = self.monte_carlo_config.gpu_particles_enabled && self.world_map.zoom_level >= 11.5;
        if !enabled {
            return HazardComputeInput::default();
        }
        let mode_flags = match (
            self.district_hazard.seismic_wave_active,
            self.district_hazard.venturi_wind_active,
        ) {
            (true, true) => 3.0_f32,
            (true, false) => 1.0_f32,
            (false, true) => 2.0_f32,
            (false, false) => 3.0_f32,
        };
        let origin = if self.ground_origin_anchored {
            self.ground_origin_lat_lon
        } else {
            self.world_map.center_lat_lon
        };
        let (bmin, bmax) = bim_project
            .plan_extents_mm()
            .unwrap_or(([-7000.0, -6000.0], [7000.0, 6000.0]));
        let active_cx = ((bmin[0] + bmax[0]) * 0.5e-3) as f32;
        let active_cy = ((bmin[1] + bmax[1]) * 0.5e-3) as f32;
        let active_hw = ((bmax[0] - bmin[0]).max(4000.0) * 0.5e-3) as f32;
        let active_hd = ((bmax[1] - bmin[1]).max(4000.0) * 0.5e-3) as f32;

        let mut obstacles = Vec::with_capacity(16);
        obstacles.push(HazardObstacleGpu {
            xy_r_h: [active_cx, active_cy, active_hw.hypot(active_hd).max(8.0), 18.0],
        });
        for b in &self.world_index.buildings {
            if obstacles.len() >= MAX_GPU_HAZARD_OBSTACLES || b.is_unlocated() {
                break;
            }
            let [wx_mm, wy_mm] = crate::core::gis::SlippyMapState::lat_lon_to_world_mm(
                origin, b.lat, b.lon,
            );
            let ex = (wx_mm * 1e-3) as f32;
            let ny = (wy_mm * 1e-3) as f32;
            if ex.hypot(ny) <= 260.0 {
                let rad = b
                    .footprint_local_m
                    .iter()
                    .map(|p| p[0].hypot(p[1]))
                    .fold(8.0_f64, f64::max)
                    .clamp(6.0, 45.0) as f32;
                obstacles.push(HazardObstacleGpu {
                    xy_r_h: [ex, ny, rad, b.total_height_m.max(6.0) as f32],
                });
            }
        }
        let vs30 = self
            .last_subsurface_ssi_report
            .as_ref()
            .map(|s| s.vs30_m_s as f32)
            .unwrap_or(280.0);
        HazardComputeInput {
            enabled: true,
            params: HazardComputeParams {
                time_secs,
                pga_g: self.district_hazard.seismic_pga_g as f32,
                wave_speed_ms: self.district_hazard.wave_speed_ms as f32,
                wave_azimuth_rad: (self.district_hazard.wave_azimuth_deg as f32).to_radians(),
                wind_speed_ms: self.district_hazard.base_wind_ms as f32,
                wind_azimuth_rad: (self.district_hazard.wind_azimuth_deg as f32).to_radians(),
                vs30_ms: vs30,
                particle_count_f32: self.monte_carlo_config.normalized_particle_count() as f32,
                mode_flags_f32: mode_flags,
                domain_radius_m: 140.0,
                obstacle_count_f32: obstacles.len() as f32,
                intensity_scale: 1.0,
                active_cx,
                active_cy,
                active_half_w: active_hw,
                active_half_d: active_hd,
            },
            obstacles,
        }
    }

    /// Launches a non-blocking background Ground-Motion Replay & Async `StructGNN-CRC` worker job.
    pub fn start_async_ground_motion_replay(&mut self, bim_project: &BimProject) {
        let site = self.active_site_coupling();
        let ssi_opt = if self.ground_motion_replay_config.use_ssi_period_coupling {
            self.last_subsurface_ssi_report.clone()
        } else {
            None
        };
        self.replay_async_manager.start_job(
            bim_project.clone(),
            site,
            ssi_opt,
            self.ground_motion_replay_config.clone(),
        );
    }

    /// Polls the active background replay job non-blockingly and commits completed reports.
    pub fn poll_async_ground_motion_replay(&mut self) -> Option<Result<String, String>> {
        let res = self.replay_async_manager.poll()?;
        match res {
            Ok(rep) => {
                let summary = rep.summary.clone();
                if self.replay_anim_playing {
                    self.replay_cursor_time_s = 0.0;
                } else {
                    self.replay_cursor_time_s = rep.peak_time_s;
                }
                self.last_ground_motion_replay_report = Some(rep);
                Some(Ok(summary))
            }
            Err(err) => Some(Err(err)),
        }
    }

    /// Advances the 60 FPS live earthquake playback cursor smoothly by `dt_s`.
    pub fn advance_ground_motion_replay_clock(&mut self, dt_s: f64) {
        let Some(ref rep) = self.last_ground_motion_replay_report else {
            return;
        };
        if !self.replay_anim_playing || rep.total_duration_s <= 0.05 {
            return;
        }
        let step = dt_s.clamp(0.0, 0.05) * (self.ground_motion_replay_config.playback_speed as f64);
        self.replay_cursor_time_s += step;
        if self.replay_cursor_time_s > rep.total_duration_s {
            if self.ground_motion_replay_config.replay_loop {
                self.replay_cursor_time_s = 0.0;
            } else {
                self.replay_cursor_time_s = rep.total_duration_s;
                self.replay_anim_playing = false;
            }
        }
    }

    /// Samples the interpolated earthquake replay frame at the active playback cursor time.
    pub fn current_replay_frame(
        &self,
    ) -> Option<crate::core::ground_motion_replay::GroundMotionReplayFrame> {
        self.last_ground_motion_replay_report
            .as_ref()
            .map(|rep| rep.sample_interpolated(self.replay_cursor_time_s))
    }

    /// Local ground relief offset (meters relative to Earth surface datum `0.0` at anchored origin).
    pub fn local_site_relief_m(&self, lat: f64, lon: f64) -> f64 {
        if !self.show_terrain_contours {
            return 0.0;
        }
        let Some(ref tin) = self.active_site_tin else {
            return 0.0;
        };
        let [east_mm, north_mm] = SlippyMapState::lat_lon_to_world_mm(self.ground_origin_lat_lon, lat, lon);
        let east_m = (east_mm * 0.001) as f32;
        let north_m = (north_mm * 0.001) as f32;
        if east_m.abs() > tin.extent_x_m * 0.5 || north_m.abs() > tin.extent_y_m * 0.5 {
            return 0.0;
        }
        let (ref_z, _) = tin.sample_elevation_and_slope(0.0, 0.0);
        let (local_z, _) = tin.sample_elevation_and_slope(east_m, north_m);
        (local_z - ref_z) as f64
    }
    /// Theme-aware canvas viewport background matching Universal Canvas across all modules.
    pub fn canvas_bg(theme: &MacTheme) -> Color32 {
        if theme.is_dark() {
            Color32::from_rgb(12, 15, 21)
        } else {
            Color32::from_rgb(248, 250, 253)
        }
    }

    /// Unified height calculation used by Universal Canvas, Parametric, and Geometry viewports.
    pub fn preferred_canvas_height(&self, ctx: &egui::Context) -> f32 {
        let vp = MacTheme::viewport_size(ctx);
        let is_mobile = vp.x < MacTheme::MOBILE_BREAKPOINT;
        (vp.y * self.canvas_height_ratio).clamp(if is_mobile { 380.0 } else { 540.0 }, 960.0)
    }

    /// Frosted translucent floating HUD overlay frame (matches Universal Canvas inspector).
    pub fn floating_panel_frame(theme: &MacTheme, is_overlay: bool) -> Frame {
        let fill = if is_overlay {
            if theme.is_dark() {
                Color32::from_rgba_premultiplied(20, 24, 34, 240)
            } else {
                Color32::from_rgba_premultiplied(255, 255, 255, 244)
            }
        } else {
            theme.bg_card
        };

        Frame::new()
            .fill(fill)
            .corner_radius(CornerRadius::same(10))
            .stroke(Stroke::new(1.2, theme.accent_blue.gamma_multiply(0.55)))
            .inner_margin(Margin::same(12))
    }


    // Methods split across cad_ops.rs, interaction.rs, render_layers.rs, and toolbars.rs
    /// Returns `true` when the pointer hovers over the live, unfrozen canvas area (excluding the floating inspector).
    pub fn is_pointer_in_live_canvas(&self, ctx: &egui::Context) -> bool {
        if self.is_frozen {
            return false;
        }
        let Some(pointer) = ctx.input(|i| i.pointer.hover_pos()) else {
            return false;
        };
        let in_canvas = self.last_canvas_rect.is_some_and(|r| r.contains(pointer));
        let in_inspector = self.inspector_open
            && self
                .last_inspector_rect
                .is_some_and(|r| r.contains(pointer));
        in_canvas && !in_inspector
    }

    pub fn active_color(&self) -> Color32 {
        let [r, g, b] = PALETTE_SWATCHES
            .get(self.active_color_idx)
            .map(|(_, c)| *c)
            .unwrap_or([56, 189, 248]);
        Color32::from_rgb(r, g, b)
    }

    pub fn active_color_rgb(&self) -> [u8; 3] {
        PALETTE_SWATCHES
            .get(self.active_color_idx)
            .map(|(_, c)| *c)
            .unwrap_or([56, 189, 248])
    }

    pub fn build_unified_archive(
        &self,
        bim_project: &BimProject,
        members: &[StructuralMember],
        variables: &[ParametricVariable],
        workspace_settings: WorkspaceCanvasSettings,
    ) -> UnifiedWorkspaceArchive {
        UnifiedWorkspaceArchive {
            format_version: "EIGEN-UNIFIED-1.0".to_string(),
            engine_version: env!("CARGO_PKG_VERSION").to_string(),
            project_name: bim_project.project_name.clone(),
            bim_project: bim_project.clone(),
            members: members.to_vec(),
            parametric_variables: variables.to_vec(),
            canvas_entities: self.entities.clone(),
            workspace_settings,
            world_origin_lat_lon: self
                .ground_origin_anchored
                .then_some(self.ground_origin_lat_lon),
            map_center_lat_lon: Some(self.world_map.center_lat_lon),
            map_zoom: Some(self.world_map.zoom_level),
            real_earth_basemap: Some(self.real_earth_basemap),
            active_site_parcel: self.active_site_parcel.clone(),
            ortho_2d_view: Some(self.ortho_2d.clone()),
            design_overrides: Some(self.design_overrides.clone()),
            live_dem_contours_enabled: self.live_dem_contours_enabled,
            live_dem_contour_interval_m: self.live_dem_contour_interval_m,
            live_slope_hazard_enabled: self.live_slope_hazard_enabled,
            globe_mode: self.globe_mode,
            planetary_world: self.earth_world.clone(),
            lifecycle_ops: {
                let mut ops = self.lifecycle_ops.clone();
                ops.site_coupling = self.active_site_coupling();
                ops
            },
            city_scene: self.city_scene.clone(),
            district_hazard: self.district_hazard.clone(),
            subsurface_ssi: self.subsurface_ssi.clone(),
            portfolio_retrofit: self.portfolio_retrofit_config.clone(),
            ground_motion_replay: self.ground_motion_replay_config.clone(),
            shm_digital_twin: self.shm_twin_config.clone(),
            evacuation_routing: self.evacuation_config.clone(),
            shm_watchdog: self.shm_watchdog.config.clone(),
            monte_carlo_config: self.monte_carlo_config.clone(),
            collab_config: self.collab_state.config.clone(),
            trade_study_config: self.trade_study_config.clone(),
            eigenflow_config: self.eigenflow_config.clone(),
            extreme_events_config: self.extreme_events_config.clone(),
            isolation_studio_config: self.isolation_studio_config.clone(),
            wind_studio_config: self.wind_studio_config.clone(),
            shear_wall_studio_config: self.shear_wall_studio_config.clone(),
            connection_studio_config: self.connection_studio_config.clone(),
            prestress_studio_config: self.prestress_studio_config.clone(),
            composite_studio_config: self.composite_studio_config.clone(),
            reliability_studio_config: self.reliability_studio_config.clone(),
            foundation_studio_config: self.foundation_studio_config.clone(),
            construction_lca_config: self.construction_lca_config.clone(),
            zoning_config: self.zoning_config.clone(),
            program_config: self.program_config.clone(),
            massing_config: self.massing_config.clone(),
            solar_envelope_config: self.solar_envelope_config.clone(),
            daylight_config: self.daylight_config.clone(),
            realistic_landscape_enabled: self.realistic_landscape_enabled,
            sea_level_m: self.sea_level_m,
            show_water_surface: self.show_water_surface,
            terrain_sculpt: self.terrain_sculpt.clone(),
            section_box: self.section_box.clone(),
            mep_config: self.mep_config.clone(),
            clash_config: self.clash_config.clone(),
            urban_utilities_config: self.urban_utilities_config.clone(),
            intersection_config: self.intersection_config.clone(),
            visibility_graphics: self.visibility_graphics.clone(),
            ifcx_stage_stack: self.ifcx_stage_stack.clone(),
            ifcx_variant_set: self.ifcx_variant_set.clone(),
            sha256_seal: String::new(),
        }
    }

    /// Exports the entire synchronized workspace as 1 unified `.eigen.json` file.
    pub fn export_unified_file(
        &mut self,
        bim_project: &BimProject,
        members: &[StructuralMember],
        variables: &[ParametricVariable],
        workspace_settings: WorkspaceCanvasSettings,
    ) {
        let archive =
            self.build_unified_archive(bim_project, members, variables, workspace_settings);
        match archive.to_pretty_json() {
            Ok(json) => match DiskExporter::write_export_file(
                "EigenGraph_Unified_Workspace.eigen.json",
                &json,
            ) {
                Ok(dest) => {
                    self.status_message = Some(format!(
                        "Synced 1-file workspace ({} drawings, {} members) -> {dest}",
                        self.entities.len(),
                        members.len()
                    ));
                }
                Err(err) => {
                    self.status_message = Some(format!("Workspace export failed: {err}"));
                }
            },
            Err(err) => {
                self.status_message = Some(format!("Serialization error: {err}"));
            }
        }
    }

    /// Applies a verified unified archive back into the active application state.
    pub fn apply_unified_archive(
        &mut self,
        json_str: &str,
        bim_project: &mut BimProject,
        members: &mut Vec<StructuralMember>,
        variables: &mut Vec<ParametricVariable>,
    ) -> Result<WorkspaceCanvasSettings, String> {
        let archive = UnifiedWorkspaceArchive::from_verified_json(json_str)?;
        self.push_undo();
        *bim_project = archive.bim_project;
        *members = archive.members;
        *variables = archive.parametric_variables;
        self.entities = archive.canvas_entities;
        self.next_entity_id = self
            .entities
            .iter()
            .map(|e| e.id)
            .max()
            .unwrap_or(0)
            .saturating_add(1);
        self.is_frozen = archive.workspace_settings.freeze_by_default;
        self.canvas_height_ratio = archive
            .workspace_settings
            .canvas_height_ratio
            .clamp(0.45, 1.15);
        self.show_grid = archive.workspace_settings.show_grid;
        self.snap_to_grid = archive.workspace_settings.snap_to_grid;
        self.grid_spacing_mm = archive.workspace_settings.grid_spacing_mm.max(100.0);
        self.show_bim_base_layer = archive.workspace_settings.show_bim_base_layer;
        self.show_domain_overlay = archive.workspace_settings.show_domain_overlay;
        self.sync_all_layers = archive.workspace_settings.sync_all_layers;
        self.inspector_open = archive.workspace_settings.show_floating_inspector;
        if let Some(orig) = archive.world_origin_lat_lon {
            self.ground_origin_lat_lon = orig;
            self.ground_origin_anchored = true;
        }
        if let Some(center) = archive.map_center_lat_lon {
            self.world_map.set_center(center.0, center.1);
        }
        if let Some(zoom) = archive.map_zoom {
            self.world_map.zoom_level = zoom.clamp(1.0, 19.0);
        }
        if let Some(basemap) = archive.real_earth_basemap {
            self.real_earth_basemap = basemap;
        }
        if let Some(prev) = self.active_site_parcel.take() {
            if !prev.cleared_osm_way_ids.is_empty() {
                self.earth_osm_cache
                    .restore_suppressed_way_ids(&prev.cleared_osm_way_ids);
            }
        }
        if let Some(parcel) = archive.active_site_parcel {
            self.ground_origin_lat_lon = parcel.anchor_lat_lon;
            self.ground_origin_anchored = true;
            if !parcel.cleared_osm_way_ids.is_empty() {
                let _ = self
                    .earth_osm_cache
                    .suppress_way_ids(&parcel.cleared_osm_way_ids);
            }
            self.active_site_parcel = Some(parcel);
        }
        if let Some(ortho) = archive.ortho_2d_view {
            self.ortho_2d = ortho;
            self.globe_mode = !self.ortho_2d.is_active();
        }
        if let Some(ov) = archive.design_overrides {
            self.design_overrides = ov.sanitized();
        }
        self.live_dem_contours_enabled = archive.live_dem_contours_enabled;
        if archive.live_dem_contour_interval_m > 0.0 {
            self.live_dem_contour_interval_m = archive.live_dem_contour_interval_m.clamp(0.5, 100.0);
        }
        self.live_slope_hazard_enabled = archive.live_slope_hazard_enabled;
        self.terrain_analysis_cache_hash = 0;
        self.globe_mode = archive.globe_mode;
        self.earth_world = archive.planetary_world;
        self.earth_world.recompute_vitals();
        self.lifecycle_ops = archive.lifecycle_ops;
        self.lifecycle_ops.site_coupling = self.active_site_coupling();
        self.city_scene = archive.city_scene;
        self.district_hazard = archive.district_hazard;
        if self.district_hazard.any_active() {
            self.refresh_district_hazard(bim_project);
        } else {
            self.district_hazard_report = crate::core::gis::DistrictMultiHazardReport::default();
        }
        self.subsurface_ssi = archive.subsurface_ssi;
        if self.subsurface_ssi.ssi_coupling_enabled || self.subsurface_ssi.xray_subsurface_visible {
            self.refresh_subsurface_ssi(bim_project);
        } else {
            self.last_subsurface_ssi_report = None;
        }
        self.portfolio_retrofit_config = archive.portfolio_retrofit;
        if self.portfolio_retrofit_config.overlay_visible {
            self.refresh_portfolio_retrofit(bim_project, members);
        } else {
            self.last_portfolio_retrofit_report = None;
        }
        self.ground_motion_replay_config = archive.ground_motion_replay;
        self.shm_twin_config = archive.shm_digital_twin;
        self.last_shm_twin_report = None;
        self.evacuation_config = archive.evacuation_routing;
        self.last_evacuation_report = None;
        self.shm_watchdog = crate::core::shm_watchdog::ShmWatchdogState {
            config: archive.shm_watchdog,
            ..Default::default()
        };
        self.monte_carlo_config = archive.monte_carlo_config;
        self.last_monte_carlo_report = None;
        self.collab_state.config = archive.collab_config;
        self.trade_study_config = archive.trade_study_config;
        self.last_trade_study_report = None;
        self.last_permit_report = None;
        self.eigenflow_config = archive.eigenflow_config;
        self.last_eigenflow_report = None;
        self.eigenflow_active_cascade_wave = 0;
        self.last_eigengate_sensitivity = None;
        self.last_eigen_fusion_report = None;
        self.extreme_events_config = archive.extreme_events_config;
        self.last_extreme_events_report = None;
        self.isolation_studio_config = archive.isolation_studio_config;
        self.last_isolation_report = None;
        self.wind_studio_config = archive.wind_studio_config;
        self.last_wind_report = None;
        self.shear_wall_studio_config = archive.shear_wall_studio_config;
        self.last_shear_wall_report = None;
        self.connection_studio_config = archive.connection_studio_config;
        self.last_connection_report = None;
        self.prestress_studio_config = archive.prestress_studio_config;
        self.last_prestress_report = None;
        self.composite_studio_config = archive.composite_studio_config;
        self.last_composite_report = None;
        self.reliability_studio_config = archive.reliability_studio_config;
        self.last_reliability_report = None;
        self.foundation_studio_config = archive.foundation_studio_config;
        self.last_foundation_report = None;
        self.construction_lca_config = archive.construction_lca_config;
        self.last_construction_lca_report = None;
        self.zoning_config = archive.zoning_config;
        self.last_zoning_report = None;
        self.program_config = archive.program_config;
        self.last_program_report = None;
        self.massing_config = archive.massing_config;
        self.last_massing_report = None;
        self.last_design_pipeline_report = None;
        self.solar_envelope_config = archive.solar_envelope_config;
        self.last_solar_envelope_report = None;
        self.daylight_config = archive.daylight_config;
        self.last_daylight_report = None;
        self.realistic_landscape_enabled = archive.realistic_landscape_enabled;
        self.sea_level_m = archive.sea_level_m;
        self.show_water_surface = archive.show_water_surface;
        self.terrain_sculpt = archive.terrain_sculpt;
        self.terrain_sculpt_undo_stack.clear();
        self.section_box = archive.section_box;
        self.mep_config = archive.mep_config;
        self.last_mep_report = None;
        self.clash_config = archive.clash_config;
        self.last_clash_report = None;
        self.urban_utilities_config = archive.urban_utilities_config;
        self.last_urban_utilities_report = None;
        self.intersection_config = archive.intersection_config;
        self.last_intersection_report = None;
        self.last_promotion_summary = None;
        self.visibility_graphics = archive.visibility_graphics;
        self.ifcx_stage_stack = archive.ifcx_stage_stack;
        self.ifcx_variant_set = archive.ifcx_variant_set;
        if self.collab_state.config.risk_heatmap_visible {
            let _ = self.refresh_district_risk_field(bim_project, members);
        } else {
            self.last_risk_field_report = None;
        }
        self.status_message = Some(format!(
            "Imported verified 1-file workspace '{}' ({} canvas objects)",
            archive.project_name,
            self.entities.len()
        ));
        Ok(archive.workspace_settings)
    }

    /// Exports only the active module's entities when the user explicitly chooses to split files.
    pub fn export_split_module_file(&mut self, pillar: NavigationPillar) {
        let badge = pillar.badge();
        let layer_entities: Vec<CanvasEntity> = self
            .entities
            .iter()
            .filter(|e| e.pillar_badge == badge)
            .cloned()
            .collect();
        let payload = ModuleLayerSplitExport {
            format_version: "EIGEN-LAYER-SPLIT-1.0".to_string(),
            pillar_badge: badge.to_string(),
            pillar_name: pillar.clean_name().to_string(),
            entities: layer_entities,
        };
        match serde_json::to_string_pretty(&payload) {
            Ok(json) => {
                let filename = format!("EigenGraph_Layer_{badge}.json");
                match DiskExporter::write_export_file(&filename, &json) {
                    Ok(dest) => {
                        self.status_message = Some(format!(
                            "Split module layer [{badge}] exported -> {dest}"
                        ));
                    }
                    Err(err) => {
                        self.status_message = Some(format!("Split export failed: {err}"));
                    }
                }
            }
            Err(err) => {
                self.status_message = Some(format!("Split serialization failed: {err}"));
            }
        }
    }

    /// Exports synchronized canvas entities and BIM grids to vector SVG (honoring Visibility/Graphics & CAD layers).
    pub fn export_svg(&self, bim_project: &BimProject, active_pillar: NavigationPillar) -> String {
        let mut svg = String::from(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"-2000 -11500 16000 13500\" width=\"1200\" height=\"900\" style=\"background:#0f1117\">\n",
        );
        svg.push_str(&format!(
            "  <!-- EigenGraph Unified Canvas | Active Pillar: {} -->\n",
            active_pillar.clean_name()
        ));
        if self.visibility_graphics.bim.show_grid_and_axes {
            for g in &bim_project.grids {
                svg.push_str(&format!(
                    "  <line data-layer=\"S-GRID\" x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"#38bdf8\" stroke-opacity=\"0.35\" stroke-width=\"18\" stroke-dasharray=\"180,120\"/>\n",
                    g.start.0, -g.start.1, g.end.0, -g.end.1
                ));
            }
        }
        if self.visibility_graphics.bim.show_walls {
            for w in &bim_project.walls {
                svg.push_str(&format!(
                    "  <line data-layer=\"S-WALL\" x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"#94a3b8\" stroke-width=\"{:.1}\"/>\n",
                    w.start.0, -w.start.1, w.end.0, -w.end.1, w.thickness_mm.max(80.0)
                ));
            }
        }
        for ent in &self.entities {
            if !self.visibility_graphics.is_cad_layer_visible(&ent.layer_id) {
                continue;
            }
            if !self.sync_all_layers && ent.pillar_badge != active_pillar.badge() {
                continue;
            }
            let layer_tag = if ent.layer_id.trim().is_empty() {
                "0-Sketch"
            } else {
                ent.layer_id.trim()
            };
            let layer_attr = layer_tag
                .replace('&', "&amp;")
                .replace('"', "&quot;")
                .replace('<', "&lt;");
            let [r, g, b] = if self.visibility_graphics.color_by_layer {
                self.visibility_graphics
                    .layer_color_rgb(layer_tag)
                    .unwrap_or(ent.color_rgb)
            } else {
                ent.color_rgb
            };
            let col = format!("rgb({r},{g},{b})");
            let sw = ent.stroke_width * 24.0;
            match &ent.kind {
                CanvasShapeKind::Line { start_mm, end_mm }
                | CanvasShapeKind::Dimension { start_mm, end_mm }
                | CanvasShapeKind::BreakLine { start_mm, end_mm }
                | CanvasShapeKind::RadialDim { center_mm: start_mm, edge_mm: end_mm } => {
                    svg.push_str(&format!(
                        "  <line data-layer=\"{layer_attr}\" x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{col}\" stroke-width=\"{sw:.1}\"/>\n",
                        start_mm[0], -start_mm[1], end_mm[0], -end_mm[1]
                    ));
                }
                CanvasShapeKind::CenterLine { start_mm, end_mm } => {
                    svg.push_str(&format!(
                        "  <line data-layer=\"{layer_attr}\" x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{col}\" stroke-width=\"{sw:.1}\" stroke-dasharray=\"360,90,80,90\"/>\n",
                        start_mm[0], -start_mm[1], end_mm[0], -end_mm[1]
                    ));
                }
                CanvasShapeKind::SectionMark { start_mm, end_mm, label } => {
                    let safe = label.replace('&', "&amp;").replace('<', "&lt;");
                    svg.push_str(&format!(
                        "  <line data-layer=\"{layer_attr}\" x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{col}\" stroke-width=\"{:.1}\" stroke-dasharray=\"400,120,80,120\"/>\n  <text data-layer=\"{layer_attr}\" x=\"{:.1}\" y=\"{:.1}\" fill=\"{col}\" font-size=\"240\" font-family=\"monospace\">{safe}</text>\n",
                        start_mm[0], -start_mm[1], end_mm[0], -end_mm[1], sw * 1.6, start_mm[0], -start_mm[1]
                    ));
                }
                CanvasShapeKind::AngularDim { vertex_mm, arm1_mm, arm2_mm } => {
                    svg.push_str(&format!(
                        "  <polyline data-layer=\"{layer_attr}\" fill=\"none\" stroke=\"{col}\" stroke-width=\"{sw:.1}\" points=\"{:.1},{:.1} {:.1},{:.1} {:.1},{:.1}\"/>\n",
                        arm1_mm[0], -arm1_mm[1], vertex_mm[0], -vertex_mm[1], arm2_mm[0], -arm2_mm[1]
                    ));
                }
                CanvasShapeKind::SpotElevation { pos_mm, elev_m } => {
                    svg.push_str(&format!(
                        "  <circle data-layer=\"{layer_attr}\" cx=\"{:.1}\" cy=\"{:.1}\" r=\"180\" fill=\"none\" stroke=\"{col}\" stroke-width=\"{sw:.1}\"/>\n  <text data-layer=\"{layer_attr}\" x=\"{:.1}\" y=\"{:.1}\" fill=\"{col}\" font-size=\"220\" font-family=\"monospace\">EL {elev_m:+.2}m</text>\n",
                        pos_mm[0], -pos_mm[1], pos_mm[0] + 220.0, -pos_mm[1]
                    ));
                }
                CanvasShapeKind::SlopeArrow { start_mm, end_mm, slope_pct } => {
                    svg.push_str(&format!(
                        "  <line data-layer=\"{layer_attr}\" x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{col}\" stroke-width=\"{sw:.1}\"/>\n  <text data-layer=\"{layer_attr}\" x=\"{:.1}\" y=\"{:.1}\" fill=\"{col}\" font-size=\"210\" font-family=\"monospace\">i={slope_pct:.1}%</text>\n",
                        start_mm[0], -start_mm[1], end_mm[0], -end_mm[1], 0.5*(start_mm[0]+end_mm[0]), -0.5*(start_mm[1]+end_mm[1])
                    ));
                }
                CanvasShapeKind::ElevationMark { pos_mm, label, .. } => {
                    let safe = label.replace('&', "&amp;").replace('<', "&lt;");
                    svg.push_str(&format!(
                        "  <circle data-layer=\"{layer_attr}\" cx=\"{:.1}\" cy=\"{:.1}\" r=\"240\" fill=\"none\" stroke=\"{col}\" stroke-width=\"{sw:.1}\"/>\n  <text data-layer=\"{layer_attr}\" x=\"{:.1}\" y=\"{:.1}\" fill=\"{col}\" font-size=\"210\" font-family=\"monospace\" text-anchor=\"middle\">{safe}</text>\n",
                        pos_mm[0], -pos_mm[1], pos_mm[0], -pos_mm[1] + 70.0
                    ));
                }
                CanvasShapeKind::DetailCallout { min_mm, max_mm, ref_label } => {
                    let x = min_mm[0].min(max_mm[0]);
                    let y = (-max_mm[1]).min(-min_mm[1]);
                    let w = (max_mm[0] - min_mm[0]).abs();
                    let h = (max_mm[1] - min_mm[1]).abs();
                    let safe = ref_label.replace('&', "&amp;").replace('<', "&lt;");
                    svg.push_str(&format!(
                        "  <rect data-layer=\"{layer_attr}\" x=\"{x:.1}\" y=\"{y:.1}\" width=\"{w:.1}\" height=\"{h:.1}\" rx=\"180\" fill=\"none\" stroke=\"{col}\" stroke-width=\"{sw:.1}\" stroke-dasharray=\"260,120\"/>\n  <text data-layer=\"{layer_attr}\" x=\"{:.1}\" y=\"{:.1}\" fill=\"{col}\" font-size=\"220\" font-family=\"monospace\">{safe}</text>\n",
                        x, y - 120.0
                    ));
                }
                CanvasShapeKind::MatchLine { start_mm, end_mm } => {
                    svg.push_str(&format!(
                        "  <line data-layer=\"{layer_attr}\" x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{col}\" stroke-width=\"{:.1}\" stroke-dasharray=\"460,180\"/>\n  <text data-layer=\"{layer_attr}\" x=\"{:.1}\" y=\"{:.1}\" fill=\"{col}\" font-size=\"210\" font-family=\"monospace\">MATCHLINE</text>\n",
                        start_mm[0], -start_mm[1], end_mm[0], -end_mm[1], sw * 1.8, 0.5*(start_mm[0]+end_mm[0]), -0.5*(start_mm[1]+end_mm[1])
                    ));
                }
                CanvasShapeKind::NorthArrow { pos_mm, .. } => {
                    svg.push_str(&format!(
                        "  <circle data-layer=\"{layer_attr}\" cx=\"{:.1}\" cy=\"{:.1}\" r=\"300\" fill=\"none\" stroke=\"{col}\" stroke-width=\"{sw:.1}\"/>\n  <text data-layer=\"{layer_attr}\" x=\"{:.1}\" y=\"{:.1}\" fill=\"{col}\" font-size=\"260\" font-family=\"monospace\" text-anchor=\"middle\">N</text>\n",
                        pos_mm[0], -pos_mm[1], pos_mm[0], -pos_mm[1] - 340.0
                    ));
                }
                CanvasShapeKind::RoomTag { pos_mm, name, number, area_m2 } => {
                    let safe_n = name.replace('&', "&amp;").replace('<', "&lt;");
                    let safe_num = number.replace('&', "&amp;").replace('<', "&lt;");
                    svg.push_str(&format!(
                        "  <rect data-layer=\"{layer_attr}\" x=\"{:.1}\" y=\"{:.1}\" width=\"1600\" height=\"760\" fill=\"none\" stroke=\"{col}\" stroke-width=\"{sw:.1}\"/>\n  <text data-layer=\"{layer_attr}\" x=\"{:.1}\" y=\"{:.1}\" fill=\"{col}\" font-size=\"210\" font-family=\"monospace\" text-anchor=\"middle\">{safe_n} {safe_num} ({area_m2:.1}m2)</text>\n",
                        pos_mm[0] - 800.0, -pos_mm[1] - 380.0, pos_mm[0], -pos_mm[1] + 60.0
                    ));
                }
                CanvasShapeKind::DoorSwing { hinge_mm, latch_mm } => {
                    svg.push_str(&format!(
                        "  <line data-layer=\"{layer_attr}\" x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{col}\" stroke-width=\"{sw:.1}\"/>\n",
                        hinge_mm[0], -hinge_mm[1], latch_mm[0], -latch_mm[1]
                    ));
                }
                CanvasShapeKind::StairRun { start_mm, end_mm } => {
                    svg.push_str(&format!(
                        "  <line data-layer=\"{layer_attr}\" x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{col}\" stroke-width=\"{sw:.1}\"/>\n  <text data-layer=\"{layer_attr}\" x=\"{:.1}\" y=\"{:.1}\" fill=\"{col}\" font-size=\"200\" font-family=\"monospace\">UP</text>\n",
                        start_mm[0], -start_mm[1], end_mm[0], -end_mm[1], start_mm[0], -start_mm[1]
                    ));
                }
                CanvasShapeKind::InsulationBatt { start_mm, end_mm } => {
                    svg.push_str(&format!(
                        "  <line data-layer=\"{layer_attr}\" x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{col}\" stroke-width=\"{:.1}\" stroke-dasharray=\"120,80\"/>\n",
                        start_mm[0], -start_mm[1], end_mm[0], -end_mm[1], sw * 1.4
                    ));
                }
                CanvasShapeKind::XLine { base_mm, dir_mm } => {
                    let dx = dir_mm[0] - base_mm[0];
                    let dy = dir_mm[1] - base_mm[1];
                    let l = dx.hypot(dy).max(1.0);
                    let ux = dx / l * 25_000.0;
                    let uy = dy / l * 25_000.0;
                    svg.push_str(&format!(
                        "  <line data-layer=\"{layer_attr}\" x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{col}\" stroke-width=\"{:.1}\" stroke-dasharray=\"260,120\"/>\n",
                        base_mm[0] - ux, -(base_mm[1] - uy), base_mm[0] + ux, -(base_mm[1] + uy), sw * 0.7
                    ));
                }
                CanvasShapeKind::Ray { start_mm, through_mm } => {
                    let dx = through_mm[0] - start_mm[0];
                    let dy = through_mm[1] - start_mm[1];
                    let l = dx.hypot(dy).max(1.0);
                    let ux = dx / l * 25_000.0;
                    let uy = dy / l * 25_000.0;
                    svg.push_str(&format!(
                        "  <line data-layer=\"{layer_attr}\" x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{col}\" stroke-width=\"{:.1}\" stroke-dasharray=\"260,120\"/>\n",
                        start_mm[0], -start_mm[1], start_mm[0] + ux, -(start_mm[1] + uy), sw * 0.7
                    ));
                }
                CanvasShapeKind::NodePoint { pos_mm } => {
                    svg.push_str(&format!(
                        "  <circle data-layer=\"{layer_attr}\" cx=\"{:.1}\" cy=\"{:.1}\" r=\"120\" fill=\"none\" stroke=\"{col}\" stroke-width=\"{sw:.1}\"/>\n",
                        pos_mm[0], -pos_mm[1]
                    ));
                }
                CanvasShapeKind::Donut { center_mm, inner_r_mm, outer_r_mm } => {
                    let mid_r = 0.5 * (inner_r_mm + outer_r_mm);
                    let thick = (outer_r_mm - inner_r_mm).abs().max(20.0);
                    svg.push_str(&format!(
                        "  <circle data-layer=\"{layer_attr}\" cx=\"{:.1}\" cy=\"{:.1}\" r=\"{mid_r:.1}\" fill=\"none\" stroke=\"{col}\" stroke-width=\"{thick:.1}\" stroke-opacity=\"0.75\"/>\n",
                        center_mm[0], -center_mm[1]
                    ));
                }
                CanvasShapeKind::Wipeout { min_mm, max_mm } => {
                    let x = min_mm[0].min(max_mm[0]);
                    let y = (-max_mm[1]).min(-min_mm[1]);
                    let w = (max_mm[0] - min_mm[0]).abs();
                    let h = (max_mm[1] - min_mm[1]).abs();
                    svg.push_str(&format!(
                        "  <rect data-layer=\"{layer_attr}\" x=\"{x:.1}\" y=\"{y:.1}\" width=\"{w:.1}\" height=\"{h:.1}\" fill=\"#0b1220\" fill-opacity=\"0.92\" stroke=\"{col}\" stroke-width=\"{:.1}\" stroke-dasharray=\"120,80\"/>\n",
                        sw * 0.6
                    ));
                }
                CanvasShapeKind::MText { pos_mm, text } => {
                    let safe = text.replace('&', "&amp;").replace('<', "&lt;");
                    svg.push_str(&format!(
                        "  <text data-layer=\"{layer_attr}\" x=\"{:.1}\" y=\"{:.1}\" fill=\"{col}\" font-size=\"230\" font-family=\"monospace\">{safe}</text>\n",
                        pos_mm[0], -pos_mm[1]
                    ));
                }
                CanvasShapeKind::LeaderNote { tip_mm, tail_mm, text } => {
                    let safe = text.replace('&', "&amp;").replace('<', "&lt;");
                    svg.push_str(&format!(
                        "  <line data-layer=\"{layer_attr}\" x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{col}\" stroke-width=\"{sw:.1}\"/>\n  <text data-layer=\"{layer_attr}\" x=\"{:.1}\" y=\"{:.1}\" fill=\"{col}\" font-size=\"240\" font-family=\"monospace\">{safe}</text>\n",
                        tip_mm[0], -tip_mm[1], tail_mm[0], -tail_mm[1], tail_mm[0], -tail_mm[1]
                    ));
                }
                CanvasShapeKind::Rectangle { min_mm, max_mm }
                | CanvasShapeKind::HatchRegion { min_mm, max_mm, .. }
                | CanvasShapeKind::RevisionCloud { min_mm, max_mm, .. } => {
                    let x = min_mm[0].min(max_mm[0]);
                    let y = (-max_mm[1]).min(-min_mm[1]);
                    let w = (max_mm[0] - min_mm[0]).abs();
                    let h = (max_mm[1] - min_mm[1]).abs();
                    let dash = if matches!(ent.kind, CanvasShapeKind::RevisionCloud { .. }) {
                        " stroke-dasharray=\"180,100\""
                    } else {
                        ""
                    };
                    let fill = if matches!(ent.kind, CanvasShapeKind::HatchRegion { .. }) {
                        format!("{col}\" fill-opacity=\"0.14")
                    } else {
                        "none".to_string()
                    };
                    svg.push_str(&format!(
                        "  <rect data-layer=\"{layer_attr}\" x=\"{x:.1}\" y=\"{y:.1}\" width=\"{w:.1}\" height=\"{h:.1}\" fill=\"{fill}\" stroke=\"{col}\" stroke-width=\"{sw:.1}\"{dash}/>\n"
                    ));
                }
                CanvasShapeKind::Polygon { center_mm, radius_mm, sides } => {
                    let pts: Vec<String> = cad_ops::regular_polygon_points(*center_mm, *radius_mm, *sides)
                        .iter()
                        .map(|p| format!("{:.1},{:.1}", p[0], -p[1]))
                        .collect();
                    svg.push_str(&format!(
                        "  <polygon data-layer=\"{layer_attr}\" fill=\"none\" stroke=\"{col}\" stroke-width=\"{sw:.1}\" points=\"{}\"/>\n",
                        pts.join(" ")
                    ));
                }
                CanvasShapeKind::Ellipse { center_mm, rx_mm, ry_mm } => {
                    svg.push_str(&format!(
                        "  <ellipse data-layer=\"{layer_attr}\" cx=\"{:.1}\" cy=\"{:.1}\" rx=\"{:.1}\" ry=\"{:.1}\" fill=\"none\" stroke=\"{col}\" stroke-width=\"{sw:.1}\"/>\n",
                        center_mm[0], -center_mm[1], rx_mm, ry_mm
                    ));
                }
                CanvasShapeKind::Arc { start_mm, mid_mm, end_mm } => {
                    let pts: Vec<String> = cad_ops::circumcircle_arc_points(*start_mm, *mid_mm, *end_mm, 24)
                        .iter()
                        .map(|p| format!("{:.1},{:.1}", p[0], -p[1]))
                        .collect();
                    svg.push_str(&format!(
                        "  <polyline data-layer=\"{layer_attr}\" fill=\"none\" stroke=\"{col}\" stroke-width=\"{sw:.1}\" points=\"{}\"/>\n",
                        pts.join(" ")
                    ));
                }
                CanvasShapeKind::Spline { control_pts_mm } => {
                    let pts: Vec<String> = cad_ops::catmull_rom_spline_points(control_pts_mm, 10)
                        .iter()
                        .map(|p| format!("{:.1},{:.1}", p[0], -p[1]))
                        .collect();
                    svg.push_str(&format!(
                        "  <polyline data-layer=\"{layer_attr}\" fill=\"none\" stroke=\"{col}\" stroke-width=\"{sw:.1}\" points=\"{}\"/>\n",
                        pts.join(" ")
                    ));
                }
                CanvasShapeKind::Polyline { points_mm, closed } => {
                    if points_mm.len() >= 2 {
                        let pts: Vec<String> = points_mm
                            .iter()
                            .map(|p| format!("{:.1},{:.1}", p[0], -p[1]))
                            .collect();
                        let tag = if *closed { "polygon" } else { "polyline" };
                        svg.push_str(&format!(
                            "  <{tag} data-layer=\"{layer_attr}\" fill=\"none\" stroke=\"{col}\" stroke-width=\"{sw:.1}\" points=\"{}\"/>\n",
                            pts.join(" ")
                        ));
                    }
                }
                CanvasShapeKind::Circle {
                    center_mm,
                    radius_mm,
                } => {
                    svg.push_str(&format!(
                        "  <circle data-layer=\"{layer_attr}\" cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\" fill=\"none\" stroke=\"{col}\" stroke-width=\"{sw:.1}\"/>\n",
                        center_mm[0], -center_mm[1], radius_mm
                    ));
                }
                CanvasShapeKind::Freehand { points_mm } => {
                    if points_mm.len() >= 2 {
                        let pts: Vec<String> = points_mm
                            .iter()
                            .map(|p| format!("{:.1},{:.1}", p[0], -p[1]))
                            .collect();
                        svg.push_str(&format!(
                            "  <polyline data-layer=\"{layer_attr}\" fill=\"none\" stroke=\"{col}\" stroke-width=\"{sw:.1}\" points=\"{}\"/>\n",
                            pts.join(" ")
                        ));
                    }
                }
                CanvasShapeKind::Callout { pos_mm, text } => {
                    let safe = text.replace('&', "&amp;").replace('<', "&lt;");
                    svg.push_str(&format!(
                        "  <text data-layer=\"{layer_attr}\" x=\"{:.1}\" y=\"{:.1}\" fill=\"{col}\" font-size=\"260\" font-family=\"monospace\">{safe}</text>\n",
                        pos_mm[0], -pos_mm[1]
                    ));
                }
            }
        }
        svg.push_str("</svg>\n");
        svg
    }

    /// Builds an IFCX-native 2D drafting layer & entity overlay from `VisibilityGraphicsState`
    /// and `entities`. When `visible_only` is true, entities on hidden CAD layers are omitted.
    pub fn build_ifcx_drafting_overlay(
        &self,
        visible_only: bool,
    ) -> crate::core::ifcx::IfcxDraftingSketchOverlay {
        let layers = self
            .visibility_graphics
            .cad_layers
            .iter()
            .map(|l| crate::core::ifcx::IfcxDraftingLayer {
                id: l.id.clone(),
                name: l.name.clone(),
                visible: l.visible,
                locked: l.locked,
                color_rgb: l.color_rgb,
            })
            .collect();

        let entities = self
            .entities
            .iter()
            .filter(|e| !visible_only || self.visibility_graphics.is_cad_layer_visible(&e.layer_id))
            .map(|e| {
                let layer_id = if e.layer_id.trim().is_empty() {
                    "0-Sketch".to_string()
                } else {
                    e.layer_id.trim().to_string()
                };
                let geometry = match &e.kind {
                    CanvasShapeKind::Freehand { points_mm } => {
                        crate::core::ifcx::IfcxDraftingShape2D::Freehand {
                            points_mm: points_mm.clone(),
                        }
                    }
                    CanvasShapeKind::Polyline { points_mm, closed } => {
                        let mut pts = points_mm.clone();
                        if *closed && pts.len() >= 3 {
                            pts.push(pts[0]);
                        }
                        crate::core::ifcx::IfcxDraftingShape2D::Freehand { points_mm: pts }
                    }
                    CanvasShapeKind::Polygon { center_mm, radius_mm, sides } => {
                        let mut pts = cad_ops::regular_polygon_points(*center_mm, *radius_mm, *sides);
                        if let Some(&first) = pts.first() {
                            pts.push(first);
                        }
                        crate::core::ifcx::IfcxDraftingShape2D::Freehand { points_mm: pts }
                    }
                    CanvasShapeKind::Ellipse { center_mm, rx_mm, ry_mm } => {
                        let pts = (0..=32)
                            .map(|i| {
                                let a = (i as f64 / 32.0) * std::f64::consts::TAU;
                                [center_mm[0] + rx_mm * a.cos(), center_mm[1] + ry_mm * a.sin()]
                            })
                            .collect();
                        crate::core::ifcx::IfcxDraftingShape2D::Freehand { points_mm: pts }
                    }
                    CanvasShapeKind::Arc { start_mm, mid_mm, end_mm } => {
                        crate::core::ifcx::IfcxDraftingShape2D::Freehand {
                            points_mm: cad_ops::circumcircle_arc_points(*start_mm, *mid_mm, *end_mm, 24),
                        }
                    }
                    CanvasShapeKind::Spline { control_pts_mm } => {
                        crate::core::ifcx::IfcxDraftingShape2D::Freehand {
                            points_mm: cad_ops::catmull_rom_spline_points(control_pts_mm, 10),
                        }
                    }
                    CanvasShapeKind::HatchRegion { min_mm, max_mm, .. }
                    | CanvasShapeKind::RevisionCloud { min_mm, max_mm, .. } => {
                        crate::core::ifcx::IfcxDraftingShape2D::Rectangle {
                            min_mm: *min_mm,
                            max_mm: *max_mm,
                        }
                    }
                    CanvasShapeKind::Line { start_mm, end_mm }
                    | CanvasShapeKind::CenterLine { start_mm, end_mm }
                    | CanvasShapeKind::BreakLine { start_mm, end_mm }
                    | CanvasShapeKind::SectionMark { start_mm, end_mm, .. } => {
                        crate::core::ifcx::IfcxDraftingShape2D::Line {
                            start_mm: *start_mm,
                            end_mm: *end_mm,
                        }
                    }
                    CanvasShapeKind::AngularDim { vertex_mm, arm1_mm, arm2_mm } => {
                        crate::core::ifcx::IfcxDraftingShape2D::Freehand {
                            points_mm: vec![*arm1_mm, *vertex_mm, *arm2_mm],
                        }
                    }
                    CanvasShapeKind::RadialDim { center_mm, edge_mm } => {
                        crate::core::ifcx::IfcxDraftingShape2D::Dimension {
                            start_mm: *center_mm,
                            end_mm: *edge_mm,
                        }
                    }
                    CanvasShapeKind::SpotElevation { pos_mm, elev_m } => {
                        crate::core::ifcx::IfcxDraftingShape2D::Callout {
                            pos_mm: *pos_mm,
                            text: format!("EL {elev_m:+.2} m"),
                        }
                    }
                    CanvasShapeKind::SlopeArrow { start_mm, end_mm, .. }
                    | CanvasShapeKind::MatchLine { start_mm, end_mm } => {
                        crate::core::ifcx::IfcxDraftingShape2D::Line {
                            start_mm: *start_mm,
                            end_mm: *end_mm,
                        }
                    }
                    CanvasShapeKind::ElevationMark { pos_mm, label, .. } => {
                        crate::core::ifcx::IfcxDraftingShape2D::Callout {
                            pos_mm: *pos_mm,
                            text: label.clone(),
                        }
                    }
                    CanvasShapeKind::DetailCallout { min_mm, max_mm, .. } => {
                        crate::core::ifcx::IfcxDraftingShape2D::Rectangle {
                            min_mm: *min_mm,
                            max_mm: *max_mm,
                        }
                    }
                    CanvasShapeKind::NorthArrow { pos_mm, .. } => {
                        crate::core::ifcx::IfcxDraftingShape2D::Callout {
                            pos_mm: *pos_mm,
                            text: "N".to_string(),
                        }
                    }
                    CanvasShapeKind::RoomTag { pos_mm, name, number, area_m2 } => {
                        crate::core::ifcx::IfcxDraftingShape2D::Callout {
                            pos_mm: *pos_mm,
                            text: format!("{name} #{number} ({area_m2:.1} m²)"),
                        }
                    }
                    CanvasShapeKind::DoorSwing { hinge_mm, latch_mm } => {
                        crate::core::ifcx::IfcxDraftingShape2D::Line {
                            start_mm: *hinge_mm,
                            end_mm: *latch_mm,
                        }
                    }
                    CanvasShapeKind::StairRun { start_mm, end_mm }
                    | CanvasShapeKind::InsulationBatt { start_mm, end_mm }
                    | CanvasShapeKind::XLine { base_mm: start_mm, dir_mm: end_mm }
                    | CanvasShapeKind::Ray { start_mm, through_mm: end_mm } => {
                        crate::core::ifcx::IfcxDraftingShape2D::Line {
                            start_mm: *start_mm,
                            end_mm: *end_mm,
                        }
                    }
                    CanvasShapeKind::NodePoint { pos_mm } => {
                        crate::core::ifcx::IfcxDraftingShape2D::Callout {
                            pos_mm: *pos_mm,
                            text: "PT".to_string(),
                        }
                    }
                    CanvasShapeKind::Donut { center_mm, outer_r_mm, .. } => {
                        crate::core::ifcx::IfcxDraftingShape2D::Circle {
                            center_mm: *center_mm,
                            radius_mm: *outer_r_mm,
                        }
                    }
                    CanvasShapeKind::Wipeout { min_mm, max_mm } => {
                        crate::core::ifcx::IfcxDraftingShape2D::Rectangle {
                            min_mm: *min_mm,
                            max_mm: *max_mm,
                        }
                    }
                    CanvasShapeKind::MText { pos_mm, text } => {
                        crate::core::ifcx::IfcxDraftingShape2D::Callout {
                            pos_mm: *pos_mm,
                            text: text.clone(),
                        }
                    }
                    CanvasShapeKind::LeaderNote { tail_mm, text, .. } => {
                        crate::core::ifcx::IfcxDraftingShape2D::Callout {
                            pos_mm: *tail_mm,
                            text: text.clone(),
                        }
                    }
                    CanvasShapeKind::Rectangle { min_mm, max_mm } => {
                        crate::core::ifcx::IfcxDraftingShape2D::Rectangle {
                            min_mm: *min_mm,
                            max_mm: *max_mm,
                        }
                    }
                    CanvasShapeKind::Circle {
                        center_mm,
                        radius_mm,
                    } => crate::core::ifcx::IfcxDraftingShape2D::Circle {
                        center_mm: *center_mm,
                        radius_mm: *radius_mm,
                    },
                    CanvasShapeKind::Dimension { start_mm, end_mm } => {
                        crate::core::ifcx::IfcxDraftingShape2D::Dimension {
                            start_mm: *start_mm,
                            end_mm: *end_mm,
                        }
                    }
                    CanvasShapeKind::Callout { pos_mm, text } => {
                        crate::core::ifcx::IfcxDraftingShape2D::Callout {
                            pos_mm: *pos_mm,
                            text: text.clone(),
                        }
                    }
                };
                crate::core::ifcx::IfcxDraftingEntity2D {
                    id: e.id,
                    layer_id,
                    pillar_badge: e.pillar_badge.clone(),
                    pillar_name: e.pillar_name.clone(),
                    color_rgb: e.color_rgb,
                    stroke_width: e.stroke_width,
                    geometry,
                }
            })
            .collect();

        crate::core::ifcx::IfcxDraftingSketchOverlay {
            active_layer_id: if self.visibility_graphics.active_cad_layer_id.trim().is_empty() {
                "0-Sketch".to_string()
            } else {
                self.visibility_graphics.active_cad_layer_id.clone()
            },
            color_by_layer: self.visibility_graphics.color_by_layer,
            layers,
            entities,
        }
    }

    /// Restores 2D CAD drafting layers, `ByLayer` state, and sketch entities from an
    /// `eigengraph::drafting::sketch_2d` IFCX overlay, returning `(layer_count, entity_count)`.
    pub fn apply_ifcx_drafting_overlay(
        &mut self,
        overlay: &crate::core::ifcx::IfcxDraftingSketchOverlay,
    ) -> (usize, usize) {
        if !self.entities.is_empty() {
            self.undo_stack.push(self.entities.clone());
            if self.undo_stack.len() > 64 {
                self.undo_stack.remove(0);
            }
            self.redo_stack.clear();
        }

        if !overlay.layers.is_empty() {
            let mut restored: Vec<CadDraftingLayer> = overlay
                .layers
                .iter()
                .map(|l| CadDraftingLayer {
                    id: l.id.clone(),
                    name: l.name.clone(),
                    visible: l.visible,
                    locked: l.locked,
                    color_rgb: l.color_rgb,
                })
                .collect();
            if !restored
                .iter()
                .any(|l| l.id.eq_ignore_ascii_case("0-Sketch"))
            {
                restored.insert(
                    0,
                    CadDraftingLayer {
                        id: "0-Sketch".to_string(),
                        name: "0-Sketch".to_string(),
                        visible: true,
                        locked: false,
                        color_rgb: [56, 189, 248],
                    },
                );
            }
            self.visibility_graphics.cad_layers = restored;
        }

        self.visibility_graphics.color_by_layer = overlay.color_by_layer;
        if let Some(matched) = self
            .visibility_graphics
            .cad_layers
            .iter()
            .find(|l| l.id.eq_ignore_ascii_case(&overlay.active_layer_id))
            .map(|l| l.id.clone())
        {
            self.visibility_graphics.active_cad_layer_id = matched;
        } else {
            self.visibility_graphics.active_cad_layer_id = "0-Sketch".to_string();
        }

        let mut max_id = 0usize;
        self.entities = overlay
            .entities
            .iter()
            .map(|e| {
                max_id = max_id.max(e.id);
                let kind = match &e.geometry {
                    crate::core::ifcx::IfcxDraftingShape2D::Freehand { points_mm } => {
                        CanvasShapeKind::Freehand {
                            points_mm: points_mm.clone(),
                        }
                    }
                    crate::core::ifcx::IfcxDraftingShape2D::Line { start_mm, end_mm } => {
                        CanvasShapeKind::Line {
                            start_mm: *start_mm,
                            end_mm: *end_mm,
                        }
                    }
                    crate::core::ifcx::IfcxDraftingShape2D::Rectangle { min_mm, max_mm } => {
                        CanvasShapeKind::Rectangle {
                            min_mm: *min_mm,
                            max_mm: *max_mm,
                        }
                    }
                    crate::core::ifcx::IfcxDraftingShape2D::Circle {
                        center_mm,
                        radius_mm,
                    } => CanvasShapeKind::Circle {
                        center_mm: *center_mm,
                        radius_mm: *radius_mm,
                    },
                    crate::core::ifcx::IfcxDraftingShape2D::Dimension { start_mm, end_mm } => {
                        CanvasShapeKind::Dimension {
                            start_mm: *start_mm,
                            end_mm: *end_mm,
                        }
                    }
                    crate::core::ifcx::IfcxDraftingShape2D::Callout { pos_mm, text } => {
                        CanvasShapeKind::Callout {
                            pos_mm: *pos_mm,
                            text: text.clone(),
                        }
                    }
                };
                CanvasEntity {
                    id: e.id,
                    pillar_badge: e.pillar_badge.clone(),
                    pillar_name: e.pillar_name.clone(),
                    kind,
                    color_rgb: e.color_rgb,
                    stroke_width: e.stroke_width,
                    layer_id: if e.layer_id.trim().is_empty() {
                        "0-Sketch".to_string()
                    } else {
                        e.layer_id.trim().to_string()
                    },
                }
            })
            .collect();
        self.next_entity_id = max_id.saturating_add(1).max(1);
        self.selected_entity_id = None;
        self.selected_entity_ids.clear();

        (
            self.visibility_graphics.cad_layers.len(),
            self.entities.len(),
        )
    }

    /// Exports an IFCX (IFC 5) JSON document containing visible BIM categories per `VisibilityGraphicsState`,
    /// composed with `eigengraph::view::visibility_graphics` and `eigengraph::drafting::sketch_2d` overlays.
    pub fn export_vg_filtered_ifcx(&self, bim_project: &BimProject) -> String {
        let filtered = self.visibility_graphics.bim.filter_bim_project(bim_project);
        let geo = (self.ground_origin_lat_lon.0, self.ground_origin_lat_lon.1, 0.0);
        let base_doc = crate::core::ifcx::IfcxDocument::from_bim_project(
            &filtered,
            Some(geo),
            0.0,
            None,
            None,
            None,
        );
        let hidden: Vec<String> = self
            .visibility_graphics
            .bim
            .hidden_labels()
            .into_iter()
            .map(str::to_string)
            .collect();
        let locked: Vec<String> = self
            .visibility_graphics
            .bim
            .locked_labels()
            .into_iter()
            .map(str::to_string)
            .collect();
        let vis_layers: Vec<String> = self
            .visibility_graphics
            .cad_layers
            .iter()
            .filter(|l| l.visible)
            .map(|l| l.id.clone())
            .collect();
        let vg_composed = crate::core::ifcx::IfcxStage::compose_with_visibility_graphics_overlay(
            &base_doc,
            &hidden,
            &locked,
            &vis_layers,
        );
        let drafting_ov = self.build_ifcx_drafting_overlay(true);
        let composed = crate::core::ifcx::IfcxStage::compose_with_drafting_sketch_overlay(
            &vg_composed,
            &drafting_ov,
        );
        serde_json::to_string_pretty(&composed).unwrap_or_else(|_| "{}".to_string())
    }

    /// Exports an IFCX-native 2D drafting & layer document (`eigengraph::drafting::sketch_2d`)
    /// combining visible BIM categories and visible 2D CAD drafting layers/entities.
    pub fn export_drafting_ifcx(&self, bim_project: &BimProject) -> String {
        self.export_vg_filtered_ifcx(bim_project)
    }

    /// Seeds or refreshes the base `"base_bim"` layer inside [`Self::ifcx_stage_stack`].
    pub fn sync_ifcx_base_layer(&mut self, bim_project: &BimProject) {
        let geo = (self.ground_origin_lat_lon.0, self.ground_origin_lat_lon.1, 0.0);
        let base_doc = crate::core::ifcx::IfcxDocument::from_bim_project(
            bim_project,
            Some(geo),
            0.0,
            None,
            None,
            None,
        );
        self.ifcx_stage_stack.ensure_base_layer(base_doc);
    }

    /// Captures the sparse delta between the currently composed active IFCX stage and the live
    /// BIM + 2D drafting state as a new non-destructive `UserDelta` layer.
    pub fn capture_ifcx_delta_layer(
        &mut self,
        bim_project: &BimProject,
        custom_name: Option<&str>,
    ) -> (String, usize) {
        if self.ifcx_stage_stack.is_empty() {
            self.sync_ifcx_base_layer(bim_project);
        }
        let ref_doc = self
            .ifcx_stage_stack
            .compose_active_stage()
            .to_composed_document("stage_ref");
        let geo = (self.ground_origin_lat_lon.0, self.ground_origin_lat_lon.1, 0.0);
        let cur_base = crate::core::ifcx::IfcxDocument::from_bim_project(
            bim_project,
            Some(geo),
            0.0,
            None,
            None,
            None,
        );
        let cur_doc = if !self.entities.is_empty() {
            let drafting_ov = self.build_ifcx_drafting_overlay(false);
            crate::core::ifcx::IfcxStage::compose_with_drafting_sketch_overlay(
                &cur_base,
                &drafting_ov,
            )
        } else {
            cur_base
        };

        let delta_idx = self.ifcx_stage_stack.layers.len();
        let layer_name = custom_name
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| format!("User Delta #{delta_idx}"));
        let delta_id = format!("delta_{delta_idx}");
        let delta_doc = crate::core::ifcx::IfcxStageStack::compute_delta_document(
            &ref_doc,
            &cur_doc,
            &delta_id,
        );
        let changed_nodes = delta_doc.data.len();
        let id = self.ifcx_stage_stack.push_layer(
            layer_name,
            crate::core::ifcx::IfcxStageLayerKind::UserDelta,
            delta_doc,
        );
        (id, changed_nodes)
    }

    /// Captures all 2D drafting layers & sketch entities as a standalone composable `Drafting2D` layer.
    pub fn capture_drafting_2d_stage_layer(&mut self, custom_name: Option<&str>) -> (String, usize) {
        let base = crate::core::ifcx::IfcxDocument::new("drafting_2d_layer");
        let drafting_ov = self.build_ifcx_drafting_overlay(false);
        let ent_count = drafting_ov.entities.len();
        let doc =
            crate::core::ifcx::IfcxStage::compose_with_drafting_sketch_overlay(&base, &drafting_ov);
        let idx = self.ifcx_stage_stack.layers.len();
        let layer_name = custom_name
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| format!("2D Drafting #{idx}"));
        let id = self.ifcx_stage_stack.push_layer(
            layer_name,
            crate::core::ifcx::IfcxStageLayerKind::Drafting2D,
            doc,
        );
        (id, ent_count)
    }

    /// Stacks an external or imported `.ifcx` document onto the active stage stack as a non-destructive reference layer.
    pub fn stack_external_ifcx_layer(
        &mut self,
        name: &str,
        doc: crate::core::ifcx::IfcxDocument,
    ) -> String {
        self.ifcx_stage_stack.push_layer(
            name,
            crate::core::ifcx::IfcxStageLayerKind::ExternalReference,
            doc,
        )
    }

    /// Composes all unmuted stage layers bottom-to-top and applies the resolved BIM & 2D drafting state
    /// transactionally onto `bim_bus` (pushing an Undo snapshot).
    pub fn apply_composed_ifcx_stage_to_bim(
        &mut self,
        bim_bus: &mut crate::core::BimCommandBus,
    ) -> Result<String, String> {
        if self.ifcx_stage_stack.is_empty() {
            self.sync_ifcx_base_layer(&bim_bus.project);
        }
        let active = self.ifcx_stage_stack.active_layer_count();
        let total = self.ifcx_stage_stack.layers.len();
        let composed = self
            .ifcx_stage_stack
            .export_flattened_document("composed_stage");
        let node_count = composed.data.len();
        let raw = serde_json::to_string(&composed)
            .map_err(|e| format!("Failed to serialize composed IFCX stage: {e}"))?;
        let (proj, _, _, _, _) = crate::core::ifcx::IfcxDocument::parse_to_bim_project_with_geo(
            &raw,
            "composed_stage.ifcx",
            "composed_stage.ifcx",
        )?;

        bim_bus.undo_stack.push(bim_bus.project.clone());
        if bim_bus.undo_stack.len() > 64 {
            bim_bus.undo_stack.remove(0);
        }
        bim_bus.redo_stack.clear();
        bim_bus.project = proj;
        bim_bus.revision = bim_bus.revision.saturating_add(1);

        if let Some(drafting_ov) = composed.extract_drafting_sketch_overlay() {
            self.apply_ifcx_drafting_overlay(&drafting_ov);
        }

        Ok(format!(
            "Applied IFCX Stage ({active}/{total} active layers, {node_count} nodes)"
        ))
    }

    /// Exports all unmuted stage layers flattened into a single `.ifcx` with layer stack manifest.
    pub fn export_flattened_stage_ifcx(&mut self, bim_project: &BimProject) -> String {
        if self.ifcx_stage_stack.is_empty() {
            self.sync_ifcx_base_layer(bim_project);
        }
        let doc = self
            .ifcx_stage_stack
            .export_flattened_document("eigengraph_flattened_stage");
        serde_json::to_string_pretty(&doc).unwrap_or_else(|_| "{}".to_string())
    }

    /// Exports only the active stage layer / sparse delta `.ifcx` document.
    pub fn export_active_layer_delta_ifcx(&mut self, bim_project: &BimProject) -> String {
        if self.ifcx_stage_stack.is_empty() {
            self.sync_ifcx_base_layer(bim_project);
        }
        match self.ifcx_stage_stack.export_active_delta_document() {
            Some(doc) => serde_json::to_string_pretty(&doc).unwrap_or_else(|_| "{}".to_string()),
            None => "{}".to_string(),
        }
    }

    /// Seeds the baseline variant inside [`Self::ifcx_variant_set`] when empty.
    pub fn ensure_ifcx_variant_baseline(&mut self, bim_project: &BimProject) {
        if self.ifcx_variant_set.is_empty() {
            let geo = (self.ground_origin_lat_lon.0, self.ground_origin_lat_lon.1, 0.0);
            let base_doc = crate::core::ifcx::IfcxDocument::from_bim_project(
                bim_project,
                Some(geo),
                0.0,
                None,
                None,
                None,
            );
            let metrics = crate::core::ifcx::evaluate_bim_variant_metrics(bim_project);
            self.ifcx_variant_set.ensure_baseline(base_doc, metrics);
        }
    }

    /// Captures and evaluates the live BIM + 2D drafting state as a variant inside [`Self::ifcx_variant_set`].
    pub fn capture_ifcx_variant(
        &mut self,
        bim_project: &BimProject,
        name: &str,
        notes: &str,
    ) -> String {
        self.ensure_ifcx_variant_baseline(bim_project);
        let geo = (self.ground_origin_lat_lon.0, self.ground_origin_lat_lon.1, 0.0);
        let base_doc = crate::core::ifcx::IfcxDocument::from_bim_project(
            bim_project,
            Some(geo),
            0.0,
            None,
            None,
            None,
        );
        let full_doc = if !self.entities.is_empty() {
            let drafting_ov = self.build_ifcx_drafting_overlay(false);
            crate::core::ifcx::IfcxStage::compose_with_drafting_sketch_overlay(
                &base_doc,
                &drafting_ov,
            )
        } else {
            base_doc
        };
        let metrics = crate::core::ifcx::evaluate_bim_variant_metrics(bim_project);
        self.ifcx_variant_set
            .add_or_update_variant(name, notes, &full_doc, metrics)
    }

    /// Generates a controlled 5-option structural research Variant Set (`Baseline` + 4 TradeStudy archetypes)
    /// evaluated against the exact same baseline BIM model, returning total variant count.
    pub fn generate_research_variant_suite(&mut self, base_bim: &BimProject) -> usize {
        self.ensure_ifcx_variant_baseline(base_bim);
        let baseline_bim = self
            .ifcx_variant_set
            .base_document
            .as_ref()
            .and_then(|d| {
                let raw = serde_json::to_string(d).ok()?;
                crate::core::ifcx::IfcxDocument::parse_to_bim_project_with_geo(
                    &raw,
                    "baseline.ifcx",
                    "baseline.ifcx",
                )
                .ok()
                .map(|(p, _, _, _, _)| p)
            })
            .unwrap_or_else(|| base_bim.clone());

        let geo = (self.ground_origin_lat_lon.0, self.ground_origin_lat_lon.1, 0.0);
        let archetypes = [
            crate::core::trade_study::TradeScenarioArchetype::DuctileColumnsPlus100,
            crate::core::trade_study::TradeScenarioArchetype::LateralBracedCore,
            crate::core::trade_study::TradeScenarioArchetype::HighStrengthConcrete,
            crate::core::trade_study::TradeScenarioArchetype::LowCarbonHybrid,
        ];
        for archetype in archetypes {
            let mut cloned = baseline_bim.clone();
            let _ = crate::core::trade_study::apply_trade_study_scenario_to_bim(
                &mut cloned,
                archetype,
            );
            let doc = crate::core::ifcx::IfcxDocument::from_bim_project(
                &cloned,
                Some(geo),
                0.0,
                None,
                None,
                None,
            );
            let metrics = crate::core::ifcx::evaluate_bim_variant_metrics(&cloned);
            self.ifcx_variant_set.add_or_update_variant(
                archetype.short_label(),
                archetype.description(),
                &doc,
                metrics,
            );
        }
        self.ifcx_variant_set.active_variant_id = "baseline".to_string();
        self.ifcx_variant_set.variants.len()
    }

    /// Switches the active 3D BIM model to `variant_id` transactionally (recording Undo).
    pub fn switch_ifcx_variant(
        &mut self,
        variant_id: &str,
        bim_bus: &mut crate::core::BimCommandBus,
    ) -> Result<String, String> {
        let composed = self
            .ifcx_variant_set
            .compose_variant_document(variant_id)
            .ok_or_else(|| format!("Variant '{variant_id}' not found in IFCX Variant Set."))?;
        let raw = serde_json::to_string(&composed)
            .map_err(|e| format!("Failed to serialize IFCX variant '{variant_id}': {e}"))?;
        let (proj, _, _, _, _) = crate::core::ifcx::IfcxDocument::parse_to_bim_project_with_geo(
            &raw,
            "variant.ifcx",
            "variant.ifcx",
        )?;

        bim_bus.undo_stack.push(bim_bus.project.clone());
        if bim_bus.undo_stack.len() > 64 {
            bim_bus.undo_stack.remove(0);
        }
        bim_bus.redo_stack.clear();
        bim_bus.project = proj;
        bim_bus.revision = bim_bus.revision.saturating_add(1);

        if let Some(drafting_ov) = composed.extract_drafting_sketch_overlay() {
            self.apply_ifcx_drafting_overlay(&drafting_ov);
        }
        self.ifcx_variant_set.active_variant_id = variant_id.to_string();

        if let Some(v) = self
            .ifcx_variant_set
            .variants
            .iter()
            .find(|v| v.id == variant_id)
        {
            Ok(format!(
                "Switched 3D Variant -> '{}' (EG {:.2}, Max DCR {:.1}%, {})",
                v.name,
                v.metrics.min_eigengate,
                v.metrics.max_dcr_pct,
                v.metrics.cascade_verdict
            ))
        } else {
            Ok(format!("Switched 3D Variant -> '{variant_id}'"))
        }
    }

    pub fn export_variant_set_ifcx(&mut self, bim_project: &BimProject) -> String {
        self.ensure_ifcx_variant_baseline(bim_project);
        let doc = self
            .ifcx_variant_set
            .compose_into_ifcx_document("eigengraph_variant_set");
        serde_json::to_string_pretty(&doc).unwrap_or_else(|_| "{}".to_string())
    }

    pub fn export_variant_set_csv(&mut self, bim_project: &BimProject) -> String {
        self.ensure_ifcx_variant_baseline(bim_project);
        self.ifcx_variant_set.to_comparison_csv()
    }

    pub fn export_variant_set_latex(&mut self, bim_project: &BimProject) -> String {
        self.ensure_ifcx_variant_baseline(bim_project);
        self.ifcx_variant_set.to_comparison_latex()
    }

    /// Applies an EigenGate Sensitivity Advisor retrofit candidate directly to `bim_bus`,
    /// captures the sparse modification as a non-destructive `EngineeringOverlay` delta layer inside
    /// `ifcx_stage_stack`, registers a new variant inside `ifcx_variant_set`, and runs
    /// Before/After EigenGate + EigenFlow Cascade validation.
    pub fn apply_eigengate_retrofit_as_delta_ifcx(
        &mut self,
        bim_bus: &mut crate::core::BimCommandBus,
        member_id: usize,
        strategy: crate::core::RetrofitStrategyKind,
    ) -> crate::core::RetrofitDeltaValidationReport {
        self.sync_ifcx_base_layer(&bim_bus.project);
        self.ensure_ifcx_variant_baseline(&bim_bus.project);

        let before = crate::core::ifcx::evaluate_bim_variant_metrics(&bim_bus.project);
        let ref_doc = self
            .ifcx_stage_stack
            .compose_active_stage()
            .to_composed_document("retrofit_ref");

        bim_bus.undo_stack.push(bim_bus.project.clone());
        if bim_bus.undo_stack.len() > 64 {
            bim_bus.undo_stack.remove(0);
        }
        bim_bus.redo_stack.clear();
        let action_desc =
            crate::core::apply_eigengate_retrofit_to_bim(&mut bim_bus.project, member_id, strategy);
        bim_bus.revision = bim_bus.revision.saturating_add(1);

        let after = crate::core::ifcx::evaluate_bim_variant_metrics(&bim_bus.project);

        let geo = (self.ground_origin_lat_lon.0, self.ground_origin_lat_lon.1, 0.0);
        let cur_doc = crate::core::ifcx::IfcxDocument::from_bim_project(
            &bim_bus.project,
            Some(geo),
            0.0,
            None,
            None,
            None,
        );
        let delta_idx = self.ifcx_stage_stack.layers.len();
        let delta_doc = crate::core::ifcx::IfcxStageStack::compute_delta_document(
            &ref_doc,
            &cur_doc,
            &format!("retrofit_delta_{delta_idx}"),
        );
        let delta_node_count = delta_doc.data.len();
        let layer_name = format!("Retrofit #{member_id} ({})", strategy.label());
        let delta_layer_id = self.ifcx_stage_stack.push_layer(
            layer_name.clone(),
            crate::core::ifcx::IfcxStageLayerKind::EngineeringOverlay,
            delta_doc,
        );
        let variant_id = self.ifcx_variant_set.add_or_update_variant(
            layer_name,
            &action_desc,
            &cur_doc,
            after.clone(),
        );

        let ef_rep = crate::core::eigenflow::evaluate_eigenflow_studio(
            &bim_bus.project,
            None,
            &self.eigenflow_config,
        );
        self.last_eigenflow_report = Some(ef_rep);
        self.last_eigengate_sensitivity =
            crate::core::EigenGateEngine::evaluate_sensitivity_and_retrofit_advisor(
                &bim_bus.project.to_structural_model(),
            )
            .ok();

        let delta_eg = after.min_eigengate - before.min_eigengate;
        let summary = format!(
            "Applied Retrofit #{member_id} ({}) -> Layer '{delta_layer_id}' ({delta_node_count} Δn) | Min EG {:.3}->{:.3} ({delta_eg:+.3}) | Cascade {} -> {}",
            strategy.label(),
            before.min_eigengate,
            after.min_eigengate,
            before.cascade_verdict,
            after.cascade_verdict
        );
        let report = crate::core::RetrofitDeltaValidationReport {
            target_member_id: member_id,
            target_member_name: action_desc,
            strategy,
            delta_layer_id,
            delta_node_count,
            variant_id,
            before_min_eigengate: before.min_eigengate,
            after_min_eigengate: after.min_eigengate,
            delta_min_eigengate: delta_eg,
            before_max_dcr_pct: before.max_dcr_pct,
            after_max_dcr_pct: after.max_dcr_pct,
            before_cascade_verdict: before.cascade_verdict,
            after_cascade_verdict: after.cascade_verdict,
            before_cascade_failed: before.cascade_failed_elements,
            after_cascade_failed: after.cascade_failed_elements,
            before_cascade_damage_pct: before.cascade_damage_ratio_pct,
            after_cascade_damage_pct: after.cascade_damage_ratio_pct,
            summary,
        };
        self.last_retrofit_delta_validation = Some(report.clone());
        report
    }

    /// Runs the configured Parametric Experiment Sweep across the active BIM project and caches it.
    pub fn run_experiment_sweep(
        &mut self,
        bim_project: &BimProject,
    ) -> crate::core::ExperimentSweepReport {
        let rep = crate::core::run_parametric_experiment_sweep(
            bim_project,
            &self.experiment_sweep_config,
        );
        self.last_experiment_sweep = Some(rep.clone());
        rep
    }

    pub fn export_experiment_sweep_ifcx(&mut self, bim_project: &BimProject) -> String {
        let rep = match self.last_experiment_sweep.clone() {
            Some(r) => r,
            None => self.run_experiment_sweep(bim_project),
        };
        let geo = (self.ground_origin_lat_lon.0, self.ground_origin_lat_lon.1, 0.0);
        let base_doc = crate::core::ifcx::IfcxDocument::from_bim_project(
            bim_project,
            Some(geo),
            0.0,
            None,
            None,
            None,
        );
        let composed = rep.to_ifcx_document(&base_doc);
        serde_json::to_string_pretty(&composed).unwrap_or_else(|_| "{}".to_string())
    }

    pub fn export_experiment_sweep_csv(&mut self, bim_project: &BimProject) -> String {
        let rep = match self.last_experiment_sweep.clone() {
            Some(r) => r,
            None => self.run_experiment_sweep(bim_project),
        };
        rep.to_csv()
    }

    pub fn export_experiment_sweep_latex(&mut self, bim_project: &BimProject) -> String {
        let rep = match self.last_experiment_sweep.clone() {
            Some(r) => r,
            None => self.run_experiment_sweep(bim_project),
        };
        rep.to_latex()
    }

    pub fn export_experiment_sweep_svg(&mut self, bim_project: &BimProject) -> String {
        let rep = match self.last_experiment_sweep.clone() {
            Some(r) => r,
            None => self.run_experiment_sweep(bim_project),
        };
        rep.to_svg_chart()
    }

    /// Renders the unified canvas-first drawing workspace for the active sidebar module.
    #[allow(clippy::too_many_arguments)]
    pub fn show(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        active_pillar: NavigationPillar,
        bim_project: &mut BimProject,
        members: &mut Vec<StructuralMember>,
        variables: &mut Vec<ParametricVariable>,
        workspace_settings: WorkspaceCanvasSettings,
        sidebar_toggle_inset_px: f32,
    ) {
        ui_kit::set_canvas_frozen(ui.ctx(), self.is_frozen);

        let canvas_h = self.preferred_canvas_height(ui.ctx());

        Frame::new()
            .fill(theme.bg_sidebar)
            .corner_radius(CornerRadius::same(12))
            .stroke(Stroke::new(1.0, theme.border_card))
            .inner_margin(Margin::same(8))
            .show(ui, |ui| {
                let outer_w = ui.available_width().max(160.0);
                ui.set_width(outer_w);
                ui.set_max_width(outer_w);

                self.render_viewport_core(
                    ui,
                    theme,
                    active_pillar,
                    bim_project,
                    members,
                    Vec2::new(outer_w.max(200.0), canvas_h),
                    sidebar_toggle_inset_px,
                    false,
                    true,
                    10.0,
                );

                ui.add_space(6.0);

                // 2. Coordinate & CAD Telemetry Bar directly below Viewport and above Bottom Toolbar
                self.render_status_footer(ui, theme, active_pillar, bim_project);

                // Optional status toast
                Self::render_toast_bar(ui, theme, &mut self.status_message);

                ui.add_space(6.0);

                // 3. Bottom Canvas HUD Toolbar (rich drawing + modify buttons below Coordinate Bar)
                self.render_canvas_toolbar(
                    ui,
                    theme,
                    active_pillar,
                    bim_project,
                    members,
                    variables,
                    workspace_settings.clone(),
                    sidebar_toggle_inset_px,
                );

                // 4. Bottom-Docked Collapsible Inspector Panel (exact full toolbar/viewport width)
                if self.inspector_open {
                    ui.add_space(6.0);
                    self.render_floating_inspector_panel(
                        ui,
                        theme,
                        active_pillar,
                        bim_project,
                        members,
                        variables,
                        workspace_settings,
                        false,
                    );
                }
            });
    }

    /// Phase 46: Renders the zero-chrome, edge-to-edge full-viewport Earth & BIM/CAD spatial canvas
    /// without below-viewport toolbars or scroll-locking frames.
    #[allow(clippy::too_many_arguments)]
    pub fn show_spatial_fullscreen(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        active_pillar: NavigationPillar,
        bim_project: &mut BimProject,
        members: &[StructuralMember],
        pointer_blocked_by_hud: bool,
    ) -> Rect {
        ui_kit::set_canvas_frozen(ui.ctx(), self.is_frozen);
        let avail = ui.available_size().max(Vec2::new(240.0, 240.0));
        self.render_viewport_core(
            ui,
            theme,
            active_pillar,
            bim_project,
            members,
            avail,
            0.0,
            pointer_blocked_by_hud,
            false,
            0.0,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn render_viewport_core(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        active_pillar: NavigationPillar,
        bim_project: &mut BimProject,
        members: &[StructuralMember],
        viewport_size: Vec2,
        sidebar_toggle_inset_px: f32,
        pointer_blocked_by_hud: bool,
        show_freeze_pill: bool,
        corner_radius: f32,
    ) -> Rect {
        // Apply CAD Keyboard Shortcuts (Space freeze, Esc, Del, Ctrl+Z/Y, F8 Ortho, F3 Snap, single keys, G Globe, [ / ] Tilt)
        self.handle_universal_shortcuts(ui.ctx(), bim_project);

        // Step Earth animations (smooth auto-spin, inertia, Google Earth fly-to, sun timelapse, camera tour)
        if self.globe_mode && !self.is_frozen {
            self.earth_world.step_animations(ui.ctx(), &mut self.world_map);
            let tour_dt = ui.ctx().input(|i| i.unstable_dt).clamp(0.001, 0.05);
            if self.tick_camera_tour(tour_dt) {
                ui.ctx().request_repaint();
            }
        }

        // 1. Main Interactive Drawing Viewport
        let (response, painter) = ui.allocate_painter(viewport_size, Sense::click_and_drag());
        let rect = response.rect;
        self.last_canvas_rect = Some(rect);
        self.last_inspector_rect = None;

        if self.ortho_2d.is_active() {
            self.globe_mode = false;
            self.last_globe_xform = None;
        } else if self.globe_mode {
            self.last_globe_xform = Some(GlobeScreenTransform::from_view(
                rect,
                self.world_map.center_lat_lon.0,
                self.world_map.center_lat_lon.1,
                self.world_map.zoom_level,
                &self.earth_world.camera,
            ));
        } else {
            self.last_globe_xform = None;
        }

        painter.rect_filled(
            rect,
            CornerRadius::same(corner_radius.round() as u8),
            Self::canvas_bg(theme),
        );

        let (freeze_pill_rect, pointer_in_freeze_pill, freeze_pill_hovered) = if show_freeze_pill {
            Self::interact_floating_freeze_pill(
                ui,
                rect,
                "universal",
                &mut self.is_frozen,
                sidebar_toggle_inset_px,
            )
        } else {
            (Rect::NOTHING, false, false)
        };

        let pointer_in_2d_nav = if self.ortho_2d.is_active() {
            self.interact_ortho_2d_nav_hud(ui, rect, bim_project, members)
        } else {
            false
        };
        let (pointer_in_nav_hud, compass_hovered, tilt_hovered) = if self.ortho_2d.is_active() {
            (pointer_in_2d_nav, false, false)
        } else {
            self.interact_earth_nav_hud(ui, rect)
        };

        let prev_next_ent_id = self.next_entity_id;

        // Handle Pan / Zoom / Drawing / Smart Element Picking (respecting Freeze Canvas & Floating Overlays)
        self.handle_canvas_interaction(
            ui,
            &response,
            rect,
            active_pillar,
            bim_project,
            pointer_in_freeze_pill || pointer_blocked_by_hud || pointer_in_nav_hud,
        );

        if self.ortho_2d.is_active() {
            for ent in &self.entities {
                if ent.id >= prev_next_ent_id {
                    self.ortho_2d.tag_entity_to_active_view(ent.id);
                }
            }
            let world_to_screen = |w: [f64; 2]| self.ortho_2d.world_to_screen(rect, w);
            self.paint_ortho_2d_sheet(&painter, rect, theme, bim_project, members, active_pillar);
            self.paint_entities(&painter, rect, theme, active_pillar, &world_to_screen);
            self.paint_live_preview(&painter, rect, theme, &world_to_screen);
            self.paint_ortho_2d_nav_hud(&painter, rect, theme, bim_project);
            if show_freeze_pill {
                Self::paint_floating_freeze_pill(
                    &painter,
                    freeze_pill_rect,
                    theme,
                    self.is_frozen,
                    freeze_pill_hovered,
                );
            }
            if corner_radius > 0.0 {
                Self::paint_rounded_viewport_border(
                    &painter,
                    rect,
                    corner_radius,
                    theme.bg_sidebar,
                    theme.border_subtle,
                );
            }
            return rect;
        }

        // 1a. Phase 64–75: 100% Pure WebGPU (`wgpu` / WGSL) 3D Pure-Vector IFCX Earth + City-Builder + Unified BIM/FEM/Modal/N-1
        let active_globe_xform = if self.globe_mode {
            let active_heading_deg = self
                .active_world_project_rel_path
                .as_deref()
                .and_then(|r| self.world_index.get(r))
                .map(|b| b.heading_deg)
                .unwrap_or(0.0);
            let modal_phase_sin = if self.earth_bim_author.modal_anim_playing {
                ((ui.ctx().input(|i| i.time) * 3.8).sin()) as f32
            } else {
                1.0_f32
            };
            if self.district_hazard.any_active() {
                self.district_hazard.sim_time_sec = ui.ctx().input(|i| i.time);
                if self.district_hazard_report.streamlines.is_empty() {
                    self.refresh_district_hazard(bim_project);
                }
            }
            let force_diagram_snap = if self.force_diagram_mode.is_active() || self.show_load_arrows {
                self.ensure_force_diagram_snapshot(bim_project).cloned()
            } else {
                None
            };
            let story_drift_snap = if self.show_story_drift_overlay {
                self.ensure_story_drift_report(bim_project).cloned()
            } else {
                None
            };
            let slab_audit_snap = if self.show_slab_audit_overlay {
                self.ensure_slab_audit_report(bim_project).cloned()
            } else {
                None
            };
            let active_bldg_h_m = bim_project
                .levels
                .iter()
                .map(|l| l.elevation_mm * 0.001)
                .fold(0.0_f64, f64::max)
                .max(6.0);
            let hazard_site_origin = if self.ground_origin_anchored {
                self.ground_origin_lat_lon
            } else {
                self.world_map.center_lat_lon
            };
            let hazard_gpu_input = if self.district_hazard.any_active() {
                Some(crate::views::webgpu_earth::DistrictHazardGpuInput {
                    config: &self.district_hazard,
                    report: &self.district_hazard_report,
                    neighborhood: &self.neighborhood_report,
                    origin_lat_lon: hazard_site_origin,
                    active_building_height_m: active_bldg_h_m,
                    active_site_tin: self.active_site_tin.as_ref(),
                })
            } else {
                None
            };
            let n1_removed_bim = self
                .earth_fem_cache
                .n1_simulation
                .as_ref()
                .map(|ov| (ov.removed_kind, ov.removed_bim_id));
            let (cascade_failed_bim, cascade_step_progress) =
                if let Some(ref crc) = self.last_crc_cascade_report {
                    let step = self.active_cascade_step.clamp(1, crc.total_steps.max(1));
                    let progress = if crc.total_steps > 0 {
                        (step as f32 / crc.total_steps as f32).clamp(0.15, 1.0)
                    } else {
                        1.0
                    };
                    (crc.cumulative_failed_bim_up_to_step(step), progress)
                } else {
                    (Vec::new(), 0.0_f32)
                };
            let subsurface_pile_depth_m = self
                .last_subsurface_ssi_report
                .as_ref()
                .map(|r| r.recommended_pile_depth_m as f32)
                .unwrap_or(match self.subsurface_ssi.borehole_preset {
                    crate::core::geotech::BoreholePreset::AlluvialSoftClay => 22.0,
                    crate::core::geotech::BoreholePreset::CoastalLiquefiableSand => 18.0,
                    crate::core::geotech::BoreholePreset::StiffVolcanicAlluvium => 10.0,
                    crate::core::geotech::BoreholePreset::DenseGravelBedrock => 4.5,
                });
            let (diff_added, diff_modified, diff_deleted_ghosts): (
                Vec<(crate::core::BimElementKind, usize)>,
                Vec<(crate::core::BimElementKind, usize)>,
                Vec<([f64; 3], [f64; 3], String)>,
            ) = if self.ifcx_diff_overlay_active {
                if let Some(ref d) = self.last_ifcx_visual_diff {
                    (
                        d.added_bim_elements.clone(),
                        d.modified_bim_elements.clone(),
                        d.deleted_ghost_boxes_m.clone(),
                    )
                } else {
                    (Vec::new(), Vec::new(), Vec::new())
                }
            } else {
                (Vec::new(), Vec::new(), Vec::new())
            };
            let replay_frame_opt = if self.earth_bim_author.active_lens == EarthBimLens::TimeHistoryReplay {
                self.current_replay_frame()
            } else {
                None
            };
            let replay_elevs: Vec<f64> = replay_frame_opt
                .as_ref()
                .map(|f| f.story_elevations_m.clone())
                .unwrap_or_default();
            let replay_disp_triples: Vec<[f64; 3]> = replay_frame_opt
                .as_ref()
                .map(|f| {
                    (0..f.story_elevations_m.len())
                        .map(|i| {
                            [
                                f.story_disp_x_m.get(i).copied().unwrap_or(0.0),
                                f.story_disp_y_m.get(i).copied().unwrap_or(0.0),
                                f.story_disp_z_m.get(i).copied().unwrap_or(0.0),
                            ]
                        })
                        .collect()
                })
                .unwrap_or_default();
            let replay_ground_shake = replay_frame_opt
                .as_ref()
                .map(|f| [f.ground_disp_m, f.ground_disp_y_m, f.ground_disp_z_m])
                .unwrap_or([0.0, 0.0, 0.0]);
            let replay_hinge_states: Vec<(
                crate::core::BimElementKind,
                usize,
                crate::core::nonlinear::PlasticHingeState,
            )> = if self.earth_bim_author.active_lens == EarthBimLens::TimeHistoryReplay {
                self.last_ground_motion_replay_report
                    .as_ref()
                    .map(|rep| rep.worst_hinge_states_at(self.replay_cursor_time_s))
                    .unwrap_or_default()
            } else {
                Vec::new()
            };
            let shm_story_retention: Vec<(f64, f64)> =
                if self.earth_bim_author.active_lens == EarthBimLens::ShmDigitalTwin {
                    self.last_shm_twin_report
                        .as_ref()
                        .map(|r| r.story_retention_pairs())
                        .unwrap_or_default()
                } else {
                    Vec::new()
                };
            let active_bim_gpu = if !bim_project.is_empty() {
                self.webgpu_earth.bim_visibility = self.visibility_graphics.bim;
                Some(crate::views::webgpu_earth::ActiveBimGpuInput {
                    project: bim_project,
                    members,
                    lens: self.earth_bim_author.active_lens,
                    erection_day_limit: self.earth_bim_author.erection_day_limit,
                    deform_scale: self.earth_bim_author.deform_scale,
                    active_modal_mode: self.earth_bim_author.active_modal_mode,
                    modal_phase_sin,
                    n1_removed_bim,
                    cascade_failed_bim: &cascade_failed_bim,
                    cascade_step_progress,
                    heading_deg: active_heading_deg,
                    subsurface_pile_depth_m,
                    diff_overlay_active: self.ifcx_diff_overlay_active,
                    diff_added_bim: &diff_added,
                    diff_modified_bim: &diff_modified,
                    diff_deleted_ghosts: &diff_deleted_ghosts,
                    replay_story_elevs_m: &replay_elevs,
                    replay_story_disp_xyz_m: &replay_disp_triples,
                    replay_ground_shake_xyz_m: replay_ground_shake,
                    replay_hinge_states: &replay_hinge_states,
                    shm_story_retention: &shm_story_retention,
                })
            } else {
                None
            };
            let hinge_gpu_input = if !bim_project.is_empty() {
                replay_frame_opt.as_ref().map(|fr| {
                    crate::views::webgpu_earth::PlasticHingeGpuInput {
                        project: bim_project,
                        frame: fr,
                        show_hinges: self.ground_motion_replay_config.show_plastic_hinges,
                        deform_scale: self.earth_bim_author.deform_scale,
                        heading_deg: active_heading_deg,
                    }
                })
            } else {
                None
            };
            let fragility_gpu_input = if !bim_project.is_empty()
                && self.ground_motion_replay_config.show_fragility_loss_overlay
            {
                self.last_ground_motion_replay_report.as_ref().map(|rep| {
                    crate::views::webgpu_earth::FragilityLossGpuInput {
                        project: bim_project,
                        synthesis: &rep.fragility_loss,
                        visible: true,
                        heading_deg: active_heading_deg,
                    }
                })
            } else {
                None
            };
            let shm_origin = if self.ground_origin_anchored {
                self.ground_origin_lat_lon
            } else {
                self.world_map.center_lat_lon
            };
            let shm_gpu_input = if !bim_project.is_empty()
                && self.earth_bim_author.active_lens == EarthBimLens::ShmDigitalTwin
            {
                self.last_shm_twin_report.as_ref().map(|rep| {
                    crate::views::webgpu_earth::ShmTriageGpuInput {
                        project: bim_project,
                        report: rep,
                        visible: true,
                        heading_deg: active_heading_deg,
                        site_origin: shm_origin,
                    }
                })
            } else {
                None
            };
            let subsurface_gpu_input = if self.subsurface_ssi.xray_subsurface_visible {
                Some(crate::views::webgpu_earth::SubsurfaceSsiGpuInput {
                    project: bim_project,
                    config: &self.subsurface_ssi,
                    report: self.last_subsurface_ssi_report.as_ref(),
                    heading_deg: active_heading_deg,
                })
            } else {
                None
            };
            let portfolio_origin = if self.ground_origin_anchored {
                self.ground_origin_lat_lon
            } else {
                self.world_map.center_lat_lon
            };
            let portfolio_gpu_input = if self.portfolio_retrofit_config.overlay_visible {
                self.last_portfolio_retrofit_report.as_ref().map(|rep| {
                    crate::views::webgpu_earth::PortfolioGpuOverlayInput {
                        report: rep,
                        origin_lat_lon: portfolio_origin,
                    }
                })
            } else {
                None
            };
            let evacuation_gpu_input = if self.evacuation_config.overlay_visible {
                self.last_evacuation_report.as_ref().map(|rep| {
                    crate::views::webgpu_earth::EvacuationLifelineGpuInput {
                        report: rep,
                        visible: true,
                    }
                })
            } else {
                None
            };
            let risk_heatmap_gpu_input = if self.collab_state.config.risk_heatmap_visible {
                self.last_risk_field_report.as_ref().map(|rep| {
                    crate::views::webgpu_earth::DistrictRiskHeatmapGpuInput {
                        report: rep,
                        opacity: self.collab_state.config.risk_opacity,
                        visible: true,
                    }
                })
            } else {
                None
            };
            let field_qaqc_gpu_input = if self.field_qaqc_overlay_visible {
                self.last_field_fab_report.as_ref().map(|rep| {
                    crate::views::webgpu_earth::FieldQaqcGpuInput {
                        report: rep,
                        heading_deg: active_heading_deg,
                        visible: true,
                    }
                })
            } else {
                None
            };
            let eigenflow_gpu_input = if self.eigenflow_overlay_visible {
                self.last_eigenflow_report.as_ref().map(|rep| {
                    crate::views::webgpu_earth::EigenFlowGpuInput {
                        report: rep,
                        active_step_idx: self.eigenflow_config.active_step_idx,
                        active_cascade_wave: self.eigenflow_active_cascade_wave,
                        heading_deg: active_heading_deg,
                        visible: true,
                    }
                })
            } else {
                None
            };
            let extreme_events_gpu_input = if self.extreme_events_overlay_visible {
                self.last_extreme_events_report.as_ref().map(|rep| {
                    crate::views::webgpu_earth::ExtremeEventsGpuInput {
                        report: rep,
                        heading_deg: active_heading_deg,
                        visible: true,
                    }
                })
            } else {
                None
            };
            let isolation_gpu_input = if self.isolation_overlay_visible {
                self.last_isolation_report.as_ref().map(|rep| {
                    crate::views::webgpu_earth::IsolationGpuInput {
                        report: rep,
                        heading_deg: active_heading_deg,
                        visible: true,
                    }
                })
            } else {
                None
            };
            let wind_gpu_input = if self.wind_overlay_visible {
                self.last_wind_report.as_ref().map(|rep| {
                    crate::views::webgpu_earth::WindGpuInput {
                        report: rep,
                        heading_deg: active_heading_deg,
                        visible: true,
                    }
                })
            } else {
                None
            };
            let shear_wall_gpu_input = if self.shear_wall_overlay_visible {
                self.last_shear_wall_report.as_ref().map(|rep| {
                    crate::views::webgpu_earth::ShearWallGpuInput {
                        report: rep,
                        heading_deg: active_heading_deg,
                        visible: true,
                    }
                })
            } else {
                None
            };
            let connection_gpu_input = if self.connection_overlay_visible {
                self.last_connection_report.as_ref().map(|rep| {
                    crate::views::webgpu_earth::ConnectionGpuInput {
                        report: rep,
                        heading_deg: active_heading_deg,
                        visible: true,
                    }
                })
            } else {
                None
            };
            let prestress_gpu_input = if self.prestress_overlay_visible {
                self.last_prestress_report.as_ref().map(|rep| {
                    crate::views::webgpu_earth::PrestressGpuInput {
                        report: rep,
                        heading_deg: active_heading_deg,
                        visible: true,
                    }
                })
            } else {
                None
            };
            let composite_gpu_input = if self.composite_overlay_visible {
                self.last_composite_report.as_ref().map(|rep| {
                    crate::views::webgpu_earth::CompositeGpuInput {
                        report: rep,
                        heading_deg: active_heading_deg,
                        visible: true,
                    }
                })
            } else {
                None
            };
            let reliability_gpu_input = if self.reliability_overlay_visible {
                self.last_reliability_report.as_ref().map(|rep| {
                    crate::views::webgpu_earth::ReliabilityGpuInput {
                        report: rep,
                        heading_deg: active_heading_deg,
                        visible: true,
                    }
                })
            } else {
                None
            };
            let foundation_gpu_input = if self.foundation_overlay_visible {
                self.last_foundation_report.as_ref().map(|rep| {
                    crate::views::webgpu_earth::FoundationGpuInput {
                        report: rep,
                        heading_deg: active_heading_deg,
                        visible: true,
                    }
                })
            } else {
                None
            };
            let construction_lca_gpu_input = if self.construction_lca_overlay_visible {
                self.last_construction_lca_report.as_ref().map(|rep| {
                    crate::views::webgpu_earth::ConstructionLcaGpuInput {
                        report: rep,
                        heading_deg: active_heading_deg,
                        visible: true,
                    }
                })
            } else {
                None
            };
            let zoning_envelope_gpu_input = if self.zoning_overlay_visible {
                self.last_zoning_report.as_ref().map(|rep| {
                    crate::views::webgpu_earth::ZoningEnvelopeGpuInput {
                        report: rep,
                        heading_deg: active_heading_deg,
                        visible: true,
                    }
                })
            } else {
                None
            };
            let spatial_program_gpu_input = if self.program_overlay_visible {
                self.last_program_report.as_ref().map(|rep| {
                    crate::views::webgpu_earth::SpatialProgramGpuInput {
                        report: rep,
                        heading_deg: active_heading_deg,
                        visible: true,
                    }
                })
            } else {
                None
            };
            let massing_study_gpu_input = if self.massing_overlay_visible {
                self.last_massing_report.as_ref().map(|rep| {
                    crate::views::webgpu_earth::MassingStudyGpuInput {
                        report: rep,
                        heading_deg: active_heading_deg,
                        visible: true,
                    }
                })
            } else {
                None
            };
            let solar_envelope_gpu_input = if self.solar_overlay_visible {
                self.last_solar_envelope_report.as_ref().map(|rep| {
                    crate::views::webgpu_earth::SolarEnvelopeGpuInput {
                        report: rep,
                        heading_deg: active_heading_deg,
                        visible: true,
                    }
                })
            } else {
                None
            };
            let daylight_interior_gpu_input = if self.daylight_overlay_visible {
                self.last_daylight_report.as_ref().map(|rep| {
                    crate::views::webgpu_earth::DaylightInteriorGpuInput {
                        report: rep,
                        heading_deg: active_heading_deg,
                        visible: true,
                    }
                })
            } else {
                None
            };
            let mep_systems_gpu_input = if self.mep_overlay_visible {
                self.last_mep_report.as_ref().map(|rep| {
                    crate::views::webgpu_earth::MepSystemsGpuInput {
                        report: rep,
                        heading_deg: active_heading_deg,
                        visible: true,
                    }
                })
            } else {
                None
            };
            let clash_guardrail_gpu_input = if self.clash_overlay_visible {
                self.last_clash_report.as_ref().map(|rep| {
                    crate::views::webgpu_earth::ClashGuardrailGpuInput {
                        report: rep,
                        heading_deg: active_heading_deg,
                        visible: true,
                    }
                })
            } else {
                None
            };
            let urban_utilities_gpu_input = if self.urban_utilities_overlay_visible {
                self.last_urban_utilities_report.as_ref().map(|rep| {
                    crate::views::webgpu_earth::UrbanUtilitiesGpuInput {
                        report: rep,
                        visible: true,
                    }
                })
            } else {
                None
            };
            let compute_time_secs = (ui.ctx().input(|i| i.time) % 3600.0) as f32;
            let hazard_compute_input =
                self.build_hazard_compute_input(bim_project, compute_time_secs);
            let hazard_compute_opt = hazard_compute_input
                .enabled
                .then_some(hazard_compute_input.clone());
            let coastal_water_gpu_input = if self.show_terrain_contours
                && self.realistic_landscape_enabled
                && self.show_water_surface
            {
                self.active_site_tin
                    .as_ref()
                    .filter(|t| t.min_elevation < self.sea_level_m)
                    .map(|tin| crate::views::webgpu_earth::CoastalWaterGpuInput {
                        tin,
                        sea_level_m: self.sea_level_m,
                        visible: true,
                    })
            } else {
                None
            };
            self.webgpu_earth.active_eigen_fusion_overlay = self
                .eigen_fusion_overlay_visible
                .then(|| self.last_eigen_fusion_report.clone())
                .flatten();
            let active_axis = if self.gizmo_active_axis != crate::views::webgpu_earth::GizmoAxis::None {
                self.gizmo_active_axis
            } else {
                self.gizmo_hovered_axis
            };
            self.webgpu_earth.active_direct_manip = if self.globe_mode
                && (self.highlighted_bim_element.is_some()
                    || !self.selected_bim_elements.is_empty()
                    || self.hovered_bim_element.is_some())
            {
                Some(crate::views::webgpu_earth::DirectManipOverlayState {
                    selected: self.highlighted_bim_element,
                    extra_selected: self.selected_bim_elements.clone(),
                    hovered: self.hovered_bim_element,
                    active_axis,
                    drag_preview_delta_mm: self.gizmo_drag_delta_mm,
                    show_gizmo: self.gizmo_enabled
                        && self.globe_mode
                        && self.highlighted_bim_element.is_some_and(|(k, _)| {
                            !self.visibility_graphics.bim.is_bim_kind_locked(k)
                        }),
                })
            } else {
                None
            };
            self.webgpu_earth.rebar_3d_visible = self.rebar_3d_visible;
            self.webgpu_earth.concrete_xray_mode = self.concrete_xray_mode;
            self.webgpu_earth.force_diagram_mode = self.force_diagram_mode;
            self.webgpu_earth.force_diagram_scale = self.force_diagram_scale;
            self.webgpu_earth.show_load_arrows = self.show_load_arrows;
            self.webgpu_earth.load_arrows_scale = self.force_diagram_scale;
            self.webgpu_earth.show_story_drift = self.show_story_drift_overlay;
            self.webgpu_earth.active_story_drift_report = story_drift_snap;
            self.webgpu_earth.show_3d_grid_datum = self.show_3d_datum_overlay;
            self.webgpu_earth.active_datum_story_idx = self.active_datum_story_idx;
            self.webgpu_earth.show_slab_audit = self.show_slab_audit_overlay;
            self.webgpu_earth.active_slab_audit_report = slab_audit_snap;
            self.webgpu_earth.hardware_shadows_enabled = self.hardware_shadows_enabled;
            self.webgpu_earth.section_box_hovered_face = self.section_box_hovered_face;
            self.webgpu_earth.section_box_active_face = self.section_box_active_face;
            self.webgpu_earth.active_force_diagram_snapshot = force_diagram_snap;

            // Update v1.0.5 (1/10): Stream Real Earth Satellite/Hybrid/Street/Topo Web Mercator tiles into GPU atlas
            for ev in crate::core::web_bridge::earth_tile_poll_decoded(6) {
                let Some(basemap) = crate::core::gis::RealEarthBasemapMode::from_token(&ev.basemap)
                else {
                    continue;
                };
                let key = crate::core::gis::EarthTileKey {
                    basemap,
                    z: ev.z,
                    x: ev.x,
                    y: ev.y,
                };
                if ev.ok {
                    let _ = self
                        .earth_tile_atlas
                        .ingest_decoded_tile(key, ev.width, ev.height, ev.rgba);
                } else {
                    self.earth_tile_atlas.record_failed_tile(key);
                }
            }
            self.earth_tile_atlas.begin_frame();
            let visible_tiles = if self.real_earth_basemap.uses_live_tiles() {
                let vis = crate::core::gis::compute_visible_tiles(
                    self.world_map.center_lat_lon.0,
                    self.world_map.center_lat_lon.1,
                    self.world_map.zoom_level,
                    rect.width(),
                    rect.height(),
                    self.earth_world.camera.tilt_deg,
                    self.real_earth_basemap,
                );
                let to_fetch = self.earth_tile_atlas.request_missing_tiles(&vis);
                for key in to_fetch {
                    crate::core::web_bridge::earth_tile_request(
                        key.basemap.id(),
                        key.z,
                        key.x,
                        key.y,
                    );
                }
                vis
            } else {
                Vec::new()
            };

            // Update v1.0.5 (2/10): Automatic Global 3D DEM (AWS Terrarium) streaming & cursor telemetry
            for ev in crate::core::web_bridge::earth_dem_tile_poll_decoded(4) {
                let key = crate::core::gis::DemTileKey {
                    z: ev.z,
                    x: ev.x,
                    y: ev.y,
                };
                if ev.ok {
                    let _ = self
                        .earth_dem_cache
                        .ingest_dem_tile(key, ev.grid_res, ev.elevations_m);
                } else {
                    self.earth_dem_cache.record_failed_dem_tile(key);
                }
            }
            self.earth_dem_cache.begin_frame();
            if self.globe_mode && self.earth_dem_cache.enabled && self.world_map.zoom_level >= 7.5 {
                let needed_dem = crate::core::gis::EarthDemTileCache::compute_needed_dem_tiles(
                    self.world_map.center_lat_lon.0,
                    self.world_map.center_lat_lon.1,
                    self.world_map.zoom_level,
                    &visible_tiles,
                );
                let dem_fetch = self.earth_dem_cache.request_missing_dem_tiles(&needed_dem);
                for key in dem_fetch {
                    crate::core::web_bridge::earth_dem_tile_request(key.z, key.x, key.y);
                }
                if let Some(tel) = self.earth_dem_cache.sample_cursor_telemetry(
                    self.cursor_lat_lon.0,
                    self.cursor_lat_lon.1,
                    self.world_map.zoom_level,
                ) {
                    self.cursor_dem_elev_m = Some(tel.elev_m);
                    self.cursor_dem_slope_deg = Some(tel.slope_deg);
                } else if let Some(ref tin) = self.active_site_tin {
                    let origin = if self.ground_origin_anchored {
                        self.ground_origin_lat_lon
                    } else {
                        self.world_map.center_lat_lon
                    };
                    let mm = crate::core::gis::SlippyMapState::lat_lon_to_world_mm(
                        origin,
                        self.cursor_lat_lon.0,
                        self.cursor_lat_lon.1,
                    );
                    let ex = (mm[0] * 0.001) as f32;
                    let ny = (mm[1] * 0.001) as f32;
                    if ex.abs() <= tin.extent_x_m * 0.5 && ny.abs() <= tin.extent_y_m * 0.5 {
                        let (z, sl) = tin.sample_elevation_and_slope(ex, ny);
                        self.cursor_dem_elev_m = Some(z);
                        self.cursor_dem_slope_deg = Some(sl);
                    } else {
                        self.cursor_dem_elev_m = None;
                        self.cursor_dem_slope_deg = None;
                    }
                } else {
                    self.cursor_dem_elev_m = None;
                    self.cursor_dem_slope_deg = None;
                }
            } else {
                self.cursor_dem_elev_m = None;
                self.cursor_dem_slope_deg = None;
            }

            if self.earth_tile_atlas.in_flight_count() > 0
                || self.earth_dem_cache.in_flight_count() > 0
            {
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_millis(80));
            }
            self.webgpu_earth.sync_real_earth_tiles(
                rect,
                &self.world_map,
                &self.earth_world.camera,
                self.ground_origin_lat_lon,
                self.ground_origin_anchored,
                self.show_terrain_contours,
                self.active_site_tin.as_ref(),
                self.real_earth_basemap,
                &mut self.earth_tile_atlas,
                Some(&self.earth_dem_cache),
            );

            // Update v1.0.5 (3/10): Automatic Viewport-Driven 3D OSM Buildings, Roads & Waterways
            for ev in crate::core::web_bridge::earth_osm_tile_poll_decoded(2) {
                let key = crate::core::gis::OsmTileKey {
                    z: ev.z,
                    x: ev.x,
                    y: ev.y,
                };
                if ev.ok {
                    if let Ok(payload) = crate::core::gis::parse_overpass_tile_json(key, &ev.json) {
                        self.earth_osm_cache.ingest_osm_tile(key, payload);
                    } else {
                        self.earth_osm_cache.record_failed_osm_tile(key);
                    }
                } else {
                    self.earth_osm_cache.record_failed_osm_tile(key);
                }
            }
            self.earth_osm_cache.begin_frame();
            let now_secs = ui.ctx().input(|i| i.time);
            let curr_cam = (
                self.world_map.center_lat_lon.0,
                self.world_map.center_lat_lon.1,
                self.world_map.zoom_level,
            );
            let cam_moving = (curr_cam.0 - self.last_osm_cam_state.0).abs() > 1e-5
                || (curr_cam.1 - self.last_osm_cam_state.1).abs() > 1e-5
                || (curr_cam.2 - self.last_osm_cam_state.2).abs() > 0.02;
            self.last_osm_cam_state = curr_cam;
            if self.globe_mode
                && self.earth_osm_cache.enabled
                && self.world_map.zoom_level >= crate::core::gis::OSM_MIN_STREAM_ZOOM
            {
                let needed_osm = crate::core::gis::EarthOsmContextCache::compute_needed_osm_tiles(
                    curr_cam.0,
                    curr_cam.1,
                    curr_cam.2,
                );
                let to_fetch_osm = self
                    .earth_osm_cache
                    .request_missing_osm_tiles(&needed_osm, now_secs, cam_moving);
                for key in to_fetch_osm {
                    let (south, north, west, east) =
                        crate::core::gis::tile_bounds_lat_lon(key.z, key.x, key.y);
                    crate::core::web_bridge::earth_osm_tile_request(
                        key.z, key.x, key.y, south, west, north, east,
                    );
                }
            }
            if self.earth_osm_cache.in_flight_count() > 0 {
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_millis(100));
            }
            self.webgpu_earth.sync_live_osm_context(
                &self.earth_osm_cache,
                &self.world_map,
                self.ground_origin_lat_lon,
                self.ground_origin_anchored,
                self.show_terrain_contours,
                self.active_site_tin.as_ref(),
                Some(&self.earth_dem_cache),
            );

            let gpu_globe_active = self.webgpu_earth.schedule_paint_pass(
                ui,
                &painter,
                rect,
                &self.earth_world,
                &self.world_map,
                self.ground_origin_lat_lon,
                self.ground_origin_anchored,
                self.show_terrain_contours,
                self.realistic_landscape_enabled,
                self.sea_level_m,
                self.active_site_tin.as_ref(),
                &self.world_index,
                self.active_world_project_rel_path.as_deref(),
                &self.urban_vectors,
                Some(&self.city_scene),
                coastal_water_gpu_input,
                active_bim_gpu,
                hazard_gpu_input,
                subsurface_gpu_input,
                portfolio_gpu_input,
                hinge_gpu_input,
                fragility_gpu_input,
                shm_gpu_input,
                evacuation_gpu_input,
                risk_heatmap_gpu_input,
                field_qaqc_gpu_input,
                eigenflow_gpu_input,
                extreme_events_gpu_input,
                isolation_gpu_input,
                wind_gpu_input,
                shear_wall_gpu_input,
                connection_gpu_input,
                prestress_gpu_input,
                composite_gpu_input,
                reliability_gpu_input,
                foundation_gpu_input,
                construction_lca_gpu_input,
                zoning_envelope_gpu_input,
                spatial_program_gpu_input,
                massing_study_gpu_input,
                solar_envelope_gpu_input,
                daylight_interior_gpu_input,
                mep_systems_gpu_input,
                clash_guardrail_gpu_input,
                urban_utilities_gpu_input,
                hazard_compute_opt,
                &self.section_box,
                &self.measure_3d,
            );
            let xform = self.earth_world.render_3d_globe_with_gpu_mode(
                ui,
                &painter,
                rect,
                theme,
                &self.world_map,
                self.ground_origin_lat_lon,
                self.ground_origin_anchored,
                self.show_grid,
                self.active_tool.earth_brush_action(),
                self.cursor_lat_lon,
                self.is_frozen,
                gpu_globe_active,
            );
            if !gpu_globe_active && hazard_compute_input.enabled {
                self.paint_cpu_hazard_particles_fallback(&painter, rect, &xform, &hazard_compute_input);
            }
            if !gpu_globe_active && self.district_hazard.any_active() {
                self.paint_cpu_district_hazard_fallback(&painter, rect, theme, &xform);
            }
            if !gpu_globe_active && self.subsurface_ssi.xray_subsurface_visible {
                self.paint_cpu_subsurface_ssi_fallback(&painter, rect, theme, &xform, bim_project);
            }
            if !gpu_globe_active && self.ifcx_diff_overlay_active {
                self.paint_cpu_ifcx_diff_ghosts_fallback(&painter, rect, theme, &xform);
            }
            if !gpu_globe_active && self.portfolio_retrofit_config.overlay_visible {
                self.paint_cpu_portfolio_retrofit_fallback(&painter, rect, theme, &xform);
            }
            if !gpu_globe_active
                && self.earth_bim_author.active_lens == EarthBimLens::TimeHistoryReplay
            {
                self.paint_cpu_plastic_hinges_fallback(&painter, rect, theme, &xform, bim_project);
                if self.ground_motion_replay_config.show_fragility_loss_overlay {
                    self.paint_cpu_fragility_loss_fallback(&painter, rect, theme, &xform, bim_project);
                }
            } else if !gpu_globe_active
                && self.ground_motion_replay_config.show_fragility_loss_overlay
                && self.last_ground_motion_replay_report.is_some()
            {
                self.paint_cpu_fragility_loss_fallback(&painter, rect, theme, &xform, bim_project);
            }
            if !gpu_globe_active
                && self.earth_bim_author.active_lens == EarthBimLens::ShmDigitalTwin
            {
                self.paint_cpu_shm_triage_fallback(&painter, rect, &xform, bim_project);
            }
            if !gpu_globe_active && self.evacuation_config.overlay_visible {
                self.paint_cpu_evacuation_lifelines_fallback(&painter, rect, &xform);
            }
            if !gpu_globe_active && self.collab_state.config.risk_heatmap_visible {
                self.paint_cpu_district_risk_heatmap_fallback(&painter, rect, &xform);
            }
            if !gpu_globe_active && self.field_qaqc_overlay_visible {
                self.paint_cpu_field_qaqc_fallback(&painter, rect, &xform);
            }
            if !gpu_globe_active && self.eigenflow_overlay_visible {
                self.paint_cpu_eigenflow_fallback(&painter, rect, &xform);
            }
            if !gpu_globe_active && self.extreme_events_overlay_visible {
                self.paint_cpu_extreme_events_fallback(&painter, rect, &xform);
            }
            if !gpu_globe_active && self.isolation_overlay_visible {
                self.paint_cpu_isolation_fallback(&painter, rect, &xform);
            }
            if !gpu_globe_active && self.wind_overlay_visible {
                self.paint_cpu_wind_fallback(&painter, rect, &xform);
            }
            if !gpu_globe_active && self.shear_wall_overlay_visible {
                self.paint_cpu_shear_wall_fallback(&painter, rect, &xform);
            }
            if !gpu_globe_active && self.connection_overlay_visible {
                self.paint_cpu_connection_fallback(&painter, rect, &xform);
            }
            if !gpu_globe_active && self.prestress_overlay_visible {
                self.paint_cpu_prestress_fallback(&painter, rect, &xform);
            }
            if !gpu_globe_active && self.composite_overlay_visible {
                self.paint_cpu_composite_fallback(&painter, rect, &xform);
            }
            if !gpu_globe_active && self.reliability_overlay_visible {
                self.paint_cpu_reliability_fallback(&painter, rect, &xform);
            }
            if !gpu_globe_active && self.foundation_overlay_visible {
                self.paint_cpu_foundation_fallback(&painter, rect, &xform);
            }
            if !gpu_globe_active && self.construction_lca_overlay_visible {
                self.paint_cpu_construction_lca_fallback(&painter, rect, &xform);
            }
            if !gpu_globe_active && self.zoning_overlay_visible {
                self.paint_cpu_zoning_envelope_fallback(&painter, rect, &xform);
            }
            if !gpu_globe_active && self.program_overlay_visible {
                self.paint_cpu_spatial_program_fallback(&painter, rect, &xform);
            }
            if !gpu_globe_active && self.massing_overlay_visible {
                self.paint_cpu_massing_study_fallback(&painter, rect, &xform);
            }
            if !gpu_globe_active && self.solar_overlay_visible {
                self.paint_cpu_solar_envelope_fallback(&painter, rect, &xform);
            }
            if !gpu_globe_active && self.daylight_overlay_visible {
                self.paint_cpu_daylight_interior_fallback(&painter, rect, &xform);
            }
            if !gpu_globe_active && self.mep_overlay_visible {
                self.paint_cpu_mep_systems_fallback(&painter, rect, &xform);
            }
            if !gpu_globe_active && self.clash_overlay_visible {
                self.paint_cpu_clash_guardrail_fallback(&painter, rect, &xform);
            }
            if !gpu_globe_active && self.urban_utilities_overlay_visible {
                self.paint_cpu_urban_utilities_fallback(&painter, rect, &xform);
            }
            if !gpu_globe_active && self.last_intersection_report.is_some() {
                self.paint_cpu_city_intersections_fallback(&painter, rect, &xform);
            }
            self.last_globe_xform = Some(xform.clone());
            Some(xform)
        } else {
            self.last_globe_xform = None;
            self.world_map.render_world_background(
                ui,
                &painter,
                rect,
                theme,
                self.ground_origin_lat_lon,
                self.show_grid,
                false,
            );
            None
        };

        // 1b. Render Pure-Vector Grid (only in flat 2D or anchored 2D drafting mode), Local Vault Vector Layers, IFC/Survey TIN & World Buildings
        self.refresh_live_terrain_analysis_if_needed();
        let world_to_screen = |w: [f64; 2]| self.world_to_screen(rect, w);
        if self.should_paint_2d_cad_grid() {
            self.paint_grid(&painter, rect, theme, &world_to_screen);
        }
        if self.globe_mode {
            if let Some(ref xform) = active_globe_xform {
                if self.world_map.zoom_level >= 12.5 && self.urban_vectors.feature_count() > 0 {
                    let (min_la, max_la, min_lo, max_lo) = self.visible_geo_bbox(xform);
                    let vis_feats = self.urban_vectors.snapshot_visible(min_la, max_la, min_lo, max_lo, 900);
                    self.earth_world.paint_urban_vector_features(&painter, xform, theme, &vis_feats);
                }
            }
            if self.show_terrain_contours {
                if let Some((ref tin, ref xform)) = self.active_site_tin.as_ref().zip(active_globe_xform.as_ref()) {
                    self.earth_world.paint_site_tin_contours_and_hazards(
                        &painter,
                        xform,
                        theme,
                        self.ground_origin_lat_lon,
                        0.0,
                        tin,
                    );
                }
            }
            if let Some(ref xform) = active_globe_xform {
                self.paint_terrain_sculpt_brush_ring(&painter, xform);
                self.paint_road_spline_preview(&painter, xform);
                self.paint_zone_parcel_preview(&painter, xform);
                self.paint_section_box_wireframe_overlay(&painter, xform);
                self.paint_3d_measurements_overlay(&painter, xform, theme);
                self.paint_force_station_callout_overlay(&painter, xform, theme, bim_project);
                self.paint_story_drift_badges_overlay(&painter, xform, theme);
                self.paint_3d_grid_and_level_bubbles_overlay(&painter, xform, theme, bim_project);
                self.paint_slab_audit_badges_overlay(&painter, xform, theme);
                self.paint_review_pins_3d_overlay(&painter, xform, theme);
            }
            self.paint_planetary_world_buildings(&painter, rect, theme);
            if self.show_neighborhood_hazards {
                self.paint_neighborhood_hazards(&painter, rect, theme);
            }
        }
        if self.show_bim_base_layer {
            self.paint_bim_base_layer(
                &painter,
                rect,
                theme,
                bim_project,
                members,
                active_pillar,
                &world_to_screen,
            );
        }
        if self.show_domain_overlay {
            self.paint_domain_overlay(
                &painter,
                rect,
                theme,
                active_pillar,
                bim_project,
                members,
                &world_to_screen,
            );
        }
        if let Some(ref xform) = active_globe_xform {
            self.paint_selected_element_badge_overlay(&painter, xform, bim_project);
            self.paint_section_box_handles_overlay(&painter, xform);
        }
        if let (Some(a), Some(b)) = (self.marquee_start_screen, self.marquee_current_screen) {
            let sel_rect = Rect::from_two_pos(a, b);
            let mcol = Color32::from_rgb(56, 189, 248);
            painter.rect(
                sel_rect,
                CornerRadius::same(3),
                Color32::from_rgba_unmultiplied(56, 189, 248, 36),
                Stroke::new(1.5, mcol),
                egui::StrokeKind::Inside,
            );
            painter.text(
                sel_rect.min + egui::vec2(6.0, 4.0),
                egui::Align2::LEFT_TOP,
                "Box Select",
                egui::FontId::proportional(10.0),
                mcol,
            );
        }
        self.paint_entities(&painter, rect, theme, active_pillar, &world_to_screen);
        self.paint_live_preview(&painter, rect, theme, &world_to_screen);

        // Live Great-Circle Bridge / Corridor arc preview while dragging Earth megastructures
        if let (Some(start_ll), Some(kind)) = (
            self.pending_earth_arc_start,
            self.active_tool.earth_megastructure_kind(),
        ) {
            let arc_pts = crate::core::gis::great_circle_arc(start_ll, self.cursor_lat_lon, 20);
            let arc_color = kind.accent_color();
            let clip_arc = painter.with_clip_rect(rect);
            let proj_ll = |ll: (f64, f64)| -> Option<Pos2> {
                if let Some(ref xf) = active_globe_xform {
                    xf.project_lat_lon_elev(ll.0, ll.1, 0.0)
                        .and_then(|(p, _, vis)| if vis { Some(p) } else { None })
                } else {
                    Some(self.world_map.lat_lon_to_screen(ll.0, ll.1, rect))
                }
            };
            for pair in arc_pts.windows(2) {
                if let (Some(p0), Some(p1)) = (proj_ll(pair[0]), proj_ll(pair[1])) {
                    clip_arc.line_segment([p0, p1], Stroke::new(2.6, arc_color));
                }
            }
            if let Some(p_end) = proj_ll(self.cursor_lat_lon) {
                clip_arc.circle_filled(p_end, 4.5, arc_color);
            }
        }

        let geo_to_screen = |lat: f64, lon: f64| -> Pos2 {
            if let Some(ref xf) = active_globe_xform {
                if let Some((pos, _, vis)) = xf.project_lat_lon_elev(lat, lon, 0.0) {
                    if vis {
                        return pos;
                    }
                }
                Pos2::new(-1e6, -1e6)
            } else {
                self.world_map.lat_lon_to_screen(lat, lon, rect)
            }
        };
        self.render_geodetic_measure_overlay(&painter, rect, theme, &geo_to_screen);
        self.render_live_terrain_analysis_overlay(&painter, rect, theme, &geo_to_screen);
        self.render_site_parcel_overlay(&painter, rect, theme, &geo_to_screen);
        self.render_drainage_and_borehole_overlay(&painter, rect, theme, &geo_to_screen);
        self.render_fluid_authoring_overlay(&painter, rect, theme, &world_to_screen);
        if let Some(ref xf) = active_globe_xform {
            self.paint_earth_nav_hud(
                &painter,
                rect,
                theme,
                xf,
                freeze_pill_rect,
                compass_hovered,
                tilt_hovered,
            );
        }

        // Highlight clicked Earth target pin when an open Earth location is inspected
        if let Some((plat, plon)) = self.last_picked_earth_lat_lon {
            let pin_pos = geo_to_screen(plat, plon);
            if rect.expand(8.0).contains(pin_pos) {
                let clip = painter.with_clip_rect(rect);
                clip.circle_stroke(pin_pos, 13.0, Stroke::new(1.8, theme.accent_blue.gamma_multiply(0.85)));
                clip.circle_stroke(pin_pos, 6.5, Stroke::new(2.0, Color32::WHITE));
                clip.circle_filled(pin_pos, 3.8, theme.accent_blue);
            }
        }

        // Highlight geodetic site anchor when zoomed out on World Map / 3D Globe
        if !self.globe_mode
            && self.world_map.zoom_level < 12.5
            && (self.ground_origin_anchored || !self.entities.is_empty() || !bim_project.is_empty())
        {
            let site_pos = world_to_screen([0.0, 0.0]);
            if rect.expand(16.0).contains(site_pos) {
                painter.circle_filled(site_pos, 6.0, theme.accent_blue);
                painter.circle_stroke(site_pos, 11.0, Stroke::new(1.6, theme.accent_blue));
                painter.text(
                    site_pos + Vec2::new(12.0, -6.0),
                    Align2::LEFT_BOTTOM,
                    format!(
                        "Site Origin ({:.3}°, {:.3}°)",
                        self.ground_origin_lat_lon.0, self.ground_origin_lat_lon.1
                    ),
                    egui::FontId::monospace(10.0),
                    theme.text_primary,
                );
            }
        }

        if show_freeze_pill {
            Self::paint_floating_freeze_pill(
                &painter,
                freeze_pill_rect,
                theme,
                self.is_frozen,
                freeze_pill_hovered,
            );
        }

        if corner_radius > 0.0 {
            Self::paint_rounded_viewport_border(
                &painter,
                rect,
                corner_radius,
                theme.bg_sidebar,
                theme.border_subtle,
            );
        }

        rect
    }

    fn handle_universal_shortcuts(&mut self, ctx: &egui::Context, bim_project: &BimProject) {
        let fb = Self::poll_cad_shortcuts(ctx, self.is_frozen);
        if fb.toggle_freeze {
            self.is_frozen = !self.is_frozen;
            self.pending_start_mm = None;
            self.active_arc_end_mm = None;
            self.active_chain_pts_mm.clear();
            self.active_freehand_mm.clear();
            self.status_message = Some(if self.is_frozen {
                "Canvas Frozen (Space) • Scroll safely".to_string()
            } else {
                "Canvas Live (Space) • CAD keys & pan/draw active".to_string()
            });
        }
        if fb.escape {
            self.pending_start_mm = None;
            self.pending_earth_arc_start = None;
            self.marquee_anchor_mm = None;
            self.marquee_current_mm = None;
            self.active_freehand_mm.clear();
            self.measure_active = false;
            self.measure_3d.active = false;
            self.measure_3d.clear_pending();
            self.parcel_pick_active = false;
            self.parcel_draft_lat_lon.clear();
            self.set_single_selection(None);
            self.active_tool = UniversalCanvasTool::SelectPan;
        }
        if fb.undo {
            if self.active_tool.is_earth_tool() && self.earth_world.undo_earth() {
                self.status_message = Some("Undo Earth modification (Ctrl/Cmd+Z)".to_string());
            } else if self.undo() {
                self.status_message = Some("Undo canvas action (Ctrl/Cmd+Z)".to_string());
            } else if self.earth_world.undo_earth() {
                self.status_message = Some("Undo Earth modification (Ctrl/Cmd+Z)".to_string());
            }
        }
        if fb.redo {
            if self.active_tool.is_earth_tool() && self.earth_world.redo_earth() {
                self.status_message = Some("Redo Earth modification (Ctrl/Cmd+Y)".to_string());
            } else if self.redo() {
                self.status_message = Some("Redo canvas action (Ctrl/Cmd+Y)".to_string());
            } else if self.earth_world.redo_earth() {
                self.status_message = Some("Redo Earth modification (Ctrl/Cmd+Y)".to_string());
            }
        }
        if fb.delete_selected && self.delete_selected_or_last() {
            self.status_message = Some("Deleted canvas entity (Del)".to_string());
        }
        if fb.toggle_ortho {
            self.ortho_mode = !self.ortho_mode;
        }
        if fb.toggle_snap {
            self.snap_to_grid = !self.snap_to_grid;
        }
        if fb.toggle_osnap {
            self.osnap_enabled = !self.osnap_enabled;
            self.status_message = Some(format!(
                "Object Snap (OSNAP F4): {}",
                if self.osnap_enabled { "ON" } else { "OFF" }
            ));
        }
        if fb.fit_model {
            if self.ortho_2d.is_active() {
                let fit_rect = self
                    .last_canvas_rect
                    .unwrap_or_else(|| Rect::from_min_size(Pos2::ZERO, Vec2::new(1200.0, 760.0)));
                self.ortho_2d
                    .fit_to_bim(bim_project, self.active_site_parcel.as_ref(), fit_rect);
            } else if let Some(extents) = bim_project.plan_extents_mm() {
                self.fit_world_to_bim_extents(Some(extents));
            } else {
                self.fit_world_or_site(!bim_project.is_empty());
            }
        }
        if !self.is_frozen && self.globe_mode && !ctx.egui_wants_keyboard_input() {
            let (tilt_down, tilt_up, reset_north, toggle_tilt, num_idx) = ctx.input(|i| {
                let d = i.key_pressed(egui::Key::OpenBracket);
                let u = i.key_pressed(egui::Key::CloseBracket);
                let no_mods = !i.modifiers.ctrl && !i.modifiers.command && !i.modifiers.alt;
                let rn = no_mods && i.key_pressed(egui::Key::N);
                let tt = no_mods && i.key_pressed(egui::Key::U);
                let idx = if i.key_pressed(egui::Key::Num1) {
                    Some(0)
                } else if i.key_pressed(egui::Key::Num2) {
                    Some(1)
                } else if i.key_pressed(egui::Key::Num3) {
                    Some(2)
                } else if i.key_pressed(egui::Key::Num4) {
                    Some(3)
                } else if i.key_pressed(egui::Key::Num5) {
                    Some(4)
                } else if i.key_pressed(egui::Key::Num6) {
                    Some(5)
                } else if i.key_pressed(egui::Key::Num7) {
                    Some(6)
                } else if i.key_pressed(egui::Key::Num8) {
                    Some(7)
                } else if i.key_pressed(egui::Key::Num9) {
                    Some(8)
                } else {
                    None
                };
                (d, u, rn, tt, idx)
            });
            if tilt_down {
                self.earth_world.camera.cancel_smooth_orientation();
                self.earth_world.camera.tilt_deg =
                    (self.earth_world.camera.tilt_deg - 5.0).clamp(0.0, 65.0);
            }
            if tilt_up {
                self.earth_world.camera.cancel_smooth_orientation();
                self.earth_world.camera.tilt_deg =
                    (self.earth_world.camera.tilt_deg + 5.0).clamp(0.0, 65.0);
            }
            if reset_north {
                self.earth_world.camera.reset_north_smooth();
                self.status_message = Some("Compass aligned to True North (N)".to_string());
            }
            if toggle_tilt {
                self.earth_world.camera.toggle_nadir_tilt_smooth();
                self.status_message = Some(if self.earth_world.camera.tilt_deg > 8.0 {
                    "Top-down 2D nadir view (U)".to_string()
                } else {
                    "3D oblique Earth view (U)".to_string()
                });
            }
            if let Some(i) = num_idx {
                if let Some(tool) = UniversalCanvasTool::EARTH_TOOLS.get(i).copied() {
                    self.active_tool = tool;
                    self.pending_start_mm = None;
                    self.pending_earth_arc_start = None;
                    self.status_message = Some(format!(
                        "Selected Earth Tool: {} (key {})",
                        tool.short_label(),
                        i + 1
                    ));
                }
            }
        }
        if let Some(ch) = fb.letter_key {
            let mirror_x = bim_project
                .plan_extents_mm()
                .map_or(0.0, |(a, b)| 0.5 * (a[0] + b[0]));
            match ch {
                'G' => {
                    self.globe_mode = !self.globe_mode;
                    self.pending_earth_arc_start = None;
                    self.status_message = Some(if self.globe_mode {
                        "3D Google Earth Globe mode active (G)".to_string()
                    } else {
                        "2D Slippy World Map mode active (G)".to_string()
                    });
                }
                'V' => self.active_tool = UniversalCanvasTool::BoxSelect,
                'L' => self.active_tool = UniversalCanvasTool::Line,
                'R' => self.active_tool = UniversalCanvasTool::Rectangle,
                'C' => self.active_tool = UniversalCanvasTool::Circle,
                'D' => self.active_tool = UniversalCanvasTool::Dimension,
                'T' => self.active_tool = UniversalCanvasTool::Callout,
                'E' => self.active_tool = UniversalCanvasTool::Eraser,
                'M' => {
                    if self.translate_selected_or_last(1000.0, 0.0) {
                        self.status_message =
                            Some("Moved selected/last entity +1000 mm East (M)".to_string());
                    }
                }
                'O' => {
                    if self.offset_selected_or_last(500.0) {
                        self.status_message =
                            Some("Offset duplicate +500 mm (O)".to_string());
                    }
                }
                'X' => {
                    if self.mirror_selected_or_last(mirror_x) {
                        self.status_message =
                            Some(format!("Mirrored duplicate across X={mirror_x:.0} mm (X)"));
                    }
                }
                _ => {}
            }
        }
    }

}

pub(super) fn point_to_segment_dist(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let vx = b[0] - a[0];
    let vy = b[1] - a[1];
    let len_sq = vx * vx + vy * vy;
    if len_sq <= 1e-9 {
        return (p[0] - a[0]).hypot(p[1] - a[1]);
    }
    let t = (((p[0] - a[0]) * vx + (p[1] - a[1]) * vy) / len_sq).clamp(0.0, 1.0);
    let proj = [a[0] + t * vx, a[1] + t * vy];
    (p[0] - proj[0]).hypot(p[1] - proj[1])
}

pub(super) fn segment_intersection_2d(
    p: [f64; 2],
    r_end: [f64; 2],
    q: [f64; 2],
    s_end: [f64; 2],
) -> Option<[f64; 2]> {
    let rx = r_end[0] - p[0];
    let ry = r_end[1] - p[1];
    let sx = s_end[0] - q[0];
    let sy = s_end[1] - q[1];
    let denom = rx * sy - ry * sx;
    if denom.abs() < 1e-6 {
        return None;
    }
    let qpx = q[0] - p[0];
    let qpy = q[1] - p[1];
    let t = (qpx * sy - qpy * sx) / denom;
    let u = (qpx * ry - qpy * rx) / denom;
    if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) {
        Some([p[0] + t * rx, p[1] + t * ry])
    } else {
        None
    }
}

#[cfg(test)]
mod tests;
