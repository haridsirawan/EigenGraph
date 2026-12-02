//! core/eigen_pipeline.rs — EigenThink Autonomous End-to-End Engineering Pipeline (Update 6/10 -> v0.9.2).
//!
//! Orchestrates a deterministic, 100% IFCX-first, wasm32-safe 4-stage pipeline from a single
//! natural-language brief and/or uploaded reference photo:
//! 1. **Earth & Site**: Resolve geodetic coordinates, synthesize DEM TIN terrain, derive live seismic/wind hazards.
//! 2. **LOD 400 BIM**: Synthesize seismic-coupled architectural & structural BIM (walls/openings/rooms/balconies/3D rebar).
//! 3. **Eigen-Fusion**: Execute EigenGraph -> EigenGate -> selective EigenFlow non-linear cascade & closed-loop retrofit.
//! 4. **Archival Dossier**: Emit verifiable pure-vector Sheet `S-119` (and optional Master Index `S-000`) with SHA-256 seals.

use serde::{Deserialize, Serialize};

use crate::core::bim::{BimCommandBus, BuildingPlanShape, DetailedBuildingReport, DetailedBuildingSpec};
use crate::core::eigen_fusion::{
    run_eigen_fusion_pipeline, EigenFusionConfig, EigenFusionReport,
};
use crate::core::gis::real_world_stream::{
    compute_real_world_site_hazard_profile, parse_raw_lat_lon, search_offline_city_catalog,
    synthesize_offline_real_world_bundle, RealWorldSiteBundle, RealWorldSiteHazardProfile,
};
use crate::core::gis::PlanetaryWorldState;
use crate::core::lifecycle_ops::{
    compute_site_environmental_coupling, SiteEnvironmentalCoupling,
};
use crate::core::vector_dossier::{
    build_eigen_fusion_proof_svg, build_master_dossier_index_svg, evaluate_master_dossier_entries,
    VectorDossierExport,
};
use crate::core::web_bridge::analyze_reference_image_metadata;

/// Execution status of one stage in the 4-stage EigenThink autonomous pipeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AutonomousStepStatus {
    Pending,
    Running,
    Completed,
    Warning,
    Skipped,
}

impl AutonomousStepStatus {
    /// Returns a concise uppercase status pill label for Dynamic Island HUD rendering.
    pub fn badge_label(self) -> &'static str {
        match self {
            Self::Pending => "PENDING",
            Self::Running => "RUNNING",
            Self::Completed => "DONE",
            Self::Warning => "WARN",
            Self::Skipped => "SKIP",
        }
    }
}

/// Telemetry record for a single stage inside [`AutonomousPipelineReport`].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutonomousPipelineStep {
    pub index: usize,
    pub pillar: String,
    pub title: String,
    pub status: AutonomousStepStatus,
    pub detail: String,
}

/// Input specification parsed from a user brief, photo hints, or Tool #30 JSON arguments.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutonomousPipelineRequest {
    pub prompt: String,
    pub location_query: Option<String>,
    pub target_lat: Option<f64>,
    pub target_lon: Option<f64>,
    pub project_name: Option<String>,
    pub typology: Option<String>,
    pub plan_shape: Option<String>,
    pub stories: Option<usize>,
    pub bays_x: Option<usize>,
    pub bays_y: Option<usize>,
    pub roof_slope_deg: Option<f64>,
    pub structural_system: Option<String>,
    pub auto_converge_fusion: bool,
    pub generate_dossier: bool,
    pub include_master_index_s000: bool,
    pub reference_image_name: Option<String>,
    pub reference_image_dims: Option<(u32, u32)>,
}

impl Default for AutonomousPipelineRequest {
    fn default() -> Self {
        Self {
            prompt: "Design a 3-story seismic building with full Eigen-Fusion and S-119 dossier"
                .to_string(),
            location_query: None,
            target_lat: None,
            target_lon: None,
            project_name: None,
            typology: None,
            plan_shape: None,
            stories: None,
            bays_x: None,
            bays_y: None,
            roof_slope_deg: None,
            structural_system: None,
            auto_converge_fusion: true,
            generate_dossier: true,
            include_master_index_s000: true,
            reference_image_name: None,
            reference_image_dims: None,
        }
    }
}

