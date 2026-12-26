//! views/spatial_workspace.rs — Phase 46: Antigravity Spatial Canvas Shell,
//! Unified Command Palette (`/`) & Smart Context Pop-Up Inspector.
//!
//! Provides a zero-chrome full-viewport Earth + BIM/CAD spatial workspace where all 15
//! engineering modules, structural lenses, generative BIM commands, and element-level
//! calculations live behind an Antigravity-style AI Command Bar and context-sensitive
//! floating element pop-ups.

use egui::Rect;

use crate::core::{BimCommand, BimElementKind, BimProject};
use crate::models::{NavigationPillar, StructuralMember};
use crate::views::build::Ground3DAuthorTool;
use crate::views::universal_canvas::UniversalCanvasTool;
use crate::views::{AiAssistantView, BuildView, UniversalCanvasState};


mod ai_tool_loop;
mod arch_env_ribbon_decks;
mod commands;
mod drawers;
mod island_ui;
mod hazards_ribbon_decks;
mod infra_ops_ribbon_decks;
mod launchpad_ui;
mod ribbon_decks;
mod ribbon_ui;
mod sheet_preview_ui;
mod smart_popup;
mod structural_ribbon_decks;
mod studio_ribbon_decks;
mod types;
pub use island_ui::SpatialIslandHost;
pub use sheet_preview_ui::SheetPreviewState;
pub use types::*;

/// Complete state for the Phase 48 Full-Canvas + Hover Dynamic Island UI.
pub struct SpatialWorkspaceState {
    pub spatial_mode_enabled: bool,
    pub embedded_uses_ribbon_deck: bool,
    pub active_canvas_mode: SpatialCanvasMode,
    pub active_view_mode: ViewportViewMode,
    pub view_mode_menu_open: bool,
    pub contextual_tool_layer_active: bool,
    pub active_lens: SpatialLens,
    pub selected_target: Option<SmartSelectionTarget>,
    pub popup_pinned: bool,
    pub popup_tab: SmartPopupTab,
    pub command_bar_expanded: bool,
    pub dynamic_island_rect: Rect,
    pub island_expanded_prev: bool,
    pub agent_mode: AgentExecutionMode,
    pub agent_model: AgentModelChoice,
    pub attached_contexts: Vec<AiContextAttachment>,
    pub context_picker_open: bool,
    pub context_search_query: String,
    pub vault_drawer_open: bool,
    pub vault_path_popover_open: bool,
    pub vault_inline_path: String,
    pub vault_inline_name: String,
    pub vault_feedback: Option<String>,
    pub history_popover_open: bool,
    pub conversation_title: String,
    pub conversation_archives: Vec<AgentThreadArchive>,
    pub turn_metadata: Vec<AntigravityTurnMeta>,
    pub pending_context_file_pick: bool,
    pub command_input: String,
    pub request_focus_command: bool,
    pub active_overlay_pillar: Option<NavigationPillar>,
    pub recent_trace_chips: Vec<AgentTraceChip>,
    pub last_uc_pick_seq: u64,
    pub last_build_pick_seq: u64,
    pub hud_rects: Vec<Rect>,
    composer_had_focus: bool,
    last_command_len: usize,

    // Phase 49 & 50: Live Gemini API, Planning Proposals, Obsidian Notes & Precision Placement
    pub gemini_api_key_draft: String,
    pub remember_gemini_key: bool,
    pub api_key_popover_open: bool,
    pub gemini_inflight_req_id: Option<u64>,
    pub pending_proposals: Vec<PlannedAgentProposal>,
    next_proposal_id: u64,
    pub sessions_dirty: bool,
    pub vault_sessions_hydrated: bool,
    pub vault_note_composer_open: bool,
    pub vault_note_title_input: String,
    pub vault_note_body_input: String,
    pub previewed_vault_note: Option<(String, String)>,
    pub preview_note_editing: bool,
    pub manual_place_x_mm: f64,
    pub manual_place_y_mm: f64,
    pub manual_polar_len_m: f64,
    pub manual_polar_deg: f64,

    // Editable element inspector draft state synced lazily when selection changes
    last_loaded_target: Option<SmartSelectionTarget>,
    pub edit_width_mm: f64,
    pub edit_depth_mm: f64,
    pub edit_length_mm: f64,
    pub edit_thickness_mm: f64,
    pub edit_rot_deg: f64,
    pub edit_is_structural: bool,
    pub edit_profile_name: String,
    pub active_4d_day: u32,
    // Phase 52: Mobile/touch island pin toggle, precision 2D draw drafts, & 2D entity style editor
    pub mobile_deck_pinned: bool,
    pub draw_2d_len_m: f64,
    pub draw_2d_deg: f64,
    pub draw_2d_rect_w_m: f64,
    pub draw_2d_rect_h_m: f64,
    pub draw_2d_radius_m: f64,
    pub sketch_edit_color: [u8; 3],
    pub sketch_edit_width: f32,
    // Phase 53: Chronological mixed Undo/Redo, Story/Slab authoring, & Obsidian Vault organizer
    pub undo_timeline: Vec<SpatialUndoDomain>,
    pub redo_timeline: Vec<SpatialUndoDomain>,
    last_bim_undo_len: usize,
    last_uc_undo_len: usize,
    pub active_story_idx: usize,
    pub vault_filter_query: String,
    pub vault_new_folder_name: String,
    pub vault_rename_target: Option<(String, String)>,
    // Phase 54: Restructured essential Dynamic Island drawer, subfolder note save, & structural triage
    pub hover_more_tools_open: bool,
    pub studio_tab: DynamicIslandStudioTab,
    pub vault_note_folder: String,
    // Phase 58: Planetary Portfolio triage filter inside Vault drawer & Dynamic Island
    pub world_portfolio_filter: crate::core::gis::WorldPortfolioFilter,
    // Phase 59: Batch City Geo-Assign UI state inside Vault drawer
    pub batch_pin_query: String,
    pub batch_pin_city_idx: usize,
    // Phase 72: Multi-Layer IFCX Visual Diff Drawer inside Single Dynamic Island
    pub ifcx_diff_drawer_open: bool,
    // Phase 73: District Portfolio Retrofit Pareto Optimizer Drawer
    pub portfolio_drawer_open: bool,
    // Phase 74: Live Earthquake Ground-Motion Replay & Async StructGNN-CRC Drawer
    pub ground_motion_drawer_open: bool,
    // Phase 75: Replay Drawer Sub-Tab (0 = Time-History, 1 = Response Spectrum & FEMA P-58 Fragility)
    pub ground_motion_drawer_tab: usize,
    // Phase 76: Live SHM Digital Twin & Automated Post-Earthquake ATC-20 Placard Triage Drawer
    pub shm_drawer_open: bool,
    pub shm_drawer_tab: usize,
    // Phase 77: Autonomous Multi-Hazard Evacuation Routing & Emergency Lifelines Drawer
    pub evacuation_drawer_open: bool,
    // Phase 80: Collaborative Multi-Layer IFCX Governance & 3D District Risk Field Drawer
    pub collab_drawer_open: bool,
    pub collab_drawer_tab: usize,
    // Phase 82: Field Construction QA/QC Spatial Waypoints & 1D Rebar BBS Cut-List Drawer
    pub field_qaqc_drawer_open: bool,
    pub field_qaqc_drawer_tab: usize,
    // Phase 83: EigenFlow Non-Linear Studio Drawer (Woodbury P1->P2 & Pushover ADRS)
    pub eigenflow_drawer_open: bool,
    pub eigenflow_drawer_tab: usize,
    // Phase 84: Extreme Events Studio Drawer (Blast UFC 3-340-02 & Fire ISO 834/EC)
    pub extreme_events_drawer_open: bool,
    pub extreme_events_drawer_tab: usize,
    // Update v0.8.4.1 (1/10 -> v0.8.5): Base Isolation & Damper Studio Drawer
    pub isolation_drawer_open: bool,
    pub isolation_drawer_tab: usize,
    // Update v0.8.4.2 (2/10 -> v0.8.5): Wind Aeroelasticity & ISO 10137 Comfort Drawer
    pub wind_drawer_open: bool,
    pub wind_drawer_tab: usize,
    // Update v0.8.4.3 (3/10 -> v0.8.5): Special RC Shear Wall, SBE & Coupling Beam Drawer
    pub shear_wall_drawer_open: bool,
    pub shear_wall_drawer_tab: usize,
    // Update v0.8.4.4 (4/10 -> v0.8.5): Steel Seismic Connection & Panel-Zone Drawer
    pub connection_drawer_open: bool,
    pub connection_drawer_tab: usize,
    // Update v0.8.4.5 (5/10 -> v0.8.5): Post-Tensioned Tendon Drape & Losses Drawer
    pub prestress_drawer_open: bool,
    pub prestress_drawer_tab: usize,
    // Update v0.8.4.6 (6/10 -> v0.8.5): Composite Deck & DG11 Vibration Drawer
    pub composite_drawer_open: bool,
    pub composite_drawer_tab: usize,
    // Update v0.8.4.7 (7/10 -> v0.8.5): Structural Reliability FORM/SORM Drawer
    pub reliability_drawer_open: bool,
    pub reliability_drawer_tab: usize,
    // Update v0.8.4.8 (8/10 -> v0.8.5): Deep Foundation Pile Group Drawer
    pub foundation_drawer_open: bool,
    pub foundation_drawer_tab: usize,
    // Update v0.8.4.9 (9/10 -> v0.8.5): 4D/5D/6D Construction & Carbon LCA Drawer
    pub construction_lca_drawer_open: bool,
    pub construction_lca_drawer_tab: usize,
    // Update v0.8.5.6 (6/10 -> v0.8.6): Site Zoning & 3D Buildable Envelope Drawer
    pub zoning_drawer_open: bool,
    pub zoning_drawer_tab: usize,
    // Update v0.8.5.7 (7/10 -> v0.8.6): Spatial Program & 3D Stack/Pack Drawer
    pub program_drawer_open: bool,
    pub program_drawer_tab: usize,
    // Update v0.8.5.8 (8/10 -> v0.8.6): Multi-Option Massing Explorer & 1-Click Mass-to-BIM Drawer
    pub massing_drawer_open: bool,
    pub massing_drawer_tab: usize,
    // Update v0.8.5.9 (9/10 -> v0.8.6): Chained AI Building Design Agent Drawer
    pub design_agent_drawer_open: bool,
    pub design_agent_brief_draft: String,
    // Update v0.8.6.1 (1/10 -> v0.8.7): 3D Solar Irradiation, Cast Shadow & SNI 6389 OTTV Drawer
    pub solar_drawer_open: bool,
    pub solar_drawer_tab: usize,
    // Update v0.8.6.4 (4/10 -> v0.8.7): Interior Daylight Autonomy (sDA/ASE/DGP) & Finishes Drawer
    pub daylight_drawer_open: bool,
    pub daylight_drawer_tab: usize,
    // Update v0.8.6.2 (2/10 -> v0.8.7): Smart Layered 10-Category AEC Ribbon Dynamic Island
    pub active_ribbon_tab: RibbonCategoryTab,
    // Update v1.0.6 (6/10 -> v1.0.6): Layered 4-Domain Navigation Hub (`Hub` -> Domain -> Tab)
    pub active_domain_layer: WorkspaceDomainLayer,
    // Update v1.0.6 (7/10 -> v1.0.6): Compact Parametric Edit strip docked directly above the middle toolbox
    pub parametric_edit_strip_open: bool,
    // Update v1.0.3 (1/10): Focused Workspace Profile switcher reducing default Row A & Row B clutter
    pub workspace_profile: WorkspaceProfile,
    pub workspace_profile_picker_open: bool,
    // Update v1.0.3 (5/10): Non-blocking 60-second FTUE Launchpad & 3-step micro-checklist
    pub launchpad: crate::core::LaunchpadState,
    // Update v1.0.3 (6/10): Crash-safe OPFS/IndexedDB Vault Recovery (10 rolling checkpoints)
    pub vault_recovery: crate::core::VaultRecoveryStore,
    // Update v1.0.3 (8/10): Custom Engineering Firm Title-Block Profile (S-000..S-205)
    pub title_block_profile: crate::core::TitleBlockProfile,
    // Update v1.0.3 (9/10): Interactive In-App A3 Vector Sheet Previewer (Pan/Zoom)
    pub sheet_preview: SheetPreviewState,
    // Update v0.8.7.4 (4/10 -> v0.8.8): Native Gemini Function Calling Loop & Custom Model ID
    pub custom_gemini_model_id: String,
    pub gemini_native_tools_enabled: bool,
    pub gemini_tool_loop_contents: Vec<serde_json::Value>,
    pub gemini_tool_loop_system_prompt: String,
    pub gemini_tool_loop_depth: u8,
    // Update v0.8.7.5 (5/10 -> v0.8.8): Building MEP Systems Studio Drawer
    pub mep_drawer_open: bool,
    pub mep_drawer_tab: usize,
    // Update v0.8.7.6 (6/10 -> v0.8.8): Unified 3D Clash & BCF Guardrail Drawer
    pub clash_drawer_open: bool,
    pub clash_drawer_tab: usize,
    // Update v0.8.7.7 (7/10 -> v0.8.8): Subsurface Urban Utilities & Underground X-Ray Drawer
    pub utilities_drawer_open: bool,
    pub utilities_drawer_tab: usize,
    // Update v0.8.7.8 (8/10 -> v0.8.8): City-to-BIM Promotion & Smart Road Intersections Drawer
    pub city_hub_drawer_open: bool,
    pub city_hub_drawer_tab: usize,
    // Update v0.9.5 (2/10): Story Drift, Torsional Irregularity & Soft-Story Audit Drawer
    pub story_drift_drawer_open: bool,
    // Update v0.9.5 (3/10): 3D Structural Grids & Parametric Level Elevations Drawer
    pub datum_drawer_open: bool,
    // Update v0.9.5 (5/10): 3D Slab Deflection, Crack-Width & Punching-Shear Audit Drawer
    pub slab_audit_drawer_open: bool,
    pub calc_trace_drawer_open: bool,
    // Update v0.8.8.1 (1/10 -> v0.8.9): Row A Project Browser & Properties Quick Pills + Unified Layers/VG
    pub project_browser_drawer_open: bool,
    pub project_browser_tab: usize,
    pub project_browser_search: String,
    pub project_browser_split_properties: bool,
    pub properties_drawer_open: bool,
    pub new_cad_layer_name: String,
    pub new_ifcx_layer_name: String,
    // Update v0.8.9.5 (5/10 -> v0.9.0): IFCX Variant Sets Sub-Tab & Capture Name
    pub ifcx_stack_subtab: usize,
    pub new_ifcx_variant_name: String,
    // Update v0.8.9.8 (8/10 -> v0.9.0): Local WebGPU WebLLM (Qwen 3.5 GeoBIM) Bridge & Tool Loop
    pub webllm_model_id: String,
    pub webllm_custom_model_url: String,
    pub webllm_custom_model_lib_url: String,
    pub webllm_json_tools_enabled: bool,
    pub webllm_inflight_req_id: Option<u64>,
    pub webllm_pending_prompt: Option<(String, Vec<serde_json::Value>)>,
    pub webllm_pending_user_text: Option<String>,
    pub webllm_tool_loop_messages: Vec<serde_json::Value>,
    pub webllm_tool_loop_system_prompt: String,
    pub webllm_tool_loop_depth: u8,
    pub webllm_last_tool_signature: Option<String>,
    pub webllm_self_repair_attempts: u8,
    pub webllm_autoload_triggered: bool,
    pub webllm_user_overrode_model: bool,
    // Update v0.9.3.5 (5/10 -> v0.9.4): Live EigenThink Tool Timeline Card
    pub eigenthink_tool_timeline: Option<EigenThinkToolTimeline>,
    pub eigenthink_timeline_card_visible: bool,
    pub eigenthink_timeline_expanded: bool,
    // Update v0.8.9.9 (9/10 -> v0.9.0): Low-Profile Horizontal-Slide Dynamic Island & IFCXQL Query
    pub island_height_expanded: bool,
    pub ifcxql_query_input: String,
    pub last_ifcxql_result: Option<crate::core::IfcxQueryResult>,
    // Update v0.9.0.5 (5/10 -> v0.9.1): Real-World Earth Streamer (Geocoding, DEM & OSM)
    pub geo_search_query: String,
    pub geo_search_hits: Vec<crate::core::gis::RealWorldGeocodeHit>,
    pub geo_stream_radius_m: f64,
    pub geo_stream_busy: bool,
    pub geo_stream_status: String,
    // Update v1.0.6 (2/10): Inline /fly place search debounce & auto-fly
    pub fly_geocode_last_query: String,
    pub fly_geocode_last_dispatch_secs: f64,
    pub pending_fly_on_geocode: bool,
    // Update v0.9.5 (9/10 -> v0.9.6): Multi-layer Dynamic Island Ribbon Deck states
    pub project_browser_ribbon_layer: ProjectBrowserRibbonLayer,
    pub properties_ribbon_layer: PropertiesRibbonLayer,
    pub vault_ribbon_layer: VaultRibbonLayer,
    pub api_key_ribbon_layer: ApiKeyRibbonLayer,
    pub shortcuts_ribbon_layer: ShortcutsRibbonLayer,
    // Update v0.9.5 (4/10 -> v0.9.6): Core Structural Studio Multi-layer Ribbon Deck states
    pub story_drift_ribbon_layer: StoryDriftRibbonLayer,
    pub slab_audit_ribbon_layer: SlabAuditRibbonLayer,
    pub datum_ribbon_layer: DatumRibbonLayer,
    pub shear_wall_ribbon_layer: ShearWallRibbonLayer,
    pub foundation_ribbon_layer: FoundationRibbonLayer,
    // Update v0.9.5 (5/10 -> v0.9.6): Remaining Structural Studio Multi-layer Ribbon Deck states
    pub connection_ribbon_layer: ConnectionRibbonLayer,
    pub prestress_ribbon_layer: PrestressRibbonLayer,
    pub composite_ribbon_layer: CompositeRibbonLayer,
    pub reliability_ribbon_layer: ReliabilityRibbonLayer,
    pub isolation_ribbon_layer: IsolationRibbonLayer,
    pub wind_ribbon_layer: WindRibbonLayer,
    // Update v0.9.5 (6/10 -> v0.9.6): Hazard, Digital Twin & Nonlinear Multi-layer Ribbon Deck states
    pub ifcx_diff_ribbon_layer: IfcxDiffRibbonLayer,
    pub portfolio_ribbon_layer: PortfolioRibbonLayer,
    pub ground_motion_ribbon_layer: GroundMotionRibbonLayer,
    pub shm_ribbon_layer: ShmRibbonLayer,
    pub evacuation_ribbon_layer: EvacuationRibbonLayer,
    pub eigenflow_ribbon_layer: EigenFlowRibbonLayer,
    pub extreme_events_ribbon_layer: ExtremeEventsRibbonLayer,
    // Update v0.9.5 (7/10 -> v0.9.6): Architecture, Massing & Environmental Multi-layer Ribbon Deck states
    pub zoning_ribbon_layer: ZoningRibbonLayer,
    pub program_ribbon_layer: ProgramRibbonLayer,
    pub massing_ribbon_layer: MassingRibbonLayer,
    pub design_agent_ribbon_layer: DesignAgentRibbonLayer,
    pub solar_ribbon_layer: SolarRibbonLayer,
    pub daylight_ribbon_layer: DaylightRibbonLayer,
    // Update v0.9.5 (8/10 -> v0.9.6): MEP, Urban Infra, Construction & Collab Multi-layer Ribbon Deck states
    pub mep_ribbon_layer: MepRibbonLayer,
    pub clash_ribbon_layer: ClashRibbonLayer,
    pub utilities_ribbon_layer: UtilitiesRibbonLayer,
    pub city_hub_ribbon_layer: CityHubRibbonLayer,
    pub construction_lca_ribbon_layer: ConstructionLcaRibbonLayer,
    pub field_qaqc_ribbon_layer: FieldQaqcRibbonLayer,
    pub collab_ribbon_layer: CollabRibbonLayer,
    pub bcf_pin_title_draft: String,
    pub bcf_discipline_filter: Option<crate::core::ifcx_collab::CollabDiscipline>,
    pub vault_ribbon_path_input: String,
    pub vault_ribbon_new_name_input: String,
    // Update v0.9.1.6 (6/10 -> v0.9.2): EigenThink Autonomous 4-Stage Pipeline & Stepper Card
    pub active_autonomous_pipeline: Option<crate::core::eigen_pipeline::AutonomousPipelineReport>,
    pub autonomous_pipeline_card_visible: bool,
}

