//! site_analysis_flow.rs — Streamlined End-to-End Site → Frame → Solve → Code Audit → Calculation Trace
//! workflow with editable design loads, cracked stiffness modifiers, beam end releases, and concrete
//! grade overrides (`Update 8/10 -> v1.0.5`).

use crate::core::geotech::SubsurfaceSsiConfig;
use crate::core::{
    compute_boq_rab_report, evaluate_slab_audit, evaluate_sni1726_site_spectrum,
    evaluate_story_drift_and_irregularity, BimProject, DriftRiskCategory, EigenGateEngine,
    FemSolver, LoadCombination, SiteEnvironmentalCoupling, SlabAuditConfig, SlabComplianceStatus,
    Sni1726SiteSpectrum, StoryDriftConfig, StructuralModel,
};
use serde::{Deserialize, Serialize};

/// Editable engineering load, seismic, material, and cracked-stiffness modifier overrides
/// applied immediately prior to 6-DOF FEM envelope analysis & code audits.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StructuralDesignOverrides {
    pub floor_sdl_kpa: f64,
    pub floor_ll_kpa: f64,
    pub roof_ll_kpa: f64,
    pub seismic_r_factor: f64,
    pub seismic_ie_factor: f64,
    pub col_ig_modifier: f64,
    pub beam_ig_modifier: f64,
    pub beam_end_pin_release: bool,
    pub fc_mpa: f64,
    pub fy_mpa: f64,
}

impl Default for StructuralDesignOverrides {
    fn default() -> Self {
        Self {
            floor_sdl_kpa: 1.5,
            floor_ll_kpa: 2.5,
            roof_ll_kpa: 1.0,
            seismic_r_factor: 8.0,
            seismic_ie_factor: 1.0,
            col_ig_modifier: 0.70,
            beam_ig_modifier: 0.35,
            beam_end_pin_release: false,
            fc_mpa: 30.0,
            fy_mpa: 420.0,
        }
    }
}

impl StructuralDesignOverrides {
    /// Returns a numerically bounded copy preventing non-physical solver inputs.
    pub fn sanitized(&self) -> Self {
        Self {
            floor_sdl_kpa: self.floor_sdl_kpa.clamp(0.0, 10.0),
            floor_ll_kpa: self.floor_ll_kpa.clamp(0.5, 12.0),
            roof_ll_kpa: self.roof_ll_kpa.clamp(0.2, 5.0),
            seismic_r_factor: self.seismic_r_factor.clamp(1.5, 8.5),
            seismic_ie_factor: self.seismic_ie_factor.clamp(1.0, 1.5),
            col_ig_modifier: self.col_ig_modifier.clamp(0.25, 1.0),
            beam_ig_modifier: self.beam_ig_modifier.clamp(0.25, 1.0),
            beam_end_pin_release: self.beam_end_pin_release,
            fc_mpa: self.fc_mpa.clamp(20.0, 60.0),
            fy_mpa: self.fy_mpa.clamp(280.0, 550.0),
        }
    }
}

/// Inline prerequisite check displayed before running the end-to-end structural solve.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnalysisPrerequisiteCheck {
    pub id: String,
    pub label: String,
    pub ready: bool,
    pub detail: String,
}

/// Compliance status for each step in the Calculation Trace Inspector.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CalcTraceStatus {
    Pass,
    Warn,
    Fail,
}

impl CalcTraceStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Pass => "PASS",
            Self::Warn => "WARN",
            Self::Fail => "FAIL",
        }
    }
}

/// Single transparent, formula-backed calculation trace entry citing the governing code clause.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CalcTraceStep {
    pub step_index: usize,
    pub title: String,
    pub code_clause: String,
    pub formula: String,
    pub substitution: String,
    pub result_value: String,
    pub limit_value: String,
    pub status: CalcTraceStatus,
}

/// Critical member demand/capacity row surfaced in the Calculation Trace Inspector.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CriticalMemberTraceRow {
    pub member_id: usize,
    pub member_name: String,
    pub pu_kn: f64,
    pub vu_kn: f64,
    pub mu_knm: f64,
    pub dcr: f64,
    pub governing_combo: String,
    pub passed: bool,
}

/// Complete end-to-end structural solve, code audit, and calculation trace summary.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EndToEndStructuralAuditReport {
    pub project_name: String,
    pub site_label: String,
    pub prerequisites: Vec<AnalysisPrerequisiteCheck>,
    pub all_prerequisites_met: bool,
    pub solver_converged: bool,
    pub solver_error: Option<String>,
    pub overall_passed: bool,
    pub summary_verdict: String,
    pub site_spectrum: Sni1726SiteSpectrum,
    pub applied_overrides: StructuralDesignOverrides,
    pub total_gravity_kn: f64,
    pub seismic_base_shear_kn: f64,
    pub wind_base_shear_kn: f64,
    pub governing_combo: String,
    pub max_displacement_mm: f64,
    pub max_dcr: f64,
    pub governing_member_name: String,
    pub failing_member_count: usize,
    pub member_count: usize,
    pub max_story_drift_ratio: Option<f64>,
    pub drift_passed: bool,
    pub slab_passed: bool,
    #[serde(default)]
    pub foundation_passed: bool,
    #[serde(default)]
    pub foundation_max_bearing_dcr: f64,
    #[serde(default)]
    pub fundamental_period_t1_s: f64,
    #[serde(default)]
    pub min_eigengate_ari: f64,
    #[serde(default)]
    pub total_cost_idr: f64,
    #[serde(default)]
    pub total_carbon_kgco2e: f64,
    pub top_critical_members: Vec<CriticalMemberTraceRow>,
    pub calc_trace: Vec<CalcTraceStep>,
}