/// Complete report emitted by [`run_autonomous_engineering_pipeline`].
#[derive(Debug, Clone)]
pub struct AutonomousPipelineReport {
    pub request_summary: String,
    pub resolved_site_label: String,
    pub site_lat_lon: (f64, f64),
    pub site_coupling: SiteEnvironmentalCoupling,
    pub site_hazard: RealWorldSiteHazardProfile,
    pub real_world_bundle: RealWorldSiteBundle,
    pub building_report: DetailedBuildingReport,
    pub fusion_report: EigenFusionReport,
    pub s119_dossier: Option<VectorDossierExport>,
    pub s000_index: Option<VectorDossierExport>,
    pub steps: Vec<AutonomousPipelineStep>,
    pub summary: String,
}

const KNOWN_PIPELINE_CITIES: &[&str] = &[
    "jakarta",
    "bandung",
    "surabaya",
    "yogyakarta",
    "jogja",
    "bali",
    "denpasar",
    "medan",
    "makassar",
    "semarang",
    "palembang",
    "balikpapan",
    "ikn",
    "nusantara",
    "singapore",
    "tokyo",
    "san francisco",
    "los angeles",
    "london",
    "new york",
    "seattle",
    "sydney",
    "manila",
    "bangkok",
    "kuala lumpur",
    "taipei",
    "seoul",
    "osaka",
];

/// Returns `true` when an English or Indonesian user prompt asks for multi-stage end-to-end
/// building synthesis + Eigen-Fusion audit/retrofit + archival dossier generation.
pub fn is_autonomous_pipeline_intent(prompt: &str, has_reference_image: bool) -> bool {
    let lower = prompt.trim().to_ascii_lowercase();
    if lower.is_empty() {
        return false;
    }

    if lower.contains("/autopilot")
        || lower.contains("autopilot")
        || lower.contains("end-to-end")
        || lower.contains("end to end")
        || lower.contains("full pipeline")
        || lower.contains("autonomous pipeline")
    {
        return true;
    }

    let build_cues = [
        "desain",
        "buat",
        "bangun",
        "rancang",
        "design",
        "build",
        "generate",
        "reconstruct",
    ];
    let workflow_cues = [
        "lengkap",
        "laporan",
        "dossier",
        "tahan gempa",
        "seismic",
        "s-119",
        "s-000",
        "fusion",
        "otomatis",
        "complete",
        "compliant",
    ];

    let has_build = build_cues.iter().any(|c| lower.contains(c));
    let has_workflow = workflow_cues.iter().any(|c| lower.contains(c));
    if has_build && has_workflow {
        return true;
    }

    if has_reference_image {
        let photo_workflow = [
            "lengkap",
            "laporan",
            "dossier",
            "fusion",
            "tahan gempa",
            "seismic",
            "analisis",
            "audit",
        ];
        if photo_workflow.iter().any(|c| lower.contains(c)) {
            return true;
        }
    }

    false
}

fn extract_story_count_from_text(lower: &str) -> Option<usize> {
    let normalized = lower.replace('-', " ");
    let tokens: Vec<&str> = normalized
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| !t.is_empty())
        .collect();
    for pair in tokens.windows(2) {
        let unit = pair[1];
        if matches!(
            unit,
            "lantai" | "story" | "stories" | "storey" | "storeys" | "tingkat" | "floor" | "floors"
        ) {
            if let Ok(n) = pair[0].parse::<usize>() {
                if (1..=20).contains(&n) {
                    return Some(n.clamp(1, 12));
                }
            }
        }
    }
    None
}

fn detect_location_query(prompt: &str) -> Option<String> {
    let lower = prompt.to_ascii_lowercase();
    for city in KNOWN_PIPELINE_CITIES {
        if lower.contains(city) {
            let query = if *city == "jogja" {
                "yogyakarta"
            } else {
                *city
            };
            if !search_offline_city_catalog(query).is_empty() {
                return Some(query.to_string());
            }
        }
    }
    if lower.contains("ikn") || lower.contains("nusantara") {
        let hits = search_offline_city_catalog("balikpapan");
        if !hits.is_empty() {
            return Some("balikpapan".to_string());
        }
    }
    None
}