impl Default for SpatialWorkspaceState {
    fn default() -> Self {
        Self {
            spatial_mode_enabled: true,
            embedded_uses_ribbon_deck: false,
            active_canvas_mode: SpatialCanvasMode::EarthGlobe,
            active_view_mode: ViewportViewMode::Isometric3D,
            view_mode_menu_open: false,
            contextual_tool_layer_active: false,
            active_lens: SpatialLens::Clean,
            selected_target: None,
            popup_pinned: false,
            popup_tab: SmartPopupTab::Properties,
            command_bar_expanded: false,
            dynamic_island_rect: Rect::NOTHING,
            island_expanded_prev: false,
            agent_mode: AgentExecutionMode::Planning,
            agent_model: AgentModelChoice::EigenAiProFem,
            attached_contexts: Vec::new(),
            context_picker_open: false,
            context_search_query: String::new(),
            vault_drawer_open: false,
            vault_path_popover_open: false,
            vault_inline_path: crate::core::InternalVault::default_vault_dir()
                .to_string_lossy()
                .to_string(),
            vault_inline_name: "EigenGraph_Vault".to_string(),
            vault_feedback: None,
            history_popover_open: false,
            conversation_title: "EigenAI Spatial Agent".to_string(),
            conversation_archives: Vec::new(),
            turn_metadata: Vec::new(),
            pending_context_file_pick: false,
            command_input: String::new(),
            request_focus_command: false,
            active_overlay_pillar: None,
            recent_trace_chips: vec![AgentTraceChip {
                label: "Earth Globe Ready • Hover Dynamic Island for Vault, AI & Draw".to_string(),
                ok: true,
            }],
            last_uc_pick_seq: 0,
            last_build_pick_seq: 0,
            hud_rects: Vec::new(),
            composer_had_focus: false,
            last_command_len: 0,
            gemini_api_key_draft: String::new(),
            remember_gemini_key: false,
            api_key_popover_open: false,
            gemini_inflight_req_id: None,
            pending_proposals: Vec::new(),
            next_proposal_id: 1,
            sessions_dirty: false,
            vault_sessions_hydrated: false,
            vault_note_composer_open: false,
            vault_note_title_input: String::new(),
            vault_note_body_input: String::new(),
            previewed_vault_note: None,
            preview_note_editing: false,
            manual_place_x_mm: 0.0,
            manual_place_y_mm: 0.0,
            manual_polar_len_m: 6.0,
            manual_polar_deg: 0.0,
            last_loaded_target: None,
            edit_width_mm: 400.0,
            edit_depth_mm: 400.0,
            edit_length_mm: 1400.0,
            edit_thickness_mm: 450.0,
            edit_rot_deg: 0.0,
            edit_is_structural: true,
            edit_profile_name: "RC 400x400".to_string(),
            active_4d_day: 90,
            mobile_deck_pinned: false,
            draw_2d_len_m: 6.0,
            draw_2d_deg: 0.0,
            draw_2d_rect_w_m: 8.0,
            draw_2d_rect_h_m: 5.0,
            draw_2d_radius_m: 3.0,
            sketch_edit_color: [59, 130, 246],
            sketch_edit_width: 2.2,
            undo_timeline: Vec::new(),
            redo_timeline: Vec::new(),
            last_bim_undo_len: 0,
            last_uc_undo_len: 0,
            active_story_idx: 0,
            vault_filter_query: String::new(),
            vault_new_folder_name: String::new(),
            vault_rename_target: None,
            hover_more_tools_open: false,
            studio_tab: DynamicIslandStudioTab::ViewAndLens,
            vault_note_folder: "KnowledgeBase".to_string(),
            world_portfolio_filter: crate::core::gis::WorldPortfolioFilter::All,
            batch_pin_query: String::new(),
            batch_pin_city_idx: 0,
            ifcx_diff_drawer_open: false,
            portfolio_drawer_open: false,
            ground_motion_drawer_open: false,
            ground_motion_drawer_tab: 0,
            shm_drawer_open: false,
            shm_drawer_tab: 0,
            evacuation_drawer_open: false,
            collab_drawer_open: false,
            collab_drawer_tab: 0,
            field_qaqc_drawer_open: false,
            field_qaqc_drawer_tab: 0,
            eigenflow_drawer_open: false,
            eigenflow_drawer_tab: 0,
            extreme_events_drawer_open: false,
            extreme_events_drawer_tab: 0,
            isolation_drawer_open: false,
            isolation_drawer_tab: 0,
            wind_drawer_open: false,
            wind_drawer_tab: 0,
            shear_wall_drawer_open: false,
            shear_wall_drawer_tab: 0,
            connection_drawer_open: false,
            connection_drawer_tab: 0,
            prestress_drawer_open: false,
            prestress_drawer_tab: 0,
            composite_drawer_open: false,
            composite_drawer_tab: 0,
            reliability_drawer_open: false,
            reliability_drawer_tab: 0,
            foundation_drawer_open: false,
            foundation_drawer_tab: 0,
            construction_lca_drawer_open: false,
            construction_lca_drawer_tab: 0,
            zoning_drawer_open: false,
            zoning_drawer_tab: 0,
            program_drawer_open: false,
            program_drawer_tab: 0,
            massing_drawer_open: false,
            massing_drawer_tab: 0,
            design_agent_drawer_open: false,
            design_agent_brief_draft: "Design a 10-story mixed-use tower on 54x42m urban lot, KDB 60%, KLB 5.0, 7.2m bay".to_string(),
            solar_drawer_open: false,
            solar_drawer_tab: 0,
            daylight_drawer_open: false,
            daylight_drawer_tab: 0,
            active_ribbon_tab: RibbonCategoryTab::Modeling,
            active_domain_layer: WorkspaceDomainLayer::Hub,
            parametric_edit_strip_open: false,
            workspace_profile: WorkspaceProfile::CoreStructural,
            workspace_profile_picker_open: false,
            launchpad: crate::core::LaunchpadState::default(),
            vault_recovery: crate::core::VaultRecoveryStore::new(),
            title_block_profile: crate::core::TitleBlockProfile::default(),
            sheet_preview: SheetPreviewState::default(),
            custom_gemini_model_id: String::new(),
            gemini_native_tools_enabled: true,
            gemini_tool_loop_contents: Vec::new(),
            gemini_tool_loop_system_prompt: String::new(),
            gemini_tool_loop_depth: 0,
            mep_drawer_open: false,
            mep_drawer_tab: 0,
            clash_drawer_open: false,
            clash_drawer_tab: 0,
            utilities_drawer_open: false,
            utilities_drawer_tab: 0,
            city_hub_drawer_open: false,
            city_hub_drawer_tab: 0,
            story_drift_drawer_open: false,
            datum_drawer_open: false,
            slab_audit_drawer_open: false,
            calc_trace_drawer_open: false,
            project_browser_drawer_open: false,
            project_browser_tab: 0,
            project_browser_search: String::new(),
            project_browser_split_properties: true,
            properties_drawer_open: false,
            new_cad_layer_name: String::new(),
            new_ifcx_layer_name: String::new(),
            ifcx_stack_subtab: 0,
            new_ifcx_variant_name: String::new(),
            webllm_model_id: crate::core::web_bridge::EIGENTHINK_MODEL_ID.to_string(),
            webllm_custom_model_url: String::new(),
            webllm_custom_model_lib_url: String::new(),
            webllm_json_tools_enabled: true,
            webllm_inflight_req_id: None,
            webllm_pending_prompt: None,
            webllm_pending_user_text: None,
            webllm_tool_loop_messages: Vec::new(),
            webllm_tool_loop_system_prompt: String::new(),
            webllm_tool_loop_depth: 0,
            webllm_last_tool_signature: None,
            webllm_self_repair_attempts: 0,
            webllm_autoload_triggered: false,
            webllm_user_overrode_model: false,
            eigenthink_tool_timeline: None,
            eigenthink_timeline_card_visible: false,
            eigenthink_timeline_expanded: true,
            island_height_expanded: false,
            ifcxql_query_input: "class:IfcColumn".to_string(),
            last_ifcxql_result: None,
            geo_search_query: "Bandung".to_string(),
            geo_search_hits: Vec::new(),
            geo_stream_radius_m: 220.0,
            geo_stream_busy: false,
            geo_stream_status: "Search any address/coordinates or load real DEM + OSM here.".to_string(),
            fly_geocode_last_query: String::new(),
            fly_geocode_last_dispatch_secs: 0.0,
            pending_fly_on_geocode: false,
            project_browser_ribbon_layer: ProjectBrowserRibbonLayer::default(),
            properties_ribbon_layer: PropertiesRibbonLayer::default(),
            vault_ribbon_layer: VaultRibbonLayer::default(),
            api_key_ribbon_layer: ApiKeyRibbonLayer::default(),
            shortcuts_ribbon_layer: ShortcutsRibbonLayer::default(),
            story_drift_ribbon_layer: StoryDriftRibbonLayer::default(),
            slab_audit_ribbon_layer: SlabAuditRibbonLayer::default(),
            datum_ribbon_layer: DatumRibbonLayer::default(),
            shear_wall_ribbon_layer: ShearWallRibbonLayer::default(),
            foundation_ribbon_layer: FoundationRibbonLayer::default(),
            connection_ribbon_layer: ConnectionRibbonLayer::default(),
            prestress_ribbon_layer: PrestressRibbonLayer::default(),
            composite_ribbon_layer: CompositeRibbonLayer::default(),
            reliability_ribbon_layer: ReliabilityRibbonLayer::default(),
            isolation_ribbon_layer: IsolationRibbonLayer::default(),
            wind_ribbon_layer: WindRibbonLayer::default(),
            ifcx_diff_ribbon_layer: IfcxDiffRibbonLayer::default(),
            portfolio_ribbon_layer: PortfolioRibbonLayer::default(),
            ground_motion_ribbon_layer: GroundMotionRibbonLayer::default(),
            shm_ribbon_layer: ShmRibbonLayer::default(),
            evacuation_ribbon_layer: EvacuationRibbonLayer::default(),
            eigenflow_ribbon_layer: EigenFlowRibbonLayer::default(),
            extreme_events_ribbon_layer: ExtremeEventsRibbonLayer::default(),
            zoning_ribbon_layer: ZoningRibbonLayer::default(),
            program_ribbon_layer: ProgramRibbonLayer::default(),
            massing_ribbon_layer: MassingRibbonLayer::default(),
            design_agent_ribbon_layer: DesignAgentRibbonLayer::default(),
            solar_ribbon_layer: SolarRibbonLayer::default(),
            daylight_ribbon_layer: DaylightRibbonLayer::default(),
            mep_ribbon_layer: MepRibbonLayer::default(),
            clash_ribbon_layer: ClashRibbonLayer::default(),
            utilities_ribbon_layer: UtilitiesRibbonLayer::default(),
            city_hub_ribbon_layer: CityHubRibbonLayer::default(),
            construction_lca_ribbon_layer: ConstructionLcaRibbonLayer::default(),
            field_qaqc_ribbon_layer: FieldQaqcRibbonLayer::default(),
            collab_ribbon_layer: CollabRibbonLayer::default(),
            bcf_pin_title_draft: String::new(),
            bcf_discipline_filter: None,
            vault_ribbon_path_input: crate::core::InternalVault::default_vault_dir()
                .to_string_lossy()
                .to_string(),
            vault_ribbon_new_name_input: "EigenGraph_Vault".to_string(),
            active_autonomous_pipeline: None,
            autonomous_pipeline_card_visible: false,
        }
    }
}

impl SpatialWorkspaceState {
    /// Returns the effective Gemini REST model ID (custom override if non-empty, else active preset).
    pub fn active_gemini_model_id(&self) -> String {
        let custom = self.custom_gemini_model_id.trim();
        if !custom.is_empty() {
            custom.to_string()
        } else {
            self.agent_model.gemini_model_id().to_string()
        }
    }

    /// Returns a human-readable label for the currently selected AI reasoning model.
    pub fn active_model_display_label(&self) -> String {
        if self.agent_model == AgentModelChoice::WebLlmLocal {
            "EigenThink (Qwen 3.5 4B)".to_string()
        } else {
            let custom = self.custom_gemini_model_id.trim();
            if !custom.is_empty() {
                format!("Gemini ({custom})")
            } else {
                self.agent_model.short_label().to_string()
            }
        }
    }

    /// Returns true when the local WebGPU WebLLM (Qwen 3.5) reasoning engine is active.
    pub fn is_webllm_armed(&self) -> bool {
        self.agent_model == AgentModelChoice::WebLlmLocal
    }

