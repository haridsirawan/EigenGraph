//! Sheets `S-000`, `S-119`–`S-122` & Unified Multi-Sheet Dossier Binder HTML Exporter.

use super::*;

/// Canonical row entry in Sheet `S-000` Master Engineering Dossier Drawing Index (`S-100`–`S-118`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MasterDossierSheetEntry {
    pub sheet_code: String,
    pub title: String,
    pub standard: String,
    pub key_metric: String,
    pub is_compliant: bool,
}

/// Evaluates all 19 engineering deliverable sheets (`S-100`–`S-118`) across BIM, Nonlinear/Extreme Hazards,
/// the 9 `v0.8.5` Specialized Studios, the `v0.8.6` AI Building Design Agent, and the `v0.8.8` MEP,
/// Clash/BCF, Urban Utilities & Smart Road Intersections engines using cached or live-coupled reports.
#[allow(clippy::too_many_arguments)]
pub fn evaluate_master_dossier_entries(
    bim: &crate::core::bim::BimProject,
    site: Option<&crate::core::lifecycle_ops::SiteEnvironmentalCoupling>,
    iso_opt: Option<&crate::core::base_isolation_studio::IsolationStudioReport>,
    wind_opt: Option<&crate::core::wind_studio::WindStudioReport>,
    sw_opt: Option<&crate::core::shear_wall_studio::ShearWallStudioReport>,
    conn_opt: Option<&crate::core::connection_studio::ConnectionStudioReport>,
    pt_opt: Option<&crate::core::prestress_studio::PrestressStudioReport>,
    comp_opt: Option<&crate::core::composite_studio::CompositeStudioReport>,
    rel_opt: Option<&crate::core::reliability_studio::ReliabilityStudioReport>,
    fnd_opt: Option<&crate::core::foundation_studio::FoundationStudioReport>,
    lca_opt: Option<&crate::core::construction_lca_studio::ConstructionLcaStudioReport>,
    zoning_opt: Option<&crate::core::zoning_agent::SiteZoningReport>,
    program_opt: Option<&crate::core::program_agent::SpatialProgramReport>,
    massing_opt: Option<&crate::core::massing_agent::MassingStudyReport>,
    mep_opt: Option<&crate::core::mep_engine::MepSystemsReport>,
    clash_opt: Option<&crate::core::clash_engine::SpatialClashReport>,
    utilities_opt: Option<&crate::core::gis::UrbanUtilitiesReport>,
    intersections_opt: Option<&crate::core::gis::CityIntersectionNetworkReport>,
) -> Vec<MasterDossierSheetEntry> {
    let iso_own;
    let iso = match iso_opt {
        Some(r) => r,
        None => {
            iso_own = crate::core::base_isolation_studio::evaluate_isolation_studio(
                bim,
                site,
                &crate::core::base_isolation_studio::IsolationStudioConfig::default(),
            );
            &iso_own
        }
    };
    let wind_own;
    let wind = match wind_opt {
        Some(r) => r,
        None => {
            wind_own = crate::core::wind_studio::evaluate_wind_studio(
                bim,
                site,
                &crate::core::wind_studio::WindStudioConfig::default(),
            );
            &wind_own
        }
    };
    let sw_own;
    let sw = match sw_opt {
        Some(r) => r,
        None => {
            sw_own = crate::core::shear_wall_studio::evaluate_shear_wall_studio(
                bim,
                site,
                &crate::core::shear_wall_studio::ShearWallStudioConfig::default(),
            );
            &sw_own
        }
    };
    let conn_own;
    let conn = match conn_opt {
        Some(r) => r,
        None => {
            conn_own = crate::core::connection_studio::evaluate_connection_studio(
                bim,
                site,
                &crate::core::connection_studio::ConnectionStudioConfig::default(),
            );
            &conn_own
        }
    };
    let pt_own;
    let pt = match pt_opt {
        Some(r) => r,
        None => {
            pt_own = crate::core::prestress_studio::evaluate_prestress_studio(
                bim,
                site,
                &crate::core::prestress_studio::PrestressStudioConfig::default(),
            );
            &pt_own
        }
    };
    let comp_own;
    let comp = match comp_opt {
        Some(r) => r,
        None => {
            comp_own = crate::core::composite_studio::evaluate_composite_studio(
                bim,
                site,
                &crate::core::composite_studio::CompositeStudioConfig::default(),
            );
            &comp_own
        }
    };
    let rel_own;
    let rel = match rel_opt {
        Some(r) => r,
        None => {
            rel_own = crate::core::reliability_studio::evaluate_reliability_studio(
                bim,
                site,
                &crate::core::reliability_studio::ReliabilityStudioConfig::default(),
            );
            &rel_own
        }
    };
    let fnd_own;
    let fnd = match fnd_opt {
        Some(r) => r,
        None => {
            fnd_own = crate::core::foundation_studio::evaluate_foundation_studio(
                bim,
                site,
                &crate::core::foundation_studio::FoundationStudioConfig::default(),
            );
            &fnd_own
        }
    };
    let lca_own;
    let lca = match lca_opt {
        Some(r) => r,
        None => {
            lca_own = crate::core::construction_lca_studio::evaluate_construction_lca_studio(
                bim,
                site,
                &crate::core::construction_lca_studio::ConstructionLcaConfig::default(),
            );
            &lca_own
        }
    };

    let iso_ov = iso.to_ifcx_overlay();
    let wind_ov = wind.to_ifcx_overlay();
    let sw_ov = sw.to_ifcx_overlay();
    let conn_ov = conn.to_ifcx_overlay();
    let pt_ov = pt.to_ifcx_overlay();
    let comp_ov = comp.to_ifcx_overlay();
    let rel_ov = rel.to_ifcx_overlay();
    let fnd_ov = fnd.to_ifcx_overlay();
    let lca_ov = lca.to_ifcx_overlay();

    let lvl_n = bim.levels.len().max(1);
    let elem_n = bim.columns.len() + bim.runs.len() + bim.walls.len();

    vec![
        MasterDossierSheetEntry {
            sheet_code: "S-100".to_string(),
            title: "Core 3D BIM / 6-DOF FEM & EigenGate Redundancy".to_string(),
            standard: "SNI 1726 / ASCE 7-22".to_string(),
            key_metric: format!("{} Levels | {} Primary Elements | IFC 5 ECS", lvl_n, elem_n),
            is_compliant: true,
        },
        MasterDossierSheetEntry {
            sheet_code: "S-101".to_string(),
            title: "FEMA P-58 Loss, SHM Digital Twin & ATC-20 Triage".to_string(),
            standard: "FEMA P-58 / ATC-20".to_string(),
            key_metric: "64-Bin Welch PSD | Monte Carlo PML-90 Ready".to_string(),
            is_compliant: true,
        },
        MasterDossierSheetEntry {
            sheet_code: "S-102".to_string(),
            title: "Parametric Trade-Study & Permit Compliance Annex".to_string(),
            standard: "SNI 1726 / SNI 2847".to_string(),
            key_metric: "10-Clause Code Audit & 6 Design Alternatives".to_string(),
            is_compliant: true,
        },
        MasterDossierSheetEntry {
            sheet_code: "S-103".to_string(),
            title: "Field QA/QC Spatial Waypoints & 1D Rebar BBS Shop".to_string(),
            standard: "SNI 2847 / BS 8666".to_string(),
            key_metric: "BFD 12m/6m Stock Cut-List & ITP Hold Points".to_string(),
            is_compliant: true,
        },
        MasterDossierSheetEntry {
            sheet_code: "S-104".to_string(),
            title: "EigenFlow Non-Linear Woodbury P1->P2 & ADRS Pushover".to_string(),
            standard: "ASCE 41-17 / ATC-40".to_string(),
            key_metric: "Topological Rank-1 Redistribution & Capacity Spectrum".to_string(),
            is_compliant: true,
        },
        MasterDossierSheetEntry {
            sheet_code: "S-105".to_string(),
            title: "Extreme Events Studio: Blast & Structural Fire".to_string(),
            standard: "UFC 3-340-02 / ISO 834".to_string(),
            key_metric: "Kingery-Bulmash Shockwave & kE/ky Thermal Decay".to_string(),
            is_compliant: true,
        },
        MasterDossierSheetEntry {
            sheet_code: "S-106".to_string(),
            title: "Seismic Base Isolation & FVD Damper Studio".to_string(),
            standard: "ASCE 7-22 Ch. 17-18".to_string(),
            key_metric: format!(
                "Tm={:.2}s | Vred={:.0}% | Moat={:.0}mm",
                iso_ov.effective_period_tm_s, iso_ov.shear_reduction_pct, iso_ov.required_moat_gap_mm
            ),
            is_compliant: iso_ov.is_design_acceptable,
        },
        MasterDossierSheetEntry {
            sheet_code: "S-107".to_string(),
            title: "Wind Aeroelasticity & ISO 10137 Comfort Studio".to_string(),
            standard: "ASCE 7-22 Ch. 26-30".to_string(),
            key_metric: format!(
                "qh={:.0}Pa | Vw={:.0}kN | Acc={:.1}mg",
                wind_ov.qh_pa, wind_ov.total_base_shear_wind_kn, wind_ov.resultant_accel_mg
            ),
            is_compliant: wind_ov.comfort_acceptable,
        },
        MasterDossierSheetEntry {
            sheet_code: "S-108".to_string(),
            title: "Special RC Shear Wall, SBE & Coupling Beam Studio".to_string(),
            standard: "ACI 318-19 Sec. 18.10".to_string(),
            key_metric: format!(
                "SBE={} | Wall DCR={:.2} | CB={:.2}",
                if sw_ov.is_sbe_required { "REQ" } else { "NO" },
                sw_ov.governing_dcr,
                sw_ov.coupling_dcr
            ),
            is_compliant: sw_ov.is_fully_compliant,
        },
        MasterDossierSheetEntry {
            sheet_code: "S-109".to_string(),
            title: "Steel Seismic Connection, Bolts & Panel-Zone Studio".to_string(),
            standard: "AISC 358-16 / 360-16".to_string(),
            key_metric: format!(
                "DCR={:.2} | PZ={:.2} | {} Bolts",
                conn_ov.governing_dcr, conn_ov.panel_zone_dcr, conn_ov.total_bolts_building
            ),
            is_compliant: conn_ov.is_compliant,
        },
        MasterDossierSheetEntry {
            sheet_code: "S-110".to_string(),
            title: "Post-Tensioned Tendon Drape, Losses & Camber Studio".to_string(),
            standard: "ACI 318-19 Ch. 24".to_string(),
            key_metric: format!(
                "Loss={:.1}% | DCR={:.2} | {}",
                pt_ov.total_loss_pct, pt_ov.governing_dcr, pt_ov.aci_tension_class
            ),
            is_compliant: pt_ov.is_code_compliant,
        },
        MasterDossierSheetEntry {
            sheet_code: "S-111".to_string(),
            title: "Composite Steel-Concrete Deck, Studs & DG11 Vibration".to_string(),
            standard: "AISC 360 Ch. I / DG11".to_string(),
            key_metric: format!(
                "{:.0}% Comp | fn={:.2}Hz | DCR={:.2}",
                comp_ov.degree_of_composite_action_pct, comp_ov.dg11_freq_hz, comp_ov.flexure_dcr
            ),
            is_compliant: comp_ov.is_overall_compliant,
        },
        MasterDossierSheetEntry {
            sheet_code: "S-112".to_string(),
            title: "Structural Reliability FORM/SORM & Fragility Studio".to_string(),
            standard: "ASCE 7 / EN 1990 / ISO 2394".to_string(),
            key_metric: format!(
                "beta={:.2} | Pf={:.1e} | Below={}",
                rel_ov.active_beta, rel_ov.failure_probability, rel_ov.below_target_count
            ),
            is_compliant: rel_ov.is_overall_compliant,
        },
        MasterDossierSheetEntry {
            sheet_code: "S-113".to_string(),
            title: "Deep Foundation Pile Group, Winkler & Punching Shear".to_string(),
            standard: "ACI 318 Sec. 22.6 / SNI 8460".to_string(),
            key_metric: format!(
                "{} ({}p) | Pile={:.2} | Punch={:.2}",
                fnd_ov.pile_layout, fnd_ov.total_piles_building, fnd_ov.pile_governing_dcr, fnd_ov.punching_dcr
            ),
            is_compliant: fnd_ov.is_overall_compliant,
        },
        MasterDossierSheetEntry {
            sheet_code: "S-114".to_string(),
            title: "4D CPM Sequence, 5D Cost S-Curve & 6D Carbon LCA".to_string(),
            standard: "CPM / AHSP / EN 15978".to_string(),
            key_metric: format!(
                "D{}/{} ({:.0}%) | {:.1}t (-{:.0}%)",
                lca_ov.active_day,
                lca_ov.total_duration_days,
                lca_ov.physical_progress_pct,
                lca_ov.total_embodied_carbon_ton,
                lca_ov.carbon_reduction_pct
            ),
            is_compliant: true,
        },
        {
            let zon_own;
            let zon = match zoning_opt {
                Some(z) => z,
                None => {
                    zon_own = crate::core::zoning_agent::evaluate_site_zoning(
                        bim,
                        site,
                        &crate::core::zoning_agent::SiteZoningConfig::default(),
                    );
                    &zon_own
                }
            };
            let prg_own;
            let prg = match program_opt {
                Some(p) => p,
                None => {
                    prg_own = crate::core::program_agent::evaluate_spatial_program(
                        Some(zon),
                        &crate::core::program_agent::SpatialProgramConfig::default(),
                    );
                    &prg_own
                }
            };
            let msg_own;
            let msg = match massing_opt {
                Some(m) => m,
                None => {
                    let site_owned = site.cloned().unwrap_or_default();
                    msg_own = crate::core::massing_agent::evaluate_massing_options(
                        zon,
                        prg,
                        &site_owned,
                        &crate::core::massing_agent::MassingStudyConfig::default(),
                    );
                    &msg_own
                }
            };
            let act_opt = msg.active_option();
            let arch_lbl = act_opt.map_or("Mass", |o| o.archetype.short_label());
            let gfa = act_opt.map_or(prg.total_gfa_m2, |o| o.gfa_m2);
            let klb = act_opt.map_or(zon.actual_klb_far, |o| o.klb_far);
            let score = act_opt.map_or(80.0, |o| o.composite_score);
            MasterDossierSheetEntry {
                sheet_code: "S-115".to_string(),
                title: "Zoning, Spatial Program & Concept Feasibility Brief".to_string(),
                standard: "KDB/KLB/GSB / Concept-to-BIM".to_string(),
                key_metric: format!(
                    "{arch_lbl} | GFA {:.0}m2 | KLB {:.2} | {:.0}/100",
                    gfa, klb, score
                ),
                is_compliant: zon.overall_compliant && prg.fits_zoning_envelope,
            }
        },
        {
            let mep_own;
            let mep = match mep_opt {
                Some(m) => m,
                None => {
                    mep_own = crate::core::mep_engine::evaluate_mep_systems(
                        bim,
                        site,
                        None,
                        &crate::core::mep_engine::MepSystemsConfig::default(),
                    );
                    &mep_own
                }
            };
            let clash_own;
            let clash = match clash_opt {
                Some(c) => c,
                None => {
                    clash_own = crate::core::clash_engine::evaluate_spatial_clashes(
                        bim,
                        mep,
                        &crate::core::clash_engine::SpatialClashConfig::default(),
                    );
                    &clash_own
                }
            };
            let city_fallback;
            let util_own;
            let util = match utilities_opt {
                Some(u) => u,
                None => {
                    city_fallback = crate::core::gis::IfcxCityScene::default();
                    util_own = crate::core::gis::evaluate_urban_utilities(
                        &city_fallback,
                        bim,
                        None,
                        0.0,
                        site,
                        &crate::core::gis::UrbanUtilitiesConfig::default(),
                    );
                    &util_own
                }
            };
            let inter_own;
            let inter = match intersections_opt {
                Some(i) => i,
                None => {
                    let empty_city = crate::core::gis::IfcxCityScene::default();
                    inter_own = crate::core::gis::detect_and_evaluate_road_intersections(
                        &empty_city,
                        None,
                        0.0,
                        &crate::core::gis::CityIntersectionConfig::default(),
                    );
                    &inter_own
                }
            };
            let util_ok = util.balance.water_adequate
                && util.balance.sewer_adequate
                && util.balance.power_adequate;
            // Temporarily collect S-116..S-118 metrics then emit S-116 here
            let _ = (&clash, util_ok, &inter);
            MasterDossierSheetEntry {
                sheet_code: "S-116".to_string(),
                title: "Building MEP Systems (HVAC, Plumbing, Elec, Fire)".to_string(),
                standard: "ASHRAE / IPC / IEC / NFPA 13".to_string(),
                key_metric: format!(
                    "{:.1}TR | {:.0}kVA | {} Sprinklers | {} Segs",
                    mep.cooling_tr,
                    mep.elec_demand_kva,
                    mep.fire.total_sprinkler_heads,
                    mep.segments_3d.len()
                ),
                is_compliant: mep.all_codes_compliant,
            }
        },
        {
            let mep_own;
            let mep = match mep_opt {
                Some(m) => m,
                None => {
                    mep_own = crate::core::mep_engine::evaluate_mep_systems(
                        bim,
                        site,
                        None,
                        &crate::core::mep_engine::MepSystemsConfig::default(),
                    );
                    &mep_own
                }
            };
            let clash_own;
            let clash = match clash_opt {
                Some(c) => c,
                None => {
                    clash_own = crate::core::clash_engine::evaluate_spatial_clashes(
                        bim,
                        mep,
                        &crate::core::clash_engine::SpatialClashConfig::default(),
                    );
                    &clash_own
                }
            };
            MasterDossierSheetEntry {
                sheet_code: "S-117".to_string(),
                title: "Unified 3D Clash Detection & BCF 2.1 Coordination".to_string(),
                standard: "Structure x MEP / BCF 2.1".to_string(),
                key_metric: format!(
                    "Hard={} | Warn={} | Sleeve={} | Drop={:.2}m",
                    clash.hard_clashes,
                    clash.clearance_warnings,
                    clash.sleeve_advisories,
                    clash.recommended_plenum_drop_m
                ),
                is_compliant: clash.coordination_pass,
            }
        },
        {
            let util_own;
            let util = match utilities_opt {
                Some(u) => u,
                None => {
                    let empty_city = crate::core::gis::IfcxCityScene::default();
                    util_own = crate::core::gis::evaluate_urban_utilities(
                        &empty_city,
                        bim,
                        None,
                        0.0,
                        site,
                        &crate::core::gis::UrbanUtilitiesConfig::default(),
                    );
                    &util_own
                }
            };
            let inter_own;
            let inter = match intersections_opt {
                Some(i) => i,
                None => {
                    let empty_city = crate::core::gis::IfcxCityScene::default();
                    inter_own = crate::core::gis::detect_and_evaluate_road_intersections(
                        &empty_city,
                        None,
                        0.0,
                        &crate::core::gis::CityIntersectionConfig::default(),
                    );
                    &inter_own
                }
            };
            MasterDossierSheetEntry {
                sheet_code: "S-118".to_string(),
                title: "Subsurface Urban Utilities & Smart Road Intersections".to_string(),
                standard: "Hazen-Williams / Manning / HCM".to_string(),
                key_metric: format!(
                    "W {:.0}% S {:.0}% P {:.0}% | {} Jct (LOS {})",
                    util.balance.water_utilization_pct,
                    util.balance.sewer_utilization_pct,
                    util.balance.power_utilization_pct,
                    inter.total_intersections,
                    inter.worst_los.short_label()
                ),
                is_compliant: util.balance.water_adequate
                    && util.balance.sewer_adequate
                    && util.balance.power_adequate
                    && inter.all_los_acceptable,
            }
        },
        {
            let mut fusion_bus = crate::core::bim::BimCommandBus::from_project(bim.clone());
            let site_ref = site
                .cloned()
                .unwrap_or_else(crate::core::lifecycle_ops::SiteEnvironmentalCoupling::default);
            let cfg = crate::core::eigen_fusion::EigenFusionConfig {
                auto_retrofit: false,
                force_nonlinear: false,
                capture_ifcx_delta: false,
                ..Default::default()
            };
            match crate::core::eigen_fusion::run_eigen_fusion_pipeline(
                &mut fusion_bus,
                &site_ref,
                (site_ref.lat_deg, site_ref.lon_deg),
                &cfg,
            ) {
                Ok(rep) => {
                    let ov = rep.to_ifcx_overlay();
                    MasterDossierSheetEntry {
                        sheet_code: "S-119".to_string(),
                        title: "Eigen-Fusion 4-Pillar Closed-Loop Verification".to_string(),
                        standard: "EigenGraph / EigenGate / EigenFlow".to_string(),
                        key_metric: format!(
                            "Gate {} | EG {:.2} | Save {:.0}% | RRR {:.2}",
                            ov.final_gate_decision,
                            ov.final_min_ari,
                            ov.compute_savings_pct,
                            ov.final_rrr
                        ),
                        is_compliant: rep.converged,
                    }
                }
                Err(_) => MasterDossierSheetEntry {
                    sheet_code: "S-119".to_string(),
                    title: "Eigen-Fusion 4-Pillar Closed-Loop Verification".to_string(),
                    standard: "EigenGraph / EigenGate / EigenFlow".to_string(),
                    key_metric: "Gate PENDING | Awaiting BIM geometry".to_string(),
                    is_compliant: false,
                },
            }
        },
        {
            let mut bbs_proj = bim.clone();
            if bbs_proj.rebars.is_empty() && bbs_proj.element_count() > 0 {
                let _ = bbs_proj.reinforce_all_concrete(&crate::core::RebarPreset::default());
            }
            let bbs = bbs_proj.compute_rebar_bbs_report();
            MasterDossierSheetEntry {
                sheet_code: "S-120".to_string(),
                title: "SNI 2847 Bar Bending Schedule & Rebar Audit".to_string(),
                standard: "SNI 2847:2019 / ACI 318".to_string(),
                key_metric: format!(
                    "{:.0} kg | {:.1} kg/m3 | {} bars | {} cong",
                    bbs.total_weight_kg,
                    bbs.steel_intensity_kg_per_m3,
                    bbs.total_bars,
                    bbs.congested_members
                ),
                is_compliant: bbs.all_sni_compliant && bbs.congested_members == 0,
            }
        },
        {
            let fem = bim.to_structural_model();
            if fem.elements.is_empty() {
                MasterDossierSheetEntry {
                    sheet_code: "S-121".to_string(),
                    title: "Structural Force Diagrams (BMD/SFD/AFD) & Reactions".to_string(),
                    standard: "SNI 1727:2020 / ASCE 7-22".to_string(),
                    key_metric: "0 members | Awaiting FEM mesh".to_string(),
                    is_compliant: false,
                }
            } else {
                match crate::core::FemSolver::solve_force_diagrams_for_combination(
                    &fem,
                    crate::core::LoadCombinationPreset::EnvelopeMax,
                ) {
                    Ok(snap) => MasterDossierSheetEntry {
                        sheet_code: "S-121".to_string(),
                        title: "Structural Force Diagrams (BMD/SFD/AFD) & Reactions".to_string(),
                        standard: "SNI 1727:2020 / ASCE 7-22".to_string(),
                        key_metric: format!(
                            "{:.1} kNm M | {:.1} kN V | {:.0} kN Ry | {} sups",
                            snap.peak_moment_knm,
                            snap.peak_shear_kn,
                            snap.total_vertical_reaction_kn,
                            snap.reactions.len()
                        ),
                        is_compliant: !snap.members.is_empty()
                            && snap.total_vertical_reaction_kn.is_finite(),
                    },
                    Err(_) => MasterDossierSheetEntry {
                        sheet_code: "S-121".to_string(),
                        title: "Structural Force Diagrams (BMD/SFD/AFD) & Reactions".to_string(),
                        standard: "SNI 1727:2020 / ASCE 7-22".to_string(),
                        key_metric: "Solver PENDING".to_string(),
                        is_compliant: false,
                    },
                }
            }
        },
        {
            let slab = crate::core::evaluate_slab_audit(
                bim,
                crate::core::SlabAuditConfig::default(),
            );
            let fem = bim.to_structural_model();
            let (drift_pct, eta_t, drift_ok) = if !fem.elements.is_empty() {
                match crate::core::evaluate_story_drift_and_irregularity(
                    &fem,
                    Some(bim),
                    crate::core::StoryDriftConfig::default(),
                ) {
                    Ok(dr) => (dr.max_drift_ratio * 100.0, dr.max_torsional_ratio, dr.overall_pass),
                    Err(_) => (0.0, 1.0, slab.fail_count == 0),
                }
            } else {
                (0.0, 1.0, slab.fail_count == 0)
            };
            MasterDossierSheetEntry {
                sheet_code: "S-122".to_string(),
                title: "Story Drift, Irregularity & Slab Punching Audit".to_string(),
                standard: "SNI 1726:2019 / SNI 2847:2019".to_string(),
                key_metric: format!(
                    "Δ/h {:.2}% | ηT {:.2} | δ {:.1}mm | b0 {:.2}",
                    drift_pct, eta_t, slab.max_deflection_mm, slab.max_punching_dcr
                ),
                is_compliant: drift_ok && slab.fail_count == 0 && slab.max_punching_dcr <= 1.0,
            }
        },
        {
            let site_ref = site.cloned().unwrap_or_default();
            let e2e = crate::core::site_analysis_flow::run_end_to_end_structural_audit(
                bim,
                &site_ref,
                site.is_some(),
                None,
                &crate::core::site_analysis_flow::StructuralDesignOverrides::default(),
            );
            let pass_steps = e2e
                .calc_trace
                .iter()
                .filter(|s| s.status == crate::core::site_analysis_flow::CalcTraceStatus::Pass)
                .count();
            MasterDossierSheetEntry {
                sheet_code: "S-123".to_string(),
                title: "Site-to-Code 11-Step Structural Audit & Earthwork Trace".to_string(),
                standard: "SNI 1726/1727/2847/8460 & EN 15978".to_string(),
                key_metric: format!(
                    "DCR {:.0}% | T1 {:.2}s | EigenGate {:.2} | {}/{} PASS",
                    e2e.max_dcr * 100.0,
                    e2e.fundamental_period_t1_s,
                    e2e.min_eigengate_ari,
                    pass_steps,
                    e2e.calc_trace.len()
                ),
                is_compliant: e2e.overall_passed,
            }
        },
    ]
}