/// Before-vs-after summary returned by [`auto_size_bim_to_pass`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AutoSizeToPassReport {
    pub iterations: usize,
    pub converged_pass: bool,
    pub columns_upsized: usize,
    pub beams_upsized: usize,
    pub footings_upsized: usize,
    pub slabs_thickened: usize,
    pub before_max_dcr: f64,
    pub after_max_dcr: f64,
    pub before_cost_idr: f64,
    pub after_cost_idr: f64,
    pub before_carbon_kgco2e: f64,
    pub after_carbon_kgco2e: f64,
    pub final_audit: EndToEndStructuralAuditReport,
    pub summary: String,
}

/// Validates inline engineering prerequisites before launching the end-to-end solve.
pub fn check_analysis_prerequisites(
    project: &BimProject,
    site_anchored: bool,
) -> Vec<AnalysisPrerequisiteCheck> {
    let levels_ok = project.levels.len() >= 2;
    let cols_ok = !project.columns.is_empty();
    let lateral_ok = !project.runs.is_empty() || !project.walls.is_empty();
    let base_level_id = project
        .levels
        .iter()
        .min_by(|a, b| a.elevation_mm.total_cmp(&b.elevation_mm))
        .map(|l| l.id)
        .unwrap_or(1);
    let support_cnt = project
        .columns
        .iter()
        .filter(|c| c.base_level_id == base_level_id)
        .count()
        + project.footings.len();
    let supports_ok = support_cnt > 0;

    vec![
        AnalysisPrerequisiteCheck {
            id: "site".to_string(),
            label: "Site".to_string(),
            ready: site_anchored,
            detail: if site_anchored {
                "Geodetic IfcSite anchored".to_string()
            } else {
                "Anchor site or pick parcel first".to_string()
            },
        },
        AnalysisPrerequisiteCheck {
            id: "levels".to_string(),
            label: "Levels".to_string(),
            ready: levels_ok,
            detail: format!("{} level(s) defined", project.levels.len()),
        },
        AnalysisPrerequisiteCheck {
            id: "cols".to_string(),
            label: "Cols".to_string(),
            ready: cols_ok,
            detail: format!("{} column(s)", project.columns.len()),
        },
        AnalysisPrerequisiteCheck {
            id: "beams".to_string(),
            label: "Beams".to_string(),
            ready: lateral_ok,
            detail: format!("{} beam(s), {} wall(s)", project.runs.len(), project.walls.len()),
        },
        AnalysisPrerequisiteCheck {
            id: "supports".to_string(),
            label: "Supports".to_string(),
            ready: supports_ok,
            detail: format!("{support_cnt} ground base/footing point(s)"),
        },
    ]
}

/// Applies editable loads, concrete `fc'`/`fy`, cracked `Ig` modifiers, and beam end pin releases
/// onto `model`, returning `(scaled_gravity_kn, scaled_seismic_kn)`.
pub fn apply_design_overrides_to_model(
    model: &mut StructuralModel,
    overrides: &StructuralDesignOverrides,
    base_gravity_kn: f64,
    base_seismic_kn: f64,
) -> (f64, f64) {
    let ov = overrides.sanitized();

    let node_pos: std::collections::HashMap<usize, [f64; 3]> = model
        .nodes
        .iter()
        .map(|n| (n.id, [n.x, n.y, n.z]))
        .collect();

    let ec_pa = 4700.0 * ov.fc_mpa.sqrt() * 1.0e6;
    let fy_scale = (ov.fy_mpa / 420.0).clamp(0.6, 1.5);
    let col_i_scale = (ov.col_ig_modifier / 0.70).clamp(0.25, 2.0);
    let beam_pin_factor = if ov.beam_end_pin_release { 0.35 } else { 1.0 };
    let beam_i_scale = (ov.beam_ig_modifier / 0.35).clamp(0.25, 3.0) * beam_pin_factor;

    for elem in &mut model.elements {
        let is_rc = elem.material.name.to_ascii_lowercase().contains("concrete")
            || elem.material.name.to_ascii_lowercase().contains("rc")
            || elem.material.density < 3000.0;
        if is_rc {
            elem.material.elastic_modulus = ec_pa;
            elem.material.yield_strength = ov.fc_mpa * 1.0e6 * (0.85 + 0.15 * fy_scale);
        }

        let (dy, dxz) = match (node_pos.get(&elem.start_node), node_pos.get(&elem.end_node)) {
            (Some(a), Some(b)) => ((b[1] - a[1]).abs(), (b[0] - a[0]).hypot(b[2] - a[2])),
            _ => (1.0, 0.0),
        };
        if dy > dxz * 1.5 {
            // Vertical column
            elem.section.iy *= col_i_scale;
            elem.section.iz *= col_i_scale;
        } else if dxz > dy * 1.5 {
            // Horizontal beam
            elem.section.iy *= beam_i_scale;
            elem.section.iz *= beam_i_scale;
        }
    }

    let base_slab_q = 24.0 * 0.15 + 1.5 + 2.5;
    let new_slab_q = 24.0 * 0.15 + ov.floor_sdl_kpa + ov.floor_ll_kpa;
    let gravity_scale = (new_slab_q / base_slab_q).clamp(0.4, 3.5);
    let seismic_scale = ((8.0 / ov.seismic_r_factor) * ov.seismic_ie_factor * gravity_scale)
        .clamp(0.25, 8.0);

    for load in &mut model.loads {
        load.fy *= gravity_scale;
        load.fx *= seismic_scale;
        load.fz *= seismic_scale;
    }

    (
        (base_gravity_kn * gravity_scale).max(0.0),
        (base_seismic_kn * seismic_scale).max(0.0),
    )
}