    /// Returns true when a Gemini API key is configured alongside a Gemini preset or custom model ID.
    pub fn is_live_gemini_armed(&self) -> bool {
        if self.agent_model == AgentModelChoice::WebLlmLocal {
            return false;
        }
        !self.gemini_api_key_draft.trim().is_empty()
            && (self.agent_model != AgentModelChoice::EigenAiProFem
                || !self.custom_gemini_model_id.trim().is_empty())
    }
    /// Returns true when the Floating Dynamic Island is hovered, has an active composer/popover,
    /// or displays the active Earth Site Location card.
    pub fn is_dynamic_island_expanded(&self, ctx: &egui::Context) -> bool {
        let pointer_pos = ctx.input(|i| i.pointer.hover_pos());
        let hover_margin = if self.island_expanded_prev { 12.0 } else { 4.0 };
        let hovered_island = self.dynamic_island_rect.is_positive()
            && pointer_pos.is_some_and(|p| {
                self.dynamic_island_rect.expand(hover_margin).contains(p)
            });
        let engaged = self.composer_had_focus
            || !self.command_input.trim().is_empty()
            || self.context_picker_open
            || self.vault_drawer_open
            || self.vault_path_popover_open
            || self.history_popover_open
            || self.api_key_popover_open
            || self.ifcx_diff_drawer_open
            || self.portfolio_drawer_open
            || self.ground_motion_drawer_open
            || self.shm_drawer_open
            || self.evacuation_drawer_open
            || self.collab_drawer_open
            || self.field_qaqc_drawer_open
            || self.eigenflow_drawer_open
            || self.extreme_events_drawer_open
            || self.isolation_drawer_open
            || self.wind_drawer_open
            || self.shear_wall_drawer_open
            || self.connection_drawer_open
            || self.prestress_drawer_open
            || self.composite_drawer_open
            || self.reliability_drawer_open
            || self.foundation_drawer_open
            || self.construction_lca_drawer_open
            || self.zoning_drawer_open
            || self.program_drawer_open
            || self.massing_drawer_open
            || self.design_agent_drawer_open
            || self.solar_drawer_open
            || self.daylight_drawer_open
            || self.mep_drawer_open
            || self.clash_drawer_open
            || self.utilities_drawer_open
            || self.city_hub_drawer_open
            || self.story_drift_drawer_open
            || self.datum_drawer_open
            || self.slab_audit_drawer_open
            || self.calc_trace_drawer_open
            || self.project_browser_drawer_open
            || self.properties_drawer_open
            || self.gemini_inflight_req_id.is_some()
            || self.webllm_inflight_req_id.is_some()
            || self.webllm_pending_prompt.is_some()
            || self.mobile_deck_pinned
            || self.selected_target.is_some()
            || self.view_mode_menu_open
            || self.contextual_tool_layer_active
            || self.workspace_profile_picker_open
            || self.launchpad.open
            || self.sheet_preview.open
            || self.command_bar_expanded;
        hovered_island || engaged
    }

    /// Switches the active layered 4-Domain Navigation Hub layer and ensures the selected
    /// ribbon tab belongs to that domain when entering a domain layer.
    pub fn enter_domain_layer(&mut self, domain: WorkspaceDomainLayer) {
        self.active_domain_layer = domain;
        if domain != WorkspaceDomainLayer::Hub {
            let tabs = domain.tabs();
            if !tabs.contains(&self.active_ribbon_tab) {
                if let Some(&first) = tabs.first() {
                    self.active_ribbon_tab = first;
                }
            }
        }
    }

    /// Collapses any pinned Dynamic Island drawers/popovers so moving cursor to Earth folds it back.
    pub fn collapse_dynamic_island(&mut self) {
        self.active_domain_layer = WorkspaceDomainLayer::Hub;
        self.parametric_edit_strip_open = false;
        self.command_bar_expanded = false;
        self.view_mode_menu_open = false;
        self.context_picker_open = false;
        self.vault_drawer_open = false;
        self.vault_path_popover_open = false;
        self.history_popover_open = false;
        self.api_key_popover_open = false;
        self.ifcx_diff_drawer_open = false;
        self.portfolio_drawer_open = false;
        self.ground_motion_drawer_open = false;
        self.shm_drawer_open = false;
        self.evacuation_drawer_open = false;
        self.collab_drawer_open = false;
        self.field_qaqc_drawer_open = false;
        self.eigenflow_drawer_open = false;
        self.extreme_events_drawer_open = false;
        self.isolation_drawer_open = false;
        self.wind_drawer_open = false;
        self.shear_wall_drawer_open = false;
        self.connection_drawer_open = false;
        self.prestress_drawer_open = false;
        self.composite_drawer_open = false;
        self.reliability_drawer_open = false;
        self.foundation_drawer_open = false;
        self.construction_lca_drawer_open = false;
        self.zoning_drawer_open = false;
        self.program_drawer_open = false;
        self.massing_drawer_open = false;
        self.design_agent_drawer_open = false;
        self.solar_drawer_open = false;
        self.daylight_drawer_open = false;
        self.mep_drawer_open = false;
        self.clash_drawer_open = false;
        self.utilities_drawer_open = false;
        self.city_hub_drawer_open = false;
        self.story_drift_drawer_open = false;
        self.story_drift_ribbon_layer = StoryDriftRibbonLayer::Root;
        self.datum_drawer_open = false;
        self.datum_ribbon_layer = DatumRibbonLayer::Root;
        self.slab_audit_drawer_open = false;
        self.calc_trace_drawer_open = false;
        self.slab_audit_ribbon_layer = SlabAuditRibbonLayer::Root;
        self.shear_wall_ribbon_layer = ShearWallRibbonLayer::Root;
        self.foundation_ribbon_layer = FoundationRibbonLayer::Root;
        self.connection_ribbon_layer = ConnectionRibbonLayer::Root;
        self.prestress_ribbon_layer = PrestressRibbonLayer::Root;
        self.composite_ribbon_layer = CompositeRibbonLayer::Root;
        self.reliability_ribbon_layer = ReliabilityRibbonLayer::Root;
        self.isolation_ribbon_layer = IsolationRibbonLayer::Root;
        self.wind_ribbon_layer = WindRibbonLayer::Root;
        self.ifcx_diff_ribbon_layer = IfcxDiffRibbonLayer::Root;
        self.portfolio_ribbon_layer = PortfolioRibbonLayer::Root;
        self.ground_motion_ribbon_layer = GroundMotionRibbonLayer::Root;
        self.shm_ribbon_layer = ShmRibbonLayer::Root;
        self.evacuation_ribbon_layer = EvacuationRibbonLayer::Root;
        self.eigenflow_ribbon_layer = EigenFlowRibbonLayer::Root;
        self.extreme_events_ribbon_layer = ExtremeEventsRibbonLayer::Root;
        self.zoning_ribbon_layer = ZoningRibbonLayer::Root;
        self.program_ribbon_layer = ProgramRibbonLayer::Root;
        self.massing_ribbon_layer = MassingRibbonLayer::Root;
        self.design_agent_ribbon_layer = DesignAgentRibbonLayer::Root;
        self.solar_ribbon_layer = SolarRibbonLayer::Root;
        self.daylight_ribbon_layer = DaylightRibbonLayer::Root;
        self.mep_ribbon_layer = MepRibbonLayer::Root;
        self.clash_ribbon_layer = ClashRibbonLayer::Root;
        self.utilities_ribbon_layer = UtilitiesRibbonLayer::Root;
        self.city_hub_ribbon_layer = CityHubRibbonLayer::Root;
        self.construction_lca_ribbon_layer = ConstructionLcaRibbonLayer::Root;
        self.field_qaqc_ribbon_layer = FieldQaqcRibbonLayer::Root;
        self.collab_ribbon_layer = CollabRibbonLayer::Root;
        self.project_browser_drawer_open = false;
        self.properties_drawer_open = false;
        self.mobile_deck_pinned = false;
        self.hover_more_tools_open = false;
        self.composer_had_focus = false;
        self.selected_target = None;
        self.popup_pinned = false;
    }

    /// Toggles `"vault"`, `"context"`, `"history"`, or `"api_key"` exclusively so
    /// multiple popovers never stack vertically inside the Dynamic Island.
    pub fn toggle_exclusive_drawer(&mut self, drawer: &'static str) {
        if drawer != "vault" {
            self.vault_drawer_open = false;
            self.vault_path_popover_open = false;
            self.vault_ribbon_layer = VaultRibbonLayer::Root;
        } else {
            self.vault_drawer_open = !self.vault_drawer_open;
            self.vault_ribbon_layer = VaultRibbonLayer::Root;
            if !self.vault_drawer_open {
                self.vault_path_popover_open = false;
            }
        }
        if drawer != "launchpad" {
            self.launchpad.open = false;
        } else {
            self.launchpad.open = !self.launchpad.open;
        }
        if drawer != "workspace_profile" {
            self.workspace_profile_picker_open = false;
        } else {
            self.workspace_profile_picker_open = !self.workspace_profile_picker_open;
        }
        if drawer != "sheet_preview" {
            self.sheet_preview.open = false;
        } else {
            self.sheet_preview.open = !self.sheet_preview.open;
        }
        if drawer != "context" {
            self.context_picker_open = false;
        } else {
            self.context_picker_open = !self.context_picker_open;
        }
        if drawer != "history" {
            self.history_popover_open = false;
        } else {
            self.history_popover_open = !self.history_popover_open;
        }
        if drawer != "api_key" {
            self.api_key_popover_open = false;
            self.api_key_ribbon_layer = ApiKeyRibbonLayer::Root;
        } else {
            self.api_key_popover_open = !self.api_key_popover_open;
            self.api_key_ribbon_layer = ApiKeyRibbonLayer::Root;
        }
        if drawer != "ifcx_diff" {
            self.ifcx_diff_drawer_open = false;
            self.ifcx_diff_ribbon_layer = IfcxDiffRibbonLayer::Root;
        } else {
            self.ifcx_diff_drawer_open = !self.ifcx_diff_drawer_open;
            self.ifcx_diff_ribbon_layer = IfcxDiffRibbonLayer::Root;
        }
        if drawer != "portfolio" {
            self.portfolio_drawer_open = false;
            self.portfolio_ribbon_layer = PortfolioRibbonLayer::Root;
        } else {
            self.portfolio_drawer_open = !self.portfolio_drawer_open;
            self.portfolio_ribbon_layer = PortfolioRibbonLayer::Root;
        }
        if drawer != "ground_motion" {
            self.ground_motion_drawer_open = false;
            self.ground_motion_ribbon_layer = GroundMotionRibbonLayer::Root;
        } else {
            self.ground_motion_drawer_open = !self.ground_motion_drawer_open;
            self.ground_motion_ribbon_layer = if self.ground_motion_drawer_open {
                match self.ground_motion_drawer_tab {
                    1 => GroundMotionRibbonLayer::SpectrumAndFragility,
                    2 => GroundMotionRibbonLayer::GpuMonteCarlo,
                    _ => GroundMotionRibbonLayer::Root,
                }
            } else {
                GroundMotionRibbonLayer::Root
            };
        }
        if drawer != "shm" {
            self.shm_drawer_open = false;
            self.shm_ribbon_layer = ShmRibbonLayer::Root;
        } else {
            self.shm_drawer_open = !self.shm_drawer_open;
            self.shm_ribbon_layer = if self.shm_drawer_open {
                match self.shm_drawer_tab {
                    1 => ShmRibbonLayer::Atc20Triage,
                    2 => ShmRibbonLayer::WatchdogStream,
                    _ => ShmRibbonLayer::Root,
                }
            } else {
                ShmRibbonLayer::Root
            };
        }
        if drawer != "evacuation" {
            self.evacuation_drawer_open = false;
            self.evacuation_ribbon_layer = EvacuationRibbonLayer::Root;
        } else {
            self.evacuation_drawer_open = !self.evacuation_drawer_open;
            self.evacuation_ribbon_layer = EvacuationRibbonLayer::Root;
        }
        if drawer != "collab" {
            self.collab_drawer_open = false;
            self.collab_ribbon_layer = CollabRibbonLayer::Root;
        } else {
            self.collab_drawer_open = !self.collab_drawer_open;
            self.collab_ribbon_layer = if self.collab_drawer_open {
                match self.collab_drawer_tab {
                    1 => CollabRibbonLayer::DistrictRiskField,
                    2 => CollabRibbonLayer::TradeStudyAndPermit,
                    3 => CollabRibbonLayer::ReviewPinsBcf,
                    _ => CollabRibbonLayer::Root,
                }
            } else {
                CollabRibbonLayer::Root
            };
        }
        if drawer != "field_qaqc" {
            self.field_qaqc_drawer_open = false;
            self.field_qaqc_ribbon_layer = FieldQaqcRibbonLayer::Root;
        } else {
            self.field_qaqc_drawer_open = !self.field_qaqc_drawer_open;
            self.field_qaqc_ribbon_layer = if self.field_qaqc_drawer_open && self.field_qaqc_drawer_tab == 1 {
                FieldQaqcRibbonLayer::WaypointsAndItp
            } else {
                FieldQaqcRibbonLayer::Root
            };
        }
        if drawer != "eigenflow" {
            self.eigenflow_drawer_open = false;
            self.eigenflow_ribbon_layer = EigenFlowRibbonLayer::Root;
        } else {
            self.eigenflow_drawer_open = !self.eigenflow_drawer_open;
            self.eigenflow_ribbon_layer = if self.eigenflow_drawer_open {
                match self.eigenflow_drawer_tab {
                    1 => EigenFlowRibbonLayer::PushoverAdrs,
                    2 => EigenFlowRibbonLayer::CascadeRetrofit,
                    3 => EigenFlowRibbonLayer::EigenFusion,
                    _ => EigenFlowRibbonLayer::Root,
                }
            } else {
                EigenFlowRibbonLayer::Root
            };
        }
        if drawer != "extreme_events" {
            self.extreme_events_drawer_open = false;
            self.extreme_events_ribbon_layer = ExtremeEventsRibbonLayer::Root;
        } else {
            self.extreme_events_drawer_open = !self.extreme_events_drawer_open;
            self.extreme_events_ribbon_layer = if self.extreme_events_drawer_open && self.extreme_events_drawer_tab == 1 {
                ExtremeEventsRibbonLayer::StructuralFire
            } else {
                ExtremeEventsRibbonLayer::Root
            };
        }
        if drawer != "isolation" {
            self.isolation_drawer_open = false;
            self.isolation_ribbon_layer = IsolationRibbonLayer::Root;
        } else {
            self.isolation_drawer_open = !self.isolation_drawer_open;
            self.isolation_ribbon_layer = if self.isolation_drawer_open && self.isolation_drawer_tab == 1 {
                IsolationRibbonLayer::HysteresisAndAudit
            } else {
                IsolationRibbonLayer::Root
            };
        }
        if drawer != "wind_studio" {
            self.wind_drawer_open = false;
            self.wind_ribbon_layer = WindRibbonLayer::Root;
        } else {
            self.wind_drawer_open = !self.wind_drawer_open;
            self.wind_ribbon_layer = if self.wind_drawer_open && self.wind_drawer_tab == 1 {
                WindRibbonLayer::ComfortAndEnvelope
            } else {
                WindRibbonLayer::Root
            };
        }
        if drawer != "shear_wall" {
            self.shear_wall_drawer_open = false;
            self.shear_wall_ribbon_layer = ShearWallRibbonLayer::Root;
        } else {
            self.shear_wall_drawer_open = !self.shear_wall_drawer_open;
            self.shear_wall_ribbon_layer = if self.shear_wall_drawer_open && self.shear_wall_drawer_tab == 1 {
                ShearWallRibbonLayer::CouplingAndAudit
            } else {
                ShearWallRibbonLayer::Root
            };
        }
        if drawer != "connection" {
            self.connection_drawer_open = false;
            self.connection_ribbon_layer = ConnectionRibbonLayer::Root;
        } else {
            self.connection_drawer_open = !self.connection_drawer_open;
            self.connection_ribbon_layer = if self.connection_drawer_open && self.connection_drawer_tab == 1 {
                ConnectionRibbonLayer::LimitStatesAndPanelZone
            } else {
                ConnectionRibbonLayer::Root
            };
        }
        if drawer != "prestress" {
            self.prestress_drawer_open = false;
            self.prestress_ribbon_layer = PrestressRibbonLayer::Root;
        } else {
            self.prestress_drawer_open = !self.prestress_drawer_open;
            self.prestress_ribbon_layer = if self.prestress_drawer_open && self.prestress_drawer_tab == 1 {
                PrestressRibbonLayer::StressAndCamber
            } else {
                PrestressRibbonLayer::Root
            };
        }
        if drawer != "composite" {
            self.composite_drawer_open = false;
            self.composite_ribbon_layer = CompositeRibbonLayer::Root;
        } else {
            self.composite_drawer_open = !self.composite_drawer_open;
            self.composite_ribbon_layer = if self.composite_drawer_open && self.composite_drawer_tab == 1 {
                CompositeRibbonLayer::VibrationAndDeflection
            } else {
                CompositeRibbonLayer::Root
            };
        }
        if drawer != "reliability" {
            self.reliability_drawer_open = false;
            self.reliability_ribbon_layer = ReliabilityRibbonLayer::Root;
        } else {
            self.reliability_drawer_open = !self.reliability_drawer_open;
            self.reliability_ribbon_layer = if self.reliability_drawer_open && self.reliability_drawer_tab == 1 {
                ReliabilityRibbonLayer::FragilityAndHotspots
            } else {
                ReliabilityRibbonLayer::Root
            };
        }
        if drawer != "foundation" {
            self.foundation_drawer_open = false;
            self.foundation_ribbon_layer = FoundationRibbonLayer::Root;
        } else {
            self.foundation_drawer_open = !self.foundation_drawer_open;
            self.foundation_ribbon_layer = if self.foundation_drawer_open && self.foundation_drawer_tab == 1 {
                FoundationRibbonLayer::WinklerAndPunching
            } else {
                FoundationRibbonLayer::Root
            };
        }
        if drawer != "construction_lca" {
            self.construction_lca_drawer_open = false;
            self.construction_lca_ribbon_layer = ConstructionLcaRibbonLayer::Root;
        } else {
            self.construction_lca_drawer_open = !self.construction_lca_drawer_open;
            self.construction_lca_ribbon_layer = if self.construction_lca_drawer_open && self.construction_lca_drawer_tab == 1 {
                ConstructionLcaRibbonLayer::CarbonLcaAndQto
            } else {
                ConstructionLcaRibbonLayer::Root
            };
        }
        if drawer != "zoning" {
            self.zoning_drawer_open = false;
            self.zoning_ribbon_layer = ZoningRibbonLayer::Root;
        } else {
            self.zoning_drawer_open = !self.zoning_drawer_open;
            self.zoning_ribbon_layer = if self.zoning_drawer_open && self.zoning_drawer_tab == 1 {
                ZoningRibbonLayer::SolarPathAndAudit
            } else {
                ZoningRibbonLayer::Root
            };
        }
        if drawer != "program" {
            self.program_drawer_open = false;
            self.program_ribbon_layer = ProgramRibbonLayer::Root;
        } else {
            self.program_drawer_open = !self.program_drawer_open;
            self.program_ribbon_layer = if self.program_drawer_open && self.program_drawer_tab == 1 {
                ProgramRibbonLayer::FloorPlateAndAdjacency
            } else {
                ProgramRibbonLayer::Root
            };
        }
        if drawer != "massing" {
            self.massing_drawer_open = false;
            self.massing_ribbon_layer = MassingRibbonLayer::Root;
        } else {
            self.massing_drawer_open = !self.massing_drawer_open;
            self.massing_ribbon_layer = if self.massing_drawer_open && self.massing_drawer_tab == 1 {
                MassingRibbonLayer::FramingGrid
            } else {
                MassingRibbonLayer::Root
            };
        }
        if drawer != "design_agent" {
            self.design_agent_drawer_open = false;
            self.design_agent_ribbon_layer = DesignAgentRibbonLayer::Root;
        } else {
            self.design_agent_drawer_open = !self.design_agent_drawer_open;
            self.design_agent_ribbon_layer = DesignAgentRibbonLayer::Root;
        }
        if drawer != "solar" {
            self.solar_drawer_open = false;
            self.solar_ribbon_layer = SolarRibbonLayer::Root;
        } else {
            self.solar_drawer_open = !self.solar_drawer_open;
            self.solar_ribbon_layer = if self.solar_drawer_open && self.solar_drawer_tab == 1 {
                SolarRibbonLayer::OrientationChart
            } else {
                SolarRibbonLayer::Root
            };
        }
        if drawer != "daylight" {
            self.daylight_drawer_open = false;
            self.daylight_ribbon_layer = DaylightRibbonLayer::Root;
        } else {
            self.daylight_drawer_open = !self.daylight_drawer_open;
            self.daylight_ribbon_layer = if self.daylight_drawer_open && self.daylight_drawer_tab == 1 {
                DaylightRibbonLayer::LuxGridAndRooms
            } else {
                DaylightRibbonLayer::Root
            };
        }
        if drawer != "mep" {
            self.mep_drawer_open = false;
            self.mep_ribbon_layer = MepRibbonLayer::Root;
        } else {
            self.mep_drawer_open = !self.mep_drawer_open;
            self.mep_ribbon_layer = if self.mep_drawer_open && self.mep_drawer_tab == 1 {
                MepRibbonLayer::FireAndRisers
            } else {
                MepRibbonLayer::Root
            };
        }
        if drawer != "clash" {
            self.clash_drawer_open = false;
            self.clash_ribbon_layer = ClashRibbonLayer::Root;
        } else {
            self.clash_drawer_open = !self.clash_drawer_open;
            self.clash_ribbon_layer = if self.clash_drawer_open && self.clash_drawer_tab == 1 {
                ClashRibbonLayer::BcfIssueLedger
            } else {
                ClashRibbonLayer::Root
            };
        }
        if drawer != "utilities" {
            self.utilities_drawer_open = false;
            self.utilities_ribbon_layer = UtilitiesRibbonLayer::Root;
        } else {
            self.utilities_drawer_open = !self.utilities_drawer_open;
            self.utilities_ribbon_layer = if self.utilities_drawer_open && self.utilities_drawer_tab == 1 {
                UtilitiesRibbonLayer::PipesAndPlants
            } else {
                UtilitiesRibbonLayer::Root
            };
        }
        if drawer != "city_hub" {
            self.city_hub_drawer_open = false;
            self.city_hub_ribbon_layer = CityHubRibbonLayer::Root;
        } else {
            self.city_hub_drawer_open = !self.city_hub_drawer_open;
            self.city_hub_ribbon_layer = if self.city_hub_drawer_open {
                match self.city_hub_drawer_tab {
                    1 => CityHubRibbonLayer::Intersections,
                    2 => CityHubRibbonLayer::RealWorldEarth,
                    _ => CityHubRibbonLayer::Root,
                }
            } else {
                CityHubRibbonLayer::Root
            };
        }
        if drawer != "story_drift" {
            self.story_drift_drawer_open = false;
            self.story_drift_ribbon_layer = StoryDriftRibbonLayer::Root;
        } else {
            self.story_drift_drawer_open = !self.story_drift_drawer_open;
            self.story_drift_ribbon_layer = StoryDriftRibbonLayer::Root;
        }
        if drawer != "datum" {
            self.datum_drawer_open = false;
            self.datum_ribbon_layer = DatumRibbonLayer::Root;
        } else {
            self.datum_drawer_open = !self.datum_drawer_open;
            self.datum_ribbon_layer = DatumRibbonLayer::Root;
        }
        if drawer != "slab_audit" {
            self.slab_audit_drawer_open = false;
            self.slab_audit_ribbon_layer = SlabAuditRibbonLayer::Root;
        } else {
            self.slab_audit_drawer_open = !self.slab_audit_drawer_open;
            self.slab_audit_ribbon_layer = SlabAuditRibbonLayer::Root;
        }
        if drawer != "calc_trace" {
            self.calc_trace_drawer_open = false;
        } else {
            self.calc_trace_drawer_open = !self.calc_trace_drawer_open;
        }
        if drawer != "project_browser" {
            self.project_browser_drawer_open = false;
            self.project_browser_ribbon_layer = ProjectBrowserRibbonLayer::Root;
        } else {
            self.project_browser_drawer_open = !self.project_browser_drawer_open;
            if self.project_browser_drawer_open {
                self.project_browser_ribbon_layer = match self.project_browser_tab {
                    1 => ProjectBrowserRibbonLayer::VisibilityGraphicsRoot,
                    2 => ProjectBrowserRibbonLayer::IfcxStackRoot,
                    3 => ProjectBrowserRibbonLayer::Vault,
                    _ => ProjectBrowserRibbonLayer::Root,
                };
            } else {
                self.project_browser_ribbon_layer = ProjectBrowserRibbonLayer::Root;
            }
        }
        if drawer != "view_modes" {
            self.view_mode_menu_open = false;
        } else {
            self.view_mode_menu_open = !self.view_mode_menu_open;
        }
        if drawer != "properties" {
            self.properties_drawer_open = false;
            self.properties_ribbon_layer = PropertiesRibbonLayer::Root;
        } else {
            self.properties_drawer_open = !self.properties_drawer_open;
            self.properties_ribbon_layer = PropertiesRibbonLayer::Root;
        }
    }