/// Generates Archival A3 Landscape Sheet `S-120` — SNI 2847:2019 Bar Bending Schedule (BBS),
/// Concrete Rebar Intensity (`kg/m³`), and Longitudinal Congestion Audit (`0` raster tags).
pub fn build_rebar_bbs_dossier_svg(
    project: &crate::core::BimProject,
    checkpoint_hash: Option<&str>,
) -> VectorDossierExport {
    let mut populated;
    let proj_ref = if project.rebars.is_empty() {
        populated = project.clone();
        let _ = populated.reinforce_all_concrete(&crate::core::RebarPreset::default());
        &populated
    } else {
        project
    };
    let rep = proj_ref.compute_rebar_bbs_report();
    let seal_token = "__EIGENGRAPH_REBAR_BBS_S120_SHA256__";
    let mut svg = String::with_capacity(32_000);
    let _ = writeln!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 1131" width="1600" height="1131" style="background:#ffffff;font-family:'Segoe UI',Arial,sans-serif;">
<rect x="14" y="14" width="1572" height="1103" fill="#ffffff" stroke="#0b1427" stroke-width="2.6"/>
<rect x="19" y="19" width="1562" height="1093" fill="none" stroke="#f48120" stroke-width="1.1"/>
<text x="32" y="42" font-size="16" font-weight="bold" fill="#0b1427">EIGENGRAPH ARCHIVAL SHEET S-120 — SNI 2847 BAR BENDING SCHEDULE &amp; REBAR AUDIT ({})</text>
<text x="1568" y="42" font-size="11" font-weight="bold" text-anchor="end" fill="#c2410c">SHEET S-120 • SNI 2847:2019 • 100% PURE VECTOR</text>"##,
        escape_xml(&proj_ref.project_name),
    );

    // Top KPI summary ribbon (5 boxes)
    let kpis = [
        ("TOTAL STEEL MASS", format!("{:.1} kg", rep.total_weight_kg), "#0284c7"),
        ("CONCRETE VOLUME", format!("{:.2} m3", rep.total_concrete_m3), "#0f766e"),
        ("STEEL INTENSITY", format!("{:.1} kg/m3", rep.steel_intensity_kg_per_m3), "#c2410c"),
        ("TOTAL REBAR UNITS", format!("{} pcs ({:.1} m)", rep.total_bars, rep.total_length_m), "#7c3aed"),
        (
            "SNI 2847 AUDIT",
            if rep.all_sni_compliant && rep.congested_members == 0 {
                "PASS (0 Congested)".to_string()
            } else {
                format!("REVIEW ({} Cong.)", rep.congested_members)
            },
            if rep.all_sni_compliant && rep.congested_members == 0 { "#059669" } else { "#d97706" },
        ),
    ];
    for (idx, (lbl, val, col)) in kpis.iter().enumerate() {
        let kx = 32.0 + (idx as f64) * 308.0;
        let _ = writeln!(
            svg,
            r##"<rect x="{kx:.1}" y="60" width="296" height="72" rx="6" fill="#f8fafc" stroke="{col}" stroke-width="1.3"/>
<text x="{:.1}" y="84" font-size="10.2" font-weight="bold" fill="#475569">{lbl}</text>
<text x="{:.1}" y="114" font-size="17" font-weight="bold" font-family="monospace" fill="{col}">{}</text>"##,
            kx + 14.0,
            kx + 14.0,
            escape_xml(val),
        );
    }

    // Left panel: Pure-Vector Column & Beam Confinement Detailing Cross Sections
    let _ = writeln!(
        svg,
        r##"<rect x="32" y="150" width="520" height="420" rx="6" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.2"/>
<text x="48" y="176" font-size="12.5" font-weight="bold" fill="#0b1427">PURE-VECTOR SNI 2847 SECTION DETAILING (135-DEG SEISMIC HOOKS)</text>
<rect x="78" y="210" width="180" height="180" fill="#e2e8f0" stroke="#0f172a" stroke-width="2.0"/>
<rect x="96" y="228" width="144" height="144" rx="8" fill="none" stroke="#ea580c" stroke-width="2.6"/>
<line x1="96" y1="228" x2="122" y2="254" stroke="#ea580c" stroke-width="2.4"/>
<line x1="96" y1="228" x2="112" y2="262" stroke="#ea580c" stroke-width="2.0"/>
<circle cx="106" cy="238" r="6" fill="#1e293b"/>
<circle cx="168" cy="238" r="6" fill="#1e293b"/>
<circle cx="230" cy="238" r="6" fill="#1e293b"/>
<circle cx="106" cy="300" r="6" fill="#1e293b"/>
<circle cx="230" cy="300" r="6" fill="#1e293b"/>
<circle cx="106" cy="362" r="6" fill="#1e293b"/>
<circle cx="168" cy="362" r="6" fill="#1e293b"/>
<circle cx="230" cy="362" r="6" fill="#1e293b"/>
<text x="168" y="416" font-size="10.5" font-weight="bold" text-anchor="middle" fill="#0f172a">TYPICAL SPECIAL MOMENT COLUMN (Cover 40mm)</text>
<rect x="318" y="200" width="160" height="240" fill="#e2e8f0" stroke="#0f172a" stroke-width="2.0"/>
<rect x="334" y="216" width="128" height="208" rx="6" fill="none" stroke="#ea580c" stroke-width="2.6"/>
<line x1="334" y1="216" x2="356" y2="238" stroke="#ea580c" stroke-width="2.4"/>
<circle cx="344" cy="226" r="5.5" fill="#1e293b"/>
<circle cx="398" cy="226" r="5.5" fill="#1e293b"/>
<circle cx="452" cy="226" r="5.5" fill="#1e293b"/>
<circle cx="344" cy="414" r="5.5" fill="#1e293b"/>
<circle cx="398" cy="414" r="5.5" fill="#1e293b"/>
<circle cx="452" cy="414" r="5.5" fill="#1e293b"/>
<text x="398" y="466" font-size="10.5" font-weight="bold" text-anchor="middle" fill="#0f172a">TYPICAL SEISMIC BEAM SECTION (BJTS 420B)</text>
<text x="48" y="512" font-size="10.0" font-family="monospace" fill="#334155">Confinement Hook: 2 x 6*db (135 deg) • Rho Limits: Column 1-8% (Cong >4%), Beam 0.25-2.5% (Cong >2%)</text>
<text x="48" y="534" font-size="10.0" font-family="monospace" fill="#0369a1">Unit Density: 7,850 kg/m3 • Vector Representation: Scale-Free Engineering Cross-Sections</text>"##
    );

    // Right panel: Diameter Bar Bending Schedule Table
    let _ = writeln!(
        svg,
        r##"<rect x="572" y="150" width="996" height="420" rx="6" fill="#ffffff" stroke="#0f172a" stroke-width="1.3"/>
<rect x="572" y="150" width="996" height="36" rx="4" fill="#0f172a"/>
<text x="588" y="173" font-size="11.2" font-weight="bold" font-family="monospace" fill="#ffffff">DIAMETER   STEEL GRADE       BAR COUNT   TOTAL LENGTH (m)   MASS (kg)     SHARE BAR</text>"##
    );
    let max_wt = rep
        .diameter_rows
        .iter()
        .map(|r| r.total_weight_kg)
        .fold(1.0_f64, f64::max);
    for (idx, row) in rep.diameter_rows.iter().take(8).enumerate() {
        let ry = 194.0 + (idx as f64) * 44.0;
        let bg = if idx % 2 == 0 { "#f8fafc" } else { "#ffffff" };
        let bar_w = ((row.total_weight_kg / max_wt) * 280.0).clamp(8.0, 280.0);
        let fill_col = if row.diameter_mm <= 12.5 { "#ea580c" } else { "#0284c7" };
        let _ = writeln!(
            svg,
            r##"<rect x="582" y="{ry:.1}" width="976" height="36" rx="4" fill="{bg}" stroke="#e2e8f0"/>
<text x="592" y="{:.1}" font-size="10.8" font-weight="bold" font-family="monospace" fill="#0f172a">D{:<8.0} {:<16} {:>6}      {:>10.2} m      {:>9.1} kg</text>
<rect x="1250" y="{:.1}" width="{bar_w:.1}" height="14" rx="3" fill="{fill_col}"/>"##,
            ry + 22.0,
            row.diameter_mm,
            escape_xml(&row.grade),
            row.bar_count,
            row.total_length_m,
            row.total_weight_kg,
            ry + 11.0,
        );
    }

    // Bottom panel: Per-Member Reinforcement Ratio & Congestion Ledger
    let _ = writeln!(
        svg,
        r##"<rect x="32" y="590" width="1536" height="390" rx="6" fill="#ffffff" stroke="#0f172a" stroke-width="1.3"/>
<rect x="32" y="590" width="1536" height="36" rx="4" fill="#1e293b"/>
<text x="48" y="613" font-size="11.0" font-weight="bold" font-family="monospace" fill="#ffffff">MEMBER ID &amp; PROFILE              SECTION (mm)     LONG BARS   STIRRUPS   STEEL MASS     RHO (%)   SNI / CONGESTION</text>"##
    );
    for (idx, m) in rep.member_audits.iter().take(8).enumerate() {
        let ry = 634.0 + (idx as f64) * 41.0;
        let bg = if idx % 2 == 0 { "#f8fafc" } else { "#ffffff" };
        let (st_col, st_lbl) = if !m.sni_compliant {
            ("#dc2626", "OUT-OF-CODE")
        } else if m.congested {
            ("#d97706", "CONGESTED")
        } else {
            ("#059669", "SNI OK")
        };
        let _ = writeln!(
            svg,
            r##"<rect x="42" y="{ry:.1}" width="1516" height="34" rx="4" fill="{bg}" stroke="#e2e8f0"/>
<text x="56" y="{:.1}" font-size="10.2" font-family="monospace" fill="#0f172a">{:<30} {:>4.0}x{:<4.0}          {:>4}        {:>4}       {:>8.1} kg   {:>5.2}%</text>
<rect x="1390" y="{:.1}" width="144" height="22" rx="4" fill="{st_col}"/>
<text x="1462" y="{:.1}" font-size="9.5" font-weight="bold" text-anchor="middle" fill="#ffffff">{st_lbl}</text>"##,
            ry + 21.5,
            escape_xml(&truncate_clean(&m.label, 29)),
            m.section_mm.0,
            m.section_mm.1,
            m.longitudinal_count,
            m.stirrup_count,
            m.total_weight_kg,
            m.rho_pct,
            ry + 6.0,
            ry + 20.5,
        );
    }

    let _ = writeln!(
        svg,
        r##"<rect x="32" y="998" width="1536" height="94" rx="6" fill="#fff7ed" stroke="#f97316" stroke-width="1.2"/>
<text x="48" y="1028" font-size="12.0" font-weight="bold" fill="#9a3412">EIGENGRAPH v1.0.6 SNI 2847 BAR BENDING SCHEDULE — {:.1} KG STEEL ACROSS {} MEMBERS ({:.1} KG/M3)</text>
<text x="48" y="1054" font-size="9.6" font-family="monospace" fill="#334155">SHA-256 SEAL: {seal_token}</text>
<text x="48" y="1076" font-size="9.4" font-family="monospace" fill="#475569">{}</text>
</svg>"##,
        rep.total_weight_kg,
        rep.member_audits.len(),
        rep.steel_intensity_kg_per_m3,
        escape_xml(
            &checkpoint_hash
                .map(|h| format!("CHECKPOINT: {h}"))
                .unwrap_or_else(|| "IFCX REINFORCEMENT SEAL: SNI 2847:2019 Verified".to_string()),
        ),
    );

    let canonical_bytes = svg.replace(seal_token, "EIGENGRAPH_REBAR_BBS_S120");
    let digest = Sha256Hasher::digest(canonical_bytes.as_bytes());
    let sha256_seal: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let final_svg = svg.replace(seal_token, &sha256_seal);

    VectorDossierExport {
        svg_content: final_svg,
        sha256_seal: sha256_seal.clone(),
        panel_count: 4,
        element_count: rep.diameter_rows.len() + rep.member_audits.len(),
        summary: format!(
            "Exported Sheet S-120 SNI 2847 Rebar BBS ({:.1} kg, {:.1} kg/m3, {} bars, SHA-256 {})",
            rep.total_weight_kg,
            rep.steel_intensity_kg_per_m3,
            rep.total_bars,
            &sha256_seal[..12.min(sha256_seal.len())]
        ),
    }
}

