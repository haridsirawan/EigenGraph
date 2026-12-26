//! agent_tools.rs — Headless Deterministic Engineering JSON Tool Registry (`wasm32`-safe).
//!
//! Exposes EigenGraph's BIM inspection, 6-DOF FEM + EigenGate redundancy audit,
//! SNI 6389 Solar OTTV, BRE Daylight Autonomy, parametric resizing, and 3D WebGPU Section Box
//! tools as structured `functionDeclarations` schemas for native Gemini Function Calling
//! and future autonomous reasoning models.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::core::bim::{
    BimCommand, BimCommandBus, BimCustomLoadKind, BimElementKind, BuildingPlanShape,
    BuildingTransformOp, DetailedBuildingSpec, OpeningKind, ParametricBuildingSpec, RebarPreset,
    RunCategory, RunJustify,
};
use crate::core::daylight_interior::{
    evaluate_daylight_interior, DaylightInteriorConfig, InteriorFinishPalette,
    InteriorSpaceTypology,
};
use crate::core::eigengate::EigenGateEngine;
use crate::core::geom::P2;
use crate::core::lifecycle_ops::SiteEnvironmentalCoupling;
use crate::core::solar_envelope::{
    evaluate_solar_envelope, GlazingPerformancePreset, SolarEnvelopeConfig, SolarShadingStrategy,
};

/// Structured tool invocation emitted by Gemini `functionCall` parts or headless agents.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GeminiToolCall {
    pub name: String,
    #[serde(default)]
    pub args: Value,
}

/// Section box mutation emitted by `set_section_box` for the spatial viewport to apply.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ToolSectionBoxCommand {
    Fit,
    Disable,
    LevelCut {
        z_m: Option<f32>,
        story_idx: Option<usize>,
    },
    SetBounds {
        min_enu_m: [f32; 3],
        max_enu_m: [f32; 3],
        clip_terrain: bool,
    },
}

/// Visibility/Graphics (VG) & overlay action requested by the Gemini agent.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ToolVgCommand {
    ResetAll,
    ShowAllBim,
    ClearOverlays,
    IsolateCategory {
        category: String,
    },
    SetCategory {
        category: String,
        visible: Option<bool>,
        locked: Option<bool>,
    },
    ExportVgIfcx,
}

/// AutoCAD-compatible CAD drafting layer action requested by the Gemini agent.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ToolCadLayerCommand {
    AddLayer {
        name: String,
        color_rgb: [u8; 3],
    },
    SetActiveLayer {
        name: String,
    },
    ConfigureLayer {
        name: String,
        visible: Option<bool>,
        locked: Option<bool>,
    },
    SetByLayer {
        enabled: bool,
    },
    IsolateLayer {
        name: String,
    },
    ShowAllLayers,
    DeleteLayer {
        name: String,
    },
    ApplyPreset {
        preset: String,
    },
    ExportDraftingIfcx,
}

/// Non-linear EigenFlow Cascade & EigenGate Sensitivity action requested by the Gemini agent.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ToolEigenFlowCommand {
    RunCascade {
        disrupted_element_id: Option<usize>,
        lambda: f64,
        show_3d: bool,
    },
    OpenSensitivityAdvisor,
    SyncFusionReport {
        open_studio: bool,
        show_3d: bool,
        capture_delta_name: Option<String>,
    },
}

/// Research workflow action (#20-#23) shared between Gemini Cloud & Local WebGPU Qwen 3.5.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ToolResearchCommand {
    QueryIfcxGraph {
        expression: String,
        limit: usize,
    },
    ManageIfcxStack {
        action: String,
        layer_name: Option<String>,
    },
    ManageIfcxVariants {
        action: String,
        variant_name: Option<String>,
    },
    RunParametricSweep {
        parameter: String,
        start_value: f64,
        end_value: f64,
        steps: usize,
        apply_top_retrofit: bool,
    },
}

/// 3D WebGPU structural force diagrams & Sheet S-121 export action requested by the agent.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ToolForceDiagramCommand {
    pub combination: crate::core::LoadCombinationPreset,
    pub diagram_kind: Option<crate::core::ForceDiagramKind>,
    pub export_sheet_s121: bool,
}

/// Interactive 3D WebGPU measurement & IFCX annotation overlay action requested by the agent.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ToolMeasurementCommand {
    Pin {
        mode: String,
        points_enu_m: Vec<[f32; 3]>,
        note: String,
    },
    Activate {
        mode: Option<String>,
    },
    Deactivate,
    SetVisible(bool),
    ClearAll,
    ExportIfcx,
}

/// SNI 1726 Story Drift / Irregularity & SNI 2847 Slab Audit viewport/export command requested by the agent.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ToolDriftSlabCommand {
    pub drift_config: crate::core::StoryDriftConfig,
    pub slab_config: Option<crate::core::SlabAuditConfig>,
    pub show_drift_overlay: Option<bool>,
    pub show_slab_overlay: Option<bool>,
    pub export_sheet_s122: bool,
}