    /// Idempotently opens the Ground-Motion Replay / Fragility drawer inside the Dynamic Island,
    /// closing all competing exclusive drawers without collapsing an already-open panel.
    pub fn open_ground_motion_drawer(&mut self) {
        self.toggle_exclusive_drawer("__none");
        self.ground_motion_ribbon_layer = match self.ground_motion_drawer_tab {
            1 => GroundMotionRibbonLayer::SpectrumAndFragility,
            2 => GroundMotionRibbonLayer::GpuMonteCarlo,
            _ => GroundMotionRibbonLayer::Root,
        };
        self.ground_motion_drawer_open = true;
    }

    /// Idempotently opens the Live SHM Digital Twin & Post-Earthquake ATC-20 Placard drawer
    /// inside the Dynamic Island, closing competing drawers without toggling closed if already open.
    pub fn open_shm_drawer(&mut self) {
        self.toggle_exclusive_drawer("__none");
        self.shm_ribbon_layer = match self.shm_drawer_tab {
            1 => ShmRibbonLayer::Atc20Triage,
            2 => ShmRibbonLayer::WatchdogStream,
            _ => ShmRibbonLayer::Root,
        };
        self.shm_drawer_open = true;
    }

    /// Idempotently opens the Post-Disaster Evacuation & Emergency Lifelines drawer
    /// inside the Dynamic Island, closing competing drawers without toggling closed if already open.
    pub fn open_evacuation_drawer(&mut self) {
        self.toggle_exclusive_drawer("__none");
        self.evacuation_ribbon_layer = EvacuationRibbonLayer::Root;
        self.evacuation_drawer_open = true;
    }

    /// Idempotently opens the Phase 80/81 Collaborative IFCX Governance, Risk & Trade-Study drawer.
    pub fn open_collab_drawer(&mut self, tab: usize) {
        self.toggle_exclusive_drawer("__none");
        let clamped = tab.min(3);
        self.collab_drawer_tab = clamped;
        self.collab_ribbon_layer = match clamped {
            1 => CollabRibbonLayer::DistrictRiskField,
            2 => CollabRibbonLayer::TradeStudyAndPermit,
            3 => CollabRibbonLayer::ReviewPinsBcf,
            _ => CollabRibbonLayer::Root,
        };
        self.collab_drawer_open = true;
    }

    /// Idempotently opens the Phase 82 Field Construction QA/QC & 1D Rebar BBS Cut-List drawer.
    pub fn open_field_qaqc_drawer(&mut self, tab: usize) {
        self.toggle_exclusive_drawer("__none");
        let clamped = tab.min(1);
        self.field_qaqc_drawer_tab = clamped;
        self.field_qaqc_ribbon_layer = if clamped == 1 {
            FieldQaqcRibbonLayer::WaypointsAndItp
        } else {
            FieldQaqcRibbonLayer::Root
        };
        self.field_qaqc_drawer_open = true;
    }

    /// Idempotently opens the EigenFlow Non-Linear Studio drawer (`0` = Woodbury `P1->P2`, `1` = Pushover & ADRS, `2` = Cascade & Retrofit, `3` = Eigen-Fusion 4-Pillar Cockpit).
    pub fn open_eigenflow_drawer(&mut self, tab: usize) {
        self.toggle_exclusive_drawer("__none");
        let clamped = tab.min(3);
        self.eigenflow_drawer_tab = clamped;
        self.eigenflow_ribbon_layer = match clamped {
            1 => EigenFlowRibbonLayer::PushoverAdrs,
            2 => EigenFlowRibbonLayer::CascadeRetrofit,
            3 => EigenFlowRibbonLayer::EigenFusion,
            _ => EigenFlowRibbonLayer::Root,
        };
        self.eigenflow_drawer_open = true;
    }

    /// Idempotently opens the Phase 84 Extreme Events Studio drawer (`0` = Blast `UFC 3-340-02`, `1` = Fire `ISO 834/EC`).
    pub fn open_extreme_events_drawer(&mut self, tab: usize) {
        self.toggle_exclusive_drawer("__none");
        let clamped = tab.min(1);
        self.extreme_events_drawer_tab = clamped;
        self.extreme_events_ribbon_layer = if clamped == 1 {
            ExtremeEventsRibbonLayer::StructuralFire
        } else {
            ExtremeEventsRibbonLayer::Root
        };
        self.extreme_events_drawer_open = true;
    }

    /// Idempotently opens the Update `v0.8.4.1` Base Isolation & Damper Studio drawer (`0` = Sizing & Moat, `1` = Hysteresis & Compliance).
    pub fn open_isolation_drawer(&mut self, tab: usize) {
        self.toggle_exclusive_drawer("__none");
        let clamped = tab.min(1);
        self.isolation_drawer_tab = clamped;
        self.isolation_ribbon_layer = if clamped == 1 {
            IsolationRibbonLayer::HysteresisAndAudit
        } else {
            IsolationRibbonLayer::Root
        };
        self.isolation_drawer_open = true;
    }

    /// Idempotently opens the Update `v0.8.4.2` Wind Aeroelasticity & ISO 10137 Comfort Studio drawer
    /// (`0` = Wind Profile & Cladding, `1` = ISO 10137 Comfort & Governing Envelope).
    pub fn open_wind_drawer(&mut self, tab: usize) {
        self.toggle_exclusive_drawer("__none");
        let clamped = tab.min(1);
        self.wind_drawer_tab = clamped;
        self.wind_ribbon_layer = if clamped == 1 {
            WindRibbonLayer::ComfortAndEnvelope
        } else {
            WindRibbonLayer::Root
        };
        self.wind_drawer_open = true;
    }

    /// Idempotently opens the Update `v0.8.4.3` Special RC Shear Wall, SBE & Diagonal Coupling Beam drawer
    /// (`0` = Wall Pier & SBE Confinement, `1` = Coupling Beam & ACI/SNI Audit).
    pub fn open_shear_wall_drawer(&mut self, tab: usize) {
        self.toggle_exclusive_drawer("__none");
        let clamped = tab.min(1);
        self.shear_wall_drawer_tab = clamped;
        self.shear_wall_ribbon_layer = if clamped == 1 {
            ShearWallRibbonLayer::CouplingAndAudit
        } else {
            ShearWallRibbonLayer::Root
        };
        self.shear_wall_drawer_open = true;
    }

    /// Idempotently opens the Update `v0.8.4.4` Steel Seismic Connection & Panel-Zone Studio drawer
    /// (`0` = Joint Sizing & Bolt Pattern, `1` = Limit States & Panel Zone).
    pub fn open_connection_drawer(&mut self, tab: usize) {
        self.toggle_exclusive_drawer("__none");
        let clamped = tab.min(1);
        self.connection_drawer_tab = clamped;
        self.connection_ribbon_layer = if clamped == 1 {
            ConnectionRibbonLayer::LimitStatesAndPanelZone
        } else {
            ConnectionRibbonLayer::Root
        };
        self.connection_drawer_open = true;
    }

    /// Idempotently opens the Update `v0.8.4.5` Post-Tensioned Tendon Drape & Losses Studio drawer
    /// (`0` = Tendon Profile & Losses, `1` = Fiber Stress, Shear & Camber).
    pub fn open_prestress_drawer(&mut self, tab: usize) {
        self.toggle_exclusive_drawer("__none");
        let clamped = tab.min(1);
        self.prestress_drawer_tab = clamped;
        self.prestress_ribbon_layer = if clamped == 1 {
            PrestressRibbonLayer::StressAndCamber
        } else {
            PrestressRibbonLayer::Root
        };
        self.prestress_drawer_open = true;
    }

    /// Idempotently opens the Update `v0.8.4.6` Composite Deck, Shear Studs & AISC DG11 Studio drawer
    /// (`0` = Deck & Shear Studs, `1` = DG11 Vibration & Deflection).
    pub fn open_composite_drawer(&mut self, tab: usize) {
        self.toggle_exclusive_drawer("__none");
        let clamped = tab.min(1);
        self.composite_drawer_tab = clamped;
        self.composite_ribbon_layer = if clamped == 1 {
            CompositeRibbonLayer::VibrationAndDeflection
        } else {
            CompositeRibbonLayer::Root
        };
        self.composite_drawer_open = true;
    }