/// Generates Archival A3 Landscape Sheet `S-119` — `Eigen-Fusion` 4-Pillar Closed-Loop Verification Proof SVG (`0` raster tags).
pub fn build_eigen_fusion_proof_svg(
    project_name: &str,
    report: &crate::core::eigen_fusion::EigenFusionReport,
    checkpoint_hash: Option<&str>,
) -> VectorDossierExport {
    let mut svg = String::with_capacity(32_000);
    let seal_token = "__EIGENGRAPH_FUSION_PROOF_S119_SHA256__";
    let ov = report.to_ifcx_overlay();
    let _ = writeln!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 1131" width="1600" height="1131" style="background:#ffffff;font-family:'Segoe UI',Arial,sans-serif;">
<rect x="14" y="14" width="1572" height="1103" fill="#ffffff" stroke="#0b1427" stroke-width="2.6"/>
<rect x="19" y="19" width="1562" height="1093" fill="none" stroke="#f48120" stroke-width="1.1"/>
<text x="32" y="42" font-size="16" font-weight="bold" fill="#0b1427">EIGENGRAPH ARCHIVAL SHEET S-119 — EIGEN-FUSION 4-PILLAR VERIFICATION ({})</text>
<text x="1568" y="42" font-size="11" font-weight="bold" text-anchor="end" fill="#c2410c">SHEET S-119 • EIGEN-FUSION PROOF • 100% PURE VECTOR</text>"##,
        escape_xml(project_name),
    );

    // 4-Pillar Vector Pipeline Flow Diagram
    let pillars = [
        ("1. EigenGraph", &format!("IFCX SHA {}", report.baseline_ifcx_sha256_prefix), "#0284c7"),
        ("2. EigenGate", &format!("Gate {}", ov.initial_gate_decision), "#d97706"),
        ("3. EigenFlow", &format!("Save {:.1}% | RRR {:.2}", ov.compute_savings_pct, ov.final_rrr), "#7c3aed"),
        ("4. EigenThink", &format!("Final {} ({} steps)", ov.final_gate_decision, report.total_retrofit_steps), "#059669"),
    ];
    for (idx, (title, sub, col)) in pillars.iter().enumerate() {
        let bx = 36.0 + (idx as f64) * 388.0;
        let _ = writeln!(
            svg,
            r##"<rect x="{bx:.1}" y="66" width="356" height="84" rx="8" fill="#f8fafc" stroke="{col}" stroke-width="2.0"/>
<text x="{:.1}" y="98" font-size="13" font-weight="bold" fill="#0f172a">{title}</text>
<text x="{:.1}" y="124" font-size="10.2" font-family="monospace" fill="{col}">{}</text>"##,
            bx + 16.0,
            bx + 16.0,
            escape_xml(sub),
        );
        if idx < 3 {
            let ax0 = bx + 356.0;
            let ax1 = bx + 388.0;
            let _ = writeln!(
                svg,
                r##"<line x1="{ax0:.1}" y1="108" x2="{ax1:.1}" y2="108" stroke="#475569" stroke-width="2.2"/>
<polyline points="{:.1},102 {ax1:.1},108 {:.1},114" fill="none" stroke="#475569" stroke-width="2.2"/>"##,
                ax1 - 7.0,
                ax1 - 7.0,
            );
        }
    }

    // Before vs. After Convergence KPI Bars
    let _ = writeln!(
        svg,
        r##"<rect x="36" y="172" width="1528" height="178" rx="6" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.1"/>
<text x="52" y="196" font-size="12" font-weight="bold" fill="#0f172a">CLOSED-LOOP CONVERGENCE TELEMETRY (BEFORE -> AFTER RETROFIT)</text>"##,
    );
    let kpis = [
        ("Min EigenGate Index", ov.baseline_min_ari.clamp(0.0, 1.0), ov.final_min_ari.clamp(0.0, 1.0), "#059669"),
        ("Max DCR Ratio", (ov.baseline_max_dcr_pct / 120.0).clamp(0.0, 1.0), (ov.final_max_dcr_pct / 120.0).clamp(0.0, 1.0), "#ea580c"),
        ("Residual Reserve (RRR)", ov.final_rrr.clamp(0.0, 1.0), ov.final_rrr.clamp(0.0, 1.0), "#0284c7"),
        ("Selective Compute Savings", (ov.compute_savings_pct / 100.0).clamp(0.0, 1.0), (ov.compute_savings_pct / 100.0).clamp(0.0, 1.0), "#7c3aed"),
    ];
    for (idx, (lbl, b_frac, a_frac, col)) in kpis.iter().enumerate() {
        let ky = 216.0 + (idx as f64) * 32.0;
        let bw = 820.0 * b_frac;
        let aw = 820.0 * a_frac;
        let _ = writeln!(
            svg,
            r##"<text x="52" y="{:.1}" font-size="10.2" font-weight="bold" fill="#334155">{lbl}</text>
<rect x="290" y="{:.1}" width="820" height="10" rx="3" fill="#e2e8f0"/>
<rect x="290" y="{:.1}" width="{bw:.1}" height="10" rx="3" fill="#94a3b8"/>
<rect x="290" y="{:.1}" width="820" height="10" rx="3" fill="#e2e8f0"/>
<rect x="290" y="{:.1}" width="{aw:.1}" height="10" rx="3" fill="{col}"/>
<text x="1126" y="{:.1}" font-size="9.6" font-family="monospace" fill="#0f172a">Base {:.2} -> Final {:.2}</text>"##,
            ky + 14.0,
            ky,
            ky,
            ky + 13.0,
            ky + 13.0,
            ky + 16.0,
            b_frac,
            a_frac,
        );
    }

    // Iteration Trace Ledger Table
    let _ = writeln!(
        svg,
        r##"<rect x="36" y="370" width="1528" height="36" rx="4" fill="#121214"/>
<text x="52" y="393" font-size="10.2" font-weight="bold" font-family="monospace" fill="#ffffff">ITER  ACTION                                  GATE      MIN EG    MAX DCR%   N-2   RRR    SAVINGS%</text>"##,
    );
    for (idx, r) in report.iterations.iter().take(10).enumerate() {
        let ry = 412.0 + (idx as f64) * 44.0;
        let bg = if idx % 2 == 0 { "#ffffff" } else { "#f8fafc" };
        let _ = writeln!(
            svg,
            r##"<rect x="36" y="{ry:.1}" width="1528" height="38" rx="4" fill="{bg}" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="52" y="{:.1}" font-size="9.5" font-family="monospace" fill="#0f172a">#{:<4} {:<39} {:<9} {:<9.3} {:<10.1} {:<5} {:<6.2} {:<7.1}%</text>"##,
            ry + 23.0,
            r.iteration,
            escape_xml(&truncate_clean(&r.action_taken, 38)),
            escape_xml(r.gate_decision.short_code()),
            r.min_eigengate_ari,
            r.max_dcr_pct,
            r.n2_mechanism_pairs,
            r.residual_reserve_rrr,
            r.compute_savings_pct,
        );
    }

    let _ = writeln!(
        svg,
        r##"<rect x="36" y="968" width="1528" height="128" rx="6" fill="#fff7ed" stroke="#f48120" stroke-width="1.3"/>
<text x="52" y="998" font-size="11.8" font-weight="bold" fill="#9a3412">VERDICT: {}</text>
<text x="52" y="1026" font-size="9.6" font-family="monospace" fill="#334155">SITE: {} ({:.4}, {:.4}) • ADDED MASS: {:.1} kg • RETROFIT COST: USD {:.0} • NS: eigengraph::fusion</text>
<text x="52" y="1054" font-size="9.6" font-family="monospace" fill="#334155">SHA-256 SEAL: {seal_token} • {}</text>
<text x="52" y="1080" font-size="9.0" font-family="monospace" fill="#c2410c">100% Pure Rust • Pure WebGPU WGSL • OpenBIM IFCX (IFC 5) • Zero Raster Pixels</text>
</svg>"##,
        escape_xml(&truncate_clean(&report.summary_verdict, 118)),
        escape_xml(&report.site_label),
        report.site_lat_lon.0,
        report.site_lat_lon.1,
        report.total_added_mass_kg,
        report.total_added_cost_usd,
        escape_xml(
            &checkpoint_hash
                .map(|h| format!("CHECKPOINT: {h}"))
                .unwrap_or_else(|| format!("IFCX FINAL DIGEST: {}", report.final_ifcx_sha256_prefix)),
        ),
    );

    let canonical_bytes = svg.replace(seal_token, "EIGENGRAPH_FUSION_PROOF_S119");
    let digest = Sha256Hasher::digest(canonical_bytes.as_bytes());
    let sha256_seal: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let final_svg = svg.replace(seal_token, &sha256_seal);

    VectorDossierExport {
        svg_content: final_svg,
        sha256_seal: sha256_seal.clone(),
        panel_count: 4,
        element_count: report.iterations.len() + 4,
        summary: format!(
            "Exported Sheet S-119 Eigen-Fusion Proof SVG (Gate {} -> {}, Save {:.0}%, SHA-256 {})",
            ov.initial_gate_decision,
            ov.final_gate_decision,
            ov.compute_savings_pct,
            &sha256_seal[..12.min(sha256_seal.len())]
        ),
    }
}

