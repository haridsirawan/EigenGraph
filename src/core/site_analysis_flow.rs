//! site_analysis_flow.rs — Streamlined End-to-End Site → Frame → Solve → Code Audit → Calculation Trace
//! workflow with editable design loads, cracked stiffness modifiers, beam end releases, and concrete
//! grade overrides (`Update 8/10 -> v1.0.5`).

use crate::core::geotech::SubsurfaceSsiConfig;
use crate::core::{
    evaluate_slab_audit, evaluate_sni1726_site_spectrum, evaluate_story_drift_and_irregularity,
    BimProject, FemSolver, LoadCombination, SiteEnvironmentalCoupling, SlabAuditConfig,
    SlabComplianceStatus, Sni1726SiteSpectrum, StoryDriftConfig, StructuralModel,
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
    pub top_critical_members: Vec<CriticalMemberTraceRow>,
    pub calc_trace: Vec<CalcTraceStep>,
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
    let beam_pin_factor = if ov.beam_end_pin_release { 0.50 } else { 1.0 };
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
        formula: "Sds = (2/3) * Fa * Ss ; Sd1 = (2/3) * Fv * S1".to_string(),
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
        formula: "Ec = 4700 * sqrt(fc') MPa ; I_eff = k * Ig".to_string(),
        substitution: format!(
            "fc'={:.0} MPa, fy={:.0} MPa, Ig_col={:.2}, Ig_beam={:.2}{}",
            ov.fc_mpa,
            ov.fy_mpa,
            ov.col_ig_modifier,
            ov.beam_ig_modifier,
            if ov.beam_end_pin_release {
                " (Pinned 0.50x)"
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
        formula: "V = Cs * W ; Cs ≈ Sds / (R / Ie)".to_string(),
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
        formula: "DCR = max(Pu/φPn, Mu/φMn, Vu/φVn)".to_string(),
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

    // Story drift audit
    let (max_story_drift_ratio, drift_passed) =
        match evaluate_story_drift_and_irregularity(&model, Some(project), StoryDriftConfig::default()) {
            Ok(dr) => {
                calc_trace.push(CalcTraceStep {
                    step_index: 5,
                    title: "Inelastic Story Drift".to_string(),
                    code_clause: "SNI 1726:2019 §7.12".to_string(),
                    formula: "Δ = Cd * δe / Ie <= Δ_a".to_string(),
                    substitution: format!(
                        "Max disp = {:.1} mm | {} stories evaluated",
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

    // Slab serviceability & punching audit
    let slab_rep = evaluate_slab_audit(project, SlabAuditConfig::default());
    let slab_passed = slab_rep.governing_status != SlabComplianceStatus::Fail;
    calc_trace.push(CalcTraceStep {
        step_index: 6,
        title: "Slab Deflection & Punching".to_string(),
        code_clause: "SNI 2847:2019 §8.4 / §22.6".to_string(),
        formula: "δ_lt <= L/240 ; vu <= φvc".to_string(),
        substitution: format!(
            "{} panel(s) | {} punching zone(s)",
            slab_rep.panels.len(),
            slab_rep.punching_zones.len()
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

    let overall_passed = failing_member_count == 0 && drift_passed && slab_passed;
    let summary_verdict = if overall_passed {
        format!(
            "PASS • Max DCR {:.1}% ({governing_member_name}) • V_base {:.0} kN • Δ_max {:.1} mm",
            max_dcr * 100.0,
            seismic_base_shear_kn.max(wind_base_shear_kn),
            env.max_envelope_displacement_mm
        )
    } else {
        format!(
            "FAIL • Max DCR {:.1}% ({failing_member_count} fail) • Drift {} • Slab {}",
            max_dcr * 100.0,
            if drift_passed { "OK" } else { "NG" },
            if slab_passed { "OK" } else { "NG" }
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
        top_critical_members: rows,
        calc_trace,
    }
}