    /// Idempotently opens the Update `v0.8.4.7` Structural Reliability FORM/SORM & Fragility Studio drawer
    /// (`0` = FORM/SORM & Sensitivity, `1` = FEMA P-58 Fragility & Audit).
    pub fn open_reliability_drawer(&mut self, tab: usize) {
        self.toggle_exclusive_drawer("__none");
        let clamped = tab.min(1);
        self.reliability_drawer_tab = clamped;
        self.reliability_ribbon_layer = if clamped == 1 {
            ReliabilityRibbonLayer::FragilityAndHotspots
        } else {
            ReliabilityRibbonLayer::Root
        };
        self.reliability_drawer_open = true;
    }

    /// Idempotently opens the Update `v0.8.4.8` Deep Foundation Pile Group, Winkler Springs & Punching Shear drawer
    /// (`0` = Pile Group & Cap, `1` = Winkler SSI & Punching).
    pub fn open_foundation_drawer(&mut self, tab: usize) {
        self.toggle_exclusive_drawer("__none");
        let clamped = tab.min(1);
        self.foundation_drawer_tab = clamped;
        self.foundation_ribbon_layer = if clamped == 1 {
            FoundationRibbonLayer::WinklerAndPunching
        } else {
            FoundationRibbonLayer::Root
        };
        self.foundation_drawer_open = true;
    }

    /// Idempotently opens the Update `v0.8.4.9` 4D/5D/6D Construction Sequence, Cost S-Curve & LCA drawer
    /// (`0` = 4D Sequence & 5D S-Curve, `1` = 6D Carbon LCA & QTO).
    pub fn open_construction_lca_drawer(&mut self, tab: usize) {
        self.toggle_exclusive_drawer("__none");
        let clamped = tab.min(1);
        self.construction_lca_drawer_tab = clamped;
        self.construction_lca_ribbon_layer = if clamped == 1 {
            ConstructionLcaRibbonLayer::CarbonLcaAndQto
        } else {
            ConstructionLcaRibbonLayer::Root
        };
        self.construction_lca_drawer_open = true;
    }

    /// Idempotently opens the Update `v0.8.5.6` Site Zoning & 3D Buildable Envelope drawer
    /// (`0` = Zoning & Envelope, `1` = Solar Path & Compliance).
    pub fn open_zoning_drawer(&mut self, tab: usize) {
        self.toggle_exclusive_drawer("__none");
        let clamped = tab.min(1);
        self.zoning_drawer_tab = clamped;
        self.zoning_ribbon_layer = if clamped == 1 {
            ZoningRibbonLayer::SolarPathAndAudit
        } else {
            ZoningRibbonLayer::Root
        };
        self.zoning_drawer_open = true;
    }

    /// Idempotently opens the Update `v0.8.5.7` Spatial Program, Adjacency & 3D Stack/Pack drawer
    /// (`0` = Program Table & Stack, `1` = Adjacency & Floor-Plate).
    pub fn open_program_drawer(&mut self, tab: usize) {
        self.toggle_exclusive_drawer("__none");
        let clamped = tab.min(1);
        self.program_drawer_tab = clamped;
        self.program_ribbon_layer = if clamped == 1 {
            ProgramRibbonLayer::FloorPlateAndAdjacency
        } else {
            ProgramRibbonLayer::Root
        };
        self.program_drawer_open = true;
    }

    /// Idempotently opens the Update `v0.8.5.8` Multi-Option Massing Explorer & 1-Click Mass-to-BIM drawer
    /// (`0` = Options & Mass-to-BIM, `1` = Grid, Framing & Trade-Off).
    pub fn open_massing_drawer(&mut self, tab: usize) {
        self.toggle_exclusive_drawer("__none");
        let clamped = tab.min(1);
        self.massing_drawer_tab = clamped;
        self.massing_ribbon_layer = if clamped == 1 {
            MassingRibbonLayer::FramingGrid
        } else {
            MassingRibbonLayer::Root
        };
        self.massing_drawer_open = true;
    }

    /// Idempotently opens the Update `v0.8.5.9` Chained 6-Stage AI Building Design Agent drawer.
    pub fn open_design_agent_drawer(&mut self) {
        self.toggle_exclusive_drawer("__none");
        self.design_agent_ribbon_layer = DesignAgentRibbonLayer::Root;
        self.design_agent_drawer_open = true;
    }

    /// Idempotently opens the Update `v0.8.6.1` (`1/10` -> `v0.8.7`) 3D Solar Irradiation,
    /// Cast Shadow & SNI 6389 OTTV Facade Envelope drawer
    /// (`0` = Glazing, Shading & Scorecards, `1` = Orientation N/E/S/W/Roof OTTV Chart).
    pub fn open_solar_drawer(&mut self, tab: usize) {
        self.toggle_exclusive_drawer("__none");
        let clamped = tab.min(1);
        self.solar_drawer_tab = clamped;
        self.solar_ribbon_layer = if clamped == 1 {
            SolarRibbonLayer::OrientationChart
        } else {
            SolarRibbonLayer::Root
        };
        self.solar_drawer_open = true;
    }

    /// Idempotently opens the Update `v0.8.6.4` (`4/10` -> `v0.8.7`) Interior Daylight Autonomy,
    /// Glare (`DGP`), LEED v4.1 & Architectural Room Finishes Studio drawer
    /// (`0` = Daylight & LEED Scorecard, `1` = Floor-Plate Lux Grid & Finish BOQ).
    pub fn open_daylight_drawer(&mut self, tab: usize) {
        self.toggle_exclusive_drawer("__none");
        let clamped = tab.min(1);
        self.daylight_drawer_tab = clamped;
        self.daylight_ribbon_layer = if clamped == 1 {
            DaylightRibbonLayer::LuxGridAndRooms
        } else {
            DaylightRibbonLayer::Root
        };
        self.daylight_drawer_open = true;
    }

    /// Idempotently opens the Update `v0.8.7.5` (`5/10` -> `v0.8.8`) Building MEP Systems Studio drawer
    /// (`0` = HVAC, Plumbing & Electrical, `1` = Fire Sprinkler & 3D Risers).
    pub fn open_mep_drawer(&mut self, tab: usize) {
        self.toggle_exclusive_drawer("__none");
        let clamped = tab.min(1);
        self.mep_drawer_tab = clamped;
        self.mep_ribbon_layer = if clamped == 1 {
            MepRibbonLayer::FireAndRisers
        } else {
            MepRibbonLayer::Root
        };
        self.mep_drawer_open = true;
    }

    /// Idempotently opens the Update `v0.8.7.6` (`6/10` -> `v0.8.8`) Unified 3D Clash & BCF Guardrail drawer
    /// (`0` = Scorecard & Auto-Resolve, `1` = BCF 2.1 Issue Ledger).
    pub fn open_clash_drawer(&mut self, tab: usize) {
        self.toggle_exclusive_drawer("__none");
        let clamped = tab.min(1);
        self.clash_drawer_tab = clamped;
        self.clash_ribbon_layer = if clamped == 1 {
            ClashRibbonLayer::BcfIssueLedger
        } else {
            ClashRibbonLayer::Root
        };
        self.clash_drawer_open = true;
    }

    /// Idempotently opens the Update `v0.8.7.7` (`7/10` -> `v0.8.8`) Subsurface Urban Utilities & Underground X-Ray drawer
    /// (`0` = Network & Capacity Balance, `1` = Trunk Mains & Plant Nodes).
    pub fn open_utilities_drawer(&mut self, tab: usize) {
        self.toggle_exclusive_drawer("__none");
        let clamped = tab.min(1);
        self.utilities_drawer_tab = clamped;
        self.utilities_ribbon_layer = if clamped == 1 {
            UtilitiesRibbonLayer::PipesAndPlants
        } else {
            UtilitiesRibbonLayer::Root
        };
        self.utilities_drawer_open = true;
    }

    /// Idempotently opens the Update `v0.8.7.8` (`8/10` -> `v0.8.8`) City-to-BIM Promotion & Smart Intersections drawer
    /// (`0` = City-to-BIM Promote, `1` = Smart Intersections & LOS, `2` = Real-World Earth).
    pub fn open_city_hub_drawer(&mut self, tab: usize) {
        self.toggle_exclusive_drawer("__none");
        let clamped = tab.min(2);
        self.city_hub_drawer_tab = clamped;
        self.city_hub_ribbon_layer = match clamped {
            1 => CityHubRibbonLayer::Intersections,
            2 => CityHubRibbonLayer::RealWorldEarth,
            _ => CityHubRibbonLayer::Root,
        };
        self.city_hub_drawer_open = true;
    }

    /// Idempotently opens the Update `v0.9.5 (2/10)` Story Drift, Torsional Irregularity & Soft-Story Audit drawer.
    pub fn open_story_drift_drawer(&mut self) {
        self.toggle_exclusive_drawer("__none");
        self.story_drift_ribbon_layer = StoryDriftRibbonLayer::Root;
        self.story_drift_drawer_open = true;
    }

    /// Idempotently opens the Update `v0.9.5 (3/10)` 3D Structural Grids & Level Elevations drawer.
    pub fn open_datum_drawer(&mut self) {
        self.toggle_exclusive_drawer("__none");
        self.datum_ribbon_layer = DatumRibbonLayer::Root;
        self.datum_drawer_open = true;
    }

    /// Idempotently opens the Update `v0.9.5 (5/10)` 3D Slab Deflection, Crack-Width & Punching-Shear drawer.
    pub fn open_slab_audit_drawer(&mut self) {
        self.toggle_exclusive_drawer("__none");
        self.slab_audit_ribbon_layer = SlabAuditRibbonLayer::Root;
        self.slab_audit_drawer_open = true;
    }

    /// Idempotently opens the Update `v1.0.5 (8/10)` End-to-End Calculation Trace Inspector drawer.
    pub fn open_calc_trace_drawer(&mut self) {
        self.toggle_exclusive_drawer("__none");
        self.calc_trace_drawer_open = true;
    }

    /// Idempotently opens the Unified `Project Browser` drawer (`0` = Model Tree, `1` = Layers / VG, `2` = IFCX Stack, `3` = Vault).
    pub fn open_project_browser_drawer(&mut self, tab: usize) {
        self.toggle_exclusive_drawer("__none");
        let clamped = tab.min(3);
        self.project_browser_tab = clamped;
        self.project_browser_ribbon_layer = match clamped {
            1 => ProjectBrowserRibbonLayer::VisibilityGraphicsRoot,
            2 => ProjectBrowserRibbonLayer::IfcxStackRoot,
            3 => ProjectBrowserRibbonLayer::Vault,
            _ => ProjectBrowserRibbonLayer::Root,
        };
        self.project_browser_drawer_open = true;
    }

    /// Idempotently opens the live `Properties` drawer inside the Dynamic Island.
    pub fn open_properties_drawer(&mut self) {
        self.toggle_exclusive_drawer("__none");
        self.properties_ribbon_layer = PropertiesRibbonLayer::Root;
        self.properties_drawer_open = true;
    }

    /// Returns the active Layer 2 exclusive focus overlay `(title, icon)` when a drawer,
    /// Project Browser, AI chat, Smart Inspector, or Slash Palette is open inside the Dynamic Island.
    pub fn active_focus_layer_info(&self, slash_mode: bool) -> Option<(&'static str, crate::icons::AppIcon)> {
        use crate::icons::AppIcon;
        if slash_mode {
            Some(("Slash Commands", AppIcon::Search))
        } else if self.workspace_profile_picker_open {
            Some(("Workspace Profile", AppIcon::SlidersPanel))
        } else if self.launchpad.open {
            Some(("Welcome", AppIcon::Sparkles))
        } else if self.sheet_preview.open {
            Some(("A3 Sheet Preview", AppIcon::Document))
        } else if self.project_browser_drawer_open {
            Some(("Project Browser", AppIcon::Layers))
        } else if self.properties_drawer_open {
            Some(("Properties", AppIcon::SlidersPanel))
        } else if self.view_mode_menu_open {
            Some(("View Modes", AppIcon::Cube3D))
        } else if self.vault_drawer_open || self.vault_path_popover_open {
            Some(("Project Browser & Vault", AppIcon::Folder))
        } else if self.context_picker_open {
            Some(("Attach @Context", AppIcon::Plus))
        } else if self.history_popover_open {
            Some(("Conversation History", AppIcon::Clock))
        } else if self.api_key_popover_open {
            Some(("Gemini API Key", AppIcon::Lock))
        } else if self.command_bar_expanded {
            Some(("EigenThink Spatial Agent", AppIcon::Bot))
        } else if self.solar_drawer_open {
            Some(("Solar & OTTV Studio", AppIcon::Sun))
        } else if self.daylight_drawer_open {
            Some(("Daylight & Interior Studio", AppIcon::Sun))
        } else if self.mep_drawer_open {
            Some(("Building MEP Systems Studio", AppIcon::Wrench))
        } else if self.clash_drawer_open {
            Some(("3D Clash & BCF Guardrail", AppIcon::AlertTriangle))
        } else if self.utilities_drawer_open {
            Some(("Urban Utilities & Subsurface X-Ray", AppIcon::Layers))
        } else if self.city_hub_drawer_open {
            Some(("City-to-BIM & Road Intersections", AppIcon::Building))
        } else if self.story_drift_drawer_open {
            Some(("Story Drift & Irregularity Audit", AppIcon::Pulse))
        } else if self.datum_drawer_open {
            Some(("3D Grids & Level Elevations", AppIcon::Grid))
        } else if self.slab_audit_drawer_open {
            Some(("Slab Deflection & Punching Audit", AppIcon::Slab))
        } else if self.calc_trace_drawer_open {
            Some(("Solve & Calculation Trace", AppIcon::Shield))
        } else if self.design_agent_drawer_open {
            Some(("AI Design Agent", AppIcon::Sparkles))
        } else if self.massing_drawer_open {
            Some(("Massing Explorer", AppIcon::Building))
        } else if self.program_drawer_open {
            Some(("Spatial Program", AppIcon::BoxPackage))
        } else if self.zoning_drawer_open {
            Some(("Site Zoning & Envelope", AppIcon::Compass))
        } else if self.construction_lca_drawer_open {
            Some(("4D/5D/6D Construction & LCA", AppIcon::Clock))
        } else if self.foundation_drawer_open {
            Some(("Deep Foundation Studio", AppIcon::Hammer))
        } else if self.reliability_drawer_open {
            Some(("Structural Reliability", AppIcon::Target))
        } else if self.composite_drawer_open {
            Some(("Composite Deck Studio", AppIcon::Grid))
        } else if self.prestress_drawer_open {
            Some(("Post-Tension Studio", AppIcon::ArcCurve))
        } else if self.connection_drawer_open {
            Some(("Steel Connection Studio", AppIcon::Wrench))
        } else if self.shear_wall_drawer_open {
            Some(("RC Shear Wall Studio", AppIcon::Wall))
        } else if self.wind_drawer_open {
            Some(("Wind Aeroelasticity", AppIcon::Wind))
        } else if self.isolation_drawer_open {
            Some(("Seismic Isolation", AppIcon::Shield))
        } else if self.extreme_events_drawer_open {
            Some(("Extreme Events Studio", AppIcon::Flame))
        } else if self.eigenflow_drawer_open {
            Some(("EigenFlow CFD Studio", AppIcon::Waves))
        } else if self.field_qaqc_drawer_open {
            Some(("Field QA/QC & BBS", AppIcon::Clipboard))
        } else if self.collab_drawer_open {
            Some(("Collab & Risk Governance", AppIcon::Layers))
        } else if self.evacuation_drawer_open {
            Some(("Evacuation & Lifelines", AppIcon::Shield))
        } else if self.shm_drawer_open {
            Some(("SHM Digital Twin", AppIcon::Pulse))
        } else if self.ground_motion_drawer_open {
            Some(("Ground-Motion Replay", AppIcon::Pulse))
        } else if self.portfolio_drawer_open {
            Some(("Portfolio Optimizer", AppIcon::ChartLine))
        } else if self.ifcx_diff_drawer_open {
            Some(("IFCX Layer Diff", AppIcon::Document))
        } else if self.selected_target.is_some() {
            Some(("Smart Inspector", AppIcon::Target))
        } else {
            None
        }
    }