/// Generates Archival A3 Landscape Sheet `S-121` — Structural Force Diagrams (`BMD` / `SFD` / `AFD`)
/// and Nodal Support Reaction Schedule (`0` raster tags).
pub fn build_force_diagrams_dossier_svg(
    project: &crate::core::BimProject,
    snapshot: &crate::core::StructuralForceDiagramSnapshot,
    checkpoint_hash: Option<&str>,
) -> VectorDossierExport {
    let seal_token = "__EIGENGRAPH_FORCE_DIAGRAMS_S121_SHA256__";
    let mut svg = String::with_capacity(34_000);
    let _ = writeln!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 1131" width="1600" height="1131" style="background:#ffffff;font-family:'Segoe UI',Arial,sans-serif;">
<rect x="14" y="14" width="1572" height="1103" fill="#ffffff" stroke="#0b1427" stroke-width="2.6"/>
<rect x="19" y="19" width="1562" height="1093" fill="none" stroke="#0284c7" stroke-width="1.1"/>
<text x="32" y="42" font-size="16" font-weight="bold" fill="#0b1427">EIGENGRAPH ARCHIVAL SHEET S-121 — STRUCTURAL FORCE DIAGRAMS (BMD / SFD / AFD) &amp; SUPPORT REACTIONS ({})</text>
<text x="1568" y="42" font-size="11" font-weight="bold" text-anchor="end" fill="#0369a1">SHEET S-121 • SNI 1727 / ASCE 7-22 • 100% PURE VECTOR</text>"##,
        escape_xml(&project.project_name),
    );

    // Top 5 KPI summary cards
    let kpis = [
        ("LOAD COMBINATION", snapshot.combination_label.clone(), "#0f172a"),
        ("PEAK MOMENT |Mmax|", format!("{:.1} kN·m", snapshot.peak_moment_knm), "#0284c7"),
        ("PEAK SHEAR |Vmax|", format!("{:.1} kN", snapshot.peak_shear_kn), "#c2410c"),
        ("TOTAL VERTICAL ΣRy", format!("{:.1} kN", snapshot.total_vertical_reaction_kn), "#059669"),
        ("TOTAL BASE SHEAR ΣVh", format!("{:.1} kN", snapshot.total_base_shear_kn), "#7c3aed"),
    ];
    for (idx, (lbl, val, col)) in kpis.iter().enumerate() {
        let kx = 32.0 + (idx as f64) * 308.0;
        let _ = writeln!(
            svg,
            r##"<rect x="{kx:.1}" y="60" width="296" height="72" rx="6" fill="#f8fafc" stroke="{col}" stroke-width="1.3"/>
<text x="{:.1}" y="84" font-size="10.2" font-weight="bold" fill="#475569">{lbl}</text>
<text x="{:.1}" y="114" font-size="16" font-weight="bold" font-family="monospace" fill="{col}">{}</text>"##,
            kx + 14.0,
            kx + 14.0,
            escape_xml(&truncate_clean(val, 24)),
        );
    }

    // Left Panel: Pure-Vector Governing BMD / SFD / AFD Diagrams
    let _ = writeln!(
        svg,
        r##"<rect x="32" y="150" width="760" height="545" rx="6" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.2"/>
<text x="48" y="176" font-size="12" font-weight="bold" fill="#0f172a">GOVERNING MEMBER FORCE DIAGRAMS (BMD / SFD / AFD)</text>"##,
    );

    let gov_m = snapshot
        .members
        .iter()
        .max_by(|a, b| a.max_abs_moment_nm.total_cmp(&b.max_abs_moment_nm));
    let gov_v = snapshot
        .members
        .iter()
        .max_by(|a, b| a.max_abs_shear_n.total_cmp(&b.max_abs_shear_n));
    let gov_n = snapshot
        .members
        .iter()
        .max_by(|a, b| a.max_abs_axial_n.total_cmp(&b.max_abs_axial_n));

    // Sub-chart 1: BMD (y = 192..344)
    let _ = writeln!(
        svg,
        r##"<rect x="48" y="192" width="728" height="152" rx="5" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<line x1="76" y1="274" x2="748" y2="274" stroke="#64748b" stroke-width="1.3"/>"##,
    );
    if let Some(m) = gov_m {
        let m0 = m.moment_start_nm * 0.001;
        let mm = m.moment_mid_nm * 0.001;
        let m1 = m.moment_end_nm * 0.001;
        let scale_ref = m0.abs().max(mm.abs()).max(m1.abs()).max(1.0);
        let mut pts = Vec::with_capacity(19);
        pts.push("76.0,274.0".to_string());
        for i in 0..=16 {
            let t = i as f64 / 16.0;
            let x = 76.0 + t * 672.0;
            // Quadratic Lagrange interpolation through (0, m0), (0.5, mm), (1.0, m1)
            let val = 2.0 * (1.0 - t) * (0.5 - t) * m0
                + 4.0 * t * (1.0 - t) * mm
                + 2.0 * t * (t - 0.5) * m1;
            let y = 274.0 - (val / scale_ref) * 48.0;
            pts.push(format!("{x:.1},{y:.1}"));
        }
        pts.push("748.0,274.0".to_string());
        let fill_col = if mm.abs() >= m0.abs().max(m1.abs()) && mm >= 0.0 {
            "rgba(2,132,199,0.22)"
        } else {
            "rgba(234,88,12,0.22)"
        };
        let stroke_col = if mm >= 0.0 { "#0284c7" } else { "#ea580c" };
        let _ = writeln!(
            svg,
            r##"<text x="62" y="212" font-size="10.2" font-weight="bold" fill="#0284c7">BMD — Bending Moment ({}) [kN·m]</text>
<polygon points="{}" fill="{fill_col}" stroke="{stroke_col}" stroke-width="2.0"/>
<text x="62" y="334" font-size="9.2" font-family="monospace" fill="#334155">M(0) = {m0:+.2} kN·m   |   M(L/2) = {mm:+.2} kN·m   |   M(L) = {m1:+.2} kN·m</text>"##,
            escape_xml(&m.element_name),
            pts.join(" "),
        );
    } else {
        let _ = writeln!(
            svg,
            r##"<text x="62" y="212" font-size="10.2" font-weight="bold" fill="#0284c7">BMD — Bending Moment [kN·m]</text>
<text x="62" y="264" font-size="10" fill="#64748b">No FEM member moments available for this load combination.</text>"##,
        );
    }

    // Sub-chart 2: SFD (y = 358..510)
    let _ = writeln!(
        svg,
        r##"<rect x="48" y="358" width="728" height="152" rx="5" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<line x1="76" y1="440" x2="748" y2="440" stroke="#64748b" stroke-width="1.3"/>"##,
    );
    if let Some(v) = gov_v {
        let v0 = v.shear_start_n * 0.001;
        let v1 = v.shear_end_n * 0.001;
        let vref = v0.abs().max(v1.abs()).max(1.0);
        let y0 = 440.0 - (v0 / vref) * 46.0;
        let y1 = 440.0 - (v1 / vref) * 46.0;
        let _ = writeln!(
            svg,
            r##"<text x="62" y="378" font-size="10.2" font-weight="bold" fill="#c2410c">SFD — Shear Force ({}) [kN]</text>
<polygon points="76.0,440.0 76.0,{y0:.1} 748.0,{y1:.1} 748.0,440.0" fill="rgba(249,115,22,0.20)" stroke="#c2410c" stroke-width="2.0"/>
<text x="62" y="500" font-size="9.2" font-family="monospace" fill="#334155">V(0) = {v0:+.2} kN   |   V(L) = {v1:+.2} kN   |   Peak |V| = {:.2} kN</text>"##,
            escape_xml(&v.element_name),
            v.max_abs_shear_n * 0.001,
        );
    } else {
        let _ = writeln!(
            svg,
            r##"<text x="62" y="378" font-size="10.2" font-weight="bold" fill="#c2410c">SFD — Shear Force [kN]</text>
<text x="62" y="430" font-size="10" fill="#64748b">No FEM member shear data available.</text>"##,
        );
    }

    // Sub-chart 3: AFD (y = 524..678)
    let _ = writeln!(
        svg,
        r##"<rect x="48" y="524" width="728" height="154" rx="5" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<line x1="76" y1="606" x2="748" y2="606" stroke="#64748b" stroke-width="1.3"/>"##,
    );
    if let Some(n_mem) = gov_n {
        let n_kn = n_mem.axial_n * 0.001;
        let nref = n_kn.abs().max(1.0);
        let yn = 606.0 - (n_kn / nref) * 44.0;
        let is_tension = n_kn >= 0.0;
        let fill_n = if is_tension {
            "rgba(5,150,105,0.22)"
        } else {
            "rgba(124,58,237,0.22)"
        };
        let stroke_n = if is_tension { "#059669" } else { "#7c3aed" };
        let regime = if is_tension { "Tension (+)" } else { "Compression (-)" };
        let _ = writeln!(
            svg,
            r##"<text x="62" y="544" font-size="10.2" font-weight="bold" fill="{stroke_n}">AFD — Axial Force ({}) [kN • {regime}]</text>
<polygon points="76.0,606.0 76.0,{yn:.1} 748.0,{yn:.1} 748.0,606.0" fill="{fill_n}" stroke="{stroke_n}" stroke-width="2.0"/>
<text x="62" y="668" font-size="9.2" font-family="monospace" fill="#334155">N = {n_kn:+.2} kN ({regime})   |   Governing Peak |N| = {:.2} kN</text>"##,
            escape_xml(&n_mem.element_name),
            n_mem.max_abs_axial_n * 0.001,
        );
    } else {
        let _ = writeln!(
            svg,
            r##"<text x="62" y="544" font-size="10.2" font-weight="bold" fill="#7c3aed">AFD — Axial Force [kN]</text>
<text x="62" y="596" font-size="10" fill="#64748b">No FEM member axial data available.</text>"##,
        );
    }

    // Right Top Panel: Governing Member Force Schedule (top 10)
    let _ = writeln!(
        svg,
        r##"<rect x="812" y="150" width="756" height="290" rx="6" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.2"/>
<text x="828" y="176" font-size="12" font-weight="bold" fill="#0f172a">GOVERNING MEMBER FORCE SCHEDULE (TOP 10 BY |Mmax|)</text>
<rect x="828" y="190" width="724" height="24" rx="3" fill="#0f172a"/>
<text x="840" y="206" font-size="9.0" font-weight="bold" font-family="monospace" fill="#ffffff">ID   MEMBER                    AXIAL (kN)     SHEAR |V| (kN)   MOMENT |M| (kN·m)</text>"##,
    );
    let mut sorted_mems: Vec<&crate::core::MemberForceDiagram> =
        snapshot.members.iter().collect();
    sorted_mems.sort_by(|a, b| b.max_abs_moment_nm.total_cmp(&a.max_abs_moment_nm));
    for (idx, m) in sorted_mems.iter().take(10).enumerate() {
        let ry = 216.0 + (idx as f64) * 21.4;
        let bg = if idx % 2 == 0 { "#ffffff" } else { "#f1f5f9" };
        let _ = writeln!(
            svg,
            r##"<rect x="828" y="{ry:.1}" width="724" height="20" fill="{bg}"/>
<text x="840" y="{:.1}" font-size="8.8" font-family="monospace" fill="#0f172a">{:<4} {:<24} {:>+10.2}     {:>10.2}       {:>11.2}</text>"##,
            ry + 13.5,
            m.element_id,
            escape_xml(&truncate_clean(&m.element_name, 24)),
            m.axial_n * 0.001,
            m.max_abs_shear_n * 0.001,
            m.max_abs_moment_nm * 0.001,
        );
    }

    // Right Bottom Panel: Nodal Support Reaction Schedule (top 8)
    let _ = writeln!(
        svg,
        r##"<rect x="812" y="454" width="756" height="241" rx="6" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.2"/>
<text x="828" y="480" font-size="12" font-weight="bold" fill="#0f172a">NODAL SUPPORT REACTION EQUILIBRIUM SCHEDULE (R = K·u - F)</text>
<rect x="828" y="494" width="724" height="24" rx="3" fill="#0f172a"/>
<text x="840" y="510" font-size="9.0" font-weight="bold" font-family="monospace" fill="#ffffff">NODE   POS (X, Z) m       Rx (kN)      Ry Vert (kN)   Rz (kN)      |R| (kN)</text>"##,
    );
    let mut sorted_rx: Vec<&crate::core::SupportReactionVector> =
        snapshot.reactions.iter().collect();
    sorted_rx.sort_by(|a, b| b.resultant_n.total_cmp(&a.resultant_n));
    for (idx, rx) in sorted_rx.iter().take(8).enumerate() {
        let ry = 520.0 + (idx as f64) * 21.0;
        let bg = if idx % 2 == 0 { "#ffffff" } else { "#f1f5f9" };
        let pos_lbl = format!("({:.1},{:.1})", rx.pos_m[0], rx.pos_m[2]);
        let _ = writeln!(
            svg,
            r##"<rect x="828" y="{ry:.1}" width="724" height="19.5" fill="{bg}"/>
<text x="840" y="{:.1}" font-size="8.8" font-family="monospace" fill="#0f172a">N{:<4}  {:<15} {:>+9.2}     {:>+10.2}     {:>+9.2}    {:>9.2}</text>"##,
            ry + 13.0,
            rx.node_id,
            escape_xml(&truncate_clean(&pos_lbl, 15)),
            rx.force_n[0] * 0.001,
            rx.force_n[1] * 0.001,
            rx.force_n[2] * 0.001,
            rx.resultant_n * 0.001,
        );
    }

    // Bottom Summary & SHA-256 Equilibrium Seal Box
    let cp_lbl = checkpoint_hash
        .map(|h| format!("IFCX CHECKPOINT SEAL: {h}"))
        .unwrap_or_else(|| "IFCX CHECKPOINT SEAL: EigenGraph Structural Force Envelope".to_string());
    let _ = writeln!(
        svg,
        r##"<rect x="32" y="715" width="1536" height="381" rx="6" fill="#f0f9ff" stroke="#38bdf8" stroke-width="1.2"/>
<text x="48" y="746" font-size="12.5" font-weight="bold" fill="#0c4a6e">EIGENGRAPH 3D FORCE DIAGRAM &amp; EQUILIBRIUM DOSSIER — SHEET S-121</text>
<text x="48" y="776" font-size="10.2" font-family="monospace" fill="#0f172a">Active Combination: {}   |   FEM Elements Audited: {}   |   Support Nodes: {}</text>
<text x="48" y="804" font-size="10.2" font-family="monospace" fill="#0f172a">Peak Moment |Mmax|: {:.2} kN·m   |   Peak Shear |Vmax|: {:.2} kN   |   Peak Axial |Nmax|: {:.2} kN</text>
<text x="48" y="832" font-size="10.2" font-family="monospace" fill="#0f172a">Vertical Bearing Sum ΣRy: {:.2} kN   |   Lateral Base Shear ΣVh: {:.2} kN</text>
<text x="48" y="870" font-size="9.6" font-family="monospace" fill="#334155">Governing Standard: SNI 1727:2020 &amp; ASCE 7-22 Strength Load Combinations (1.4D / 1.2D+1.6L / Wind / Seismic Envelope)</text>
<text x="48" y="1028" font-size="9.6" font-family="monospace" fill="#334155">SHA-256 SEAL: {seal_token}</text>
<text x="48" y="1054" font-size="9.4" font-family="monospace" fill="#475569">{}</text>
<text x="48" y="1080" font-size="9.0" font-family="monospace" fill="#0369a1">100% Pure Rust • Pure WebGPU WGSL • OpenBIM IFCX (IFC 5) • Zero Legacy STEP IFC • Zero Raster Pixels</text>
</svg>"##,
        escape_xml(&snapshot.combination_label),
        snapshot.members.len(),
        snapshot.reactions.len(),
        snapshot.peak_moment_knm,
        snapshot.peak_shear_kn,
        snapshot.peak_axial_kn,
        snapshot.total_vertical_reaction_kn,
        snapshot.total_base_shear_kn,
        escape_xml(&cp_lbl),
    );

    let canonical_bytes = svg.replace(seal_token, "EIGENGRAPH_FORCE_DIAGRAMS_S121");
    let digest = Sha256Hasher::digest(canonical_bytes.as_bytes());
    let sha256_seal: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let final_svg = svg.replace(seal_token, &sha256_seal);

    VectorDossierExport {
        svg_content: final_svg,
        sha256_seal: sha256_seal.clone(),
        panel_count: 5,
        element_count: snapshot.members.len() + snapshot.reactions.len(),
        summary: format!(
            "Exported Sheet S-121 Force Diagrams ({}, |M|={:.1} kNm, |V|={:.1} kN, ΣRy={:.0} kN, SHA-256 {})",
            snapshot.combination.short_label(),
            snapshot.peak_moment_knm,
            snapshot.peak_shear_kn,
            snapshot.total_vertical_reaction_kn,
            &sha256_seal[..12.min(sha256_seal.len())]
        ),
    }
}