/// Parses an English or Indonesian engineering brief + optional attached photo dimensions
/// into a structured [`AutonomousPipelineRequest`].
pub fn parse_autonomous_brief(
    prompt: &str,
    fallback_lat_lon: (f64, f64),
    ref_img: Option<(&str, u32, u32)>,
) -> AutonomousPipelineRequest {
    let lower = prompt.trim().to_ascii_lowercase();
    let mut req = AutonomousPipelineRequest {
        prompt: prompt.trim().to_string(),
        ..Default::default()
    };

    if let Some((lat, lon)) = parse_raw_lat_lon(prompt) {
        req.target_lat = Some(lat);
        req.target_lon = Some(lon);
    } else if let Some(city_q) = detect_location_query(prompt) {
        req.location_query = Some(city_q);
    } else {
        req.target_lat = Some(fallback_lat_lon.0);
        req.target_lon = Some(fallback_lat_lon.1);
    }

    req.stories = extract_story_count_from_text(&lower);

    req.typology = if lower.contains("ruko")
        || lower.contains("shophouse")
        || lower.contains("commercial")
        || lower.contains("komersial")
        || lower.contains("mall")
        || lower.contains("retail")
    {
        Some("commercial".to_string())
    } else if lower.contains("kantor") || lower.contains("office") {
        Some("office".to_string())
    } else if lower.contains("villa") || lower.contains("vila") {
        Some("villa".to_string())
    } else if lower.contains("gudang") || lower.contains("warehouse") || lower.contains("factory") {
        Some("warehouse".to_string())
    } else if lower.contains("tower") || lower.contains("menara") || lower.contains("apartemen") {
        Some("tower".to_string())
    } else if lower.contains("rumah") || lower.contains("house") || lower.contains("residential") {
        Some("residential".to_string())
    } else {
        None
    };

    req.plan_shape = if lower.contains("l-shape")
        || lower.contains("l_shape")
        || lower.contains("bentuk l")
    {
        Some("l_shape".to_string())
    } else if lower.contains("u-shape")
        || lower.contains("u_shape")
        || lower.contains("bentuk u")
    {
        Some("u_shape".to_string())
    } else if lower.contains("podium") || lower.contains("setback") {
        Some("podium_setback".to_string())
    } else {
        None
    };

    if lower.contains("baja") || lower.contains("steel") || lower.contains("wf") {
        req.structural_system = Some("steel".to_string());
    } else if lower.contains("beton") || lower.contains("concrete") || lower.contains("rc") {
        req.structural_system = Some("rc".to_string());
    }

    if let Some((img_name, w, h)) = ref_img {
        req.reference_image_name = Some(img_name.to_string());
        req.reference_image_dims = Some((w, h));
        let hints = analyze_reference_image_metadata(&format!("{img_name} {lower}"), w, h, None);
        if req.typology.is_none() {
            req.typology = Some(hints.suggested_typology);
        }
        if req.plan_shape.is_none() {
            req.plan_shape = Some(hints.suggested_plan_shape);
        }
        if req.stories.is_none() {
            req.stories = Some(hints.suggested_stories);
        }
        if req.bays_x.is_none() {
            req.bays_x = Some(hints.suggested_bays_x);
        }
        if req.bays_y.is_none() {
            req.bays_y = Some(hints.suggested_bays_y);
        }
        if req.roof_slope_deg.is_none() {
            req.roof_slope_deg = Some(hints.suggested_roof_slope_deg);
        }
        if req.structural_system.is_none() {
            req.structural_system = Some(hints.suggested_structural_system);
        }
    }

    req
}

fn resolve_site_coordinates(req: &AutonomousPipelineRequest) -> ((f64, f64), String) {
    if let (Some(lat), Some(lon)) = (req.target_lat, req.target_lon) {
        let clamped = (lat.clamp(-85.0, 85.0), lon.clamp(-180.0, 180.0));
        let label = req
            .location_query
            .as_deref()
            .and_then(|q| search_offline_city_catalog(q).into_iter().next())
            .map(|h| h.display_name)
            .unwrap_or_else(|| format!("Site ({:.4}°, {:.4}°)", clamped.0, clamped.1));
        return (clamped, label);
    }

    if let Some(q) = req.location_query.as_deref() {
        if let Some(lat_lon) = parse_raw_lat_lon(q) {
            return (
                lat_lon,
                format!("Site ({:.4}°, {:.4}°)", lat_lon.0, lat_lon.1),
            );
        }
        if let Some(hit) = search_offline_city_catalog(q).into_iter().next() {
            return ((hit.lat, hit.lon), hit.display_name);
        }
    }

    if let Some(lat_lon) = parse_raw_lat_lon(&req.prompt) {
        return (
            lat_lon,
            format!("Site ({:.4}°, {:.4}°)", lat_lon.0, lat_lon.1),
        );
    }

    if let Some(city_q) = detect_location_query(&req.prompt) {
        if let Some(hit) = search_offline_city_catalog(&city_q).into_iter().next() {
            return ((hit.lat, hit.lon), hit.display_name);
        }
    }

    ((-6.2088, 106.8456), "Jakarta, Indonesia".to_string())
}