/// Custom structural load, parametric datum/grid & 3D BCF review pin viewport command requested by the agent.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ToolLoadsGridsCommand {
    ShowLoadArrows(bool),
    ShowDatumOverlay(bool),
    AddReviewPin {
        title: String,
        note: String,
        pos_enu_m: [f32; 3],
        severity: String,
        linked_element: Option<String>,
    },
    ResolveReviewPin {
        id: u64,
    },
    SetReviewPinsVisible(bool),
    ClearReviewPins,
    ExportReviewPinsIfcx,
}

/// Solar lighting, 06:00-18:30 timelapse, PBR glazing/sky, WGSL architectural edge outlines & camera tour command.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ToolCameraSunCommand {
    pub sun_hour: Option<f32>,
    pub sun_azimuth_deg: Option<f32>,
    pub sun_altitude_deg: Option<f32>,
    pub sun_auto: bool,
    pub timelapse_playing: Option<bool>,
    pub timelapse_speed_hrs_per_sec: Option<f32>,
    pub glazing_reflectivity: Option<f32>,
    pub sky_dome_intensity: Option<f32>,
    pub edge_outline_strength: Option<f32>,
    pub camera_action: Option<String>,
    pub preset_name: Option<String>,
    pub tour_leg_secs: Option<f32>,
}

/// Real Earth basemap, DEM terrain, OSM buildings, live contours/slope hazard & tile cache command.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ToolRealEarthCommand {
    pub basemap: Option<String>,
    pub dem_enabled: Option<bool>,
    pub osm_enabled: Option<bool>,
    pub contours_enabled: Option<bool>,
    pub contour_interval_m: Option<f64>,
    pub slope_hazard_enabled: Option<bool>,
    pub cache_action: Option<String>,
}

/// Geodetic site parcel creation, grading & parcel-aligned BIM framing command.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ToolSiteParcelCommand {
    pub name: String,
    pub lat_lon: (f64, f64),
    pub width_m: f64,
    pub depth_m: f64,
    pub setback_m: f64,
    pub grade_pad: bool,
    pub generate_frame: bool,
    pub frame_config: crate::core::gis::SiteFrameConfig,
}

/// Interactive pure-vector 2D orthographic Plan/Elevation/Section sheet command.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ToolOrtho2DCommand {
    pub mode: Option<String>,
    pub level_idx: Option<usize>,
    pub cut_offset_m: Option<f64>,
    pub show_dcr_colors: Option<bool>,
    pub show_member_tags: Option<bool>,
    pub show_auto_dimensions: Option<bool>,
    pub parcel_aligned: Option<bool>,
    pub fit_view: bool,
    pub sync_section_mark: bool,
    pub export_svg: bool,
    pub export_sheet_pack: bool,
}

/// Site-to-code 11-step structural audit, overrides & Auto-Size to PASS command.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ToolSiteAuditCommand {
    pub overrides: Option<crate::core::StructuralDesignOverrides>,
    pub auto_size_to_pass: bool,
    pub open_calc_trace: bool,
    pub export_sheet_s123: bool,
}

/// Site deliverable export command (`s123|binder|audit_csv|audit_json|earthwork_csv|earthwork_json|ortho_svg|ortho_pack_html|bcf_xml`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ToolDeliverableExportCommand {
    pub kind: String,
}

/// Multi-code Pareto value-engineering optimization command (`MinCost`, `MinCarbon`, `MaxSafetyMargin`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ToolParetoCodeCommand {
    pub design_code: Option<crate::core::DesignCodeStandard>,
    pub apply_objective: Option<crate::core::ParetoObjective>,
    pub open_calc_trace: bool,
}

/// Collaborative IFCX handover, signed bundle, 3-way merge & UUID-bound BCF 2.1 pin command.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ToolCollabBcfCommand {
    pub action: String,
    pub title: Option<String>,
    pub note: Option<String>,
    pub discipline: Option<String>,
    pub severity: Option<String>,
    pub pos_enu_m: Option<[f32; 3]>,
    pub pin_id: Option<u64>,
    pub resolution: Option<String>,
    pub label: Option<String>,
    pub handover_note: Option<String>,
}

/// Real Earth steepest-descent `D8` surface drainage & Rational Method runoff command.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ToolDrainageCommand {
    pub rainfall_mm_hr: Option<f64>,
    pub runoff_coeff_c: Option<f64>,
    pub show_overlay: Option<bool>,
    pub clear: bool,
}

/// Site borehole placement (`BH-1..BH-n`) & 3D Engineering ViewCube orientation command.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ToolBoreholeViewCubeCommand {
    pub borehole_action: Option<String>,
    pub east_m: Option<f64>,
    pub north_m: Option<f64>,
    pub allowable_bearing_kpa: Option<f64>,
    pub groundwater_depth_m: Option<f64>,
    pub preset: Option<String>,
    pub viewcube_preset: Option<String>,
}