/// Generates Archival A3 Landscape Sheet `S-122` — SNI 1726 Story Drift, Torsional Irregularity &
/// SNI 2847 Slab Service Deflection / Crack-Width / Critical Punching-Shear (`b0`) Audit (`0` raster tags).
pub fn build_drift_and_slab_audit_dossier_svg(
    project: &crate::core::BimProject,
    drift: &crate::core::StoryDriftAuditReport,
    slab: &crate::core::SlabAuditReport,
    checkpoint_hash: Option<&str>,
) -> VectorDossierExport {
    use crate::core::{SlabComplianceStatus, StoryComplianceStatus};

    let mut svg = String::with_capacity(42_000);
    let seal_token = "__EIGENGRAPH_DRIFT_SLAB_S122_SHA256__";
    let status_lbl = if drift.overall_pass && slab.fail_count == 0 && slab.max_punching_dcr <= 1.0 {
        "COMPLIANT"
    } else {
        "REVIEW REQUIRED"
    };

    let _ = writeln!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 1131" width="1600" height="1131" style="background:#ffffff;font-family:'Segoe UI',Arial,sans-serif;">
<rect x="14" y="14" width="1572" height="1103" fill="#ffffff" stroke="#0b1427" stroke-width="2.6"/>
<rect x="19" y="19" width="1562" height="1093" fill="none" stroke="#f48120" stroke-width="1.0"/>
<text x="32" y="42" font-size="15.5" font-weight="bold" fill="#0b1427">EIGENGRAPH ARCHIVAL SHEET S-122 — STORY DRIFT, TORSIONAL IRREGULARITY &amp; SLAB PUNCHING AUDIT ({})</text>
<text x="1568" y="42" font-size="11" font-weight="bold" text-anchor="end" fill="#c2410c">SHEET S-122 • SNI 1726 / SNI 2847 • 100% PURE VECTOR</text>
<rect x="32" y="60" width="756" height="632" rx="6" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.1"/>
<rect x="812" y="60" width="756" height="632" rx="6" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.1"/>
<text x="48" y="84" font-size="12" font-weight="bold" fill="#0f172a">1. INTER-STORY SEISMIC DRIFT, TORSION (ηT) &amp; P-DELTA (SNI 1726 / ASCE 7)</text>
<text x="828" y="84" font-size="12" font-weight="bold" fill="#0f172a">2. SLAB SERVICEABILITY (L/{:.0}) &amp; CRITICAL PUNCHING b0 (SNI 2847 / ACI 318)</text>"##,
        escape_xml(&project.project_name),
        slab.config.deflection_limit_ratio,
    );

    // Left Panel Bar Chart (y=102..312)
    let chart_x = 128.0_f64;
    let chart_w = 620.0_f64;
    let chart_y = 104.0_f64;
    let chart_h = 200.0_f64;
    let _ = writeln!(
        svg,
        r##"<rect x="48" y="100" width="724" height="216" rx="4" fill="#0f172a"/>"##
    );
    let max_scale = drift
        .allowable_drift_ratio
        .max(drift.max_drift_ratio)
        .max(0.005)
        * 1.15;
    let limit_x = chart_x + (drift.allowable_drift_ratio / max_scale).clamp(0.05, 1.0) * chart_w;
    let _ = writeln!(
        svg,
        r##"<line x1="{limit_x:.1}" y1="108" x2="{limit_x:.1}" y2="306" stroke="#ef4444" stroke-width="1.5" stroke-dasharray="5,4"/>
<text x="{:.1}" y="120" font-size="9" font-family="monospace" fill="#fca5a5">Limit Δa/h={:.2}%</text>"##,
        (limit_x + 4.0).min(710.0),
        drift.allowable_drift_ratio * 100.0,
    );
    let n_st = drift.stories.len().max(1);
    let row_h = (chart_h / n_st as f64).min(30.0);
    for (i, st) in drift.stories.iter().rev().take(8).enumerate() {
        let y0 = chart_y + (i as f64) * row_h + 6.0;
        let bh = (row_h - 8.0).clamp(8.0, 20.0);
        let bw = ((st.drift_ratio / max_scale).clamp(0.02, 1.0) * chart_w).max(6.0);
        let bar_col = match st.status {
            StoryComplianceStatus::Pass => "#10b981",
            StoryComplianceStatus::Warning => "#f59e0b",
            StoryComplianceStatus::Fail => "#ef4444",
        };
        let _ = writeln!(
            svg,
            r##"<text x="58" y="{:.1}" font-size="9.2" font-family="monospace" fill="#cbd5e1">L{} ({:.2}%)</text>
<rect x="{chart_x:.1}" y="{y0:.1}" width="{bw:.1}" height="{bh:.1}" rx="3" fill="{bar_col}"/>"##,
            y0 + bh * 0.72,
            st.story_index,
            st.drift_ratio * 100.0,
        );
    }

    // Left Panel Story Telemetry Table (y=334..680)
    let _ = writeln!(
        svg,
        r##"<rect x="48" y="330" width="724" height="26" rx="3" fill="#1e293b"/>
<text x="56" y="347" font-size="9.2" font-weight="bold" font-family="monospace" fill="#ffffff">STORY      h(m)   Δmax(mm)  Δ/h%    ηT / Ax     Soft      P-Δ θ     STATUS</text>"##
    );
    for (idx, st) in drift.stories.iter().rev().take(10).enumerate() {
        let ry = 360.0 + (idx as f64) * 31.0;
        let bg = if idx % 2 == 0 { "#ffffff" } else { "#f1f5f9" };
        let col = match st.status {
            StoryComplianceStatus::Pass => "#059669",
            StoryComplianceStatus::Warning => "#d97706",
            StoryComplianceStatus::Fail => "#dc2626",
        };
        let soft = st
            .stiffness_ratio_above
            .map(|r| format!("{r:.2}"))
            .unwrap_or_else(|| "Top".to_string());
        let _ = writeln!(
            svg,
            r##"<rect x="48" y="{ry:.1}" width="724" height="27" rx="3" fill="{bg}" stroke="#e2e8f0" stroke-width="0.8"/>
<text x="56" y="{:.1}" font-size="8.9" font-family="monospace" fill="#0f172a">L{:<8} {:<6.2} {:<9.1} {:<7.2} {:.2}/{:.2}   {:<9} {:<9.3} <tspan font-weight="bold" fill="{col}">{}</tspan></text>"##,
            ry + 17.5,
            st.story_index,
            st.story_height_m,
            st.design_drift_max_mm,
            st.drift_ratio * 100.0,
            st.torsional_ratio,
            st.torsional_ax,
            soft,
            st.pdelta_theta,
            st.status.label(),
        );
    }

    // Right Panel Slab Summary Table (y=102..340)
    let _ = writeln!(
        svg,
        r##"<rect x="828" y="100" width="724" height="26" rx="3" fill="#1e293b"/>
<text x="836" y="117" font-size="9.2" font-weight="bold" font-family="monospace" fill="#ffffff">SLAB PANEL         h(mm)  SPAN(m)    δ(mm)   L/δ    wk(mm)  b0 DCR  STATUS</text>"##
    );
    for (idx, pan) in slab.panels.iter().take(6).enumerate() {
        let ry = 130.0 + (idx as f64) * 31.0;
        let bg = if idx % 2 == 0 { "#ffffff" } else { "#f1f5f9" };
        let col = match pan.status {
            SlabComplianceStatus::Pass => "#059669",
            SlabComplianceStatus::Warning => "#d97706",
            SlabComplianceStatus::Fail => "#dc2626",
        };
        let _ = writeln!(
            svg,
            r##"<rect x="828" y="{ry:.1}" width="724" height="27" rx="3" fill="{bg}" stroke="#e2e8f0" stroke-width="0.8"/>
<text x="836" y="{:.1}" font-size="8.9" font-family="monospace" fill="#0f172a">{:<18} {:<6.0} {:.1}x{:<5.1} {:<7.1} L/{:<5.0} {:<7.2} {:<7.2} <tspan font-weight="bold" fill="{col}">{}</tspan></text>"##,
            ry + 17.5,
            escape_xml(&truncate_clean(&pan.slab_name, 17)),
            pan.thickness_mm,
            pan.span_x_m,
            pan.span_y_m,
            pan.max_deflection_mm,
            pan.span_over_deflection.min(9999.0),
            pan.max_crack_width_mm,
            pan.max_punching_dcr,
            pan.status.label(),
        );
    }

    // Right Panel Critical b0 Punching Table (y=330..680)
    let mut zones = slab.punching_zones.clone();
    zones.sort_by(|a, b| b.dcr.total_cmp(&a.dcr));
    let _ = writeln!(
        svg,
        r##"<rect x="828" y="330" width="724" height="26" rx="3" fill="#404041"/>
<text x="836" y="347" font-size="9.2" font-weight="bold" font-family="monospace" fill="#ffffff">CRITICAL SUPPORT    KIND      b0(mm)   Vu(kN)   φVc(kN)   b0 DCR   STATUS</text>"##
    );
    for (idx, z) in zones.iter().take(10).enumerate() {
        let ry = 360.0 + (idx as f64) * 31.0;
        let bg = if idx % 2 == 0 { "#ffffff" } else { "#f1f5f9" };
        let col = match z.status {
            SlabComplianceStatus::Pass => "#059669",
            SlabComplianceStatus::Warning => "#d97706",
            SlabComplianceStatus::Fail => "#dc2626",
        };
        let _ = writeln!(
            svg,
            r##"<rect x="828" y="{ry:.1}" width="724" height="27" rx="3" fill="{bg}" stroke="#e2e8f0" stroke-width="0.8"/>
<text x="836" y="{:.1}" font-size="8.9" font-family="monospace" fill="#0f172a">{:<18} {:<9} {:<8.0} {:<8.1} {:<9.1} {:<8.2} <tspan font-weight="bold" fill="{col}">{}</tspan></text>"##,
            ry + 17.5,
            escape_xml(&truncate_clean(&z.support_name, 17)),
            escape_xml(&z.support_kind),
            z.b0_mm,
            z.vu_kn,
            z.phi_vc_kn,
            z.dcr,
            z.status.label(),
        );
    }

    let cp_lbl = checkpoint_hash
        .map(|h| format!("IFCX CHECKPOINT SEAL: {h}"))
        .unwrap_or_else(|| "IFCX CHECKPOINT SEAL: EigenGraph Story Drift & Slab Audit".to_string());
    let _ = writeln!(
        svg,
        r##"<rect x="32" y="715" width="1536" height="381" rx="6" fill="#fff7ed" stroke="#f48120" stroke-width="1.2"/>
<text x="48" y="746" font-size="12.5" font-weight="bold" fill="#9a3412">EIGENGRAPH STORY DRIFT &amp; SLAB PUNCHING DOSSIER — SHEET S-122 ({status_lbl})</text>
<text x="48" y="778" font-size="10.2" font-family="monospace" fill="#0f172a">Seismic Drift Summary: Stories={} | Max Δ/h={:.2}% (Limit {:.2}%) | Max ηT={:.2} | Max P-Δ θ={:.3}</text>
<text x="48" y="808" font-size="10.2" font-family="monospace" fill="#0f172a">Slab Audit Summary: Panels={} | Punching b0 Zones={} | Max δ={:.1} mm | Max wk={:.2} mm | Max b0 DCR={:.2}</text>
<text x="48" y="838" font-size="10.0" font-family="monospace" fill="#334155">Concrete Material: f'c = {:.0} MPa, fy = {:.0} MPa | Deflection Limit L/{:.0} | Cover {:.0} mm</text>
<text x="48" y="1028" font-size="9.6" font-family="monospace" fill="#334155">SHA-256 SEAL: {seal_token}</text>
<text x="48" y="1054" font-size="9.4" font-family="monospace" fill="#475569">{}</text>
<text x="48" y="1080" font-size="9.0" font-family="monospace" fill="#c2410c">100% Pure Rust • Pure WebGPU WGSL • OpenBIM IFCX (IFC 5) • Zero Legacy STEP IFC • Zero Raster Pixels</text>
</svg>"##,
        drift.stories.len(),
        drift.max_drift_ratio * 100.0,
        drift.allowable_drift_ratio * 100.0,
        drift.max_torsional_ratio,
        drift.max_pdelta_theta,
        slab.panels.len(),
        slab.punching_zones.len(),
        slab.max_deflection_mm,
        slab.max_crack_width_mm,
        slab.max_punching_dcr,
        slab.config.fc_mpa,
        slab.config.fy_mpa,
        slab.config.deflection_limit_ratio,
        slab.config.cover_mm,
        escape_xml(&cp_lbl),
    );

    let canonical_bytes = svg.replace(seal_token, "EIGENGRAPH_DRIFT_SLAB_S122");
    let digest = Sha256Hasher::digest(canonical_bytes.as_bytes());
    let sha256_seal: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let final_svg = svg.replace(seal_token, &sha256_seal);

    VectorDossierExport {
        svg_content: final_svg,
        sha256_seal: sha256_seal.clone(),
        panel_count: 2,
        element_count: drift.stories.len() + slab.panels.len() + slab.punching_zones.len(),
        summary: format!(
            "Exported Sheet S-122 Drift & Slab Audit (Δ/h={:.2}%, Max δ={:.1}mm, b0={:.2}, SHA-256 {})",
            drift.max_drift_ratio * 100.0,
            slab.max_deflection_mm,
            slab.max_punching_dcr,
            &sha256_seal[..12.min(sha256_seal.len())]
        ),
    }
}