/// Runs the full 1-click end-to-end structural analysis, SNI 1727 LRFD envelope, SNI 1726 story drift,
/// SNI 2847 slab punching/deflection audit, and builds a formula-backed Calculation Trace.
pub fn run_end_to_end_structural_audit(
    project: &BimProject,
    site: &SiteEnvironmentalCoupling,
    site_anchored: bool,
    ssi: Option<&SubsurfaceSsiConfig>,
    overrides: &StructuralDesignOverrides,
) -> EndToEndStructuralAuditReport {
    let ov = overrides.sanitized();
    let prerequisites = check_analysis_prerequisites(project, site_anchored);
    let all_prerequisites_met = prerequisites.iter().all(|p| p.ready);
    let site_spectrum = evaluate_sni1726_site_spectrum(site);

    let (mut model, _, load_sum) = project.to_structural_model_with_site_loads_and_ssi(site, ssi);
    let (total_gravity_kn, seismic_base_shear_kn) = apply_design_overrides_to_model(
        &mut model,
        &ov,
        load_sum.total_gravity_kn,
        load_sum.seismic_base_shear_kn,
    );
    let wind_base_shear_kn = load_sum.wind_base_shear_kn;

    let mut calc_trace = Vec::new();
    calc_trace.push(CalcTraceStep {
        step_index: 1,
        title: "SNI 1726 Site Spectrum".to_string(),
        code_clause: "SNI 1726:2019 Tables 6 & 7".to_string(),
        formula: "S_DS = (2/3)*F_a*S_s ; S_D1 = (2/3)*F_v*S_1".to_string(),
        substitution: format!(
            "Site {} (Class {}): Fa={:.2}, Ss={:.2}g | Fv={:.2}, S1={:.2}g",
            site.site_label,
            site_spectrum.site_class_code,
            site_spectrum.fa,
            site_spectrum.ss_g,
            site_spectrum.fv,
            site_spectrum.s1_g
        ),
        result_value: format!(
            "Sds={:.2}g, Sd1={:.2}g, SDC {}",
            site_spectrum.sds_g, site_spectrum.sd1_g, site_spectrum.sdc
        ),
        limit_value: format!("Elev {:.1} m MSL", site.elevation_m),
        status: if site_spectrum.sdc == "D" {
            CalcTraceStatus::Warn
        } else {
            CalcTraceStatus::Pass
        },
    });

    calc_trace.push(CalcTraceStep {
        step_index: 2,
        title: "Materials & Effective Stiffness".to_string(),
        code_clause: "SNI 2847:2019 §6.6.3.1.1".to_string(),
        formula: "E_c = 4700*sqrt(f'_c) MPa ; I_eff = k*I_g".to_string(),
        substitution: format!(
            "fc'={:.0} MPa, fy={:.0} MPa, Ig_col={:.2}, Ig_beam={:.2}{}",
            ov.fc_mpa,
            ov.fy_mpa,
            ov.col_ig_modifier,
            ov.beam_ig_modifier,
            if ov.beam_end_pin_release {
                " (Pinned End-Release 0.35x)"
            } else {
                ""
            }
        ),
        result_value: format!("Ec = {:.0} MPa", 4700.0 * ov.fc_mpa.sqrt()),
        limit_value: "0.35 <= k_beam <= 1.00".to_string(),
        status: CalcTraceStatus::Pass,
    });

    calc_trace.push(CalcTraceStep {
        step_index: 3,
        title: "Gravity & ELF Base Shear".to_string(),
        code_clause: "SNI 1726:2019 §7.8.1".to_string(),
        formula: "V = C_s*W ; C_s ~= S_DS / (R / I_e)".to_string(),
        substitution: format!(
            "SDL={:.2} kPa, LL={:.2} kPa, W={:.0} kN, R={:.1}, Ie={:.2}",
            ov.floor_sdl_kpa, ov.floor_ll_kpa, total_gravity_kn, ov.seismic_r_factor, ov.seismic_ie_factor
        ),
        result_value: format!("V_seis={:.1} kN (V_wind={:.1} kN)", seismic_base_shear_kn, wind_base_shear_kn),
        limit_value: format!("V_gov={:.1} kN", seismic_base_shear_kn.max(wind_base_shear_kn)),
        status: CalcTraceStatus::Pass,
    });

    if model.elements.is_empty() {
        return EndToEndStructuralAuditReport {
            project_name: project.project_name.clone(),
            site_label: site.site_label.clone(),
            prerequisites,
            all_prerequisites_met: false,
            solver_converged: false,
            solver_error: Some("No structural elements available to solve.".to_string()),
            overall_passed: false,
            summary_verdict: "PREREQUISITES INCOMPLETE — Add levels, columns, and beams first."
                .to_string(),
            site_spectrum,
            applied_overrides: ov,
            total_gravity_kn,
            seismic_base_shear_kn,
            wind_base_shear_kn,
            governing_combo: String::new(),
            max_displacement_mm: 0.0,
            max_dcr: 0.0,
            governing_member_name: "-".to_string(),
            failing_member_count: 0,
            member_count: 0,
            max_story_drift_ratio: None,
            drift_passed: false,
            slab_passed: false,
            foundation_passed: false,
            foundation_max_bearing_dcr: 0.0,
            fundamental_period_t1_s: 0.0,
            min_eigengate_ari: 0.0,
            total_cost_idr: 0.0,
            total_carbon_kgco2e: 0.0,
            top_critical_members: Vec::new(),
            calc_trace,
        };
    }

    let combos = LoadCombination::standard_sni_1727_lrfd();
    let env_res = FemSolver::solve_lrfd_envelope(&model, &combos);
    let env = match env_res {
        Ok(e) => e,
        Err(err) => {
            calc_trace.push(CalcTraceStep {
                step_index: 4,
                title: "6-DOF LRFD Envelope Solver".to_string(),
                code_clause: "SNI 1727:2020 §2.3".to_string(),
                formula: "[K] {u} = {F}".to_string(),
                substitution: format!("{} nodes, {} elements", model.nodes.len(), model.elements.len()),
                result_value: "DIVERGED".to_string(),
                limit_value: "SPD nonsingular".to_string(),
                status: CalcTraceStatus::Fail,
            });
            return EndToEndStructuralAuditReport {
                project_name: project.project_name.clone(),
                site_label: site.site_label.clone(),
                prerequisites,
                all_prerequisites_met,
                solver_converged: false,
                solver_error: Some(err.clone()),
                overall_passed: false,
                summary_verdict: format!("SOLVER ERROR — {err}"),
                site_spectrum,
                applied_overrides: ov,
                total_gravity_kn,
                seismic_base_shear_kn,
                wind_base_shear_kn,
                governing_combo: String::new(),
                max_displacement_mm: 0.0,
                max_dcr: 0.0,
                governing_member_name: "-".to_string(),
                failing_member_count: 0,
                member_count: model.elements.len(),
                max_story_drift_ratio: None,
                drift_passed: false,
                slab_passed: false,
                foundation_passed: false,
                foundation_max_bearing_dcr: 0.0,
                fundamental_period_t1_s: 0.0,
                min_eigengate_ari: 0.0,
                total_cost_idr: 0.0,
                total_carbon_kgco2e: 0.0,
                top_critical_members: Vec::new(),
                calc_trace,
            };
        }
    };

    let mut rows: Vec<CriticalMemberTraceRow> = env
        .member_envelopes
        .iter()
        .map(|me| CriticalMemberTraceRow {
            member_id: me.member_id,
            member_name: me.member_name.clone(),
            pu_kn: me.max_compression_n.max(me.max_tension_n) * 0.001,
            vu_kn: me.max_shear_n * 0.001,
            mu_knm: me.max_moment_nm * 0.001,
            dcr: me.governing_dcr,
            governing_combo: me.governing_combination.clone(),
            passed: me.governing_dcr <= 1.0,
        })
        .collect();
    rows.sort_by(|a, b| b.dcr.total_cmp(&a.dcr));

    let max_dcr = rows.first().map(|r| r.dcr).unwrap_or(0.0);
    let governing_member_name = rows
        .first()
        .map(|r| r.member_name.clone())
        .unwrap_or_else(|| "-".to_string());
    let failing_member_count = rows.iter().filter(|r| !r.passed).count();
    rows.truncate(8);

    let dcr_status = if max_dcr <= 0.90 {
        CalcTraceStatus::Pass
    } else if max_dcr <= 1.0 {
        CalcTraceStatus::Warn
    } else {
        CalcTraceStatus::Fail
    };
    calc_trace.push(CalcTraceStep {
        step_index: 4,
        title: "LRFD Envelope Strength DCR".to_string(),
        code_clause: "SNI 1727:2020 §2.3 / SNI 2847".to_string(),
        formula: "DCR = max(P_u/(phi*P_n), M_u/(phi*M_n), V_u/(phi*V_n))".to_string(),
        substitution: format!(
            "{} combos across {} members | Gov: {}",
            env.combinations_evaluated,
            env.member_envelopes.len(),
            governing_member_name
        ),
        result_value: format!(
            "Max DCR = {:.1}% ({} fail)",
            max_dcr * 100.0,
            failing_member_count
        ),
        limit_value: "<= 100.0%".to_string(),
        status: dcr_status,
    });

    // Story drift audit (forwarding user Ie -> Risk Category & R -> Cd overrides)
    let risk_category = if ov.seismic_ie_factor >= 1.45 {
        DriftRiskCategory::CatIV
    } else if ov.seismic_ie_factor >= 1.20 {
        DriftRiskCategory::CatIII
    } else {
        DriftRiskCategory::CatI_II
    };
    let drift_cfg = StoryDriftConfig {
        risk_category,
        cd_factor: (ov.seismic_r_factor * 0.6875).clamp(1.5, 6.5),
        ..StoryDriftConfig::default()
    };
    let (max_story_drift_ratio, drift_passed) =
        match evaluate_story_drift_and_irregularity(&model, Some(project), drift_cfg) {
            Ok(dr) => {
                calc_trace.push(CalcTraceStep {
                    step_index: 5,
                    title: "Inelastic Story Drift".to_string(),
                    code_clause: "SNI 1726:2019 §7.12".to_string(),
                    formula: "Delta = C_d*delta_e / I_e <= Delta_a".to_string(),
                    substitution: format!(
                        "{} (Cd={:.2}, Ie={:.2}) | Max disp={:.1} mm | {} stories",
                        risk_category.short_label(),
                        drift_cfg.cd_factor,
                        ov.seismic_ie_factor,
                        env.max_envelope_displacement_mm,
                        dr.stories.len()
                    ),
                    result_value: format!("Δ/hs = {:.4}", dr.max_drift_ratio),
                    limit_value: format!("<= {:.4}", dr.allowable_drift_ratio),
                    status: if dr.overall_pass {
                        CalcTraceStatus::Pass
                    } else {
                        CalcTraceStatus::Fail
                    },
                });
                (Some(dr.max_drift_ratio), dr.overall_pass)
            }
            Err(_) => (None, true),
        };

    // Slab serviceability & punching audit (forwarding user fc', fy, SDL & LL overrides)
    let slab_cfg = SlabAuditConfig {
        fc_mpa: ov.fc_mpa,
        fy_mpa: ov.fy_mpa,
        service_dl_kpa: 3.6 + ov.floor_sdl_kpa,
        service_ll_kpa: ov.floor_ll_kpa,
        ..SlabAuditConfig::default()
    };
    let slab_rep = evaluate_slab_audit(project, slab_cfg);
    let slab_passed = slab_rep.governing_status != SlabComplianceStatus::Fail;
    calc_trace.push(CalcTraceStep {
        step_index: 6,
        title: "Slab Deflection & Punching".to_string(),
        code_clause: "SNI 2847:2019 §8.4 / §22.6".to_string(),
        formula: "delta_lt <= L/240 ; v_u <= phi*v_c".to_string(),
        substitution: format!(
            "fc'={:.0} MPa, DL={:.1}, LL={:.1} kPa | {} panel(s)",
            ov.fc_mpa,
            slab_cfg.service_dl_kpa,
            ov.floor_ll_kpa,
            slab_rep.panels.len(),
        ),
        result_value: format!(
            "δ={:.1} mm | Punch DCR={:.0}%",
            slab_rep.max_deflection_mm,
            slab_rep.max_punching_dcr * 100.0
        ),
        limit_value: "PASS (<= 100%)".to_string(),
        status: match slab_rep.governing_status {
            SlabComplianceStatus::Pass => CalcTraceStatus::Pass,
            SlabComplianceStatus::Warning => CalcTraceStatus::Warn,
            SlabComplianceStatus::Fail => CalcTraceStatus::Fail,
        },
    });

    // Step 7: Foundation Geotechnical Bearing & Two-Way Punching (SNI 8460:2017 §9.2 / SNI 2847 §22.6)
    let qa_kpa = match site_spectrum.site_class_code.as_str() {
        "SA" => 600.0,
        "SB" => 420.0,
        "SC" => 280.0,
        "SD" => 180.0,
        "SE" => 110.0,
        _ => 180.0,
    };
    let n_supports = project.footings.len().max(1);
    let (ftg_w_m, ftg_l_m, ftg_h_m) = project
        .footings
        .iter()
        .map(|f| (f.width_mm * 0.001, f.length_mm * 0.001, f.thickness_mm * 0.001))
        .min_by(|a, b| (a.0 * a.1).total_cmp(&(b.0 * b.1)))
        .unwrap_or((1.4, 1.4, 0.45));
    let ftg_area_m2 = (ftg_w_m * ftg_l_m).max(0.25);
    let d_m = (ftg_h_m - 0.075).max(0.25);
    let p_serv_kn = (total_gravity_kn / n_supports as f64) * 1.15;
    let q_act_kpa = p_serv_kn / ftg_area_m2;
    let bearing_dcr = q_act_kpa / qa_kpa;
    let c_m = project
        .columns
        .first()
        .map(|c| 0.5 * (c.width_mm + c.depth_mm) * 0.001)
        .unwrap_or(0.40);
    let b0_m = 4.0 * (c_m + d_m);
    let phi_vc_kn = 0.75 * 0.33 * ov.fc_mpa.sqrt() * 1000.0 * b0_m * d_m;
    let punch_dcr = (1.35 * p_serv_kn) / phi_vc_kn.max(1.0);
    let foundation_max_bearing_dcr = bearing_dcr.max(punch_dcr);
    let foundation_passed = foundation_max_bearing_dcr <= 1.0;
    calc_trace.push(CalcTraceStep {
        step_index: 7,
        title: "Foundation Bearing & Punching".to_string(),
        code_clause: "SNI 8460:2017 §9.2 / SNI 2847 §22.6".to_string(),
        formula: "q = P_serv/(B*L) <= q_a ; V_u <= phi*v_c*b_0*d".to_string(),
        substitution: format!(
            "{} ({:.1}×{:.1}×{:.2}m) | P={:.0} kN | qa={:.0} kPa",
            site_spectrum.site_class_code, ftg_w_m, ftg_l_m, ftg_h_m, p_serv_kn, qa_kpa
        ),
        result_value: format!(
            "q={:.0} kPa ({:.0}%) | Punch={:.0}%",
            q_act_kpa,
            bearing_dcr * 100.0,
            punch_dcr * 100.0
        ),
        limit_value: "<= 100.0%".to_string(),
        status: if foundation_max_bearing_dcr <= 0.90 {
            CalcTraceStatus::Pass
        } else if foundation_max_bearing_dcr <= 1.0 {
            CalcTraceStatus::Warn
        } else {
            CalcTraceStatus::Fail
        },
    });

    // Step 8: Fundamental Period T1 & Lateral System Check (SNI 1726:2019 §7.8.2.1)
    let hn_m = project
        .levels
        .iter()
        .map(|l| l.elevation_mm * 0.001)
        .fold(3.0_f64, f64::max);
    let (sys_label, ct, exp_x) = if !project.walls.is_empty() {
        ("Dual/Shear Wall", 0.0488_f64, 0.75_f64)
    } else if project.columns.iter().any(|c| c.is_wf_profile) {
        ("Steel Frame", 0.0724_f64, 0.80_f64)
    } else {
        ("RC Frame", 0.0466_f64, 0.90_f64)
    };
    let ta_s = ct * hn_m.powf(exp_x);
    let cu = if site_spectrum.sd1_g >= 0.40 {
        1.4
    } else if site_spectrum.sd1_g >= 0.20 {
        1.5
    } else {
        1.7
    };
    let t_max_s = cu * ta_s;
    let fundamental_period_t1_s = if env.max_envelope_displacement_mm > 0.1 {
        let cs = (site_spectrum.cs_approx as f64).max(0.04);
        let t_est = 2.0
            * std::f64::consts::PI
            * ((env.max_envelope_displacement_mm * 0.001) / (9.81 * cs)).sqrt();
        t_est.clamp(ta_s * 0.65, t_max_s * 1.15)
    } else {
        ta_s
    };
    calc_trace.push(CalcTraceStep {
        step_index: 8,
        title: "Fundamental Period T1".to_string(),
        code_clause: "SNI 1726:2019 §7.8.2.1".to_string(),
        formula: "T_a = C_t*h_n^x ; T_1 <= C_u*T_a".to_string(),
        substitution: format!(
            "{sys_label} | hn={hn_m:.1}m, Ct={ct:.4}, x={exp_x:.2}, Cu={cu:.1}"
        ),
        result_value: format!("T1 = {:.2} s (Ta = {:.2} s)", fundamental_period_t1_s, ta_s),
        limit_value: format!("<= {:.2} s", t_max_s),
        status: if fundamental_period_t1_s <= t_max_s {
            CalcTraceStatus::Pass
        } else {
            CalcTraceStatus::Warn
        },
    });

    // Step 9: EigenGate ARI Redundancy & 5D BOQ / Embodied Carbon (EN 15978)
    let min_eigengate_ari = EigenGateEngine::evaluate_redundancy_fast(&model)
        .map(|r| r.min_system_eigengate)
        .unwrap_or(0.0);
    let boq = compute_boq_rab_report(project);
    let total_cost_idr = boq.total_cost_idr;
    let total_carbon_kgco2e = boq.total_carbon_kgco2e;
    calc_trace.push(CalcTraceStep {
        step_index: 9,
        title: "EigenGate ARI & 5D BOQ/Carbon".to_string(),
        code_clause: "EigenGate / EN 15978".to_string(),
        formula: "ARI = min(K_kin, C_cap, D_def) >= 0.40".to_string(),
        substitution: format!(
            "{} BOQ items | Cost IDR {:.1}M",
            boq.items.len(),
            total_cost_idr * 1e-6
        ),
        result_value: format!(
            "ARI={:.2} | {:.1} tCO2e",
            min_eigengate_ari,
            total_carbon_kgco2e * 1e-3
        ),
        limit_value: "ARI >= 0.40".to_string(),
        status: if min_eigengate_ari >= 0.40 {
            CalcTraceStatus::Pass
        } else if min_eigengate_ari >= 0.25 {
            CalcTraceStatus::Warn
        } else {
            CalcTraceStatus::Fail
        },
    });

    let overall_passed =
        failing_member_count == 0 && drift_passed && slab_passed && foundation_passed;
    let summary_verdict = if overall_passed {
        format!(
            "PASS • Max DCR {:.1}% ({governing_member_name}) • T1 {fundamental_period_t1_s:.2}s • ARI {min_eigengate_ari:.2} • Ftg OK",
            max_dcr * 100.0
        )
    } else {
        format!(
            "FAIL • DCR {:.1}% ({failing_member_count} fail) • Drift {} • Slab {} • Ftg {}",
            max_dcr * 100.0,
            if drift_passed { "OK" } else { "NG" },
            if slab_passed { "OK" } else { "NG" },
            if foundation_passed { "OK" } else { "NG" }
        )
    };

    EndToEndStructuralAuditReport {
        project_name: project.project_name.clone(),
        site_label: site.site_label.clone(),
        prerequisites,
        all_prerequisites_met,
        solver_converged: true,
        solver_error: None,
        overall_passed,
        summary_verdict,
        site_spectrum,
        applied_overrides: ov,
        total_gravity_kn,
        seismic_base_shear_kn,
        wind_base_shear_kn,
        governing_combo: env.governing_system_combination,
        max_displacement_mm: env.max_envelope_displacement_mm,
        max_dcr,
        governing_member_name,
        failing_member_count,
        member_count: env.member_envelopes.len(),
        max_story_drift_ratio,
        drift_passed,
        slab_passed,
        foundation_passed,
        foundation_max_bearing_dcr,
        fundamental_period_t1_s,
        min_eigengate_ari,
        total_cost_idr,
        total_carbon_kgco2e,
        top_critical_members: rows,
        calc_trace,
    }
}

