//! Unit tests for pure-vector SVG dossiers (`S-000`, `S-100`–`S-122`) and Unified Binder.

use super::*;
use crate::core::geotech::SubsurfaceSsiConfig;
use crate::core::ifcx::{IfcxDocument, IfcxStage};

#[test]
fn test_phase72_pure_vector_engineering_dossier_svg_and_sha256_seal() {
    let mut proj = BimProject::sample_bimcraft_building();
    proj.project_name = "Tower <A & B>".to_string();
    let site = SiteEnvironmentalCoupling::default();
    let ssi_cfg = SubsurfaceSsiConfig {
        ssi_coupling_enabled: true,
        xray_subsurface_visible: true,
        borehole_preset: BoreholePreset::CoastalLiquefiableSand,
        groundwater_depth_m: 1.5,
        liquefaction_trigger_active: true,
        ..Default::default()
    };
    let ssi_rep = crate::core::geotech::evaluate_coupled_subsurface_ssi_for_bim(
        &proj,
        &site,
        &ssi_cfg,
    )
    .expect("SSI report");
    let base = IfcxDocument::from_bim_project(&proj, None, 0.0, None, None, None);
    let layered = IfcxDocument::build_layered_snapshot_for_workspace(
        &proj,
        None,
        0.0,
        None,
        None,
        None,
        Some(&ssi_rep),
        None,
    );
    let diff = IfcxStage::compute_visual_diff(&base, "Base", &layered, "SSI");

    let members = vec![StructuralMember {
        id: 1,
        name: "Col-C1 <Crit>".to_string(),
        section: "RC 400x400".to_string(),
        force_kn: -420.0,
        capacity_kn: 800.0,
        utilization: 0.72,
        moment_my_knm: 45.0,
        moment_mz_knm: 32.0,
        is_critical: false,
        is_active: true,
        eigengate_score: 0.84,
        svd_sensitivity: 0.1,
        eigengate: 0.84,
        dcr_interaction: 0.78,
        shear_vy_kn: 55.0,
        svd_margin: 0.42,
        ci: 0.16,
        rr: 0.88,
    }];

    let replay_rep = crate::core::ground_motion_replay::run_ground_motion_replay_for_bim(
        &proj,
        &site,
        Some(&ssi_rep),
        &crate::core::ground_motion_replay::GroundMotionReplayConfig::default(),
        "DossierTest",
        None,
    )
    .expect("Replay report");

    let mc_rep = crate::core::gpu_fragility_mc::run_fema_p58_monte_carlo_cpu(
        &proj,
        Some(&replay_rep),
        None,
        Some(&ssi_rep),
        &crate::core::gpu_fragility_mc::MonteCarloFragilityConfig {
            sample_count: 512,
            ..Default::default()
        },
    );
    let mut collab = crate::core::ifcx_collab::IfcxCollabState::default();
    collab.create_checkpoint(
        "Approved Basis",
        crate::core::ifcx_collab::CollabDiscipline::Structural,
        layered.clone(),
        crate::core::ifcx_collab::IfcxCheckpointKpi::default(),
    );
    let _ = collab.approve_active_checkpoint("Lead Reviewer");
    let export = build_pure_vector_engineering_dossier_svg(&VectorDossierInput {
        project: &proj,
        members: &members,
        site: &site,
        lat_lon: (-6.2088, 106.8456),
        retrofit_report: None,
        crc_report: None,
        ssi_report: Some(&ssi_rep),
        hazard_report: None,
        diff_report: Some(&diff),
        portfolio_report: None,
        replay_report: Some(&replay_rep),
        shm_report: None,
        evacuation_report: None,
        watchdog_state: None,
        monte_carlo_report: Some(&mc_rep),
        collab_state: Some(&collab),
        sheet_code: "S-101",
        revision: "REV 01",
    });

    assert_eq!(export.panel_count, 6);
    assert!(export.svg_content.starts_with("<svg"));
    assert!(export.svg_content.contains(r#"viewBox="0 0 1600 1131""#));
    assert!(export.svg_content.trim_end().ends_with("</svg>"));
    assert!(!export.svg_content.contains("<image"));
    assert!(!export.svg_content.contains("data:image"));
    assert!(export.svg_content.contains("GOVERNANCE CHECKPOINT: CP-001 [APPROVED]"));
    assert!(export.svg_content.contains("NL-THA Ground-Motion &amp; Hinges"));
    assert!(export.svg_content.contains("MC PML90"));
    assert!(export.svg_content.contains("Tower &lt;A &amp; B&gt;"));
    assert!(export.svg_content.contains("Col-C1 &lt;Crit&gt;"));
    assert!(export.svg_content.contains("Vs30="));
    assert!(export.svg_content.contains("MULTI-LAYER IFCX VISUAL DIFF MANIFEST"));
    assert_eq!(export.sha256_seal.len(), 64);
    assert!(export.sha256_seal.chars().all(|c| c.is_ascii_hexdigit()));
    assert!(export.svg_content.contains(&export.sha256_seal));

    let shm_rep = crate::core::shm_twin::evaluate_shm_digital_twin_for_bim(
        &proj,
        &site,
        None,
        Some(&ssi_rep),
        Some(&replay_rep),
        None,
        &crate::core::shm_twin::ShmDigitalTwinConfig::default(),
        (-6.2088, 106.8456),
    )
    .expect("SHM report");
    let shm_export = build_pure_vector_engineering_dossier_svg(&VectorDossierInput {
        project: &proj,
        members: &members,
        site: &site,
        lat_lon: (-6.2088, 106.8456),
        retrofit_report: None,
        crc_report: None,
        ssi_report: Some(&ssi_rep),
        hazard_report: None,
        diff_report: Some(&diff),
        portfolio_report: None,
        replay_report: Some(&replay_rep),
        shm_report: Some(&shm_rep),
        evacuation_report: None,
        watchdog_state: None,
        monte_carlo_report: None,
        collab_state: None,
        sheet_code: "S-102",
        revision: "REV 02",
    });
    assert!(shm_export.svg_content.contains("Live SHM Digital Twin &amp; ATC-20 Placard"));
    assert!(shm_export.svg_content.contains("SHM "));

    let evac_rep = crate::core::evacuation_routing::evaluate_evacuation_and_lifelines(
        &proj,
        &crate::core::gis::IfcxCityScene::default(),
        Some(&shm_rep),
        None,
        None,
        Some(&ssi_rep),
        None,
        None,
        &crate::core::evacuation_routing::EvacuationRoutingConfig::default(),
        (-6.2088, 106.8456),
    )
    .expect("Evacuation report");
    let mut wd = crate::core::shm_watchdog::ShmWatchdogState::default();
    wd.start_simulator(crate::core::shm_watchdog::WatchdogSimMode::AftershockPulse);
    for _ in 0..85 {
        let _ = wd.step_live_tick(0.05, 2.25, 2);
    }
    let evac_export = build_pure_vector_engineering_dossier_svg(&VectorDossierInput {
        project: &proj,
        members: &members,
        site: &site,
        lat_lon: (-6.2088, 106.8456),
        retrofit_report: None,
        crc_report: None,
        ssi_report: Some(&ssi_rep),
        hazard_report: None,
        diff_report: Some(&diff),
        portfolio_report: None,
        replay_report: Some(&replay_rep),
        shm_report: None,
        evacuation_report: Some(&evac_rep),
        watchdog_state: Some(&wd),
        monte_carlo_report: None,
        collab_state: None,
        sheet_code: "S-103",
        revision: "REV 03",
    });
    assert!(evac_export.svg_content.contains("Post-Disaster Evacuation &amp; Lifelines"));
    assert!(evac_export.svg_content.contains("Evac Conn "));
    assert!(evac_export.svg_content.contains("WD "));

    let ts = crate::core::trade_study::run_parametric_trade_study(
        &proj,
        &members,
        &site,
        Some(&ssi_rep),
        Some(&mc_rep),
        &crate::core::trade_study::TradeStudyConfig::default(),
    );
    let permit = crate::core::trade_study::evaluate_permit_compliance_matrix(
        &proj,
        &members,
        &site,
        Some(&ssi_rep),
        None,
        Some(&shm_rep),
        Some(&evac_rep),
        Some(&mc_rep),
        Some(&collab),
    );
    let annex = build_permit_compliance_annex_svg(
        &proj,
        &permit,
        Some(&ts),
        Some(&collab),
        "S-102",
        "REV 01",
    );
    assert!(annex.svg_content.starts_with("<svg"));
    assert!(annex.svg_content.contains(r#"viewBox="0 0 1600 1131""#));
    assert!(!annex.svg_content.contains("<image"));
    assert!(annex.svg_content.contains("PERMIT COMPLIANCE"));
    assert!(annex.svg_content.contains("TRADE-STUDY"));
    assert_eq!(annex.sha256_seal.len(), 64);

    let mut field_proj = BimProject::sample_bimcraft_building();
    field_proj.reinforce_all_concrete(&crate::core::bim::RebarPreset::default());
    let ledger = crate::core::lifecycle_ops::FieldQualityControlLedger::default();
    let fab = crate::core::field_fabrication::evaluate_field_fabrication(
        &field_proj,
        &ledger,
        &crate::core::field_fabrication::FieldFabricationConfig::default(),
    );
    let shop = build_fabrication_bbs_shop_svg(
        &field_proj,
        &fab,
        Some(&collab),
        "S-103",
        "REV 01",
    );
    assert!(shop.svg_content.starts_with("<svg"));
    assert!(shop.svg_content.contains(r#"viewBox="0 0 1600 1131""#));
    assert!(shop.svg_content.contains("SHEET S-103"));
    assert!(shop.svg_content.contains("EigenGate + EigenFlow"));
    assert!(!shop.svg_content.contains("<image"));
    assert!(!shop.svg_content.contains("ARI"));
    assert_eq!(shop.sha256_seal.len(), 64);

    let ef_rep = crate::core::eigenflow::evaluate_eigenflow_studio(
        &field_proj,
        None,
        &crate::core::eigenflow::EigenFlowConfig::default(),
    );
    let s104 = build_eigenflow_nonlinear_annex_svg(
        &field_proj.project_name,
        &ef_rep,
        "S-104",
        Some("abc123def456"),
    );
    assert!(s104.svg_content.starts_with("<svg"));
    assert!(s104.svg_content.contains(r#"viewBox="0 0 1600 1131""#));
    assert!(s104.svg_content.contains("SHEET S-104"));
    assert!(s104.svg_content.contains("<polyline"));
    assert!(!s104.svg_content.contains("<image"));
    assert!(!s104.svg_content.contains("ARI"));
    assert_eq!(s104.sha256_seal.len(), 64);

    let ext_rep = crate::core::extreme_events::evaluate_extreme_events(
        &field_proj,
        None,
        &crate::core::extreme_events::ExtremeEventsConfig::default(),
    );
    let s105 = build_extreme_events_annex_svg(
        &field_proj.project_name,
        &ext_rep,
        "S-105",
        Some("ext84seal"),
    );
    assert!(s105.svg_content.starts_with("<svg"));
    assert!(s105.svg_content.contains(r#"viewBox="0 0 1600 1131""#));
    assert!(s105.svg_content.contains("SHEET S-105"));
    assert!(s105.svg_content.contains("<polyline"));
    assert!(!s105.svg_content.contains("<image"));
    assert!(!s105.svg_content.contains("ARI"));
    assert_eq!(s105.sha256_seal.len(), 64);

    let iso_rep = crate::core::base_isolation_studio::evaluate_isolation_studio(
        &field_proj,
        None,
        &crate::core::base_isolation_studio::IsolationStudioConfig::default(),
    );
    let s106 = build_seismic_isolation_annex_svg(
        &field_proj.project_name,
        &iso_rep,
        "S-106",
        Some("iso841seal"),
    );
    assert!(s106.svg_content.starts_with("<svg"));
    assert!(s106.svg_content.contains(r#"viewBox="0 0 1600 1131""#));
    assert!(s106.svg_content.contains("SHEET S-106"));
    assert!(s106.svg_content.contains("<polyline"));
    assert!(!s106.svg_content.contains("<image"));
    assert!(!s106.svg_content.contains("ARI"));
    assert_eq!(s106.sha256_seal.len(), 64);

    let wind_rep = crate::core::wind_studio::evaluate_wind_studio(
        &field_proj,
        None,
        &crate::core::wind_studio::WindStudioConfig::default(),
    );
    let s107 = build_wind_aero_annex_svg(
        &field_proj.project_name,
        &wind_rep,
        "S-107",
        Some("wind842seal"),
    );
    assert!(s107.svg_content.starts_with("<svg"));
    assert!(s107.svg_content.contains(r#"viewBox="0 0 1600 1131""#));
    assert!(s107.svg_content.contains("SHEET S-107"));
    assert!(s107.svg_content.contains("<polyline"));
    assert!(!s107.svg_content.contains("<image"));
    assert!(!s107.svg_content.contains("ARI"));
    assert_eq!(s107.sha256_seal.len(), 64);

    let sw_rep = crate::core::shear_wall_studio::evaluate_shear_wall_studio(
        &field_proj,
        None,
        &crate::core::shear_wall_studio::ShearWallStudioConfig::default(),
    );
    let s108 = build_shear_wall_annex_svg(
        &field_proj.project_name,
        &sw_rep,
        "S-108",
        Some("sw843seal"),
    );
    assert!(s108.svg_content.starts_with("<svg"));
    assert!(s108.svg_content.contains(r#"viewBox="0 0 1600 1131""#));
    assert!(s108.svg_content.contains("SHEET S-108"));
    assert!(s108.svg_content.contains("<polyline"));
    assert!(!s108.svg_content.contains("<image"));
    assert!(!s108.svg_content.contains("ARI"));
    assert_eq!(s108.sha256_seal.len(), 64);

    let conn_rep = crate::core::connection_studio::evaluate_connection_studio(
        &field_proj,
        None,
        &crate::core::connection_studio::ConnectionStudioConfig::default(),
    );
    let s109 = build_steel_connection_annex_svg(
        &field_proj.project_name,
        &conn_rep,
        "S-109",
        Some("conn844seal"),
    );
    assert!(s109.svg_content.starts_with("<svg"));
    assert!(s109.svg_content.contains(r#"viewBox="0 0 1600 1131""#));
    assert!(s109.svg_content.contains("SHEET S-109"));
    assert!(s109.svg_content.contains("<circle"));
    assert!(!s109.svg_content.contains("<image"));
    assert!(!s109.svg_content.contains("ARI"));
    assert_eq!(s109.sha256_seal.len(), 64);

    let pt_rep = crate::core::prestress_studio::evaluate_prestress_studio(
        &field_proj,
        None,
        &crate::core::prestress_studio::PrestressStudioConfig::default(),
    );
    let s110 = build_prestress_tendon_annex_svg(
        &field_proj.project_name,
        &pt_rep,
        "S-110",
        Some("pt845seal"),
    );
    assert!(s110.svg_content.starts_with("<svg"));
    assert!(s110.svg_content.contains(r#"viewBox="0 0 1600 1131""#));
    assert!(s110.svg_content.contains("SHEET S-110"));
    assert!(s110.svg_content.contains("<polyline"));
    assert!(!s110.svg_content.contains("<image"));
    assert!(!s110.svg_content.contains("ARI"));
    assert_eq!(s110.sha256_seal.len(), 64);

    let comp_rep = crate::core::composite_studio::evaluate_composite_studio(
        &field_proj,
        None,
        &crate::core::composite_studio::CompositeStudioConfig::default(),
    );
    let s111 = build_composite_deck_annex_svg(
        &field_proj.project_name,
        &comp_rep,
        "S-111",
        Some("comp846seal"),
    );
    assert!(s111.svg_content.starts_with("<svg"));
    assert!(s111.svg_content.contains(r#"viewBox="0 0 1600 1131""#));
    assert!(s111.svg_content.contains("SHEET S-111"));
    assert!(s111.svg_content.contains("<circle"));
    assert!(!s111.svg_content.contains("<image"));
    assert!(!s111.svg_content.contains("ARI"));
    assert_eq!(s111.sha256_seal.len(), 64);

    let rel_rep = crate::core::reliability_studio::evaluate_reliability_studio(
        &field_proj,
        None,
        &crate::core::reliability_studio::ReliabilityStudioConfig::default(),
    );
    let s112 = build_reliability_form_annex_svg(
        &field_proj.project_name,
        &rel_rep,
        "S-112",
        Some("rel847seal"),
    );
    assert!(s112.svg_content.starts_with("<svg"));
    assert!(s112.svg_content.contains(r#"viewBox="0 0 1600 1131""#));
    assert!(s112.svg_content.contains("SHEET S-112"));
    assert!(s112.svg_content.contains("FORM/SORM"));
    assert!(s112.svg_content.contains("<polyline"));
    assert!(!s112.svg_content.contains("<image"));
    assert!(!s112.svg_content.contains("ARI"));
    assert_eq!(s112.sha256_seal.len(), 64);

    let fnd_rep = crate::core::foundation_studio::evaluate_foundation_studio(
        &field_proj,
        None,
        &crate::core::foundation_studio::FoundationStudioConfig::default(),
    );
    let s113 = build_deep_foundation_annex_svg(
        &field_proj.project_name,
        &fnd_rep,
        "S-113",
        Some("fnd848seal"),
    );
    assert!(s113.svg_content.starts_with("<svg"));
    assert!(s113.svg_content.contains(r#"viewBox="0 0 1600 1131""#));
    assert!(s113.svg_content.contains("SHEET S-113"));
    assert!(s113.svg_content.contains("<circle"));
    assert!(!s113.svg_content.contains("<image"));
    assert!(!s113.svg_content.contains("ARI"));
    assert_eq!(s113.sha256_seal.len(), 64);

    let lca_rep = crate::core::construction_lca_studio::evaluate_construction_lca_studio(
        &field_proj,
        None,
        &crate::core::construction_lca_studio::ConstructionLcaConfig::default(),
    );
    let s114 = build_construction_lca_annex_svg(
        &field_proj.project_name,
        &lca_rep,
        "S-114",
        Some("lca849seal"),
    );
    assert!(s114.svg_content.starts_with("<svg"));
    assert!(s114.svg_content.contains(r#"viewBox="0 0 1600 1131""#));
    assert!(s114.svg_content.contains("SHEET S-114"));
    assert!(s114.svg_content.contains("<polyline"));
    assert!(!s114.svg_content.contains("<image"));
    assert!(!s114.svg_content.contains("ARI"));
    assert_eq!(s114.sha256_seal.len(), 64);

    let master_entries = evaluate_master_dossier_entries(
        &field_proj,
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
    assert_eq!(master_entries.len(), 24);
    let s000 = build_master_dossier_index_svg(
        &field_proj.project_name,
        &master_entries,
        Some("v088masterseal"),
    );
    assert!(s000.svg_content.starts_with("<svg"));
    assert!(s000.svg_content.contains(r#"viewBox="0 0 1600 1131""#));
    assert!(s000.svg_content.contains("SHEET S-000"));
    assert!(s000.svg_content.contains("S-100"));
    assert!(s000.svg_content.contains("S-114"));
    assert!(s000.svg_content.contains("S-115"));
    assert!(s000.svg_content.contains("S-116"));
    assert!(s000.svg_content.contains("S-117"));
    assert!(s000.svg_content.contains("S-118"));
    assert!(s000.svg_content.contains("S-119"));
    assert!(s000.svg_content.contains("S-120"));
    assert!(s000.svg_content.contains("S-121"));
    assert!(s000.svg_content.contains("S-122"));
    assert!(s000.svg_content.contains("S-123"));
    assert!(!s000.svg_content.contains("<image"));
    assert!(!s000.svg_content.contains("ARI"));
    assert_eq!(s000.sha256_seal.len(), 64);

    let site_demo = SiteEnvironmentalCoupling::default();
    let (pipeline_rep, _) = crate::core::design_agent::execute_chained_design_pipeline(
        "Design 8-story mixed-use tower on 48x36m lot bay 7.2m",
        &field_proj,
        &site_demo,
        &crate::core::zoning_agent::SiteZoningConfig::default(),
        &crate::core::program_agent::SpatialProgramConfig::default(),
        &crate::core::massing_agent::MassingStudyConfig::default(),
    );
    let s115 = build_feasibility_brief_annex_svg(
        &field_proj.project_name,
        &pipeline_rep.zoning_report,
        &pipeline_rep.program_report,
        &pipeline_rep.massing_report,
        Some(&pipeline_rep),
        "S-115",
        Some("brief910seal"),
    );
    assert!(s115.svg_content.starts_with("<svg"));
    assert!(s115.svg_content.contains(r#"viewBox="0 0 1600 1131""#));
    assert!(s115.svg_content.contains("SHEET S-115"));
    assert!(!s115.svg_content.contains("<image"));
    assert_eq!(s115.sha256_seal.len(), 64);
}

#[test]
fn test_v0879_pure_vector_sheets_s116_s117_s118_and_sha256_seals() {
    let proj = crate::core::bim::BimProject::sample_bimcraft_building();
    let site = crate::core::lifecycle_ops::SiteEnvironmentalCoupling::default();

    let mep = crate::core::mep_engine::evaluate_mep_systems(
        &proj,
        Some(&site),
        None,
        &crate::core::mep_engine::MepSystemsConfig::default(),
    );
    let s116 =
        build_mep_systems_annex_svg(&proj.project_name, &mep, "S-116", Some("v088mepseal"));
    assert!(s116.svg_content.starts_with("<svg"));
    assert!(s116.svg_content.contains(r#"viewBox="0 0 1600 1131""#));
    assert!(s116.svg_content.contains("SHEET S-116"));
    assert!(!s116.svg_content.contains("<image"));
    assert_eq!(s116.sha256_seal.len(), 64);

    let clash = crate::core::clash_engine::evaluate_spatial_clashes(
        &proj,
        &mep,
        &crate::core::clash_engine::SpatialClashConfig::default(),
    );
    let s117 =
        build_clash_bcf_annex_svg(&proj.project_name, &clash, "S-117", Some("v088clash"));
    assert!(s117.svg_content.starts_with("<svg"));
    assert!(s117.svg_content.contains(r#"viewBox="0 0 1600 1131""#));
    assert!(s117.svg_content.contains("SHEET S-117"));
    assert!(!s117.svg_content.contains("<image"));
    assert_eq!(s117.sha256_seal.len(), 64);

    let mut city = crate::core::gis::IfcxCityScene::default();
    city.add_road([-60.0, 0.0], [60.0, 0.0], crate::core::gis::IfcxRoadKind::Arterial, false);
    city.add_road([0.0, -50.0], [0.0, 50.0], crate::core::gis::IfcxRoadKind::Collector, false);
    let z = city
        .add_zone([24.0, 22.0], 26.0, 22.0, 0.0, crate::core::gis::IfcxZoneKind::Commercial)
        .clone();
    let (_, promo_sum) =
        crate::core::gis::promote_city_building_to_bim(&z, (-6.2088, 106.8456))
            .expect("promo");
    let utilities = crate::core::gis::evaluate_urban_utilities(
        &city,
        &proj,
        None,
        0.0,
        Some(&site),
        &crate::core::gis::UrbanUtilitiesConfig::default(),
    );
    let inter = crate::core::gis::detect_and_evaluate_road_intersections(
        &city,
        None,
        0.0,
        &crate::core::gis::CityIntersectionConfig::default(),
    );
    let s118 = build_urban_utilities_intersections_annex_svg(
        &proj.project_name,
        &utilities,
        &inter,
        Some(&promo_sum),
        "S-118",
        Some("v088cityseal"),
    );
    assert!(s118.svg_content.starts_with("<svg"));
    assert!(s118.svg_content.contains(r#"viewBox="0 0 1600 1131""#));
    assert!(s118.svg_content.contains("SHEET S-118"));
    assert!(!s118.svg_content.contains("<image"));
    assert_eq!(s118.sha256_seal.len(), 64);
}

#[test]
fn test_v0949_unified_multi_sheet_dossier_binder_pure_vector_and_sha256() {
    let mut proj = BimProject::sample_bimcraft_building();
    proj.project_name = "EigenTower <Binder>".to_string();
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
    let s000 = build_master_dossier_index_svg(&proj.project_name, &entries, Some("cp949"));
    let s120 = build_rebar_bbs_dossier_svg(&proj, Some("cp949"));
    let fem = proj.to_structural_model();
    let force_snap = crate::core::FemSolver::solve_force_diagrams_for_combination(
        &fem,
        crate::core::LoadCombinationPreset::EnvelopeMax,
    )
    .expect("force snapshot");
    let s121 = build_force_diagrams_dossier_svg(&proj, &force_snap, Some("cp949"));
    let drift_rep = crate::core::evaluate_story_drift_and_irregularity(
        &fem,
        Some(&proj),
        crate::core::StoryDriftConfig::default(),
    )
    .expect("drift report");
    let slab_rep =
        crate::core::evaluate_slab_audit(&proj, crate::core::SlabAuditConfig::default());
    let s122 =
        build_drift_and_slab_audit_dossier_svg(&proj, &drift_rep, &slab_rep, Some("cp949"));

    let sheets = vec![
        DossierBinderSheet::from_export("S-000", "Master Dossier Index", "Index", s000),
        DossierBinderSheet::from_export("S-120", "SNI 2847 Rebar BBS", "Detailing", s120),
        DossierBinderSheet::from_export("S-121", "3D Force Diagrams & Reactions", "FEM", s121),
        DossierBinderSheet::from_export(
            "S-122",
            "Story Drift & Slab Punching Audit",
            "Code Audit",
            s122,
        ),
    ];

    let binder = build_unified_dossier_binder_html(&proj.project_name, &sheets, Some("cp949"));
    assert_eq!(binder.sheet_count, 4);
    assert_eq!(binder.sheet_codes, vec!["S-000", "S-120", "S-121", "S-122"]);
    assert_eq!(binder.binder_sha256.len(), 64);
    assert!(binder.html_content.contains("@page { size: A3 landscape; margin: 0; }"));
    assert!(binder.html_content.contains("window.print()"));
    assert!(!binder.html_content.contains("<image"));
    assert!(!binder.html_content.contains("EigenTower <Binder>"));
    assert!(binder.html_content.contains("EigenTower &lt;Binder&gt;"));
    for code in ["sheet-S-000", "sheet-S-120", "sheet-S-121", "sheet-S-122"] {
        assert!(binder.html_content.contains(code), "Missing {code}");
    }
}

#[test]
fn test_v106_update07_sheet_s123_site_to_code_trace_and_s000_binder() {
    let proj = crate::core::BimProject::sample_bimcraft_building();
    let site = SiteEnvironmentalCoupling::default();
    let ov = crate::core::site_analysis_flow::StructuralDesignOverrides::default();
    let rep = crate::core::site_analysis_flow::run_end_to_end_structural_audit(
        &proj,
        &site,
        true,
        None,
        &ov,
    );
    let parcel = crate::core::gis::build_rectangular_site_parcel(
        "Demo Urban Lot",
        (-6.2088, 106.8456),
        24.0,
        18.0,
        0.0,
        3.0,
    )
    .expect("valid parcel");

    let s123_a = build_site_to_code_audit_dossier_svg(&proj, &rep, Some(&parcel), Some("cp106"));
    let s123_b = build_site_to_code_audit_dossier_svg(&proj, &rep, Some(&parcel), Some("cp106"));
    assert_eq!(s123_a.sha256_seal, s123_b.sha256_seal, "S-123 seal must be deterministic");
    assert_eq!(s123_a.sha256_seal.len(), 64);
    assert!(s123_a.svg_content.contains("viewBox=\"0 0 1600 1131\""));
    assert!(s123_a.svg_content.contains("SHEET S-123"));
    assert!(!s123_a.svg_content.contains("<image"));
    assert!(!s123_a.svg_content.contains("data:image"));
    assert!(s123_a.svg_content.contains("Demo Urban Lot"));

    let entries = evaluate_master_dossier_entries(
        &proj, Some(&site), None, None, None, None, None, None, None, None, None, None, None,
        None, None, None, None, None,
    );
    assert_eq!(entries.len(), 24);
    let s000 = build_master_dossier_index_svg(&proj.project_name, &entries, Some("cp106"));
    assert!(s000.svg_content.contains("S-123"));
    assert!(s000.svg_content.contains("S-100 TO S-123"));
    assert!(!s000.svg_content.contains("ARI"));

    let binder = build_unified_dossier_binder_html(
        &proj.project_name,
        &[
            DossierBinderSheet::from_export("S-000", "Master Index", "Index", s000),
            DossierBinderSheet::from_export("S-123", "Site-to-Code Audit", "Audit", s123_a),
        ],
        Some("cp106"),
    );
    assert_eq!(binder.sheet_count, 2);
    assert!(binder.html_content.contains("sheet-S-123"));
    assert!(!binder.html_content.contains("<image"));
}