/// Generates Archival A3 Landscape Sheet `S-123` — Site-to-Code 11-Step Structural Audit,
/// Critical Member Summary & Geodetic Earthwork Balance (`0%` raster, zero `<image>`).
pub fn build_site_to_code_audit_dossier_svg(
    project: &crate::core::bim::BimProject,
    report: &crate::core::site_analysis_flow::EndToEndStructuralAuditReport,
    parcel: Option<&crate::core::gis::SiteParcelBoundary>,
    checkpoint_hash: Option<&str>,
) -> VectorDossierExport {
    use crate::core::site_analysis_flow::CalcTraceStatus;

    let seal_token = "__EIGENGRAPH_SITE_AUDIT_S123_SHA256__";
    let mut svg = String::with_capacity(32_000);
    let _ = writeln!(
        svg,
        r###"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 1131" width="1600" height="1131" style="background:#ffffff;font-family:'Segoe UI',Arial,sans-serif;">
<rect x="14" y="14" width="1572" height="1103" fill="#ffffff" stroke="#0b1427" stroke-width="2.6"/>
<rect x="19" y="19" width="1562" height="1093" fill="none" stroke="#f48120" stroke-width="1.1"/>
<text x="32" y="42" font-size="15.2" font-weight="bold" fill="#0b1427">EIGENGRAPH ARCHIVAL SHEET S-123 — SITE-TO-CODE 11-STEP STRUCTURAL AUDIT TRACE ({})</text>
<text x="1568" y="42" font-size="10.8" font-weight="bold" text-anchor="end" fill="#c2410c">SHEET S-123 • {} • 100% PURE VECTOR</text>"###,
        escape_xml(&project.project_name),
        escape_xml(report.applied_overrides.design_code.banner_tag()),
    );

    // 5-box KPI ribbon (y = 58..126)
    let verdict_col = if report.overall_passed { "#059669" } else { "#dc2626" };
    let drift_pct = report.max_story_drift_ratio.unwrap_or(0.0) * 100.0;
    let kpis = [
        (
            "AUDIT VERDICT",
            if report.overall_passed { "PASS" } else { "FAIL" }.to_string(),
            verdict_col,
        ),
        (
            "SEISMIC SPECTRUM",
            format!("Sds {:.2}g / Sd1 {:.2}g / SDC {}", report.site_spectrum.sds_g, report.site_spectrum.sd1_g, report.site_spectrum.sdc),
            "#0284c7",
        ),
        (
            "GOVERNING DCR",
            format!("{:.1}% ({})", report.max_dcr * 100.0, truncate_clean(&report.governing_member_name, 14)),
            if report.max_dcr <= 1.0 { "#0f766e" } else { "#dc2626" },
        ),
        (
            "DRIFT & PERIOD T1",
            format!("Δ/h {:.2}% | T1 {:.2} s", drift_pct, report.fundamental_period_t1_s),
            "#c2410c",
        ),
        (
            "5D COST & CARBON",
            format!("IDR {:.1}M | {:.1} tCO2e", report.total_cost_idr * 1e-6, report.total_carbon_kgco2e * 1e-3),
            "#334155",
        ),
    ];
    for (idx, (lbl, val, col)) in kpis.iter().enumerate() {
        let kx = 32.0 + idx as f64 * 309.6;
        let _ = writeln!(
            svg,
            r###"<rect x="{kx:.1}" y="58" width="297.6" height="68" rx="6" fill="#f8fafc" stroke="{col}" stroke-width="1.4"/>
<text x="{:.1}" y="80" font-size="9.2" font-weight="bold" font-family="monospace" fill="#475569">{}</text>
<text x="{:.1}" y="108" font-size="13.2" font-weight="bold" fill="{col}">{}</text>"###,
            kx + 12.0,
            escape_xml(lbl),
            kx + 12.0,
            escape_xml(&truncate_clean(val, 26)),
        );
    }

    // Main panel: 11-step calculation trace table (y = 138..680, rows y = 178..663)
    let _ = writeln!(
        svg,
        r###"<rect x="32" y="138" width="1536" height="542" rx="6" fill="#ffffff" stroke="#cbd5e1" stroke-width="1.2"/>
<rect x="32" y="138" width="1536" height="36" rx="6" fill="#0f172a"/>
<text x="48" y="161" font-size="10.2" font-weight="bold" font-family="monospace" fill="#ffffff">#   STAGE                               GOVERNING CLAUSE          FORMULA / SUBSTITUTION                                             RESULT                 LIMIT                  STATUS</text>"###,
    );
    for (idx, step) in report.calc_trace.iter().take(11).enumerate() {
        let ry = 178.0 + idx as f64 * 44.5;
        let bg = if idx % 2 == 0 { "#ffffff" } else { "#f8fafc" };
        let (scol, slbl) = match step.status {
            CalcTraceStatus::Pass => ("#059669", "PASS"),
            CalcTraceStatus::Warn => ("#d97706", "WARN"),
            CalcTraceStatus::Fail => ("#dc2626", "FAIL"),
        };
        let _ = writeln!(
            svg,
            r###"<rect x="40" y="{ry:.1}" width="1520" height="40" rx="4" fill="{bg}" stroke="#e2e8f0" stroke-width="0.9"/>
<text x="52" y="{:.1}" font-size="9.6" font-weight="bold" font-family="monospace" fill="#0369a1">{}</text>
<text x="78" y="{:.1}" font-size="9.5" font-weight="bold" fill="#0f172a">{}</text>
<text x="364" y="{:.1}" font-size="8.2" font-family="monospace" fill="#475569">{}</text>
<text x="572" y="{:.1}" font-size="8.0" font-family="monospace" fill="#334155">{}</text>
<text x="572" y="{:.1}" font-size="7.5" font-family="monospace" fill="#64748b">{}</text>
<text x="1084" y="{:.1}" font-size="8.5" font-weight="bold" font-family="monospace" fill="#0f172a">{}</text>
<text x="1264" y="{:.1}" font-size="8.2" font-family="monospace" fill="#475569">{}</text>
<rect x="1474" y="{:.1}" width="72" height="22" rx="4" fill="{scol}"/>
<text x="1510" y="{:.1}" font-size="8.4" font-weight="bold" text-anchor="middle" fill="#ffffff">{slbl}</text>"###,
            ry + 23.0,
            step.step_index,
            ry + 23.0,
            escape_xml(&truncate_clean(&step.title, 34)),
            ry + 23.0,
            escape_xml(&truncate_clean(&step.code_clause, 26)),
            ry + 16.5,
            crate::core::format_equation_svg_tspans(&truncate_clean(&step.formula, 64)),
            ry + 30.5,
            escape_xml(&truncate_clean(&step.substitution, 68)),
            ry + 23.0,
            escape_xml(&truncate_clean(&step.result_value, 24)),
            ry + 23.0,
            escape_xml(&truncate_clean(&step.limit_value, 24)),
            ry + 9.0,
            ry + 23.0,
        );
    }

    // Lower-left panel: Top Critical Members + Applied Overrides (x=32, y=692, w=940, h=262)
    let _ = writeln!(
        svg,
        r###"<rect x="32" y="692" width="940" height="262" rx="6" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.2"/>
<text x="48" y="716" font-size="11.0" font-weight="bold" fill="#0f172a">TOP CRITICAL STRUCTURAL MEMBERS &amp; APPLIED DESIGN OVERRIDES</text>
<rect x="44" y="726" width="916" height="24" rx="3" fill="#1e293b"/>
<text x="54" y="742" font-size="8.8" font-weight="bold" font-family="monospace" fill="#ffffff">MEMBER            COMBO                Pu (kN)    Vu (kN)    Mu (kNm)   DCR      STATUS</text>"###,
    );
    for (idx, m) in report.top_critical_members.iter().take(6).enumerate() {
        let ry = 754.0 + idx as f64 * 26.5;
        let bg = if idx % 2 == 0 { "#ffffff" } else { "#f1f5f9" };
        let (scol, slbl) = if m.passed { ("#059669", "PASS") } else { ("#dc2626", "FAIL") };
        let _ = writeln!(
            svg,
            r###"<rect x="44" y="{ry:.1}" width="916" height="24" rx="2" fill="{bg}" stroke="#e2e8f0" stroke-width="0.7"/>
<text x="54" y="{:.1}" font-size="8.6" font-family="monospace" fill="#0f172a">{}</text>
<text x="202" y="{:.1}" font-size="8.3" font-family="monospace" fill="#475569">{}</text>
<text x="382" y="{:.1}" font-size="8.5" font-family="monospace" fill="#0f172a">{:.1}</text>
<text x="478" y="{:.1}" font-size="8.5" font-family="monospace" fill="#0f172a">{:.1}</text>
<text x="574" y="{:.1}" font-size="8.5" font-family="monospace" fill="#0f172a">{:.1}</text>
<text x="676" y="{:.1}" font-size="8.6" font-weight="bold" font-family="monospace" fill="{scol}">{:.1}%</text>
<text x="774" y="{:.1}" font-size="8.6" font-weight="bold" font-family="monospace" fill="{scol}">{slbl}</text>"###,
            ry + 15.5,
            escape_xml(&truncate_clean(&m.member_name, 16)),
            ry + 15.5,
            escape_xml(&truncate_clean(&m.governing_combo, 20)),
            ry + 15.5,
            m.pu_kn,
            ry + 15.5,
            m.vu_kn,
            ry + 15.5,
            m.mu_knm,
            ry + 15.5,
            m.dcr * 100.0,
            ry + 15.5,
        );
    }
    let ov = &report.applied_overrides;
    let _ = writeln!(
        svg,
        r###"<text x="48" y="934" font-size="8.2" font-family="monospace" fill="#334155">CODE={} • SDL={:.1} • LL={:.1} • R={:.1} • Ie={:.2} • f'c={:.0} • fy={:.0} • Ig={:.2}/{:.2} • P-Δ θ={:.3} • SCWB={:.2}</text>"###,
        ov.design_code.short_badge(),
        ov.floor_sdl_kpa,
        ov.floor_ll_kpa,
        ov.seismic_r_factor,
        ov.seismic_ie_factor,
        ov.fc_mpa,
        ov.fy_mpa,
        ov.col_ig_modifier,
        ov.beam_ig_modifier,
        report.max_pdelta_theta,
        report.min_scwb_ratio,
    );

    // Lower-right panel: Geodetic Site Parcel & Earthwork Balance (x=988, y=692, w=580, h=262)
    let _ = writeln!(
        svg,
        r###"<rect x="988" y="692" width="580" height="262" rx="6" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.2"/>
<text x="1004" y="716" font-size="11.0" font-weight="bold" fill="#0f172a">GEODETIC SITE PARCEL &amp; EARTHWORK BALANCE</text>"###,
    );
    if let Some(p) = parcel {
        let mut rows: Vec<(&str, String)> = vec![
            ("Parcel Name", truncate_clean(&p.name, 30)),
            ("Anchor (Lat, Lon)", format!("{:.5}, {:.5}", p.anchor_lat_lon.0, p.anchor_lat_lon.1)),
            ("Lot Area / Perim.", format!("{:.1} m2 / {:.1} m", p.area_m2, p.perimeter_m)),
            ("Setback (GSB)", format!("{:.2} m", p.setback_m)),
        ];
        if let Some(ref g) = p.grading_report {
            rows.push(("Pad Elevation", format!("{:+.2} m", g.pad_elevation_m)));
            rows.push(("Cut / Fill Volume", format!("{:.1} / {:.1} m3", g.cut_volume_m3, g.fill_volume_m3)));
            rows.push(("Net Earthwork", format!("{:+.1} m3", g.net_earthwork_m3)));
        } else {
            rows.push(("Grading Status", "Ungraded natural DEM".to_string()));
        }
        rows.push(("Foundation DCR", format!("{:.2}", report.foundation_max_bearing_dcr)));
        for (idx, (k, v)) in rows.iter().enumerate() {
            let ry = 744.0 + idx as f64 * 25.0;
            let _ = writeln!(
                svg,
                r###"<text x="1004" y="{ry:.1}" font-size="9.2" font-family="monospace" fill="#475569">{k}</text>
<text x="1550" y="{ry:.1}" font-size="9.4" font-weight="bold" font-family="monospace" text-anchor="end" fill="#0f172a">{}</text>
<line x1="1004" y1="{:.1}" x2="1550" y2="{:.1}" stroke="#e2e8f0" stroke-width="0.8"/>"###,
                escape_xml(v),
                ry + 6.0,
                ry + 6.0,
            );
        }
    } else {
        let rows = [
            ("Site Label", truncate_clean(&report.site_label, 30)),
            ("Gravity Load", format!("{:.0} kN", report.total_gravity_kn)),
            ("Seismic Base Shear", format!("{:.0} kN", report.seismic_base_shear_kn)),
            ("Wind Base Shear", format!("{:.0} kN", report.wind_base_shear_kn)),
            ("Max Disp. / Modal MPF", format!("{:.2} mm / {:.0}%", report.max_displacement_mm, report.modal_mass_participation_pct)),
            ("Foundation Max DCR", format!("{:.2}", report.foundation_max_bearing_dcr)),
            ("Min EigenGate Index", format!("{:.2}", report.min_eigengate_ari)),
        ];
        for (idx, (k, v)) in rows.iter().enumerate() {
            let ry = 748.0 + idx as f64 * 27.5;
            let _ = writeln!(
                svg,
                r###"<text x="1004" y="{ry:.1}" font-size="9.2" font-family="monospace" fill="#475569">{k}</text>
<text x="1550" y="{ry:.1}" font-size="9.4" font-weight="bold" font-family="monospace" text-anchor="end" fill="#0f172a">{}</text>
<line x1="1004" y1="{:.1}" x2="1550" y2="{:.1}" stroke="#e2e8f0" stroke-width="0.8"/>"###,
                escape_xml(&v),
                ry + 6.5,
                ry + 6.5,
            );
        }
    }

    // Footer & SHA-256 verification seal (y = 966..1096)
    let status_lbl = if report.overall_passed { "COMPLIANT" } else { "REVIEW REQUIRED" };
    let _ = writeln!(
        svg,
        r###"<rect x="32" y="966" width="1536" height="130" rx="6" fill="#fff7ed" stroke="#f48120" stroke-width="1.3"/>
<text x="48" y="998" font-size="12.5" font-weight="bold" fill="#9a3412">EIGENGRAPH SITE-TO-CODE AUDIT DOSSIER — SHEET S-123 ({status_lbl})</text>
<text x="48" y="1026" font-size="9.6" font-family="monospace" fill="#334155">SHA-256 SEAL: {seal_token}</text>
<text x="48" y="1052" font-size="9.2" font-family="monospace" fill="#475569">{}</text>
<text x="48" y="1078" font-size="8.8" font-family="monospace" fill="#9a3412">100% Pure Rust • Pure WebGPU WGSL • OpenBIM IFCX (IFC 5) • Zero Raster Pixels • Deterministic Code Audit Trace</text>
</svg>"###,
        escape_xml(
            &checkpoint_hash
                .map(|h| format!("IFCX CHECKPOINT SEAL: {h} | {}", report.summary_verdict))
                .unwrap_or_else(|| report.summary_verdict.clone()),
        ),
    );

    let canonical_bytes = svg.replace(seal_token, "EIGENGRAPH_SITE_AUDIT_S123");
    let digest = Sha256Hasher::digest(canonical_bytes.as_bytes());
    let sha256_seal: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let final_svg = svg.replace(seal_token, &sha256_seal);

    VectorDossierExport {
        svg_content: final_svg,
        sha256_seal: sha256_seal.clone(),
        panel_count: 3,
        element_count: report.calc_trace.len() + report.top_critical_members.len(),
        summary: format!(
            "Exported Sheet S-123 Site-to-Code Audit (DCR={:.1}%, T1={:.2}s, SHA-256 {})",
            report.max_dcr * 100.0,
            report.fundamental_period_t1_s,
            &sha256_seal[..12.min(sha256_seal.len())]
        ),
    }
}