    /// Returns `true` when the highest-priority active Layer-2+ focus menu renders as a
    /// fixed-height horizontal-slide Ribbon Deck directly inside `antigravity_glass_frame`.
    pub fn is_active_focus_ribbon_deck(&self, slash_mode: bool) -> bool {
        if slash_mode {
            return false;
        }
        self.project_browser_drawer_open
            || self.properties_drawer_open
            || self.view_mode_menu_open
            || self.workspace_profile_picker_open
            || self.selected_target.is_some()
            || self.vault_drawer_open
            || self.vault_path_popover_open
            || self.context_picker_open
            || self.history_popover_open
            || self.api_key_popover_open
            || self.story_drift_drawer_open
            || self.slab_audit_drawer_open
            || self.calc_trace_drawer_open
            || self.datum_drawer_open
            || self.shear_wall_drawer_open
            || self.foundation_drawer_open
            || self.connection_drawer_open
            || self.prestress_drawer_open
            || self.composite_drawer_open
            || self.reliability_drawer_open
            || self.isolation_drawer_open
            || self.wind_drawer_open
            || self.ifcx_diff_drawer_open
            || self.portfolio_drawer_open
            || self.ground_motion_drawer_open
            || self.shm_drawer_open
            || self.evacuation_drawer_open
            || self.eigenflow_drawer_open
            || self.extreme_events_drawer_open
            || self.zoning_drawer_open
            || self.program_drawer_open
            || self.massing_drawer_open
            || self.design_agent_drawer_open
            || self.solar_drawer_open
            || self.daylight_drawer_open
            || self.mep_drawer_open
            || self.clash_drawer_open
            || self.utilities_drawer_open
            || self.city_hub_drawer_open
            || self.construction_lca_drawer_open
            || self.field_qaqc_drawer_open
            || self.collab_drawer_open
    }

    /// Closes any active Layer 2 focus overlay and returns cleanly to Layer 1 Categorized Ribbon
    /// without collapsing an explicitly pinned mobile deck.
    pub fn close_focus_layer_return_to_ribbon(&mut self) {
        self.toggle_exclusive_drawer("__none");
        self.project_browser_ribbon_layer = ProjectBrowserRibbonLayer::Root;
        self.properties_ribbon_layer = PropertiesRibbonLayer::Root;
        self.vault_ribbon_layer = VaultRibbonLayer::Root;
        self.api_key_ribbon_layer = ApiKeyRibbonLayer::Root;
        self.shortcuts_ribbon_layer = ShortcutsRibbonLayer::Root;
        self.story_drift_ribbon_layer = StoryDriftRibbonLayer::Root;
        self.slab_audit_ribbon_layer = SlabAuditRibbonLayer::Root;
        self.datum_ribbon_layer = DatumRibbonLayer::Root;
        self.shear_wall_ribbon_layer = ShearWallRibbonLayer::Root;
        self.foundation_ribbon_layer = FoundationRibbonLayer::Root;
        self.connection_ribbon_layer = ConnectionRibbonLayer::Root;
        self.prestress_ribbon_layer = PrestressRibbonLayer::Root;
        self.composite_ribbon_layer = CompositeRibbonLayer::Root;
        self.reliability_ribbon_layer = ReliabilityRibbonLayer::Root;
        self.isolation_ribbon_layer = IsolationRibbonLayer::Root;
        self.wind_ribbon_layer = WindRibbonLayer::Root;
        self.ifcx_diff_ribbon_layer = IfcxDiffRibbonLayer::Root;
        self.portfolio_ribbon_layer = PortfolioRibbonLayer::Root;
        self.ground_motion_ribbon_layer = GroundMotionRibbonLayer::Root;
        self.shm_ribbon_layer = ShmRibbonLayer::Root;
        self.evacuation_ribbon_layer = EvacuationRibbonLayer::Root;
        self.eigenflow_ribbon_layer = EigenFlowRibbonLayer::Root;
        self.extreme_events_ribbon_layer = ExtremeEventsRibbonLayer::Root;
        self.zoning_ribbon_layer = ZoningRibbonLayer::Root;
        self.program_ribbon_layer = ProgramRibbonLayer::Root;
        self.massing_ribbon_layer = MassingRibbonLayer::Root;
        self.design_agent_ribbon_layer = DesignAgentRibbonLayer::Root;
        self.solar_ribbon_layer = SolarRibbonLayer::Root;
        self.daylight_ribbon_layer = DaylightRibbonLayer::Root;
        self.mep_ribbon_layer = MepRibbonLayer::Root;
        self.clash_ribbon_layer = ClashRibbonLayer::Root;
        self.utilities_ribbon_layer = UtilitiesRibbonLayer::Root;
        self.city_hub_ribbon_layer = CityHubRibbonLayer::Root;
        self.construction_lca_ribbon_layer = ConstructionLcaRibbonLayer::Root;
        self.field_qaqc_ribbon_layer = FieldQaqcRibbonLayer::Root;
        self.collab_ribbon_layer = CollabRibbonLayer::Root;
        self.command_bar_expanded = false;
        self.workspace_profile_picker_open = false;
        self.launchpad.open = false;
        self.sheet_preview.open = false;
        self.selected_target = None;
        self.popup_pinned = false;
        if self.command_input.trim_start().starts_with('/') {
            self.command_input.clear();
            self.last_command_len = 0;
        }
    }

    /// Computes global structural health telemetry + worst critical element target for 1-click triage.
    /// Fast O(M) structural health summary using the cached `EarthStructuralRenderCache` lookup table.
    pub fn structural_health_summary_cached(
        &self,
        project: &BimProject,
        members: &[StructuralMember],
        fem_cache: &crate::views::universal_canvas::EarthStructuralRenderCache,
    ) -> (Option<SmartSelectionTarget>, f64, f64, usize) {
        if !fem_cache.fem_to_bim.is_empty() {
            let mut worst_target: Option<SmartSelectionTarget> = None;
            let mut worst_score = -1.0_f64;
            let mut max_dcr = 0.0_f64;
            let mut min_eigengate = 1.0_f64;
            let mut crit_count = 0usize;
            for m in members {
                let dcr_pct = m.utilization * 100.0;
                max_dcr = max_dcr.max(dcr_pct);
                min_eigengate = min_eigengate.min(m.eigengate);
                if m.is_critical || m.eigengate < 0.70 || m.utilization > 0.95 {
                    crit_count += 1;
                }
                let severity = m.utilization + (1.0 - m.eigengate).max(0.0);
                if severity > worst_score {
                    if let Some((kind, id)) = fem_cache.bim_ref(m.id) {
                        worst_score = severity;
                        worst_target = Some(Self::target_from_bim(kind, id));
                    }
                }
            }
            return (worst_target, max_dcr, min_eigengate, crit_count);
        }
        self.structural_health_summary(project, members)
    }

    pub fn structural_health_summary(
        &self,
        project: &BimProject,
        members: &[StructuralMember],
    ) -> (Option<SmartSelectionTarget>, f64, f64, usize) {
        let mut worst_target: Option<SmartSelectionTarget> = None;
        let mut worst_score = -1.0_f64;
        let mut max_dcr = 0.0_f64;
        let mut min_eigengate = 1.0_f64;
        let mut crit_count = 0usize;
        let (_, fem_map) = project.to_structural_model_with_map();
        let mut fem_to_bim = std::collections::HashMap::with_capacity(fem_map.len());
        for (fid, kind, id) in fem_map {
            fem_to_bim.insert(fid, (kind, id));
        }
        for m in members {
            let dcr_pct = m.utilization * 100.0;
            max_dcr = max_dcr.max(dcr_pct);
            min_eigengate = min_eigengate.min(m.eigengate);
            if m.is_critical || m.eigengate < 0.70 || m.utilization > 0.95 {
                crit_count += 1;
            }
            let severity = m.utilization + (1.0 - m.eigengate).max(0.0);
            if severity > worst_score {
                if let Some(&(kind, id)) = fem_to_bim.get(&m.id) {
                    worst_score = severity;
                    worst_target = Some(Self::target_from_bim(kind, id));
                }
            }
        }
        (worst_target, max_dcr, min_eigengate, crit_count)
    }

    /// Formats top-6 bottleneck BIM elements with exact IDs & section dimensions for Gemini prompts.
    pub fn format_critical_bim_context(
        project: &BimProject,
        members: &[StructuralMember],
    ) -> String {
        let (_, fem_map) = project.to_structural_model_with_map();
        let mut fem_to_bim = std::collections::HashMap::with_capacity(fem_map.len());
        for (fid, kind, id) in fem_map {
            fem_to_bim.insert(fid, (kind, id));
        }
        let mut ranked: Vec<(f64, String)> = Vec::new();
        for m in members {
            if let Some(&(kind, id)) = fem_to_bim.get(&m.id) {
                let tag = match kind {
                    BimElementKind::Column => project
                        .columns
                        .iter()
                        .find(|c| c.id == id)
                        .map(|c| format!("Column #{id} ({:.0}x{:.0}mm)", c.width_mm, c.depth_mm)),
                    BimElementKind::Run => project
                        .runs
                        .iter()
                        .find(|r| r.id == id)
                        .map(|r| format!("Beam #{id} ({:.0}x{:.0}mm)", r.width_mm, r.depth_mm)),
                    BimElementKind::Wall => Some(format!("Wall #{id}")),
                    BimElementKind::Footing => Some(format!("Footing #{id}")),
                    BimElementKind::Slab => Some(format!("Slab #{id}")),
                };
                if let Some(desc) = tag {
                    ranked.push((
                        m.utilization + (1.0 - m.eigengate).max(0.0),
                        format!("{desc}: DCR={:.1}%, EigenGate={:.3}", m.utilization * 100.0, m.eigengate),
                    ));
                }
            }
        }
        ranked.sort_by(|a, b| b.0.total_cmp(&a.0));
        let top_list: Vec<String> = ranked.into_iter().take(6).map(|(_, s)| s).collect();
        if top_list.is_empty() {
            "No FEM elements synced yet.".to_string()
        } else {
            top_list.join("; ")
        }
    }

    /// Records new undo push events from either BIM or 2D Canvas in strict chronological LIFO order.
    pub fn observe_undo_stacks(&mut self, bim_undo_len: usize, uc_undo_len: usize) {
        if bim_undo_len > self.last_bim_undo_len {
            let delta = bim_undo_len - self.last_bim_undo_len;
            for _ in 0..delta {
                self.undo_timeline.push(SpatialUndoDomain::Bim3D);
            }
            self.redo_timeline.clear();
        }
        if uc_undo_len > self.last_uc_undo_len {
            let delta = uc_undo_len - self.last_uc_undo_len;
            for _ in 0..delta {
                self.undo_timeline.push(SpatialUndoDomain::Canvas2D);
            }
            self.redo_timeline.clear();
        }
        self.last_bim_undo_len = bim_undo_len;
        self.last_uc_undo_len = uc_undo_len;
    }

    /// Synchronizes undo baseline counters after commit/undo/redo so no spurious growth is logged.
    pub fn sync_undo_baseline(&mut self, bim_undo_len: usize, uc_undo_len: usize) {
        self.last_bim_undo_len = bim_undo_len;
        self.last_uc_undo_len = uc_undo_len;
    }

    /// Resolves the most recent domain to undo chronologically (LIFO) across BIM & 2D Canvas.
    pub fn pop_undo_domain(
        &mut self,
        bim_undo_len: usize,
        uc_undo_len: usize,
    ) -> Option<SpatialUndoDomain> {
        while let Some(dom) = self.undo_timeline.pop() {
            match dom {
                SpatialUndoDomain::Bim3D if bim_undo_len > 0 => {
                    self.redo_timeline.push(SpatialUndoDomain::Bim3D);
                    return Some(SpatialUndoDomain::Bim3D);
                }
                SpatialUndoDomain::Canvas2D if uc_undo_len > 0 => {
                    self.redo_timeline.push(SpatialUndoDomain::Canvas2D);
                    return Some(SpatialUndoDomain::Canvas2D);
                }
                _ => {}
            }
        }
        if bim_undo_len > 0 {
            self.redo_timeline.push(SpatialUndoDomain::Bim3D);
            Some(SpatialUndoDomain::Bim3D)
        } else if uc_undo_len > 0 {
            self.redo_timeline.push(SpatialUndoDomain::Canvas2D);
            Some(SpatialUndoDomain::Canvas2D)
        } else {
            None
        }
    }

    /// Resolves the next domain to redo chronologically (LIFO) across BIM & 2D Canvas.
    pub fn pop_redo_domain(
        &mut self,
        bim_redo_len: usize,
        uc_redo_len: usize,
    ) -> Option<SpatialUndoDomain> {
        while let Some(dom) = self.redo_timeline.pop() {
            match dom {
                SpatialUndoDomain::Bim3D if bim_redo_len > 0 => {
                    self.undo_timeline.push(SpatialUndoDomain::Bim3D);
                    return Some(SpatialUndoDomain::Bim3D);
                }
                SpatialUndoDomain::Canvas2D if uc_redo_len > 0 => {
                    self.undo_timeline.push(SpatialUndoDomain::Canvas2D);
                    return Some(SpatialUndoDomain::Canvas2D);
                }
                _ => {}
            }
        }
        if bim_redo_len > 0 {
            self.undo_timeline.push(SpatialUndoDomain::Bim3D);
            Some(SpatialUndoDomain::Bim3D)
        } else if uc_redo_len > 0 {
            self.undo_timeline.push(SpatialUndoDomain::Canvas2D);
            Some(SpatialUndoDomain::Canvas2D)
        } else {
            None
        }
    }

    /// Resolves sorted active story `(base_level_id, top_level_id, label, count)` for manual BIM placement.
    pub fn active_base_and_top_levels(&self, project: &BimProject) -> (usize, usize, String, usize) {
        let mut lvls = project.levels.clone();
        lvls.sort_by(|a, b| a.elevation_mm.total_cmp(&b.elevation_mm));
        if lvls.is_empty() {
            return (1, 1, "Level 1".to_string(), 1);
        }
        let idx = self.active_story_idx.min(lvls.len().saturating_sub(1));
        let base = &lvls[idx];
        let top = lvls.get(idx + 1).unwrap_or(base);
        (
            base.id,
            top.id,
            format!("{} ({:.1}m)", base.name, base.elevation_mm * 0.001),
            lvls.len(),
        )
    }

    /// Adds a new floor story `3500 mm` above the highest existing BIM level and selects it.
    pub fn add_story_above_top(&mut self, build_view: &mut BuildView) -> Result<String, String> {
        let mut lvls = build_view.bim_bus.project.levels.clone();
        lvls.sort_by(|a, b| a.elevation_mm.total_cmp(&b.elevation_mm));
        let max_elev = lvls.last().map(|l| l.elevation_mm).unwrap_or(0.0);
        let next_num = lvls.len() + 1;
        let msg = build_view.bim_bus.execute(BimCommand::AddLevel {
            name: format!("Level {next_num}"),
            elevation_mm: max_elev + 3500.0,
        })?;
        self.active_story_idx = lvls.len().saturating_sub(1);
        self.push_trace(msg.clone(), true);
        Ok(msg)
    }

    /// Creates a structural concrete slab on the target elevated story spanning project extents.
    pub fn add_slab_at_active_story(&mut self, build_view: &mut BuildView) -> Result<String, String> {
        let mut lvls = build_view.bim_bus.project.levels.clone();
        lvls.sort_by(|a, b| a.elevation_mm.total_cmp(&b.elevation_mm));
        let level_id = if lvls.is_empty() {
            1
        } else {
            let idx = (self.active_story_idx + 1).min(lvls.len() - 1);
            lvls[idx].id
        };
        let (min_x, max_x, min_y, max_y) =
            if let Some((pmin, pmax)) = build_view.bim_bus.project.plan_extents_mm() {
                if (pmax[0] - pmin[0]).abs() < 800.0 || (pmax[1] - pmin[1]).abs() < 800.0 {
                    (-4000.0, 4000.0, -3000.0, 3000.0)
                } else {
                    (pmin[0], pmax[0], pmin[1], pmax[1])
                }
            } else {
                (-4000.0, 4000.0, -3000.0, 3000.0)
            };
        let msg = build_view.bim_bus.execute(BimCommand::AddSlab {
            level_id,
            boundary: vec![
                crate::core::P2(min_x, min_y),
                crate::core::P2(max_x, min_y),
                crate::core::P2(max_x, max_y),
                crate::core::P2(min_x, max_y),
            ],
            openings: Vec::new(),
            thickness_mm: 180.0,
            is_roof: false,
            roof_slope_deg: 0.0,
        })?;
        self.active_canvas_mode = SpatialCanvasMode::EarthGlobe;
        self.push_trace(msg.clone(), true);
        Ok(msg)
    }