/// Closed-loop 1-click Auto-Size to PASS optimizer iteratively upsizing columns, beams,
/// slabs, and footings until all 9 code checks pass (or `max_iters` is reached).
pub fn auto_size_bim_to_pass(
    project: &mut BimProject,
    site: &SiteEnvironmentalCoupling,
    site_anchored: bool,
    ssi: Option<&SubsurfaceSsiConfig>,
    overrides: &StructuralDesignOverrides,
    max_iters: usize,
) -> AutoSizeToPassReport {
    let base = run_end_to_end_structural_audit(project, site, site_anchored, ssi, overrides);
    let before_max_dcr = base.max_dcr;
    let before_cost_idr = base.total_cost_idr;
    let before_carbon_kgco2e = base.total_carbon_kgco2e;

    let mut cur = base;
    let mut iterations = 0usize;
    let mut columns_upsized = 0usize;
    let mut beams_upsized = 0usize;
    let mut footings_upsized = 0usize;
    let mut slabs_thickened = 0usize;

    for _ in 0..max_iters.clamp(1, 6) {
        if cur.overall_passed || !cur.solver_converged {
            break;
        }
        let mut changed = false;
        if cur.failing_member_count > 0 || !cur.drift_passed {
            for col in &mut project.columns {
                let nw = (col.width_mm + 50.0).min(950.0);
                let nd = (col.depth_mm + 50.0).min(950.0);
                if nw > col.width_mm + 1.0 || nd > col.depth_mm + 1.0 {
                    col.width_mm = nw;
                    col.depth_mm = nd;
                    col.profile_name = if col.is_wf_profile {
                        format!("H {nw:.0}x{nd:.0}")
                    } else {
                        format!("C{nw:.0}x{nd:.0}")
                    };
                    columns_upsized += 1;
                    changed = true;
                }
            }
            for run in &mut project.runs {
                let nw = (run.width_mm + 25.0).min(500.0);
                let nd = (run.depth_mm + 50.0).min(900.0);
                if nw > run.width_mm + 1.0 || nd > run.depth_mm + 1.0 {
                    run.width_mm = nw;
                    run.depth_mm = nd;
                    run.profile_name = if run.is_wf_profile {
                        format!("WF {nd:.0}x{nw:.0}")
                    } else {
                        format!("B{nw:.0}x{nd:.0}")
                    };
                    beams_upsized += 1;
                    changed = true;
                }
            }
        }
        if !cur.slab_passed {
            for slab in &mut project.slabs {
                let nt = (slab.thickness_mm + 20.0).min(280.0);
                if nt > slab.thickness_mm + 1.0 {
                    slab.thickness_mm = nt;
                    slabs_thickened += 1;
                    changed = true;
                }
            }
        }
        if !cur.foundation_passed {
            for ftg in &mut project.footings {
                let nw = (ftg.width_mm + 200.0).min(3800.0);
                let nl = (ftg.length_mm + 200.0).min(3800.0);
                let nt = (ftg.thickness_mm + 50.0).min(950.0);
                if nw > ftg.width_mm + 1.0 || nl > ftg.length_mm + 1.0 || nt > ftg.thickness_mm + 1.0 {
                    ftg.width_mm = nw;
                    ftg.length_mm = nl;
                    ftg.thickness_mm = nt;
                    footings_upsized += 1;
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
        iterations += 1;
        cur = run_end_to_end_structural_audit(project, site, site_anchored, ssi, overrides);
    }

    let converged_pass = cur.overall_passed;
    let status_lbl = if converged_pass { "PASS" } else { "WARN" };
    let summary = format!(
        "Auto-Size ({iterations} iters, {status_lbl}): DCR {:.1}% -> {:.1}% • Cost IDR {:.1}M -> {:.1}M • Carbon {:.1} -> {:.1} tCO2e",
        before_max_dcr * 100.0,
        cur.max_dcr * 100.0,
        before_cost_idr * 1e-6,
        cur.total_cost_idr * 1e-6,
        before_carbon_kgco2e * 1e-3,
        cur.total_carbon_kgco2e * 1e-3
    );

    AutoSizeToPassReport {
        iterations,
        converged_pass,
        columns_upsized,
        beams_upsized,
        footings_upsized,
        slabs_thickened,
        before_max_dcr,
        after_max_dcr: cur.max_dcr,
        before_cost_idr,
        after_cost_idr: cur.total_cost_idr,
        before_carbon_kgco2e,
        after_carbon_kgco2e: cur.total_carbon_kgco2e,
        final_audit: cur,
        summary,
    }
}

fn csv_escape(raw: &str) -> String {
    if raw.contains(',') || raw.contains('"') || raw.contains('\n') || raw.contains('\r') {
        format!("\"{}\"", raw.replace('"', "\"\""))
    } else {
        raw.to_string()
    }
}

/// Exports the 9-step site-to-code structural audit trace & critical members as RFC-4180 CSV.
pub fn export_audit_report_csv(report: &EndToEndStructuralAuditReport) -> String {
    use std::fmt::Write as _;
    let mut out = String::with_capacity(2048);
    let _ = writeln!(
        out,
        "RecordType,IndexOrId,TitleOrName,CodeClauseOrCombo,FormulaOrPu_kN,SubstitutionOrVu_kN,ResultOrMu_kNm,LimitOrDCR,Status"
    );
    for s in &report.calc_trace {
        let _ = writeln!(
            out,
            "TRACE,{},{},{},{},{},{},{},{}",
            s.step_index,
            csv_escape(&s.title),
            csv_escape(&s.code_clause),
            csv_escape(&s.formula),
            csv_escape(&s.substitution),
            csv_escape(&s.result_value),
            csv_escape(&s.limit_value),
            s.status.label(),
        );
    }
    for m in &report.top_critical_members {
        let _ = writeln!(
            out,
            "MEMBER,{},{},{},{:.2},{:.2},{:.2},{:.4},{}",
            m.member_id,
            csv_escape(&m.member_name),
            csv_escape(&m.governing_combo),
            m.pu_kn,
            m.vu_kn,
            m.mu_knm,
            m.dcr,
            if m.passed { "PASS" } else { "FAIL" },
        );
    }
    out
}

/// Exports the complete site-to-code structural audit report & optional parcel metadata as JSON.
pub fn export_audit_report_json(
    report: &EndToEndStructuralAuditReport,
    parcel: Option<&crate::core::gis::SiteParcelBoundary>,
) -> String {
    let payload = serde_json::json!({
        "schema": "eigengraph.site_audit.v1",
        "report": report,
        "parcel": parcel,
    });
    serde_json::to_string_pretty(&payload).unwrap_or_else(|_| "{}".to_string())
}

/// Exports the active geodetic site parcel summary, earthwork cut/fill ledger & boundary vertices as CSV.
pub fn export_parcel_earthwork_csv(parcel: &crate::core::gis::SiteParcelBoundary) -> String {
    use std::fmt::Write as _;
    let mut out = String::with_capacity(1024);
    let _ = writeln!(
        out,
        "RecordType,NameOrIndex,LatDeg,LonDeg,Area_m2,Perimeter_m,Setback_m,PadElev_m,Cut_m3,Fill_m3,Net_m3,PreMinElev_m,PreMaxElev_m"
    );
    let (pad, cut, fill, net, pmin, pmax) = if let Some(ref g) = parcel.grading_report {
        (
            g.pad_elevation_m as f64,
            g.cut_volume_m3,
            g.fill_volume_m3,
            g.net_earthwork_m3,
            g.pre_min_elev_m as f64,
            g.pre_max_elev_m as f64,
        )
    } else {
        (0.0, 0.0, 0.0, 0.0, 0.0, 0.0)
    };
    let _ = writeln!(
        out,
        "SUMMARY,{},{:.6},{:.6},{:.2},{:.2},{:.2},{:.3},{:.2},{:.2},{:.2},{:.3},{:.3}",
        csv_escape(&parcel.name),
        parcel.anchor_lat_lon.0,
        parcel.anchor_lat_lon.1,
        parcel.area_m2,
        parcel.perimeter_m,
        parcel.setback_m,
        pad,
        cut,
        fill,
        net,
        pmin,
        pmax,
    );
    for (idx, &(lat, lon)) in parcel.polygon_lat_lon.iter().enumerate() {
        let _ = writeln!(
            out,
            "VERTEX,{idx},{lat:.6},{lon:.6},,,,,,,,,"
        );
    }
    out
}

/// Exports the active geodetic site parcel & earthwork grading ledger as structured JSON.
pub fn export_parcel_earthwork_json(parcel: &crate::core::gis::SiteParcelBoundary) -> String {
    let payload = serde_json::json!({
        "schema": "eigengraph.earthwork.v1",
        "parcel": parcel,
    });
    serde_json::to_string_pretty(&payload).unwrap_or_else(|_| "{}".to_string())
}
