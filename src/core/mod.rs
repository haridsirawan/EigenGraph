//! core/mod.rs — Root Core Engine Module for EigenGraph.
//! Encapsulates Mechanics, Finite Element Assembly, SVD Kinematic Guard,
//! EigenGate Analytics, Parametric CAD Generation,
//! EigenGate AI Topology Optimization, BIM 5D QTO Cost Engine, and AEC Interoperability.

pub mod linalg;
pub mod model;
pub mod solver;
pub mod sparse_fem;
pub mod eigengate;
pub mod parametric;
pub mod interop;
pub mod optimizer;
pub mod cost;
pub mod cascade;
pub mod schedule;
pub mod carbon;
pub mod nonlinear;
pub mod modal;
pub mod reliability;
pub mod connection;
pub mod dynamics;
pub mod vault;
pub mod geom;
pub mod csg;
pub mod bim;
pub mod bim_delta;
pub mod bim_topology;
pub mod fluid_authoring;
pub mod fluid_info_views;
pub mod cso;
pub mod concrete;
pub mod pushover;
pub mod geotech;
pub mod wind;
pub mod composite;
pub mod geometry_engine;
pub mod prestressed_concrete;
pub mod shear_wall;
pub mod isolation;
pub mod time_history;
pub mod fema_p58;
pub mod gpu_fragility_mc;
pub mod ifcx_collab;
pub mod field_fabrication;
pub mod eigenflow;
pub mod extreme_events;
pub mod base_isolation_studio;
pub mod wind_studio;
pub mod shear_wall_studio;
pub mod connection_studio;
pub mod prestress_studio;
pub mod composite_studio;
pub mod reliability_studio;
pub mod foundation_studio;
pub mod construction_lca_studio;
pub mod zoning_agent;
pub mod program_agent;
pub mod massing_agent;
pub mod design_agent;
pub mod solar_envelope;
pub mod daylight_interior;
pub mod blast;
pub mod fire;
pub mod ifcx;
pub mod trade_study;
pub mod retrofit;
pub mod gis;
pub mod lifecycle_ops;
pub mod portfolio_retrofit;
pub mod ground_motion_replay;
pub mod shm_twin;
pub mod shm_watchdog;
pub mod evacuation_routing;
pub mod web_bridge;
pub mod vector_dossier;
pub mod ded_engine;
pub mod vv_suite;
pub mod agent_tools;
pub mod mep_engine;
pub mod clash_engine;
pub mod eigen_fusion;
pub mod eigen_pipeline;
pub mod story_drift;
pub mod slab_audit;
pub mod starter_templates;
pub mod tabular_exports;
pub mod title_block;
pub mod vault_recovery;
pub mod math_equation;
pub mod site_analysis_flow;
#[cfg(test)]
mod verification_benchmarks;