    /// Clones all columns, beams, walls, and slabs on the active floor story one story upward (`+3500 mm`).
    pub fn clone_active_story_upward(&mut self, build_view: &mut BuildView) -> Result<String, String> {
        let (base_id, top_id, story_lbl, _) =
            self.active_base_and_top_levels(&build_view.bim_bus.project);
        let mut lvls = build_view.bim_bus.project.levels.clone();
        lvls.sort_by(|a, b| a.elevation_mm.total_cmp(&b.elevation_mm));
        let top_elev = lvls
            .iter()
            .find(|l| l.id == top_id)
            .map(|l| l.elevation_mm)
            .unwrap_or(3500.0);

        let next_top_id = if let Some(existing) = lvls.iter().find(|l| l.elevation_mm > top_elev + 500.0)
        {
            existing.id
        } else {
            let next_num = lvls.len() + 1;
            build_view.bim_bus.execute(BimCommand::AddLevel {
                name: format!("Level {next_num}"),
                elevation_mm: top_elev + 3500.0,
            })?;
            build_view
                .bim_bus
                .project
                .levels
                .iter()
                .max_by(|a, b| a.elevation_mm.total_cmp(&b.elevation_mm))
                .map(|l| l.id)
                .unwrap_or(top_id + 1)
        };

        let cols: Vec<_> = build_view
            .bim_bus
            .project
            .columns
            .iter()
            .filter(|c| c.base_level_id == base_id)
            .cloned()
            .collect();
        let runs: Vec<_> = build_view
            .bim_bus
            .project
            .runs
            .iter()
            .filter(|r| r.level_id == base_id || r.level_id == top_id)
            .cloned()
            .collect();
        let walls: Vec<_> = build_view
            .bim_bus
            .project
            .walls
            .iter()
            .filter(|w| w.base_level_id == base_id)
            .cloned()
            .collect();
        let slabs: Vec<_> = build_view
            .bim_bus
            .project
            .slabs
            .iter()
            .filter(|s| s.level_id == top_id || s.level_id == base_id)
            .cloned()
            .collect();

        let mut cloned_c = 0usize;
        for c in cols {
            if build_view
                .bim_bus
                .execute(BimCommand::AddColumn {
                    base_level_id: top_id,
                    top_level_id: next_top_id,
                    pos: c.pos,
                    width_mm: c.width_mm,
                    depth_mm: c.depth_mm,
                    is_round: c.is_round,
                    profile_name: c.profile_name,
                })
                .is_ok()
            {
                cloned_c += 1;
            }
        }
        let mut cloned_b = 0usize;
        for r in runs {
            if build_view
                .bim_bus
                .execute(BimCommand::AddBeamRun {
                    level_id: top_id,
                    category: r.category,
                    start: r.start,
                    end: r.end,
                    width_mm: r.width_mm,
                    depth_mm: r.depth_mm,
                    justify: r.justify,
                    profile_name: r.profile_name,
                })
                .is_ok()
            {
                cloned_b += 1;
            }
        }
        let mut cloned_w = 0usize;
        for w in walls {
            if build_view
                .bim_bus
                .execute(BimCommand::AddWall {
                    base_level_id: top_id,
                    start: w.start,
                    end: w.end,
                    thickness_mm: w.thickness_mm,
                    is_structural: w.is_structural,
                })
                .is_ok()
            {
                cloned_w += 1;
            }
        }
        let next_has_slab = build_view
            .bim_bus
            .project
            .slabs
            .iter()
            .any(|s| s.level_id == next_top_id);
        let mut cloned_s = 0usize;
        if !next_has_slab {
            for s in slabs {
                if build_view
                    .bim_bus
                    .execute(BimCommand::AddSlab {
                        level_id: next_top_id,
                        boundary: s.boundary,
                        openings: s.openings,
                        thickness_mm: s.thickness_mm,
                        is_roof: false,
                        roof_slope_deg: 0.0,
                    })
                    .is_ok()
                {
                    cloned_s += 1;
                    break;
                }
            }
        }

        let mut sorted_after = build_view.bim_bus.project.levels.clone();
        sorted_after.sort_by(|a, b| a.elevation_mm.total_cmp(&b.elevation_mm));
        if let Some(pos_idx) = sorted_after.iter().position(|l| l.id == top_id) {
            self.active_story_idx = pos_idx;
        }
        let msg = format!(
            "Cloned {story_lbl} upward: +{cloned_c}C +{cloned_b}B +{cloned_w}W +{cloned_s}S"
        );
        self.active_canvas_mode = SpatialCanvasMode::EarthGlobe;
        self.push_trace(msg.clone(), true);
        Ok(msg)
    }

    /// Auto-generates sized isolated pile caps / pad footings beneath every ground-story column
    /// that does not already sit atop an existing footing (`dist <= 400 mm`).
    pub fn auto_generate_missing_footings(
        &mut self,
        build_view: &mut BuildView,
    ) -> Result<String, String> {
        let mut lvls = build_view.bim_bus.project.levels.clone();
        lvls.sort_by(|a, b| a.elevation_mm.total_cmp(&b.elevation_mm));
        let ground_id = lvls.first().map(|l| l.id).unwrap_or(1);

        let mut cols: Vec<_> = build_view
            .bim_bus
            .project
            .columns
            .iter()
            .filter(|c| c.base_level_id == ground_id)
            .cloned()
            .collect();
        if cols.is_empty() {
            cols = build_view.bim_bus.project.columns.clone();
        }
        if cols.is_empty() {
            return Err("No columns found to generate footings.".to_string());
        }

        let existing_pts: Vec<crate::core::P2> = build_view
            .bim_bus
            .project
            .footings
            .iter()
            .map(|f| f.pos)
            .collect();
        let mut created = 0usize;
        for c in cols {
            let already = existing_pts.iter().any(|p| p.dist(c.pos) <= 400.0);
            if already {
                continue;
            }
            let w_mm = (c.width_mm.max(c.depth_mm) * 3.0).clamp(1200.0, 3600.0);
            let t_mm = (w_mm * 0.25).clamp(450.0, 900.0);
            if build_view
                .bim_bus
                .execute(BimCommand::AddFooting {
                    level_id: ground_id,
                    pos: c.pos,
                    width_mm: w_mm,
                    length_mm: w_mm,
                    thickness_mm: t_mm,
                })
                .is_ok()
            {
                created += 1;
            }
        }
        let msg = if created == 0 {
            "All ground columns already have footings.".to_string()
        } else {
            format!("Generated +{created} subsurface foundation pile caps")
        };
        self.push_trace(msg.clone(), true);
        Ok(msg)
    }

    /// 1-click capacity auto-sizing for the currently selected BIM element (`DCR <= 85%` target).
    pub fn auto_size_selected_element(
        &mut self,
        build_view: &mut BuildView,
    ) -> Result<String, String> {
        let Some(target) = self.selected_target else {
            return Err("No BIM element selected for Auto-Size.".to_string());
        };
        match target {
            SmartSelectionTarget::Column(col_id) => {
                let col = build_view
                    .bim_bus
                    .project
                    .columns
                    .iter()
                    .find(|c| c.id == col_id)
                    .cloned()
                    .ok_or_else(|| "Column not found.".to_string())?;
                let nw = ((col.width_mm + 100.0) / 50.0).ceil() * 50.0;
                let nd = ((col.depth_mm + 100.0) / 50.0).ceil() * 50.0;
                let nw = nw.clamp(350.0, 2000.0);
                let nd = nd.clamp(350.0, 2000.0);
                self.edit_width_mm = nw;
                self.edit_depth_mm = nd;
                self.edit_profile_name = format!("RC {nw:.0}x{nd:.0}");
                let msg = build_view.bim_bus.execute(BimCommand::ResizeColumn {
                    column_id: col_id,
                    width_mm: nw,
                    depth_mm: nd,
                    rotation_deg: col.rotation_deg,
                    profile_name: self.edit_profile_name.clone(),
                })?;
                let _ = build_view.bim_bus.execute(BimCommand::ReinforceHost {
                    host_id: col_id,
                    preset: Default::default(),
                });
                self.push_trace(format!("Auto-Sized Column -> {nw:.0}x{nd:.0}mm"), true);
                Ok(msg)
            }
            SmartSelectionTarget::Beam(run_id) => {
                let run = build_view
                    .bim_bus
                    .project
                    .runs
                    .iter()
                    .find(|r| r.id == run_id)
                    .cloned()
                    .ok_or_else(|| "Beam not found.".to_string())?;
                let nw = ((run.width_mm + 50.0) / 50.0).ceil() * 50.0;
                let nd = ((run.depth_mm + 100.0) / 50.0).ceil() * 50.0;
                let nw = nw.clamp(250.0, 1500.0);
                let nd = nd.clamp(400.0, 2500.0);
                self.edit_width_mm = nw;
                self.edit_depth_mm = nd;
                self.edit_profile_name = format!("RC {nw:.0}x{nd:.0}");
                let msg = build_view.bim_bus.execute(BimCommand::ResizeRun {
                    run_id,
                    width_mm: nw,
                    depth_mm: nd,
                    profile_name: self.edit_profile_name.clone(),
                })?;
                let _ = build_view.bim_bus.execute(BimCommand::ReinforceHost {
                    host_id: run_id,
                    preset: Default::default(),
                });
                self.push_trace(format!("Auto-Sized Beam -> {nw:.0}x{nd:.0}mm"), true);
                Ok(msg)
            }
            SmartSelectionTarget::Wall(wall_id) => {
                let wall = build_view
                    .bim_bus
                    .project
                    .walls
                    .iter()
                    .find(|w| w.id == wall_id)
                    .cloned()
                    .ok_or_else(|| "Wall not found.".to_string())?;
                let nt = (((wall.thickness_mm + 50.0) / 50.0).ceil() * 50.0).clamp(200.0, 1000.0);
                self.edit_thickness_mm = nt;
                self.edit_is_structural = true;
                let msg = build_view.bim_bus.execute(BimCommand::ResizeWall {
                    wall_id,
                    thickness_mm: nt,
                    is_structural: true,
                })?;
                self.push_trace(format!("Auto-Sized Shear Wall -> t={nt:.0}mm"), true);
                Ok(msg)
            }
            SmartSelectionTarget::Footing(foot_id) => {
                let ft = build_view
                    .bim_bus
                    .project
                    .footings
                    .iter()
                    .find(|f| f.id == foot_id)
                    .cloned()
                    .ok_or_else(|| "Footing not found.".to_string())?;
                let nw = (((ft.width_mm + 400.0) / 100.0).ceil() * 100.0).clamp(1200.0, 6000.0);
                let nl = (((ft.length_mm + 400.0) / 100.0).ceil() * 100.0).clamp(1200.0, 6000.0);
                let nt = (((ft.thickness_mm + 100.0) / 50.0).ceil() * 50.0).clamp(450.0, 2000.0);
                self.edit_width_mm = nw;
                self.edit_length_mm = nl;
                self.edit_thickness_mm = nt;
                let msg = build_view.bim_bus.execute(BimCommand::ResizeFooting {
                    footing_id: foot_id,
                    width_mm: nw,
                    length_mm: nl,
                    thickness_mm: nt,
                })?;
                self.push_trace(
                    format!("Auto-Sized Footing -> {nw:.0}x{nl:.0}x{nt:.0}mm"),
                    true,
                );
                Ok(msg)
            }
            _ => Err("Auto-Size applies to Column, Beam, Wall, or Footing.".to_string()),
        }
    }

    /// Applies an instant Earth 3D architectural camera orientation preset (`iso`, `top`, `front`).
    pub fn apply_camera_preset(
        &mut self,
        build_view: &mut BuildView,
        universal_canvas: &mut UniversalCanvasState,
        preset: &str,
    ) {
        self.active_canvas_mode = SpatialCanvasMode::EarthGlobe;
        universal_canvas.globe_mode = true;
        let target = if universal_canvas.ground_origin_anchored {
            universal_canvas.ground_origin_lat_lon
        } else {
            universal_canvas.world_map.center_lat_lon
        };
        let zoom_tgt = universal_canvas.world_map.zoom_level.max(18.2);
        match preset {
            "top" => {
                universal_canvas.earth_world.camera.tilt_deg = 0.0;
                universal_canvas.earth_world.camera.heading_deg = 0.0;
                build_view.cam_yaw = 0.0;
                build_view.cam_pitch = 1.48;
                build_view.perspective = false;
                universal_canvas.earth_world.start_fly_to(
                    &universal_canvas.world_map,
                    target.0,
                    target.1,
                    zoom_tgt,
                    "Earth Top View",
                );
                self.push_trace("Earth 3D Camera: Top Plan (0°)", true);
            }
            "front" => {
                universal_canvas.earth_world.camera.tilt_deg = 72.0;
                universal_canvas.earth_world.camera.heading_deg = 0.0;
                build_view.cam_yaw = 0.0;
                build_view.cam_pitch = 0.04;
                build_view.perspective = false;
                universal_canvas.earth_world.start_fly_to(
                    &universal_canvas.world_map,
                    target.0,
                    target.1,
                    zoom_tgt,
                    "Earth Front Elevation",
                );
                self.push_trace("Earth 3D Camera: Front (S) Elevation", true);
            }
            "right" => {
                universal_canvas.earth_world.camera.tilt_deg = 72.0;
                universal_canvas.earth_world.camera.heading_deg = 90.0;
                build_view.cam_yaw = std::f32::consts::FRAC_PI_2;
                build_view.cam_pitch = 0.04;
                build_view.perspective = false;
                universal_canvas.earth_world.start_fly_to(
                    &universal_canvas.world_map,
                    target.0,
                    target.1,
                    zoom_tgt,
                    "Earth Right Elevation",
                );
                self.push_trace("Earth 3D Camera: Right (E) Elevation", true);
            }
            "back" => {
                universal_canvas.earth_world.camera.tilt_deg = 72.0;
                universal_canvas.earth_world.camera.heading_deg = 180.0;
                build_view.cam_yaw = std::f32::consts::PI;
                build_view.cam_pitch = 0.04;
                build_view.perspective = false;
                universal_canvas.earth_world.start_fly_to(
                    &universal_canvas.world_map,
                    target.0,
                    target.1,
                    zoom_tgt,
                    "Earth Rear Elevation",
                );
                self.push_trace("Earth 3D Camera: Rear (N) Elevation", true);
            }
            "left" => {
                universal_canvas.earth_world.camera.tilt_deg = 72.0;
                universal_canvas.earth_world.camera.heading_deg = 270.0;
                build_view.cam_yaw = -std::f32::consts::FRAC_PI_2;
                build_view.cam_pitch = 0.04;
                build_view.perspective = false;
                universal_canvas.earth_world.start_fly_to(
                    &universal_canvas.world_map,
                    target.0,
                    target.1,
                    zoom_tgt,
                    "Earth Left Elevation",
                );
                self.push_trace("Earth 3D Camera: Left (W) Elevation", true);
            }
            "street" => {
                universal_canvas.earth_world.camera.tilt_deg = 66.0;
                universal_canvas.earth_world.camera.heading_deg = 38.0;
                build_view.cam_yaw = 0.72;
                build_view.cam_pitch = 0.24;
                build_view.perspective = true;
                universal_canvas.earth_world.start_fly_to(
                    &universal_canvas.world_map,
                    target.0,
                    target.1,
                    zoom_tgt.max(19.0),
                    "Street Orbit",
                );
                self.push_trace("Earth 3D Camera: Street Orbit (66°)", true);
            }
            "globe" => {
                universal_canvas.earth_world.camera.tilt_deg = 18.0;
                universal_canvas.earth_world.camera.heading_deg = 0.0;
                build_view.perspective = true;
                universal_canvas.earth_world.start_fly_to(
                    &universal_canvas.world_map,
                    target.0,
                    target.1,
                    3.2,
                    "Planetary Earth Globe",
                );
                self.push_trace("Earth 3D Camera: Planetary Globe Overview", true);
            }
            _ => {
                universal_canvas.earth_world.camera.tilt_deg = 42.0;
                universal_canvas.earth_world.camera.heading_deg = 28.0;
                build_view.cam_yaw = 0.68;
                build_view.cam_pitch = 0.44;
                build_view.perspective = true;
                universal_canvas.earth_world.start_fly_to(
                    &universal_canvas.world_map,
                    target.0,
                    target.1,
                    zoom_tgt,
                    "Earth Isometric 3D",
                );
                self.push_trace("Earth 3D Camera: Isometric (42°)", true);
            }
        }
    }