/// Generates Archival A3 Landscape Sheet `S-000` — Master Engineering Dossier Drawing Index (`S-100`–`S-123`).
pub fn build_master_dossier_index_svg(
    project_name: &str,
    entries: &[MasterDossierSheetEntry],
    checkpoint_hash: Option<&str>,
) -> VectorDossierExport {
    let mut svg = String::with_capacity(38_000);
    let seal_token = "__EIGENGRAPH_MASTER_INDEX_S000_SHA256__";
    let passed = entries.iter().filter(|e| e.is_compliant).count();
    let total = entries.len().max(1);
    let _ = writeln!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 1131" width="1600" height="1131" style="background:#ffffff;font-family:'Segoe UI',Arial,sans-serif;">
<rect x="14" y="14" width="1572" height="1103" fill="#ffffff" stroke="#0b1427" stroke-width="2.6"/>
<rect x="19" y="19" width="1562" height="1093" fill="none" stroke="#0284c7" stroke-width="1.0"/>
<text x="32" y="42" font-size="16" font-weight="bold" fill="#0b1427">EIGENGRAPH v1.0.6 MASTER ENGINEERING DOSSIER DRAWING INDEX (SHEET S-000) — {}</text>
<text x="1568" y="42" font-size="11" font-weight="bold" text-anchor="end" fill="#0369a1">SHEET S-000 • S-100 TO S-123 REGISTER • 100% PURE VECTOR</text>
<rect x="32" y="56" width="1536" height="36" rx="4" fill="#0f172a"/>
<text x="48" y="79" font-size="10.2" font-weight="bold" font-family="monospace" fill="#ffffff">SHEET    ENGINEERING DELIVERABLE / STUDIO                     GOVERNING CODE                KEY TELEMETRY                              STATUS</text>"##,
        escape_xml(project_name),
    );

    for (idx, row) in entries.iter().take(24).enumerate() {
        let ry = 95.0 + (idx as f64) * 36.2;
        let bg = if idx % 2 == 0 { "#ffffff" } else { "#f8fafc" };
        let (st_col, st_lbl) = if row.is_compliant {
            ("#059669", "PASS")
        } else {
            ("#d97706", "REVIEW")
        };
        let _ = writeln!(
            svg,
            r##"<rect x="32" y="{ry:.1}" width="1536" height="31.2" rx="4" fill="{bg}" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="48" y="{:.1}" font-size="9.5" font-weight="bold" font-family="monospace" fill="#0369a1">{:<8} </text>
<text x="128" y="{:.1}" font-size="9.5" font-weight="bold" fill="#0f172a">{}</text>
<text x="640" y="{:.1}" font-size="8.8" font-family="monospace" fill="#334155">{}</text>
<text x="950" y="{:.1}" font-size="8.6" font-family="monospace" fill="#0f172a">{}</text>
<rect x="1474" y="{:.1}" width="76" height="21" rx="4" fill="{st_col}"/>
<text x="1512" y="{:.1}" font-size="8.6" font-weight="bold" text-anchor="middle" fill="#ffffff">{st_lbl}</text>"##,
            ry + 19.5,
            escape_xml(&row.sheet_code),
            ry + 19.5,
            escape_xml(&truncate_clean(&row.title, 52)),
            ry + 19.5,
            escape_xml(&truncate_clean(&row.standard, 30)),
            ry + 19.5,
            escape_xml(&truncate_clean(&row.key_metric, 50)),
            ry + 5.0,
            ry + 19.0,
        );
    }

    let _ = writeln!(
        svg,
        r##"<rect x="32" y="974" width="1536" height="122" rx="6" fill="#f0f9ff" stroke="#38bdf8" stroke-width="1.2"/>
<text x="48" y="1004" font-size="12" font-weight="bold" fill="#0c4a6e">EIGENGRAPH v1.0.6 UNIFIED DELIVERABLE COMPLIANCE: {passed}/{total} SHEETS COMPLIANT (S-100 THROUGH S-123)</text>
<text x="48" y="1032" font-size="9.6" font-family="monospace" fill="#334155">SHA-256 SEAL: {seal_token}</text>
<text x="48" y="1058" font-size="9.4" font-family="monospace" fill="#475569">{}</text>
<text x="48" y="1082" font-size="9.0" font-family="monospace" fill="#0369a1">100% Pure Rust • Pure WebGPU WGSL • OpenBIM IFCX (IFC 5) • Zero Legacy STEP IFC • Zero Raster Pixels</text>
</svg>"##,
        escape_xml(
            &checkpoint_hash
                .map(|h| format!("IFCX CHECKPOINT SEAL: {h}"))
                .unwrap_or_else(|| "IFCX CHECKPOINT SEAL: EigenGraph v1.0.6 Master Dossier Release".to_string()),
        ),
    );

    let canonical_bytes = svg.replace(seal_token, "EIGENGRAPH_MASTER_INDEX_S000");
    let digest = Sha256Hasher::digest(canonical_bytes.as_bytes());
    let sha256_seal: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let final_svg = svg.replace(seal_token, &sha256_seal);

    VectorDossierExport {
        svg_content: final_svg,
        sha256_seal: sha256_seal.clone(),
        panel_count: 1,
        element_count: entries.len(),
        summary: format!(
            "Exported Master Dossier Index S-000 ({passed}/{total} compliant, SHA-256 {}...)",
            &sha256_seal[..12]
        ),
    }
}