pub use linalg::{CsrMatrix, Matrix};
pub use model::{
    BoundaryFixity, CrossSection, Element3D, ElementType, FrameEndRelease, LoadCaseType,
    LoadCombination, LoadCombinationPreset, Material, NodalLoad, Node3D, ShellElement4N,
    StructuralModel,
};
pub use solver::{
    AnalysisResult, AppliedLoadArrow, AppliedLoadKind, EnvelopeAnalysisResult, FemSolver,
    ForceDiagramKind, MemberEnvelopeResult, MemberForceDiagram, MemberForceStation,
    SecondOrderStabilityResult, SecondOrderStabilitySolver, SparseAnalysisResult,
    StructuralForceDiagramSnapshot, SupportReactionVector, SPARSE_AUTO_DOF_THRESHOLD,
};
pub use sparse_fem::{
    assemble_sparse_system, dispatch_eigengate_sm_wgpu, dispatch_spmv_wgpu,
    evaluate_eigengate_sm_cpu_ref, solve_mixed_precision_pcg_cpu_ref, solve_sparse_pcg,
    solve_sparse_with_backend, validate_sparse_wgsl_pipelines, BlockJacobiPreconditioner,
    CsrBuffersF32, EigenGateSmBatchReport, GpuPcgConfig, GpuPcgResult,
    ShermanMorrisonMemberInput, ShermanMorrisonMemberOutput, SparseAssemblyStats,
    SparseBackendOutcome, SparseBackendPreference, SparseLinearSystem, SparsePcgConfig,
    SparsePcgResult, SparseSolverTelemetry, DOT_AXPY_WGSL, EIGENGATE_SM_MARGIN_TOL,
    EIGENGATE_SM_WGSL, GPU_COMPUTE_AUTO_DOF_THRESHOLD, SPMV_WGSL,
};
pub use story_drift::{
    evaluate_story_drift_and_irregularity, DriftRiskCategory, PDeltaStatus, SoftStoryStatus,
    StoryComplianceStatus, StoryDriftAuditReport, StoryDriftConfig, StoryDriftEntry,
    TorsionalIrregularityStatus,
};
pub use slab_audit::{
    evaluate_slab_audit, PunchingShearZone, SlabAuditConfig, SlabAuditReport,
    SlabComplianceStatus, SlabContourCell, SlabContourMetric, SlabPanelSummary,
};
pub use eigengate::{
    apply_eigengate_retrofit_to_bim, EigenGateEngine, EigenGateRetrofitCandidate,
    EigenGateSensitivityReport, KinematicGuardReport, MemberRedundancyResult, N1SimulationReport,
    N2PairRedundancyResult, N2WoodburyScreeningReport, RedundancyAssessment,
    RetrofitDeltaValidationReport, RetrofitStrategyKind,
};
pub use parametric::{ParametricEngine, ParametricFormula};
pub use interop::{
    DiskExporter, DossierExporter, DstvExporter, DstvPiece, DxfExporter, EigenProjectArchive,
    EtabsE2kExporter, EtabsE2kImporter, HtmlViewerExporter, IfcxExporter, IfcxImporter,
    IfcxSamExporter, LatexExporter, PbgProjectMetadata, PbgReportGenerator, RebarBbsDetailer,
    RebarBbsSchedule, Sap2000Exporter, Sha256Hasher,
};
pub use optimizer::{EigenGateTopologyOptimizer, BracingCandidate, BracingOptimizationReport};
pub use cost::{AhspUnitRates, BoqLineItem, CostEngine, CostEstimationReport, ProfileQuantity};
pub use cascade::{
    run_two_stage_crc_and_cascade_for_bim, CascadingCollapseReport, CascadingSimulator,
    CollapseStatus, CollapseStep, CrcRiskTier, StructGnnCrcScenario, TwoStageCrcCascadeReport,
    NS_EG_CASCADE_CRC,
};
pub use schedule::{
    ConstructionActivity, SCurvePoint, Schedule4DReport, ScheduleEngine, StageStabilityResult,
};
pub use carbon::{CarbonEngine, CarbonLcaReport, CarbonLcaStage, CarbonSteelRoute};
pub use nonlinear::{
    NonlinearEngine, PlasticHinge, PlasticHingeState, PushoverReport, PushoverStep,
};
pub use pushover::{
    AdrsPoint, CapacitySpectrum, InelasticDemandSpectrum, LateralLoadPattern, PerformancePoint,
    PushoverCsmReport, PushoverEngine, SeismicPerformanceLevel,
};
pub use geotech::{
    evaluate_coupled_subsurface_ssi_for_bim, BoreholePreset, FootingSsiCouplingResult,
    GeotechEngine, GeotechSsiReport, PileElement, PileGroupReport, PunchingShearAudit,
    SiteBoreholePoint, SoilLayer, SoilType, SsiModalShiftReport, StratigraphyStratum,
    SubsurfaceSsiAnalysisReport, SubsurfaceSsiConfig, WinklerSpringMatrix, NS_EG_GEOTECH_SSI,
    NS_EG_GEOTECH_STRATIGRAPHY,
};
pub use modal::{
    FastModalSummary, ModalAnalysisReport, ModalEngine, ModeShape, SiteClass, Sni1726Spectrum,
};
pub use reliability::{
    FragilityCurvePoint, MemberReliabilityResult, ReliabilityAndClashReport, ReliabilityEngine,
    SpatialClash, standard_normal_cdf,
};
pub use connection::{
    BoltGrade, ConnectionAuditReport, ConnectionEngine, ConnectionReport, ConnectionType,
    LimitStateCheck, MemberConnectionDesign, PanelZoneAudit,
};
pub use dynamics::{
    DynamicsEngine, SuddenRemovalTransientReport, TimeHistoryStep,
};
pub use vault::{
    EigenGateKnowledgeMemory, InternalVault, MultiLodConvergenceReport, MultiLodStageMetrics,
};
pub use geom::{
    area as polygon_area, centroid as polygon_centroid, clip as polygon_clip, contains as polygon_contains,
    faces as planar_faces, grow as polygon_grow, line_intersection, perimeter as polygon_perimeter,
    region_at, region_in, straight_skeleton_roof, triangulate as polygon_triangulate, P2, Region,
    StraightSkeletonRoof,
};
pub use csg::{
    csg_subtract, cuboid_mesh, extrude_box_run_mesh, extrude_ring_mesh, extrude_tube_mesh,
    extrude_wf_section_mesh, mesh_bounds, mesh_surface_area, mesh_volume, slice_mesh_with_plane,
    Aabb3D, Bvh3D, CsgMeter, P3,
};
pub use bim::{
    BimColumn, BimCommand, BimCommandBus, BimCustomLoad, BimCustomLoadKind, BimDimension,
    BimElementKind, BimFooting, BimGrid, BimLevel, BimOpening, BimProject, BimRoom, BimRun,
    BimSlab, BimWall, BuildingPlanShape, BuildingTransformOp, CompoundLayer, DetailedBuildingReport,
    DetailedBuildingSpec, LayerFunction, MemberRebarAudit, OpeningKind, ParametricBuildingReport,
    ParametricBuildingSpec, RebarBar, RebarBbsReport, RebarDiameterSummary, RebarPreset,
    RunCategory, RunJustify, SectionCutProjection, SiteLoadSummary, SnapHit, SnapKind, ViewRange,
};
pub use cso::{
    BbsScheduleItem, CsoReport, CuttingItem, CuttingStockOptimizer, MasterStockBar, PlacedCut,
};
pub use concrete::{
    CardinalPoints, ConcreteEngine, ConcretePmReport, ConcreteSection, DemandAudit,
    InteractionPoint, RebarLayer,
};
pub use wind::{
    EnclosureClassification, ExposureCategory, RiskCategory, StoryWindLevel, WindAnalysisReport,
    WindComfortAudit, WindEngine,
};
pub use composite::{
    CompositeBeamEngine, CompositeBeamReport, CompositeLimitState, CompositeSlabDeck,
    DeckOrientation, PnaLocation, ShearStud,
};
pub use geometry_engine::{
    MeshTopologyEngine, ParametricSpatialWizard, PolygonPoint2D, SectionIntegrator,
    SectionPropertiesReport,
};
pub use prestressed_concrete::{
    AciTensionClass, FiberStressCheck, GirderSectionArchetype, PrestressLossBreakdown,
    PrestressedConcreteEngine, PrestressedGirderReport, PrestressingMethod, StrandGrade,
    TendonPointCoordinates, TendonProfileKind,
};
pub use shear_wall::{
    BoundaryElementApproach, BoundaryElementReport, CouplingBeamReport, CouplingBeamType,
    InPlaneShearReport, ShearWallEngine, ShearWallSystemReport, WallFactoredDemands,
    WallGeometry, WallMaterials, WallSeismicClassification,
};
pub use isolation::{
    DamperConfiguration, FluidViscousDamperParams, FrictionPendulumParams, HysteresisPoint,
    IsolatorType, LeadRubberBearingParams, RegulatoryCheckItem, SeismicIsolationEngine,
    SeismicIsolationInput, SeismicIsolationReport,
};
pub use time_history::{
    compute_elastic_response_spectrum_5pct, looks_like_accelerogram_payload, parse_accelerogram_csv,
    parse_custom_accelerogram, parse_peer_at2_accelerogram, sample_peer_at2_text,
    AccelerogramFormat, CustomAccelerogram, GroundMotionRecord, HysteresisModel,
    ResponseSpectrumPoint, StoryResponseProfile, TimeHistoryEngine, TimeHistoryInput,
    TimeHistoryReport, TimeHistorySample, TimeIntegrationScheme,
};
pub use fema_p58::{
    ComponentFragility, DamageStateDef, EdpKind, FemaComponentCategory, FemaComplianceItem,
    FemaP58Engine, FemaP58Input, FemaP58Report, REDiResilienceTier, ReplayFemaP58Synthesis,
    ReplayFragilityCurvePoint, StoryFragilityLoss, StoryLossSummary,
};
pub use blast::{
    BlastAnalysisInput, BlastAnalysisReport, BlastComponentKind, BlastComplianceItem, BlastEngine,
    BlastResponseRegime, BlastWaveParameters, BurstType, ExplosiveType, PiCurvePoint,
    SdofSystemParameters, SdofTimeStep, SupportCondition, UfcDamageLevel,
};
pub use fire::{
    ConcreteAggregateKind, FireAnalysisInput, FireAnalysisReport, FireComplianceItem, FireCurveKind,
    FireEngine, FireMemberKind, FireProtectionKind, FireTimeStep, ThermalRestraintKind,
};
pub use ifcx::{
    AiBuildingFrameInferenceReport, IfcxEigenGateOverlay, IfcxAuditItem, IfcxAuditStatus,
    IfcxClashItem, IfcxClashReport, IfcxClashSeverity, IfcxDiffKind, IfcxDiffLayerFilter,
    IfcxDiffReport, IfcxDocument, IfcxEditSession, IfcxGeoWgs84, IfcxHeader, IfcxHealthReport,
    IfcxImport, IfcxMeasurementAnnotation, IfcxMeasurementOverlay, IfcxNode, IfcxNodeDiff,
    deterministic_uuid_v5,
    IfcxReviewPinBcf, IfcxReviewPinSeverity, IfcxReviewPinStatus, IfcxReviewPinsOverlay,
    IfcxStage, IfcxUnits, IfcxVisualDiffEntry, IfcxVisualDiffReport, UsdGeomMesh,
    IFCX_DATA_VERSION, IFCX_SCHEMA_VERSION,
};
pub use ifcx::ns::EG_IFCX_DIFF as NS_EG_IFCX_DIFF;
pub use retrofit::{
    synthesize_structural_retrofit, RetrofitActionKind, RetrofitElementAction, RetrofitStrategy,
    StructuralRetrofitReport, NS_EG_RETROFIT,
};
pub use gis::{
    build_tin_from_3d_triangles, evaluate_district_flood, evaluate_district_multi_hazard,
    evaluate_seismic_wave_displacement_m, to_ifcx_hazard_node, ContourPolyline, CutFillVolumeReport,
    DemTerrainPreset, DistrictFloodAssessment, DistrictHazardConfig, DistrictMultiHazardReport,
    GeoProjectionEngine, IfcMapConversionMatrix, IfcxCityScene, IfcxGradedPad, IfcxRoadKind,
    BuildingShadowQuad, CityAmbienceConfig, CityDistrictMetrics, ForestTreeInstance, IfcxRoadSegment,
    IfcxSpatialZone, IfcxZoneKind, ProceduralCityBuilding, RoadDrawMode, RoadParcelSnapHit,
    RoadProfileSample, SiteGeodeticPin, SiteTerraformIfcxOverlay, SlippyMapState,
    TrafficVehicleSample, ZoneDensityTier, SlippyMapTelemetry, TerrainSculptBrush,
    TerrainSculptConfig, TerrainSculptStrokeResult, TileSource, TinPoint, TinSurfaceMesh,
    TinTriangle,
    UtmZoneInfo, VectorEarthPalette, VectorEarthTheme, VenturiStreamlineSegment, WebMercator,
    EARTH_HALF_CIRCUMFERENCE, EARTH_RADIUS_METERS, MAX_LATITUDE, MIN_LATITUDE, UTM_FALSE_EASTING,
    UTM_FALSE_NORTHING_SOUTH, UTM_SCALE_FACTOR_CENTRAL,
};
pub use lifecycle_ops::{
    compute_mep_engineering_sizing, compute_site_environmental_coupling,
    CommercialPositionSummary, ConcreteCylinderBatch, DailyDiaryEntry, DailyDiarySummary,
    FieldQualityControlLedger, ItpInspectionItem, LifecycleOpsState, MepSizingInput,
    MepSizingResult, MepTestingItem, NcrPunchItem, ProcurementContractLedger, ProcurementStatus,
    compute_site_environmental_coupling_with_elevation, evaluate_sni1726_site_spectrum,
    PurchaseOrderRow, QualityScorecardSummary, SiteDailyDiaryLedger, SiteEnvironmentalCoupling,
    Sni1726SiteSpectrum,
    VariationOrderRow,
};
pub use vector_dossier::{
    build_clash_bcf_annex_svg, build_composite_deck_annex_svg, build_construction_lca_annex_svg,
    build_deep_foundation_annex_svg, build_drift_and_slab_audit_dossier_svg,
    build_eigenflow_nonlinear_annex_svg, build_extreme_events_annex_svg,
    build_fabrication_bbs_shop_svg, build_feasibility_brief_annex_svg,
    build_force_diagrams_dossier_svg, build_master_dossier_index_svg, build_mep_systems_annex_svg,
    build_permit_compliance_annex_svg, build_prestress_tendon_annex_svg,
    build_pure_vector_engineering_dossier_svg, build_rebar_bbs_dossier_svg,
    build_reliability_form_annex_svg, build_seismic_isolation_annex_svg,
    build_shear_wall_annex_svg, build_site_to_code_audit_dossier_svg,
    build_steel_connection_annex_svg, build_eigen_fusion_proof_svg,
    build_unified_dossier_binder_html, build_urban_utilities_intersections_annex_svg,
    build_wind_aero_annex_svg, evaluate_master_dossier_entries, DossierBinderSheet,
    MasterDossierSheetEntry, UnifiedDossierBinderExport, VectorDossierExport, VectorDossierInput,
};
pub use ded_engine::{
    build_all_ded_sheets, build_ded_drawing_set_html, build_ded_sheet_s200_floor_plan,
    build_ded_sheet_s201_framing_plan, build_ded_sheet_s202_column_details,
    build_ded_sheet_s203_foundation_plan, build_ded_sheet_s204_sections,
    build_ded_sheet_s205_schedules_and_bbs, draw_chained_dimensions,
    draw_footing_section_detail_1_20, draw_grid_axes_and_bubbles, draw_rc_section_detail_1_20,
    draw_revision_cloud_svg, extract_revision_clouds_from_diff, project_point_to_2d,
    AntiCollisionPlacer, CutPlaneKind, DedDrawingSetExport, DedNeighborFootprint, DedPlanConfig,
    DedScale, DedSheetExport, DedSiteContext, Iso128LineWeight, LabelRect, OrthogonalViewport2D,
    RcSectionDetailSpec,
    RevisionCloudMarker, PAPER_A3_HEIGHT_MM, PAPER_A3_WIDTH_MM,
};
pub use vv_suite::{
    build_vv_certificate_sheet_s099, run_open_vv_suite, VvCaseResult, VvCategory,
    VvSuiteManifest, OPENSEES_GOLDEN_JSON,
};
pub use portfolio_retrofit::{
    optimize_district_portfolio_retrofit, DistrictPortfolioRetrofitReport,
    PortfolioBuildingDecision, PortfolioOptimizationObjective, PortfolioParetoPoint,
    PortfolioRetrofitConfig, NS_EG_PORTFOLIO_RETROFIT,
};
pub use ground_motion_replay::{
    run_ground_motion_replay_for_bim, AsyncCrcReplayTelemetry, AsyncReplayJobManager,
    AsyncReplayJobPhase, GroundMotionReplayConfig, GroundMotionReplayFrame,
    GroundMotionReplayReport, PlasticHingeJointSnapshot, TriDirectionalMode,
    NS_EG_FRAGILITY_LOSS, NS_EG_TIME_HISTORY_REPLAY,
};
pub use shm_twin::{
    evaluate_shm_digital_twin_for_bim, looks_like_shm_telemetry_payload, parse_shm_telemetry_log,
    sample_shm_telemetry_csv, Atc20ChecklistCriterion, Atc20Placard, CustomShmTelemetryLog,
    DistrictBuildingPlacard, ShmDigitalTwinConfig, ShmDigitalTwinReport, ShmFaultScenario,
    ShmPsdPoint, ShmSensorKind, ShmSensorNodeSnapshot, ShmTelemetryRecord, StoryShmHealth,
    NS_EG_ATC20_PLACARD, NS_EG_SHM_DIGITAL_TWIN,
};
pub use evacuation_routing::{
    evaluate_evacuation_and_lifelines, AssemblySafePoint, DebrisCordonZone,
    EvacuationLifelineReport, EvacuationMode, EvacuationRoutePath, EvacuationRoutingConfig,
    LifelineGraphEdge, LifelineGraphNode, RoadEdgeStatus, NS_EG_EVACUATION_LIFELINES,
};
pub use shm_watchdog::{
    ShmWatchdogConfig, ShmWatchdogState, ShmWatchdogTickOutcome, WatchdogAlertLevel,
    WatchdogEventEntry, WatchdogSamplePoint, WatchdogSimMode, NS_EG_SHM_WATCHDOG,
};
pub use gpu_fragility_mc::{
    run_fema_p58_monte_carlo_cpu, ComputeBackendKind, DowntimeHistogramBin, LossExceedancePoint,
    MonteCarloFragilityConfig, MonteCarloFragilityReport, RediTierProbabilities, StoryDemandInput,
    NS_EG_GPU_MONTE_CARLO_LOSS,
};
pub use ifcx_collab::{
    apply_conflict_resolution, evaluate_district_risk_field, format_conflict_value_preview,
    resolve_all_conflicts, synthesize_peer_branch_doc,
    three_way_merge_ifcx, verify_checkpoint_chain, CheckpointApprovalStatus, CollabDiscipline,
    ConflictResolution, DistrictRiskFieldReport, DistrictRiskGridCell, DistrictRiskHotspot,
    DistrictRiskMetric, IfcxCheckpointKpi, IfcxCheckpointRecord, IfcxCollabBundle,
    IfcxCollabConfig, IfcxCollabState, IfcxMergeConflict, IfcxThreeWayMergeResult,
    NS_EG_GOVERNANCE_SEAL,
};
pub use trade_study::{
    apply_trade_study_scenario_to_bim, evaluate_permit_compliance_matrix,
    run_parametric_trade_study, PermitClauseStatus, PermitComplianceClause,
    PermitComplianceReport, TradeScenarioArchetype, TradeStudyConfig, TradeStudyObjective,
    TradeStudyReport, TradeStudyScenarioResult, NS_EG_TRADE_STUDY_MATRIX,
};
pub use field_fabrication::{
    approve_pour_strip_batch, clear_next_or_matching_hold_point, close_ncr_by_id,
    evaluate_field_fabrication, log_quick_field_ncr, FieldFabricationConfig,
    FieldFabricationIfcxOverlay, FieldFabricationReport, FieldInspectionStatus, FieldWaypoint,
    PourStripStatus, PourStripZone,
};
pub use eigenflow::{
    evaluate_eigenflow_cascade, evaluate_eigenflow_studio, EigenFlowCascadeReport,
    EigenFlowCascadeVerdict, EigenFlowCascadeWave, EigenFlowConfig, EigenFlowHingeMarker3D,
    EigenFlowIfcxOverlay, EigenFlowStudioReport, EigenFlowWoodburyResult, RedistributedMemberFlow,
    NS_EG_EIGENFLOW,
};
pub use extreme_events::{
    evaluate_extreme_events, BlastMemberImpact3D, ExtremeEventEigenFlowCoupling,
    ExtremeEventMode, ExtremeEventsConfig, ExtremeEventsIfcxOverlay, ExtremeEventsReport,
    FireCompartmentZone3D, NS_EG_EXTREME_EVENTS,
};
pub use base_isolation_studio::{
    evaluate_isolation_studio, DamperStrut3D, IsolationStudioConfig, IsolationStudioReport,
    IsolatorPad3D, SeismicIsolationIfcxOverlay, SeismicMoatRect3D, NS_EG_SEISMIC_ISOLATION,
};
pub use wind_studio::{
    evaluate_wind_studio, FacadePressurePanel3D, WindAeroIfcxOverlay, WindStudioConfig,
    WindStudioReport, WindVectorArrow3D, NS_EG_WIND_AEROELASTICITY,
};
pub use shear_wall_studio::{
    evaluate_shear_wall_studio, CouplingBeamCage3D, ShearWallIfcxOverlay, ShearWallPier3D,
    ShearWallStudioConfig, ShearWallStudioReport, WallPmCurvePoint, NS_EG_SHEAR_WALL_SBE,
};
pub use connection_studio::{
    evaluate_connection_studio, BoltPin3D, ConnectionJoint3D, ConnectionStudioConfig,
    ConnectionStudioReport, SteelConnectionIfcxOverlay, NS_EG_STEEL_CONNECTION,
};
pub use prestress_studio::{
    evaluate_prestress_studio, AnchorageZone3D, PrestressIfcxOverlay, PrestressStudioConfig,
    PrestressStudioReport, TendonBay3D, NS_EG_PRESTRESS_TENDON,
};
pub use composite_studio::{
    evaluate_composite_studio, CompositeBay3D, CompositeDeckIfcxOverlay, CompositeStudioConfig,
    CompositeStudioReport, FloorVibrationDg11, ShearStudPin3D, NS_EG_COMPOSITE_DECK,
};
pub use reliability_studio::{
    evaluate_reliability_studio, standard_normal_inv_cdf, BetaHotspot3D, FragilityPointDto,
    LimitStateKind, ReliabilityIfcxOverlay, ReliabilityMember3D, ReliabilityMethod,
    ReliabilityStudioConfig, ReliabilityStudioReport, SensitivityFactor, NS_EG_RELIABILITY_FORM,
};
pub use foundation_studio::{
    evaluate_foundation_studio, DeepFoundationIfcxOverlay, FoundationStudioConfig,
    FoundationStudioReport, PileCap3D, PileShaft3D, WinklerSpringNode3D, NS_EG_DEEP_FOUNDATION,
};
pub use construction_lca_studio::{
    evaluate_construction_lca_studio, ConcreteMixGrade, ConstructionLcaConfig,
    ConstructionLcaIfcxOverlay, ConstructionLcaStudioReport, LcaStageDto, SCurvePointDto,
    SteelSmeltingRoute, StorySequenceZone3D, TowerCrane3D, WbsActivityDto,
    NS_EG_CONSTRUCTION_4D5D6D,
};
pub use zoning_agent::{
    evaluate_site_zoning, SiteZoningConfig, SiteZoningReport, SunPositionPoint3D,
    ZoningComplianceItem, ZoningDistrictPreset, ZoningIfcxOverlay, ZoningTierPrism3D,
    NS_EG_ZONING_ENVELOPE,
};
pub use program_agent::{
    evaluate_spatial_program, AdjacencyPairScore, BuildingTypologyPreset, DepartmentKind,
    PackedRoomBlock3D, ProgramSpaceEntry, SpatialProgramConfig, SpatialProgramIfcxOverlay,
    SpatialProgramReport, StoryStackSummary, NS_EG_SPATIAL_PROGRAM,
};
pub use massing_agent::{
    convert_massing_option_to_bim, evaluate_massing_options, MassToBimSummary, MassingArchetype,
    MassingIfcxOverlay, MassingOptionMetrics, MassingStructuralSystem, MassingStudyConfig,
    MassingStudyReport, MassingVolumeBlock3D, NS_EG_MASSING_STUDY,
};
pub use design_agent::{
    execute_chained_design_pipeline, looks_like_building_design_brief, parse_design_brief_prompt,
    DesignPipelineIfcxOverlay, DesignPipelineReport, DesignPipelineStepTrace, ParsedDesignBrief,
    NS_EG_DESIGN_PIPELINE,
};
pub use solar_envelope::{
    evaluate_solar_envelope, FacadeOrientationMetric, GlazingPerformancePreset, SolarEnvelopeConfig,
    SolarEnvelopeReport, SolarHeatmapPanel3D, SolarOttvIfcxOverlay, SolarShadingStrategy,
    SolarShadowQuad3D, NS_EG_SOLAR_OTTV,
};
pub use daylight_interior::{
    evaluate_daylight_interior, DaylightCell3D, DaylightInteriorConfig,
    DaylightInteriorIfcxOverlay, DaylightInteriorReport, InteriorFinishPalette,
    InteriorSpaceTypology, RoomFinishScheduleItem, NS_EG_DAYLIGHT_INTERIOR,
};
pub use agent_tools::{
    execute_headless_tool, gemini_function_declarations, registered_tool_names,
    tool_schema_for_names, GeminiToolCall, ToolBoreholeViewCubeCommand, ToolCadLayerCommand,
    ToolCollabBcfCommand, ToolDrainageCommand, ToolEigenFlowCommand, ToolExecutionOutcome,
    ToolForceDiagramCommand, ToolMeasurementCommand, ToolParetoCodeCommand, ToolResearchCommand,
    ToolSectionBoxCommand, ToolVgCommand,
};
pub use mep_engine::{
    evaluate_mep_systems, FireHazardClass, FireSprinklerSummary, HvacSystemPreset,
    MepConduitSegment3D, MepDiscipline, MepEquipmentNode3D, MepSystemsConfig,
    MepSystemsIfcxOverlay, MepSystemsReport, NS_EG_MEP_SYSTEMS,
};
pub use clash_engine::{
    evaluate_spatial_clashes, SpatialClashConfig, SpatialClashIfcxOverlay, SpatialClashPairKind,
    SpatialClashRecord3D, SpatialClashReport, SpatialClashSeverity, NS_EG_CLASH_GUARDRAIL,
};
pub use eigen_fusion::{
    run_eigen_fusion_pipeline, EigenFusionConfig, EigenFusionIfcxOverlay,
    EigenFusionIterationRecord, EigenFusionReport, FusionGateDecision, NS_EG_FUSION,
};
pub use eigen_pipeline::{
    is_autonomous_pipeline_intent, parse_autonomous_brief, run_autonomous_engineering_pipeline,
    AutonomousPipelineReport, AutonomousPipelineRequest, AutonomousPipelineStep,
    AutonomousStepStatus,
};
pub use gis::urban_utilities::{
    evaluate_urban_utilities, UrbanUtilitiesConfig, UrbanUtilitiesIfcxOverlay,
    UrbanUtilitiesReport, UrbanUtilityCapacityBalance, UrbanUtilityDiscipline,
    UrbanUtilityPlantNode3D, UrbanUtilitySegment3D, NS_EG_URBAN_UTILITIES,
};
pub use gis::city_promotion::{
    detect_and_evaluate_road_intersections, promote_city_building_to_bim,
    CityIntersectionConfig, CityIntersectionNetworkReport, CityIntersectionsIfcxOverlay,
    CityRoadIntersection, CityToBimPromotionSummary, IntersectionKind, IntersectionLosGrade,
    NS_EG_CITY_INTERSECTIONS,
};
pub use gis::real_world_stream::{
    build_elevation_sample_grid, build_real_world_bundle_from_payloads,
    build_real_world_ifcx_node, build_tin_from_elevation_grid,
    compute_real_world_site_hazard_profile, parse_nominatim_geocode_json,
    parse_open_meteo_elevation_to_tin, parse_osm_building_semantics_tags,
    parse_overpass_osm_to_geobim, parse_overpass_osm_to_geobim_with_semantics, parse_raw_lat_lon,
    search_offline_city_catalog, synthesize_offline_real_world_bundle, OsmBuildingSemantics,
    OsmRoofShape, RealWorldGeocodeHit, RealWorldSiteBundle, RealWorldSiteHazardProfile,
    NS_EG_REAL_WORLD_SITE,
};
pub use gis::earth_tiles::{
    compute_visible_tiles, tile_bounds_lat_lon, EarthTileAtlasCache, EarthTileKey,
    PendingTileUpload, RealEarthBasemapMode, ResolvedEarthTile, EARTH_TILE_ATLAS_LAYERS,
    EARTH_TILE_SIZE,
};
pub use gis::earth_dem_tiles::{
    decode_terrarium_rgb, DemCursorTelemetry, DemTileGrid, DemTileKey, EarthDemTileCache,
    DEM_CACHE_CAPACITY, DEM_GRID_RES, DEM_MAX_ZOOM, DEM_MIN_ZOOM,
};
pub use gis::earth_osm_tiles::{
    parse_overpass_tile_json, EarthOsmContextCache, LiveOsmBuilding, LiveOsmRoad, LiveOsmWaterway,
    OsmTileKey, OsmTilePayload, OSM_MIN_DISPLAY_ZOOM, OSM_MIN_STREAM_ZOOM,
    OSM_TILE_CACHE_CAPACITY, OSM_TILE_ZOOM,
};
pub use gis::tin_surface::{DrainageFlowPath, DrainagePondingSink, SiteDrainageReport};
pub use gis::earth_globe::nice_metric_scale_bar;
pub use math_equation::{
    format_equation_svg_tspans, format_equation_unicode, normalize_equation_symbols,
    parse_equation_runs, EquationRun, EquationRunKind,
};
pub use site_analysis_flow::{
    apply_design_overrides_to_model, auto_size_bim_to_pass, auto_size_bim_to_pass_targeted,
    check_analysis_prerequisites, evaluate_pareto_value_engineering, export_audit_report_csv,
    export_audit_report_json, export_parcel_earthwork_csv, export_parcel_earthwork_json,
    run_end_to_end_structural_audit, AnalysisPrerequisiteCheck, AutoSizeToPassReport,
    CalcTraceStatus, CalcTraceStep, CriticalMemberTraceRow, DesignCodeStandard,
    EndToEndStructuralAuditReport, ParetoDesignVariant, ParetoObjective,
    ParetoValueEngineeringReport, StructuralDesignOverrides,
};
pub use gis::site_parcel::{
    build_parcel_from_osm_building, build_rectangular_site_parcel, build_site_fitted_bim_project,
    build_site_fitted_bim_project_with_config, build_site_parcel_from_lat_lon,
    build_site_parcel_ifcx_node, check_point_against_parcel_enu,
    compute_parcel_principal_azimuth_deg, grade_tin_to_site_parcel, snap_enu_to_parcel_buildable,
    ParcelGradingReport, ParcelSetbackCheck, SiteFrameConfig, SiteFrameGenerationReport,
    SiteFrameSystem, SiteParcelBoundary, NS_EG_SITE_PARCEL,
};
pub use gis::terrain_analysis::{
    compute_parcel_profile_transect, evaluate_live_slope_hazard_grid, extract_live_dem_contours,
    sample_terrain_elevation_profile, LiveContourSegment, LiveContourSet, SlopeHazardCell,
    SlopeHazardClass, SlopeHazardGridReport, TerrainElevationProfile, TerrainProfileSample,
};
pub use bim_delta::{BimDelta, BimDeltaEntry, BimDeltaHistory};
pub use bim_topology::{
    auto_split_beam_at_t_junctions, auto_split_wall_at_t_junctions,
    build_curved_frame_fem_model, compute_l_corner_mitre, discretize_curved_run_to_fem_chords,
    AlignmentCurve, BimTopologyGraph, BulldozeDependencyReport, CornerMitreResult,
    CurvedFemDiscretizationReport, ElasticPreviewSegment, JunctionKind, NodeDragPreview,
    TopologyAttachment, TopologyAttachmentRole, TopologyElementRef, TopologyJunction,
    TopologyNodeId, WallJustify, DEFAULT_JUNCTION_WELD_TOL_MM, NS_EG_ALIGNMENT_CURVE,
    NS_EG_SLAB_BOUNDARY_CURVES,
};
pub use bim::BimUndoSource;
pub use starter_templates::{
    all_starter_templates, build_starter_template, FtueChecklistState, LaunchpadState,
    StarterTemplateId, StarterTemplateSpec, STARTER_TEMPLATES,
};
pub use tabular_exports::{
    compute_boq_rab_report, csv_escape_field, export_bcf_21_markup_xml,
    export_bcf_issue_register_csv, parse_bcf_21_markup_xml,
    export_bcf_issue_register_json, export_boq_rab_csv, export_boq_rab_json,
    export_member_design_csv, export_member_design_json, inject_print_toolbar_into_binder_html,
    BoqLineItem as RabBoqLineItem, BoqRabReport,
};
pub use title_block::{
    sanitize_vector_logo_svg, RevisionLogEntry, TitleBlockProfile, MAX_TITLE_BLOCK_REVISIONS,
    MAX_VECTOR_LOGO_BYTES,
};
pub use vault_recovery::{
    RecoveryCheckpointMeta, RecoveryCheckpointRecord, StorageQuotaTelemetry, VaultRecoveryStore,
    LOCAL_STORAGE_SAFE_LIMIT_BYTES, MAX_RECOVERY_CHECKPOINTS,
};
pub use fluid_authoring::{
    apply_upgrade_brush_to_element, build_ghost_preview, evaluate_fluid_snap,
    generate_grid_bay_fill, CursorHudPill, ElevationStepMode, ElevationStepper,
    FluidAuthoringState, FluidDrawMode, FluidGhostPreview, FluidGhostTint, FluidSnapConfig,
    FluidSnapGlyph, FluidSnapResult, NumericStrokeInput, UpgradeBrushSpec, UpgradeDeltaSummary,
};
pub use fluid_info_views::{
    commit_auto_frame_to_project, compute_adaptive_stair, evaluate_live_info_view,
    preview_auto_frame_from_polygon, AdaptiveStairSpec, AutoFramePreview, AutoFrameSpec,
    BuildingTypology, DirtyRegionTracker, FluidInfoViewMode, InfoViewMemberScore,
    InfoViewOverlayReport, PhysicsReconcileScheduler, SpringCameraState, StructuralSystemKind,
    WalkthroughState,
};
pub use ifcx::{
    evaluate_bim_variant_metrics, evaluate_bim_variant_metrics_with_lambda, parse_ifcxql_expression,
    run_parametric_experiment_sweep, ExperimentSweepConfig, ExperimentSweepParameter,
    ExperimentSweepPoint, ExperimentSweepReport, IfcxDraftingEntity2D, IfcxDraftingLayer,
    IfcxDraftingShape2D, IfcxDraftingSketchOverlay, IfcxQueryFilter, IfcxQueryHit, IfcxQueryResult,
    IfcxStageLayerEntry, IfcxStageLayerKind, IfcxStageStack, IfcxVariantMetrics, IfcxVariantOption,
    IfcxVariantSet,
};