    /// Applies any Multi-Mode View Switcher selection (camera angles or Concrete X-Ray / Section Box inspection modes).
    pub fn apply_viewport_view_mode(
        &mut self,
        mode: ViewportViewMode,
        build_view: &mut BuildView,
        universal_canvas: &mut UniversalCanvasState,
        actions: &mut SpatialHudActions,
    ) {
        self.active_view_mode = mode;
        self.view_mode_menu_open = false;
        match mode {
            ViewportViewMode::ConcreteXRay => {
                self.apply_camera_preset(build_view, universal_canvas, "iso");
                universal_canvas.concrete_xray_mode = true;
                universal_canvas.rebar_3d_visible = true;
                if build_view.bim_bus.project.rebars.is_empty() {
                    let _ = build_view.bim_bus.execute(
                        crate::core::BimCommand::ReinforceAllConcrete {
                            preset: crate::core::RebarPreset::default(),
                        },
                    );
                }
                actions.sync_fem_and_earth = true;
                self.push_trace("View Mode: Concrete X-Ray + 3D SNI 2847 Rebar", true);
            }
            ViewportViewMode::SectionCutView => {
                self.apply_camera_preset(build_view, universal_canvas, "iso");
                universal_canvas.section_box.enabled = true;
                actions.sync_fem_and_earth = true;
                self.push_trace("View Mode: 3D Section Box Cut", true);
            }
            ViewportViewMode::EarthGlobe => {
                self.apply_camera_preset(build_view, universal_canvas, "globe");
            }
            ViewportViewMode::PerspectiveOrbit => {
                self.apply_camera_preset(build_view, universal_canvas, "street");
            }
            other => {
                self.apply_camera_preset(build_view, universal_canvas, other.preset_key());
                actions.fit_camera = true;
            }
        }
    }

    /// Recalls a saved camera viewpoint bookmark and synchronizes Earth 3D, BuildView & trace telemetry.
    pub fn recall_saved_camera_preset(
        &mut self,
        build_view: &mut BuildView,
        universal_canvas: &mut UniversalCanvasState,
        id_or_name: &str,
    ) -> Option<crate::views::universal_canvas::SavedCameraPreset> {
        let preset = universal_canvas.recall_camera_preset(id_or_name)?;
        self.active_canvas_mode = SpatialCanvasMode::EarthGlobe;
        universal_canvas.globe_mode = true;
        build_view.cam_yaw = preset.heading_deg.to_radians();
        build_view.cam_pitch = ((90.0 - preset.tilt_deg).clamp(2.0, 88.0)).to_radians();
        build_view.perspective = preset.tilt_deg > 1.0 && preset.tilt_deg < 70.0;
        self.push_trace(
            format!(
                "Recalled Saved Camera View '{}' (Tilt {:.0}° · Hdg {:.0}° · Az {:.0}°/Alt {:.0}°)",
                preset.name,
                preset.tilt_deg,
                preset.heading_deg,
                preset.sun_azimuth_deg,
                preset.sun_altitude_deg,
            ),
            true,
        );
        Some(preset)
    }

    /// Returns true if any manual 3D authoring, 2D CAD drawing, or geodesic measure tool is currently active.
    pub fn has_active_manual_tool(
        &self,
        build_view: &BuildView,
        universal_canvas: &UniversalCanvasState,
    ) -> bool {
        universal_canvas.earth_bim_author.active_tool != crate::views::universal_canvas::EarthBimTool::None
            || universal_canvas.placing_unlocated_rel_path.is_some()
            || build_view.ground_author_tool != Ground3DAuthorTool::Orbit
            || build_view.pending_3d_start_mm.is_some()
            || universal_canvas.earth_bim_author.pending_start_mm.is_some()
            || universal_canvas.active_tool != UniversalCanvasTool::SelectPan
            || universal_canvas.measure_active
            || universal_canvas.measure_3d.active
    }

    /// Resets any active manual BIM/2D CAD/Measure tool cleanly back to pointer Orbit / Select-Pan.
    pub fn reset_manual_tools_to_orbit(
        &mut self,
        build_view: &mut BuildView,
        universal_canvas: &mut UniversalCanvasState,
    ) {
        build_view.ground_author_tool = Ground3DAuthorTool::Orbit;
        build_view.pending_3d_start_mm = None;
        universal_canvas.earth_bim_author.active_tool =
            crate::views::universal_canvas::EarthBimTool::None;
        universal_canvas.earth_bim_author.pending_start_mm = None;
        universal_canvas.earth_bim_author.pending_road_control_mm = None;
        universal_canvas.placing_unlocated_rel_path = None;
        universal_canvas.placing_hover_lat_lon = None;
        universal_canvas.active_tool = UniversalCanvasTool::SelectPan;
        universal_canvas.measure_active = false;
        universal_canvas.measure_3d.active = false;
        universal_canvas.measure_3d.clear_pending();
        universal_canvas.box_select_mode = false;
        universal_canvas.marquee_start_screen = None;
        universal_canvas.marquee_current_screen = None;
        universal_canvas.set_terrain_sculpt_brush(None);
        self.contextual_tool_layer_active = false;
        self.push_trace("Returned to Earth 3D Orbit / Select", true);
    }

    /// Returns `(title, icon)` when any contextual 2D CAD, 3D BIM author, Geodesic Measure,
    /// or Terraform Sculpt tool is active so Dynamic Island replaces Layer 1 with a unified Layer-2 Contextual Tool Deck.
    pub fn active_contextual_tool_info(
        &self,
        build_view: &BuildView,
        universal_canvas: &UniversalCanvasState,
    ) -> Option<(&'static str, crate::icons::AppIcon)> {
        use crate::icons::AppIcon;
        use crate::views::universal_canvas::EarthBimTool;
        if universal_canvas.terrain_sculpt.active_brush.is_some() {
            return Some(("Terraform Brush", AppIcon::Mountain));
        }
        if universal_canvas.measure_3d.active {
            return Some(("3D Measure & Annotate", AppIcon::DimensionRuler));
        }
        if universal_canvas.measure_active {
            return Some(("Geodesic Measure", AppIcon::DimensionRuler));
        }
        match universal_canvas.active_tool {
            UniversalCanvasTool::Line => {
                return Some(("Line 2D", universal_canvas.active_tool.app_icon()))
            }
            UniversalCanvasTool::Rectangle => {
                return Some(("Rectangle 2D", universal_canvas.active_tool.app_icon()))
            }
            UniversalCanvasTool::Circle => {
                return Some(("Circle 2D", universal_canvas.active_tool.app_icon()))
            }
            _ => {}
        }
        match build_view.ground_author_tool {
            Ground3DAuthorTool::Column => return Some(("Column 3D", AppIcon::Column)),
            Ground3DAuthorTool::Beam => return Some(("Beam 3D", AppIcon::Beam)),
            Ground3DAuthorTool::Wall => return Some(("Wall 3D", AppIcon::Wall)),
            Ground3DAuthorTool::Footing => return Some(("Footing 3D", AppIcon::SolidBox)),
            Ground3DAuthorTool::Orbit => {}
        }
        match universal_canvas.earth_bim_author.active_tool {
            EarthBimTool::Column => Some(("Column 3D", AppIcon::Column)),
            EarthBimTool::Beam => Some(("Beam 3D", AppIcon::Beam)),
            EarthBimTool::Wall => Some(("Wall 3D", AppIcon::Wall)),
            EarthBimTool::Footing => Some(("Footing 3D", AppIcon::SolidBox)),
            EarthBimTool::Slab => Some(("Slab 3D", AppIcon::Slab)),
            EarthBimTool::Door => Some(("Door 3D", AppIcon::Door)),
            EarthBimTool::Window => Some(("Window 3D", AppIcon::Window)),
            EarthBimTool::Road => Some(("IfcRoad Alignment", AppIcon::ArcCurve)),
            EarthBimTool::Bridge => Some(("IfcBridge Span", AppIcon::BridgeSpan)),
            EarthBimTool::Zone => Some(("IfcSpatialZone", AppIcon::Building)),
            EarthBimTool::None => None,
        }
    }

    /// Attaches a context source into the AI composer strip without duplicates.
    pub fn attach_context(&mut self, attachment: AiContextAttachment) {
        let key = attachment.dedup_key();
        if let Some(pos) = self
            .attached_contexts
            .iter()
            .position(|a| a.dedup_key() == key)
        {
            self.attached_contexts[pos] = attachment;
        } else {
            self.attached_contexts.push(attachment);
        }
    }

    /// Removes an attached context chip by deduplication key.
    pub fn detach_context(&mut self, key: &str) {
        self.attached_contexts.retain(|a| a.dedup_key() != key);
    }

    /// Attaches a picked or dropped local file directly as AI Context and reveals the panel.
    pub fn attach_local_file_context(&mut self, filename: String, content: &str) {
        let snippet: String = content.chars().take(1600).collect();
        self.attach_context(AiContextAttachment::LocalFile {
            filename: filename.clone(),
            size_bytes: content.len(),
            snippet,
        });
        self.request_focus_command = true;
        self.command_bar_expanded = true;
        self.push_trace(format!("Attached context @{filename}"), true);
    }

    /// Attaches an uploaded reference building photograph (.jpg/.png/.webp) to EigenThink and opens the composer.
    pub fn attach_reference_image(&mut self, img: crate::core::web_bridge::ReferenceImagePayload) {
        let visual_brief = if img.visual_brief.trim().is_empty() {
            crate::core::web_bridge::analyze_reference_image_metadata(
                &img.filename,
                img.width_px,
                img.height_px,
                img.metrics.as_ref(),
            )
            .visual_summary
        } else {
            img.visual_brief
        };
        let label = format!("{} ({}x{})", img.filename, img.width_px, img.height_px);
        self.attach_context(AiContextAttachment::ReferenceImage {
            filename: img.filename,
            mime_type: img.mime_type,
            size_bytes: img.size_bytes,
            width_px: img.width_px,
            height_px: img.height_px,
            data_url: img.data_url,
            visual_brief,
        });
        self.request_focus_command = true;
        self.command_bar_expanded = true;
        self.context_picker_open = false;
        self.push_trace(format!("Attached reference photo {label}"), true);
    }

    /// Archives the current conversation (if non-empty) and starts a clean Antigravity thread.
    pub fn start_new_conversation(&mut self, ai_assistant: &mut AiAssistantView) {
        if ai_assistant.chat_history.len() > 1 {
            let title = ai_assistant
                .chat_history
                .iter()
                .find(|m| m.is_user)
                .map(|m| {
                    let s: String = m.message.chars().take(34).collect();
                    if m.message.chars().count() > 34 {
                        format!("{s}...")
                    } else {
                        s
                    }
                })
                .unwrap_or_else(|| self.conversation_title.clone());
            self.conversation_archives.push(AgentThreadArchive {
                title,
                messages: ai_assistant.chat_history.clone(),
                turn_meta: self.turn_metadata.clone(),
            });
            if self.conversation_archives.len() > 12 {
                let drop_n = self.conversation_archives.len() - 12;
                self.conversation_archives.drain(0..drop_n);
            }
        }
        ai_assistant.chat_history.clear();
        ai_assistant.chat_history.push(crate::models::ChatMessage {
            is_user: false,
            message: "EigenThink thread ready. Attach @ context or ask me to model on Earth, author IFCX BIM elements, or audit FEM/EigenGate redundancy.".to_string(),
            time: crate::core::web_bridge::unix_timestamp_label(),
        });
        self.turn_metadata.clear();
        self.eigenthink_tool_timeline = None;
        self.eigenthink_timeline_card_visible = false;
        self.conversation_title = "New Spatial Thread".to_string();
        self.context_picker_open = false;
        self.history_popover_open = false;
        self.sessions_dirty = true;
        self.push_trace("Started new Antigravity conversation", true);
    }

    /// Serializes Dynamic Island thread archives and active history for `Vault/AI_Context/`.
    pub fn export_sessions_json(&self, ai_assistant: &AiAssistantView) -> String {
        let bundle = DynamicIslandPersistedState {
            conversation_title: self.conversation_title.clone(),
            conversation_archives: self.conversation_archives.clone(),
            active_messages: ai_assistant.chat_history.clone(),
            turn_metadata: self.turn_metadata.clone(),
        };
        serde_json::to_string_pretty(&bundle).unwrap_or_default()
    }

    /// Restores Dynamic Island thread archives and active history from `Vault/AI_Context/`.
    pub fn restore_sessions_json(&mut self, json: &str, ai_assistant: &mut AiAssistantView) -> bool {
        let Ok(bundle) = serde_json::from_str::<DynamicIslandPersistedState>(json) else {
            return false;
        };
        if !bundle.conversation_title.trim().is_empty() {
            self.conversation_title = bundle.conversation_title;
        }
        self.conversation_archives = bundle.conversation_archives;
        if !bundle.active_messages.is_empty() {
            ai_assistant.chat_history = bundle.active_messages;
        }
        self.turn_metadata = bundle.turn_metadata;
        self.sessions_dirty = false;
        true
    }

    /// Pushes a concise Antigravity execution trace badge, capping history to 4 chips.
    pub fn push_trace(&mut self, label: impl Into<String>, ok: bool) {
        self.recent_trace_chips.push(AgentTraceChip {
            label: label.into(),
            ok,
        });
        if self.recent_trace_chips.len() > 4 {
            let drain = self.recent_trace_chips.len() - 4;
            self.recent_trace_chips.drain(0..drain);
        }
    }

    /// Returns true if the pointer currently hovers any floating Antigravity HUD panel.
    pub fn is_pointer_over_hud(&self, ctx: &egui::Context) -> bool {
        if self.active_overlay_pillar.is_some() {
            return true;
        }
        ctx.input(|i| i.pointer.hover_pos())
            .is_some_and(|p| self.hud_rects.iter().any(|r| r.contains(p)))
    }

    /// Pulls fresh pick events from either `UniversalCanvasState` or `BuildView` into `selected_target`.
    pub fn sync_pick_events(
        &mut self,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
    ) {
        if universal_canvas.spatial_pick_seq != self.last_uc_pick_seq {
            self.last_uc_pick_seq = universal_canvas.spatial_pick_seq;
            if let Some((kind, id)) = universal_canvas.last_picked_bim_element {
                self.selected_target = Some(Self::target_from_bim(kind, id));
                self.popup_tab = SmartPopupTab::Properties;
            } else if let Some(eid) = universal_canvas.selected_entity_id {
                self.selected_target = Some(SmartSelectionTarget::SketchEntity(eid));
            } else if let Some((lat, lon)) = universal_canvas.last_picked_earth_lat_lon {
                self.selected_target = Some(SmartSelectionTarget::EarthSite { lat, lon });
            } else if !self.popup_pinned {
                self.selected_target = None;
            }
        }

        if build_view.spatial_pick_seq != self.last_build_pick_seq {
            self.last_build_pick_seq = build_view.spatial_pick_seq;
            if let Some((kind, id)) = build_view.last_spatial_bim_pick {
                let target = Self::target_from_bim(kind, id);
                self.selected_target = Some(target);
                universal_canvas.highlighted_bim_element = Some((kind, id));
                self.popup_tab = SmartPopupTab::Properties;
            } else if !self.popup_pinned {
                self.selected_target = None;
                universal_canvas.highlighted_bim_element = None;
            }
        }
    }

    fn target_from_bim(kind: BimElementKind, id: usize) -> SmartSelectionTarget {
        match kind {
            BimElementKind::Column => SmartSelectionTarget::Column(id),
            BimElementKind::Run => SmartSelectionTarget::Beam(id),
            BimElementKind::Wall => SmartSelectionTarget::Wall(id),
            BimElementKind::Footing => SmartSelectionTarget::Footing(id),
            BimElementKind::Slab => SmartSelectionTarget::Slab(id),
        }
    }

    /// Returns a contextual `@Mention` label when an element or Earth location is selected.
    pub fn active_context_mention(&self, project: &BimProject) -> Option<String> {
        match self.selected_target? {
            SmartSelectionTarget::Column(id) => project
                .columns
                .iter()
                .find(|c| c.id == id)
                .map(|c| format!("@{}", c.name)),
            SmartSelectionTarget::Beam(id) => project
                .runs
                .iter()
                .find(|r| r.id == id)
                .map(|r| format!("@{}", r.name)),
            SmartSelectionTarget::Wall(id) => project
                .walls
                .iter()
                .find(|w| w.id == id)
                .map(|w| format!("@{}", w.name)),
            SmartSelectionTarget::Footing(id) => project
                .footings
                .iter()
                .find(|f| f.id == id)
                .map(|f| format!("@{}", f.name)),
            SmartSelectionTarget::Slab(id) => project
                .slabs
                .iter()
                .find(|s| s.id == id)
                .map(|s| format!("@{}", s.name)),
            SmartSelectionTarget::SketchEntity(id) => Some(format!("@Entity#{id}")),
            SmartSelectionTarget::EarthSite { lat, lon } => {
                Some(format!("@Site({lat:.2},{lon:.2})"))
            }
        }
    }
}

#[cfg(test)]
mod tests;