/// Deterministic outcome returned by [`execute_headless_tool`] and fed back to Gemini via `functionResponse`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolExecutionOutcome {
    pub name: String,
    pub ok: bool,
    pub summary: String,
    pub result_json: Value,
    pub mutated_bim: bool,
    pub sync_fem_and_earth: bool,
    pub fit_camera: bool,
    pub section_box_update: Option<ToolSectionBoxCommand>,
    pub fly_target: Option<(f64, f64, f32)>,
    pub vg_command: Option<ToolVgCommand>,
    pub cad_layer_command: Option<ToolCadLayerCommand>,
    pub eigenflow_command: Option<ToolEigenFlowCommand>,
    pub research_command: Option<ToolResearchCommand>,
    pub force_diagram_command: Option<ToolForceDiagramCommand>,
    pub measurement_command: Option<ToolMeasurementCommand>,
    pub drift_slab_command: Option<ToolDriftSlabCommand>,
    pub loads_grids_command: Option<ToolLoadsGridsCommand>,
    pub camera_sun_command: Option<ToolCameraSunCommand>,
    pub real_earth_command: Option<ToolRealEarthCommand>,
    pub site_parcel_command: Option<ToolSiteParcelCommand>,
    pub ortho_2d_command: Option<ToolOrtho2DCommand>,
    pub site_audit_command: Option<ToolSiteAuditCommand>,
    pub deliverable_export_command: Option<ToolDeliverableExportCommand>,
    pub pareto_code_command: Option<ToolParetoCodeCommand>,
    pub collab_bcf_command: Option<ToolCollabBcfCommand>,
    pub drainage_command: Option<ToolDrainageCommand>,
    pub borehole_viewcube_command: Option<ToolBoreholeViewCubeCommand>,
}

impl ToolExecutionOutcome {
    fn err(name: &str, msg: impl Into<String>) -> Self {
        let message = msg.into();
        Self {
            name: name.to_string(),
            ok: false,
            summary: message.clone(),
            result_json: json!({ "ok": false, "error": message }),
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
}

const TOOL_NAMES: [&str; 46] = [
    "inspect_model",
    "run_structural_audit",
    "run_solar_ottv",
    "run_daylight_analysis",
    "run_mep_systems",
    "run_clash_detection",
    "run_urban_utilities",
    "evaluate_road_intersections",
    "promote_city_building_to_bim",
    "create_building",
    "design_detailed_building",
    "run_autonomous_engineering_pipeline",
    "draw_bim_element",
    "modify_bim_element",
    "transform_building",
    "batch_bim_commands",
    "run_what_if_branch",
    "resize_column",
    "resize_beam",
    "add_story",
    "auto_repair_model",
    "set_section_box",
    "fly_to_location",
    "set_visibility_graphics",
    "manage_cad_layers",
    "run_eigengate_n2_sensitivity",
    "run_eigenflow_cascade",
    "run_eigen_fusion_loop",
    "query_ifcx_graph",
    "manage_ifcx_stack",
    "manage_ifcx_variants",
    "run_parametric_sweep",
    "query_force_diagrams",
    "manage_3d_measurements",
    "query_story_drift_irregularity",
    "manage_loads_and_grids",
    "control_camera_and_sun",
    "control_real_earth",
    "manage_site_parcel_and_frame",
    "control_ortho_2d_view",
    "run_site_code_audit",
    "export_site_deliverables",
    "run_pareto_value_engineering",
    "manage_ifcx_collab_and_bcf",
    "run_site_drainage_analysis",
    "manage_site_boreholes_and_viewcube",
];

/// Returns all registered headless engineering tool names.
pub fn registered_tool_names() -> &'static [&'static str] {
    &TOOL_NAMES
}


/// Returns compact JSON schema declarations matching the requested tool names (for schema self-repair / progressive disclosure).
pub fn tool_schema_for_names(names: &[&str]) -> Value {
    let want: Vec<String> = names
        .iter()
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .collect();
    if want.is_empty() {
        return json!([]);
    }
    let decls = gemini_function_declarations();
    let matched: Vec<Value> = decls[0]["functionDeclarations"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter(|d| {
                    d.get("name")
                        .and_then(|v| v.as_str())
                        .is_some_and(|n| want.iter().any(|w| w == &n.to_ascii_lowercase()))
                })
                .cloned()
                .collect()
        })
        .unwrap_or_default();
    Value::Array(matched)
}


/// Executes a structured engineering tool call deterministically against the headless BIM & physics kernel.
pub fn execute_headless_tool(
    call: &GeminiToolCall,
    bim_bus: &mut BimCommandBus,
    site: &SiteEnvironmentalCoupling,
    site_lat_lon: (f64, f64),
    active_story_idx: usize,
    section_box_enabled: bool,
) -> ToolExecutionOutcome {
    execute_headless_tool_with_city(
        call,
        bim_bus,
        site,
        site_lat_lon,
        active_story_idx,
        section_box_enabled,
        None,
        None,
        0.0,
    )
}


mod dispatch;
mod helpers;
mod schema;

pub use dispatch::execute_headless_tool_with_city;
use helpers::*;
pub use schema::gemini_function_declarations;

#[cfg(test)]
mod tests;