/// Executes the 4-stage EigenThink Autonomous Pipeline on a live [`BimCommandBus`]:
/// `Earth & Site -> LOD 400 BIM -> Eigen-Fusion -> Archival Dossier (S-119 & optional S-000)`.
pub fn run_autonomous_engineering_pipeline(
    bim_bus: &mut BimCommandBus,
    earth_world: &PlanetaryWorldState,
    req: &AutonomousPipelineRequest,
) -> Result<AutonomousPipelineReport, String> {
    // Stage 1: Real-World Earth DEM & Seismic/Wind Hazard Coupling
    let ((lat, lon), resolved_site_label) = resolve_site_coordinates(req);
    let real_world_bundle =
        synthesize_offline_real_world_bundle(lat, lon, &resolved_site_label, 220.0, 9);
    let site_coupling = compute_site_environmental_coupling(lat, lon, earth_world);
    let site_hazard = compute_real_world_site_hazard_profile(
        lat,
        lon,
        &real_world_bundle.tin,
    );

    let step1 = AutonomousPipelineStep {
        index: 1,
        pillar: "EigenGraph Earth".to_string(),
        title: "Earth & Site".to_string(),
        status: AutonomousStepStatus::Completed,
        detail: format!(
            "{} | DEM {:.1}m | Ss={:.2}g | Wind {:.0}m/s | Class {}",
            resolved_site_label,
            site_coupling.elevation_m,
            site_hazard.seismic_ss_g,
            site_hazard.design_wind_ms,
            site_hazard.recommended_site_class
        ),
    };

    // Stage 2: LOD 400 Architectural & Structural BIM Synthesis
    let typology = req.typology.as_deref().unwrap_or("commercial");
    let shape = req
        .plan_shape
        .as_deref()
        .map(BuildingPlanShape::from_str_lossy)
        .unwrap_or(BuildingPlanShape::Rectangular);
    let mut spec = DetailedBuildingSpec::for_typology_and_shape(typology, shape);

    if let Some(st) = req.stories {
        spec.base.stories = st.clamp(1, 12);
        spec.base.column_mm = (300.0 + (spec.base.stories as f64) * 45.0).clamp(300.0, 900.0);
    }
    if let Some(bx) = req.bays_x {
        spec.base.bays_x = bx.clamp(1, 8);
    }
    if let Some(by) = req.bays_y {
        spec.base.bays_y = by.clamp(1, 8);
    }
    if let Some(rs) = req.roof_slope_deg {
        spec.base.roof_slope_deg = rs.clamp(0.0, 35.0);
    }
    if let Some(sys) = req.structural_system.as_deref() {
        let low = sys.trim().to_ascii_lowercase();
        if low == "steel" || low == "rc" {
            spec.base.structural_system = low;
        }
    }
    if site_coupling.seismic_pga_ss_g >= 0.80 {
        spec.base.column_mm = (spec.base.column_mm + 50.0).clamp(350.0, 950.0);
    }

    spec.include_interior_rooms = true;
    spec.include_balcony_canopy = true;
    spec.include_rebar_3d = true;
    spec.include_dimensions = true;
    spec.include_core_stairwell = spec.base.stories >= 2;

    if let Some(pname) = req
        .project_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        spec.base.project_name = pname.to_string();
    } else if let Some(ref img) = req.reference_image_name {
        spec.base.project_name = format!("Autopilot Ref: {img}");
    } else {
        spec.base.project_name = format!(
            "{} {} ({})",
            resolved_site_label.split(',').next().unwrap_or("EigenGraph"),
            typology.to_ascii_uppercase(),
            if spec.base.stories == 1 {
                "1F".to_string()
            } else {
                format!("{}F", spec.base.stories)
            }
        );
    }

    let building_report = bim_bus.create_detailed_building(&spec)?;
    let step2 = AutonomousPipelineStep {
        index: 2,
        pillar: "IFCX LOD 400".to_string(),
        title: "LOD 400 BIM".to_string(),
        status: AutonomousStepStatus::Completed,
        detail: format!(
            "{}F {} | Cols {} Beams {} Rooms {} Rebar {:.0}kg",
            building_report.levels,
            building_report.plan_shape,
            building_report.columns,
            building_report.beams,
            building_report.rooms_count,
            building_report.rebar_weight_kg
        ),
    };

    // Stage 3: 4-Pillar Eigen-Fusion Gatekeeper, Cascade & Auto-Converge
    let fusion_cfg = EigenFusionConfig {
        auto_retrofit: req.auto_converge_fusion,
        capture_ifcx_delta: true,
        max_iterations: 2,
        ..Default::default()
    };
    let fusion_report =
        run_eigen_fusion_pipeline(bim_bus, &site_coupling, (lat, lon), &fusion_cfg)?;
    let step3 = AutonomousPipelineStep {
        index: 3,
        pillar: "EigenGate x EigenFlow".to_string(),
        title: "Eigen-Fusion".to_string(),
        status: if fusion_report.converged {
            AutonomousStepStatus::Completed
        } else {
            AutonomousStepStatus::Warning
        },
        detail: format!(
            "Gate {} -> {} | Retrofits {} | Save {:.0}%",
            fusion_report.initial_gate_decision.short_code(),
            fusion_report.final_gate_decision.short_code(),
            fusion_report.total_retrofit_steps,
            fusion_report.compute_savings_pct
        ),
    };

    // Stage 4: Archival Pure-Vector Dossier (`S-119` & optional `S-000` Master Index)
    let (s119_dossier, s000_index, step4) = if req.generate_dossier {
        let seal_ref = fusion_report.final_ifcx_sha256_prefix.clone();
        let s119 =
            build_eigen_fusion_proof_svg(&bim_bus.project.project_name, &fusion_report, Some(&seal_ref));
        let s000 = if req.include_master_index_s000 {
            let entries = evaluate_master_dossier_entries(
                &bim_bus.project,
                Some(&site_coupling),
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
            Some(build_master_dossier_index_svg(
                &bim_bus.project.project_name,
                &entries,
                Some(&seal_ref),
            ))
        } else {
            None
        };
        let detail = if let Some(ref master) = s000 {
            format!(
                "S-119 + S-000 (20 sheets) | SHA {} / {}",
                &s119.sha256_seal[..8.min(s119.sha256_seal.len())],
                &master.sha256_seal[..8.min(master.sha256_seal.len())]
            )
        } else {
            format!(
                "Sheet S-119 Pure-Vector SVG | SHA {}",
                &s119.sha256_seal[..12.min(s119.sha256_seal.len())]
            )
        };
        (
            Some(s119),
            s000,
            AutonomousPipelineStep {
                index: 4,
                pillar: "Vector Dossier".to_string(),
                title: "Dossier S-119/S-000".to_string(),
                status: AutonomousStepStatus::Completed,
                detail,
            },
        )
    } else {
        (
            None,
            None,
            AutonomousPipelineStep {
                index: 4,
                pillar: "Vector Dossier".to_string(),
                title: "Dossier S-119/S-000".to_string(),
                status: AutonomousStepStatus::Skipped,
                detail: "Skipped per request".to_string(),
            },
        )
    };

    let request_summary = format!(
        "{} ({}, {}F, {:.4}°, {:.4}°)",
        resolved_site_label, typology, building_report.levels, lat, lon
    );
    let summary = format!(
        "Autonomous 4-stage pipeline completed for {} at {}: {} ({} columns, {} rooms), Eigen-Fusion {} -> {} (savings {:.0}%, {} retrofits){}.",
        bim_bus.project.project_name,
        resolved_site_label,
        building_report.plan_shape,
        building_report.columns,
        building_report.rooms_count,
        fusion_report.initial_gate_decision.short_code(),
        fusion_report.final_gate_decision.short_code(),
        fusion_report.compute_savings_pct,
        fusion_report.total_retrofit_steps,
        if let Some(ref s119) = s119_dossier {
            format!(
                ", Sheet S-119 SHA-256 {}",
                &s119.sha256_seal[..12.min(s119.sha256_seal.len())]
            )
        } else {
            String::new()
        }
    );

    Ok(AutonomousPipelineReport {
        request_summary,
        resolved_site_label,
        site_lat_lon: (lat, lon),
        site_coupling,
        site_hazard,
        real_world_bundle,
        building_report,
        fusion_report,
        s119_dossier,
        s000_index,
        steps: vec![step1, step2, step3, step4],
        summary,
    })
}