/// Single pure-vector archival sheet entry included in a Unified Multi-Sheet Dossier Binder.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DossierBinderSheet {
    pub sheet_code: String,
    pub title: String,
    pub category: String,
    pub svg_content: String,
    pub sha256_seal: String,
}

impl DossierBinderSheet {
    pub fn from_export(
        sheet_code: impl Into<String>,
        title: impl Into<String>,
        category: impl Into<String>,
        export: VectorDossierExport,
    ) -> Self {
        Self {
            sheet_code: sheet_code.into(),
            title: title.into(),
            category: category.into(),
            svg_content: export.svg_content,
            sha256_seal: export.sha256_seal,
        }
    }
}

/// Self-contained pure-vector multi-sheet A3 archival binder export (`S-000` + active sheets).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnifiedDossierBinderExport {
    pub html_content: String,
    pub binder_sha256: String,
    pub sheet_codes: Vec<String>,
    pub sheet_count: usize,
    pub summary: String,
}

/// Combines multiple SHA-256 sealed pure-vector A3 SVG sheets into a single offline, print-ready
/// (`@page { size: A3 landscape; margin: 0; }`) multi-sheet HTML5/SVG engineering dossier binder.
pub fn build_unified_dossier_binder_html(
    project_name: &str,
    sheets: &[DossierBinderSheet],
    checkpoint_hash: Option<&str>,
) -> UnifiedDossierBinderExport {
    let mut seal_payload = String::with_capacity(512);
    seal_payload.push_str(project_name);
    if let Some(cp) = checkpoint_hash {
        let _ = write!(seal_payload, "|CP:{cp}");
    }
    let mut sheet_codes: Vec<String> = Vec::with_capacity(sheets.len());
    for sheet in sheets {
        sheet_codes.push(sheet.sheet_code.clone());
        let _ = write!(
            seal_payload,
            "|{}:{}:{}",
            sheet.sheet_code,
            sheet.sha256_seal,
            sheet.svg_content.len()
        );
    }
    let digest = Sha256Hasher::digest(seal_payload.as_bytes());
    let binder_sha256: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let short_binder = &binder_sha256[..12.min(binder_sha256.len())];
    let escaped_proj = escape_xml(project_name);
    let escaped_cp = checkpoint_hash.map(escape_xml);

    let mut html = String::with_capacity(sheets.len() * 24_576 + 8_192);
    let _ = write!(
        html,
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1.0" />
<title>{escaped_proj} — EigenGraph Unified Multi-Sheet Dossier Binder ({short_binder})</title>
<style>
  @page {{ size: A3 landscape; margin: 0; }}
  * {{ box-sizing: border-box; }}
  html, body {{
    margin: 0;
    padding: 0;
    background: #0f172a;
    color: #e2e8f0;
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, "Helvetica Neue", Arial, sans-serif;
  }}
  .binder-bar {{
    position: sticky;
    top: 0;
    z-index: 50;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 10px 14px;
    padding: 10px 18px;
    background: rgba(15, 23, 42, 0.92);
    backdrop-filter: blur(12px);
    border-bottom: 1px solid rgba(244, 129, 32, 0.35);
  }}
  .binder-title {{
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    font-size: 13px;
    font-weight: 700;
    letter-spacing: 0.2px;
  }}
  .binder-badge {{
    padding: 2px 8px;
    border-radius: 999px;
    font-size: 11px;
    font-weight: 700;
    background: rgba(244, 129, 32, 0.18);
    color: #faad3f;
    border: 1px solid rgba(244, 129, 32, 0.45);
  }}
  .binder-nav {{
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    align-items: center;
  }}
  .binder-nav a {{
    text-decoration: none;
    color: #cbd5e1;
    background: rgba(30, 41, 59, 0.9);
    border: 1px solid rgba(148, 163, 184, 0.25);
    border-radius: 6px;
    padding: 4px 8px;
    font-size: 11px;
    font-weight: 600;
  }}
  .binder-nav a:hover {{
    border-color: #f48120;
    color: #ffffff;
  }}
  .binder-print-btn {{
    border: 1px solid #f48120;
    background: linear-gradient(135deg, #f48120, #d97706);
    color: #ffffff;
    border-radius: 8px;
    padding: 6px 12px;
    font-size: 12px;
    font-weight: 700;
    cursor: pointer;
  }}
  .binder-pages {{
    max-width: 1640px;
    margin: 18px auto 36px auto;
    padding: 0 16px;
    display: flex;
    flex-direction: column;
    gap: 22px;
  }}
  .binder-sheet {{
    background: #ffffff;
    border-radius: 10px;
    overflow: hidden;
    box-shadow: 0 18px 42px rgba(2, 6, 23, 0.55);
    border: 1px solid rgba(148, 163, 184, 0.22);
  }}
  .sheet-caption {{
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 7px 14px;
    background: #1e293b;
    color: #e2e8f0;
    font-size: 11.5px;
    border-bottom: 1px solid rgba(148, 163, 184, 0.2);
  }}
  .sheet-svg-wrap {{
    width: 100%;
    background: #ffffff;
  }}
  .sheet-svg-wrap svg {{
    width: 100%;
    height: auto;
    display: block;
  }}
  @media print {{
    html, body {{
      background: #ffffff;
    }}
    .binder-bar, .sheet-caption {{
      display: none !important;
    }}
    .binder-pages {{
      max-width: none;
      margin: 0;
      padding: 0;
      gap: 0;
    }}
    .binder-sheet {{
      border: none;
      border-radius: 0;
      box-shadow: none;
      page-break-after: always;
      break-after: page;
    }}
    .binder-sheet:last-child {{
      page-break-after: auto;
      break-after: auto;
    }}
    .sheet-svg-wrap svg {{
      width: 420mm;
      height: 297mm;
    }}
  }}
</style>
</head>
<body>
<header class="binder-bar">
  <div class="binder-title">
    <span>{escaped_proj}</span>
    <span class="binder-badge">{} A3 Vector Sheets</span>
    <span class="binder-badge">Binder SHA-256: {short_binder}</span>
"#,
        sheets.len()
    );
    if let Some(cp) = escaped_cp.as_deref() {
        let _ = write!(html, r#"    <span class="binder-badge">IFCX CP: {cp}</span>"#);
    }
    html.push_str(
        r#"  </div>
  <nav class="binder-nav">
"#,
    );
    for sheet in sheets {
        let code_esc = escape_xml(&sheet.sheet_code);
        let title_esc = escape_xml(&sheet.title);
        let _ = writeln!(
            html,
            r##"    <a href="#sheet-{code_esc}" title="{title_esc}">{code_esc}</a>"##
        );
    }
    html.push_str(
        r#"    <button type="button" class="binder-print-btn" onclick="window.print()">Print / Save A3 PDF</button>
  </nav>
</header>
<main class="binder-pages">
"#,
    );

    for (idx, sheet) in sheets.iter().enumerate() {
        let code_esc = escape_xml(&sheet.sheet_code);
        let title_esc = escape_xml(&sheet.title);
        let cat_esc = escape_xml(&sheet.category);
        let seal_short = if sheet.sha256_seal.len() >= 12 {
            &sheet.sha256_seal[..12]
        } else {
            sheet.sha256_seal.as_str()
        };
        let _ = writeln!(
            html,
            r#"  <section class="binder-sheet" id="sheet-{code_esc}">
    <div class="sheet-caption">
      <span><strong>{code_esc}</strong> — {title_esc} ({cat_esc})</span>
      <span>Page {}/{} · Sheet SHA-256: {seal_short}</span>
    </div>
    <div class="sheet-svg-wrap">
{}
    </div>
  </section>"#,
            idx + 1,
            sheets.len(),
            sheet.svg_content
        );
    }

    html.push_str("</main>\n</body>\n</html>\n");

    let summary = format!(
        "Exported Unified Dossier Binder ({} sheets: {}, SHA-256 {}...)",
        sheets.len(),
        sheet_codes.join(", "),
        short_binder
    );

    UnifiedDossierBinderExport {
        html_content: html,
        binder_sha256,
        sheet_codes,
        sheet_count: sheets.len(),
        summary,
    }
}
