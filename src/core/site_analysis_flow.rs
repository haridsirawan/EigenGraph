//! site_analysis_flow.rs — Streamlined End-to-End Site → Frame → Solve → Code Audit → Calculation Trace
//! workflow with editable design loads, cracked stiffness modifiers, beam end releases, and concrete
//! grade overrides (`Update 8/10 -> v1.0.5`).

use crate::core::geotech::SubsurfaceSsiConfig;
use crate::core::{
    compute_boq_rab_report, evaluate_slab_audit, evaluate_sni1726_site_spectrum,
    evaluate_story_drift_and_irregularity, BimProject, DriftRiskCategory, EigenGateEngine,
    FemSolver, FrameEndRelease, LoadCombination, SiteEnvironmentalCoupling, SlabAuditConfig,
    SlabComplianceStatus, Sni1726SiteSpectrum, StoryDriftConfig, StructuralModel,
};
use serde::{Deserialize, Serialize};

fn default_steel_fy_mpa() -> f64 {
    355.0
}

/// Governing structural design code standard selectable for the 11-step site-to-code audit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum DesignCodeStandard {
    #[default]
    Sni2019,
    AsceAci2022,
    Eurocode2023,
}

impl DesignCodeStandard {
    pub fn label(self) -> &'static str {
        match self {
            Self::Sni2019 => "SNI 1726/2847/1727",
            Self::AsceAci2022 => "ASCE 7-22 / ACI 318-19 / AISC 360",
            Self::Eurocode2023 => "Eurocode 2/3/8 (EN 1990–1998)",
        }
    }

    pub fn short_badge(self) -> &'static str {
        match self {
            Self::Sni2019 => "SNI",
            Self::AsceAci2022 => "ASCE/ACI",
            Self::Eurocode2023 => "EC2/EC8",
        }
    }

    pub fn banner_tag(self) -> &'static str {
        match self {
            Self::Sni2019 => "SNI 1726/1727/2847/8460",
            Self::AsceAci2022 => "ASCE 7-22/ACI 318-19/AISC 360",
            Self::Eurocode2023 => "EN 1990/EC2/EC3/EC8",
        }
    }

    pub fn cycle_next(self) -> Self {
        match self {
            Self::Sni2019 => Self::AsceAci2022,
            Self::AsceAci2022 => Self::Eurocode2023,
            Self::Eurocode2023 => Self::Sni2019,
        }
    }

    pub fn from_arg(raw: &str) -> Option<Self> {
        let t = raw.trim().to_ascii_lowercase();
        match t.as_str() {
            "sni" | "sni2019" | "id" => Some(Self::Sni2019),
            "asce" | "aci" | "aisc" | "us" | "asce7" | "aci318" => Some(Self::AsceAci2022),
            "ec" | "ec2" | "ec3" | "ec8" | "eurocode" | "en" | "eu" => Some(Self::Eurocode2023),
            _ => None,
        }
    }

    pub fn load_combinations(self) -> Vec<LoadCombination> {
        match self {
            Self::Sni2019 => LoadCombination::standard_sni_1727_lrfd(),
            Self::AsceAci2022 => LoadCombination::standard_asce_7_22_lrfd(),
            Self::Eurocode2023 => LoadCombination::standard_eurocode_0_uls(),
        }
    }

    /// Concrete secant elastic modulus (MPa) per governing design code.
    pub fn ec_mpa(self, fc_mpa: f64) -> f64 {
        match self {
            Self::Sni2019 | Self::AsceAci2022 => 4700.0 * fc_mpa.sqrt(),
            Self::Eurocode2023 => 22_000.0 * ((fc_mpa + 8.0) / 10.0).powf(0.3),
        }
    }

    pub fn ec_formula(self) -> &'static str {
        match self {
            Self::Sni2019 | Self::AsceAci2022 => "E_c = 4700*sqrt(f'_c) MPa ; I_eff = k*I_g",
            Self::Eurocode2023 => "E_cm = 22*((f_ck+8)/10)^0.3 GPa ; I_eff = k*I_g",
        }
    }

    /// Shear strength reduction factor (`phi_v` for SNI/ACI, `1/gamma_c` for Eurocode 2).
    pub fn shear_phi(self) -> f64 {
        match self {
            Self::Sni2019 | Self::AsceAci2022 => 0.75,
            Self::Eurocode2023 => 1.0 / 1.50,
        }
    }

    /// Flexural strength reduction factor (`phi_f` for SNI/ACI, `1/gamma_s` for Eurocode 2).
    pub fn flexure_phi(self) -> f64 {
        match self {
            Self::Sni2019 | Self::AsceAci2022 => 0.90,
            Self::Eurocode2023 => 1.0 / 1.15,
        }
    }

    /// Drift limit scale factor (EC8 EN 1998-1 §4.4.3.2 damage limitation tightens allowable drift).
    pub fn drift_limit_scale(self) -> f64 {
        match self {
            Self::Sni2019 | Self::AsceAci2022 => 1.0,
            Self::Eurocode2023 => 0.50,
        }
    }

    /// Minimum Strong-Column Weak-Beam flexural capacity ratio (`sum M_nc / sum M_nb`).
    pub fn scwb_min_ratio(self) -> f64 {
        match self {
            Self::Sni2019 | Self::AsceAci2022 => 1.20,
            Self::Eurocode2023 => 1.30,
        }
    }

    /// Authoritative clause citation for audit Steps 1–10.
    pub fn clause(self, step: usize) -> &'static str {
        match (self, step) {
            (Self::Sni2019, 1) => "SNI 1726:2019 Tables 6 & 7",
            (Self::AsceAci2022, 1) => "ASCE 7-22 §11.4.4 / Tables 11.4",
            (Self::Eurocode2023, 1) => "EN 1998-1:2004 §3.2.2",

            (Self::Sni2019, 2) => "SNI 2847:2019 §6.6.3.1.1",
            (Self::AsceAci2022, 2) => "ACI 318-19 §6.6.3.1.1",
            (Self::Eurocode2023, 2) => "EN 1992-1-1 Table 3.1 / §5.4",

            (Self::Sni2019, 3) => "SNI 1726:2019 §7.8.1",
            (Self::AsceAci2022, 3) => "ASCE 7-22 §12.8.1",
            (Self::Eurocode2023, 3) => "EN 1998-1 §4.3.3.2",

            (Self::Sni2019, 4) => "SNI 1727:2020 §2.3 / SNI 2847",
            (Self::AsceAci2022, 4) => "ASCE 7-22 §2.3.1 / ACI 318-19",
            (Self::Eurocode2023, 4) => "EN 1990 §6.4.3 / EN 1992-1-1",

            (Self::Sni2019, 5) => "SNI 1726:2019 §7.12",
            (Self::AsceAci2022, 5) => "ASCE 7-22 §12.12.1",
            (Self::Eurocode2023, 5) => "EN 1998-1 §4.4.3.2 (DLS)",

            (Self::Sni2019, 6) => "SNI 2847:2019 §8.4 / §22.6",
            (Self::AsceAci2022, 6) => "ACI 318-19 §24.2 / §22.6",
            (Self::Eurocode2023, 6) => "EN 1992-1-1 §7.4 / §6.4",

            (Self::Sni2019, 7) => "SNI 8460:2017 §9.2 / SNI 2847 §22.6",
            (Self::AsceAci2022, 7) => "ASCE 7-22 Ch. 12 / ACI 318-19 §13.3",
            (Self::Eurocode2023, 7) => "EN 1997-1 §6.5 / EN 1992-1-1 §6.4",

            (Self::Sni2019, 8) => "SNI 1726:2019 §7.8.2 & §7.9.1.1",
            (Self::AsceAci2022, 8) => "ASCE 7-22 §12.8.2 & §12.9.1.1",
            (Self::Eurocode2023, 8) => "EN 1998-1 §4.3.3.2 & §4.3.3.3.1",

            (Self::Sni2019, 10) => "SNI 1726 §7.8.7 / SNI 2847 §18.7.3.2",
            (Self::AsceAci2022, 10) => "ASCE 7-22 §12.8.7 / ACI 318-19 §18.7.3",
            (Self::Eurocode2023, 10) => "EN 1998-1 §4.4.2.2 & §4.4.2.3 (Eq 4.29)",

            _ => "EigenGate / EN 15978",
        }
    }

    pub fn step11_clause(self, branch: &str) -> &'static str {
        match (self, branch) {
            (Self::Sni2019, "basement") => "SNI 8460:2017 §7.2",
            (Self::AsceAci2022, "basement") => "ASCE 7-22 Ch. 3 / ACI 318-19 Ch. 11",
            (Self::Eurocode2023, "basement") => "EN 1997-1 §9.5 / EN 1992-1-1",

            (Self::Sni2019, "steel") => "AISC 360-22 Ch. E/H / SNI 1729",
            (Self::AsceAci2022, "steel") => "AISC 360-22 Ch. E & H",
            (Self::Eurocode2023, "steel") => "EN 1993-1-1 §6.3.1 / §6.2.9",

            (Self::Sni2019, "wall") => "SNI 2847:2019 §18.10.4",
            (Self::AsceAci2022, "wall") => "ACI 318-19 §18.10.4",
            (Self::Eurocode2023, "wall") => "EN 1998-1 §5.4.2.4 / EN 1992-1-1 §6.2",

            (Self::Sni2019, _) => "SNI 2847:2019 §18.6–18.7",
            (Self::AsceAci2022, _) => "ACI 318-19 §18.6–18.7",
            (Self::Eurocode2023, _) => "EN 1998-1 §5.4.3 / EN 1992-1-1 §9.5",
        }
    }
}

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
    #[serde(default = "default_steel_fy_mpa")]
    pub steel_fy_mpa: f64,
    #[serde(default)]
    pub design_code: DesignCodeStandard,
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
            steel_fy_mpa: default_steel_fy_mpa(),
            design_code: DesignCodeStandard::default(),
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
            steel_fy_mpa: self.steel_fy_mpa.clamp(235.0, 550.0),
            design_code: self.design_code,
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
    pub foundation_uplift_detected: bool,
    #[serde(default)]
    pub fundamental_period_t1_s: f64,
    #[serde(default)]
    pub modal_mass_participation_pct: f64,
    #[serde(default)]
    pub min_eigengate_ari: f64,
    #[serde(default)]
    pub max_pdelta_theta: f64,
    #[serde(default)]
    pub pdelta_passed: bool,
    #[serde(default)]
    pub min_scwb_ratio: f64,
    #[serde(default)]
    pub scwb_passed: bool,
    #[serde(default)]
    pub system_check_label: String,
    #[serde(default)]
    pub system_check_dcr: f64,
    #[serde(default)]
    pub system_check_passed: bool,
    #[serde(default)]
    pub total_cost_idr: f64,
    #[serde(default)]
    pub total_carbon_kgco2e: f64,
    #[serde(default)]
    pub failing_column_ids: Vec<usize>,
    #[serde(default)]
    pub failing_beam_ids: Vec<usize>,
    #[serde(default)]
    pub failing_footing_ids: Vec<usize>,
    #[serde(default)]
    pub failing_slab_ids: Vec<usize>,
    #[serde(default)]
    pub critical_drift_level_ids: Vec<usize>,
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
    #[serde(default)]
    pub targeted_elements_touched: usize,
    pub before_max_dcr: f64,
    pub after_max_dcr: f64,
    pub before_cost_idr: f64,
    pub after_cost_idr: f64,
    pub before_carbon_kgco2e: f64,
    pub after_carbon_kgco2e: f64,
    pub final_audit: EndToEndStructuralAuditReport,
    pub summary: String,
}

/// Value-engineering optimization objective for the 3-variant Pareto trade study.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ParetoObjective {
    MinCost,
    MinCarbon,
    MaxSafetyMargin,
}

impl ParetoObjective {
    pub fn label(self) -> &'static str {
        match self {
            Self::MinCost => "Min Cost",
            Self::MinCarbon => "Min Carbon",
            Self::MaxSafetyMargin => "Max Safety Margin",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::MinCost => "Min Cost",
            Self::MinCarbon => "Min Carbon",
            Self::MaxSafetyMargin => "Max Margin",
        }
    }

    pub fn from_arg(raw: &str) -> Option<Self> {
        let t = raw.trim().to_ascii_lowercase();
        if t.contains("cost") || t.contains("rab") || t.contains("min-cost") {
            Some(Self::MinCost)
        } else if t.contains("carbon") || t.contains("co2") || t.contains("lca") {
            Some(Self::MinCarbon)
        } else if t.contains("margin") || t.contains("safe") || t.contains("dcr") {
            Some(Self::MaxSafetyMargin)
        } else {
            None
        }
    }
}

/// Single evaluated design candidate in a 3-variant Pareto value-engineering study.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ParetoDesignVariant {
    pub objective: ParetoObjective,
    pub label: String,
    pub project: BimProject,
    pub overrides: StructuralDesignOverrides,
    pub audit: EndToEndStructuralAuditReport,
    pub cost_delta_pct: f64,
    pub carbon_delta_pct: f64,
    pub targeted_elements_touched: usize,
}

/// Complete 3-variant Pareto value-engineering trade-off report.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ParetoValueEngineeringReport {
    pub baseline_cost_idr: f64,
    pub baseline_carbon_kgco2e: f64,
    pub baseline_max_dcr: f64,
    pub variants: Vec<ParetoDesignVariant>,
    pub recommended_objective: ParetoObjective,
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

/// Applies editable loads, concrete `fc'`/`fy`, steel `Fy`, RC-only cracked `Ig` modifiers, and
/// exact static-condensed beam end pin releases onto `model`, returning
/// `(scaled_gravity_kn, scaled_seismic_kn)`.
pub fn apply_design_overrides_to_model(
    model: &mut StructuralModel,
    overrides: &StructuralDesignOverrides,
    base_gravity_kn: f64,
    base_seismic_kn: f64,
) -> (f64, f64) {
    apply_design_overrides_to_model_with_context(
        model,
        overrides,
        base_gravity_kn,
        base_seismic_kn,
        0.15,
        0.15,
    )
}

fn apply_design_overrides_to_model_with_context(
    model: &mut StructuralModel,
    overrides: &StructuralDesignOverrides,
    base_gravity_kn: f64,
    base_seismic_kn: f64,
    avg_floor_slab_t_m: f64,
    avg_roof_slab_t_m: f64,
) -> (f64, f64) {
    let ov = overrides.sanitized();

    let node_pos: std::collections::HashMap<usize, [f64; 3]> = model
        .nodes
        .iter()
        .map(|n| (n.id, [n.x, n.y, n.z]))
        .collect();

    let ec_pa = ov.design_code.ec_mpa(ov.fc_mpa) * 1.0e6;
    let fy_scale = (ov.fy_mpa / 420.0).clamp(0.6, 1.5);
    let col_i_scale = (ov.col_ig_modifier / 0.70).clamp(0.25, 2.0);
    let beam_i_scale = (ov.beam_ig_modifier / 0.35).clamp(0.25, 3.0);

    for elem in &mut model.elements {
        let is_rc = elem.material.name.to_ascii_lowercase().contains("concrete")
            || elem.material.name.to_ascii_lowercase().contains("rc")
            || elem.material.density < 3000.0;

        let (dy, dxz) = match (node_pos.get(&elem.start_node), node_pos.get(&elem.end_node)) {
            (Some(a), Some(b)) => ((b[1] - a[1]).abs(), (b[0] - a[0]).hypot(b[2] - a[2])),
            _ => (1.0, 0.0),
        };
        let is_column = dy > dxz * 1.5;
        let is_beam = dxz > dy * 1.5;

        if is_rc {
            elem.material.elastic_modulus = ec_pa;
            elem.material.yield_strength = ov.fc_mpa * 1.0e6 * (0.85 + 0.15 * fy_scale);
            if is_column {
                elem.section.iy *= col_i_scale;
                elem.section.iz *= col_i_scale;
            } else if is_beam {
                elem.section.iy *= beam_i_scale;
                elem.section.iz *= beam_i_scale;
            }
        } else {
            // Preserve elastic steel E and gross section inertia; only apply steel Fy override.
            elem.material.yield_strength = ov.steel_fy_mpa * 1.0e6;
        }

        if is_beam {
            elem.end_releases = if ov.beam_end_pin_release {
                FrameEndRelease::PinnedBoth
            } else {
                FrameEndRelease::FixedFixed
            };
        }
    }

    let t_floor = avg_floor_slab_t_m.clamp(0.10, 0.50);
    let t_roof = avg_roof_slab_t_m.clamp(0.10, 0.50);
    let base_floor_q = 24.0 * t_floor + 1.5 + 2.5;
    let new_floor_q = 24.0 * t_floor + ov.floor_sdl_kpa + ov.floor_ll_kpa;
    let floor_grav_scale = (new_floor_q / base_floor_q).clamp(0.4, 3.5);

    let base_roof_q = 24.0 * t_roof + 1.0 + 1.0;
    let new_roof_q = 24.0 * t_roof + 1.0 + ov.roof_ll_kpa;
    let roof_grav_scale = (new_roof_q / base_roof_q).clamp(0.4, 3.5);

    let max_y_m = model
        .nodes
        .iter()
        .map(|n| n.y)
        .fold(f64::NEG_INFINITY, f64::max);
    let min_y_m = model
        .nodes
        .iter()
        .map(|n| n.y)
        .fold(f64::INFINITY, f64::min);
    let has_distinct_roof =
        max_y_m.is_finite() && min_y_m.is_finite() && (max_y_m - min_y_m) > 2.5;

    let mut sum_fy_before = 0.0_f64;
    let mut sum_fy_after = 0.0_f64;
    for load in &mut model.loads {
        let is_roof_node = has_distinct_roof
            && node_pos
                .get(&load.node_id)
                .is_some_and(|p| (p[1] - max_y_m).abs() <= 0.35);
        let g_scale = if is_roof_node {
            roof_grav_scale
        } else {
            floor_grav_scale
        };
        sum_fy_before += load.fy.abs();
        load.fy *= g_scale;
        sum_fy_after += load.fy.abs();
    }

    let effective_grav_scale = if sum_fy_before > 1e-6 {
        (sum_fy_after / sum_fy_before).clamp(0.4, 3.5)
    } else {
        floor_grav_scale
    };
    let seismic_scale = ((8.0 / ov.seismic_r_factor) * ov.seismic_ie_factor * effective_grav_scale)
        .clamp(0.25, 8.0);

    for load in &mut model.loads {
        load.fx *= seismic_scale;
        load.fz *= seismic_scale;
    }

    (
        (base_gravity_kn * effective_grav_scale).max(0.0),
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

    let (mut model, fem_map, load_sum) = project.to_structural_model_with_site_loads_and_ssi(site, ssi);
    let floor_ts: Vec<f64> = project
        .slabs
        .iter()
        .filter(|s| !s.is_roof)
        .map(|s| (s.thickness_mm * 1e-3).clamp(0.10, 0.50))
        .collect();
    let roof_ts: Vec<f64> = project
        .slabs
        .iter()
        .filter(|s| s.is_roof)
        .map(|s| (s.thickness_mm * 1e-3).clamp(0.10, 0.50))
        .collect();
    let avg_floor_slab_t_m = if floor_ts.is_empty() {
        0.15
    } else {
        floor_ts.iter().sum::<f64>() / floor_ts.len() as f64
    };
    let avg_roof_slab_t_m = if roof_ts.is_empty() {
        avg_floor_slab_t_m
    } else {
        roof_ts.iter().sum::<f64>() / roof_ts.len() as f64
    };
    let has_steel = model.elements.iter().any(|e| e.material.density >= 3000.0);
    let (total_gravity_kn, seismic_base_shear_kn) = apply_design_overrides_to_model_with_context(
        &mut model,
        &ov,
        load_sum.total_gravity_kn,
        load_sum.seismic_base_shear_kn,
        avg_floor_slab_t_m,
        avg_roof_slab_t_m,
    );
    let wind_base_shear_kn = load_sum.wind_base_shear_kn;

    let mut calc_trace = Vec::new();
    let code = ov.design_code;
    calc_trace.push(CalcTraceStep {
        step_index: 1,
        title: if code == DesignCodeStandard::Sni2019 {
            "SNI 1726 Site Spectrum".to_string()
        } else {
            format!("{} Site Spectrum", code.short_badge())
        },
        code_clause: code.clause(1).to_string(),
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

    let ec_val_mpa = code.ec_mpa(ov.fc_mpa);
    calc_trace.push(CalcTraceStep {
        step_index: 2,
        title: "Materials & Effective Stiffness".to_string(),
        code_clause: code.clause(2).to_string(),
        formula: code.ec_formula().to_string(),
        substitution: format!(
            "fc'={:.0} MPa, fy={:.0} MPa{}, Ig_col={:.2}, Ig_beam={:.2}{}",
            ov.fc_mpa,
            ov.fy_mpa,
            if has_steel {
                format!(", Fy_steel={:.0} MPa", ov.steel_fy_mpa)
            } else {
                String::new()
            },
            ov.col_ig_modifier,
            ov.beam_ig_modifier,
            if ov.beam_end_pin_release {
                " (Pinned End-Release M_end=0)"
            } else {
                ""
            }
        ),
        result_value: format!("Ec = {:.0} MPa", ec_val_mpa),
        limit_value: "0.35 <= k_beam <= 1.00".to_string(),
        status: CalcTraceStatus::Pass,
    });

    calc_trace.push(CalcTraceStep {
        step_index: 3,
        title: "Gravity & ELF Base Shear".to_string(),
        code_clause: code.clause(3).to_string(),
        formula: "V = C_s*W ; C_s ~= S_DS / (R / I_e)".to_string(),
        substitution: format!(
            "SDL={:.2} kPa, LL={:.2} kPa, Lr={:.2} kPa, W={:.0} kN, R={:.1}, Ie={:.2}",
            ov.floor_sdl_kpa,
            ov.floor_ll_kpa,
            ov.roof_ll_kpa,
            total_gravity_kn,
            ov.seismic_r_factor,
            ov.seismic_ie_factor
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
            foundation_uplift_detected: false,
            fundamental_period_t1_s: 0.0,
            modal_mass_participation_pct: 0.0,
            min_eigengate_ari: 0.0,
            max_pdelta_theta: 0.0,
            pdelta_passed: false,
            min_scwb_ratio: 0.0,
            scwb_passed: false,
            system_check_label: String::new(),
            system_check_dcr: 0.0,
            system_check_passed: false,
            total_cost_idr: 0.0,
            total_carbon_kgco2e: 0.0,
            failing_column_ids: Vec::new(),
            failing_beam_ids: Vec::new(),
            failing_footing_ids: Vec::new(),
            failing_slab_ids: Vec::new(),
            critical_drift_level_ids: Vec::new(),
            top_critical_members: Vec::new(),
            calc_trace,
        };
    }

    let combos = code.load_combinations();
    let env_res = FemSolver::solve_lrfd_envelope_with_base(&model, &combos);
    let (env, base_res) = match env_res {
        Ok(pair) => pair,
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
                foundation_uplift_detected: false,
                fundamental_period_t1_s: 0.0,
                modal_mass_participation_pct: 0.0,
                min_eigengate_ari: 0.0,
                max_pdelta_theta: 0.0,
                pdelta_passed: false,
                min_scwb_ratio: 0.0,
                scwb_passed: false,
                system_check_label: String::new(),
                system_check_dcr: 0.0,
                system_check_passed: false,
                total_cost_idr: 0.0,
                total_carbon_kgco2e: 0.0,
                failing_column_ids: Vec::new(),
                failing_beam_ids: Vec::new(),
                failing_footing_ids: Vec::new(),
                failing_slab_ids: Vec::new(),
                critical_drift_level_ids: Vec::new(),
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

    // Map failing analytical members back to exact BIM Column / Beam IDs for targeted auto-sizing.
    let fem_to_bim: std::collections::HashMap<usize, (crate::core::BimElementKind, usize)> =
        fem_map
            .iter()
            .map(|&(fem_id, kind, bim_id)| (fem_id, (kind, bim_id)))
            .collect();
    let mut failing_column_ids: Vec<usize> = Vec::new();
    let mut failing_beam_ids: Vec<usize> = Vec::new();
    for me in &env.member_envelopes {
        if me.governing_dcr > 1.0 {
            if let Some(&(kind, bim_id)) = fem_to_bim.get(&me.member_id) {
                match kind {
                    crate::core::BimElementKind::Column => failing_column_ids.push(bim_id),
                    crate::core::BimElementKind::Run => failing_beam_ids.push(bim_id),
                    _ => {}
                }
            }
        }
    }
    failing_column_ids.sort_unstable();
    failing_column_ids.dedup();
    failing_beam_ids.sort_unstable();
    failing_beam_ids.dedup();

    let dcr_status = if max_dcr <= 0.90 {
        CalcTraceStatus::Pass
    } else if max_dcr <= 1.0 {
        CalcTraceStatus::Warn
    } else {
        CalcTraceStatus::Fail
    };
    calc_trace.push(CalcTraceStep {
        step_index: 4,
        title: if code == DesignCodeStandard::Eurocode2023 {
            "ULS Envelope Strength DCR".to_string()
        } else {
            "LRFD Envelope Strength DCR".to_string()
        },
        code_clause: code.clause(4).to_string(),
        formula: if code == DesignCodeStandard::Eurocode2023 {
            "DCR = max(N_Ed/N_Rd, M_Ed/M_Rd, V_Ed/V_Rd)".to_string()
        } else {
            "DCR = max(P_u/(phi*P_n), M_u/(phi*M_n), V_u/(phi*V_n))".to_string()
        },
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
    let drift_report_opt =
        evaluate_story_drift_and_irregularity(&model, Some(project), drift_cfg).ok();
    let mut critical_drift_level_ids: Vec<usize> = Vec::new();
    let (max_story_drift_ratio, drift_passed) = match drift_report_opt {
        Some(ref dr) => {
            for s in &dr.stories {
                if s.drift_ratio > s.allowable_drift_ratio || s.pdelta_theta > s.pdelta_theta_max {
                    for lvl in &project.levels {
                        if (lvl.elevation_mm * 0.001 - s.base_elev_m).abs() <= 0.40 {
                            critical_drift_level_ids.push(lvl.id);
                        }
                    }
                }
            }
            critical_drift_level_ids.sort_unstable();
            critical_drift_level_ids.dedup();
            let code_drift_limit = dr.allowable_drift_ratio * code.drift_limit_scale();
            let code_drift_ok = if (code.drift_limit_scale() - 1.0).abs() < 1e-6 {
                dr.overall_pass
            } else {
                dr.max_drift_ratio <= code_drift_limit
            };
            calc_trace.push(CalcTraceStep {
                step_index: 5,
                title: "Inelastic Story Drift".to_string(),
                code_clause: code.clause(5).to_string(),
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
                limit_value: format!("<= {:.4}", code_drift_limit),
                status: if code_drift_ok {
                    CalcTraceStatus::Pass
                } else {
                    CalcTraceStatus::Fail
                },
            });
            (Some(dr.max_drift_ratio), code_drift_ok)
        }
        None => (None, true),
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
    let mut failing_slab_ids: Vec<usize> = slab_rep
        .panels
        .iter()
        .filter(|p| p.status == SlabComplianceStatus::Fail)
        .map(|p| p.slab_id)
        .collect();
    failing_slab_ids.sort_unstable();
    failing_slab_ids.dedup();
    let slab_passed = slab_rep.governing_status != SlabComplianceStatus::Fail;
    calc_trace.push(CalcTraceStep {
        step_index: 6,
        title: "Slab Deflection & Punching".to_string(),
        code_clause: code.clause(6).to_string(),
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

    // Step 7: Foundation Bearing, Biaxial Eccentricity, Uplift & Punching from actual FEM reactions
    let reactions = FemSolver::compute_support_reactions(&model, &base_res);
    let (mut qa_kpa, mut qa_source) = if let Some(cfg) = ssi.filter(|c| c.ssi_coupling_enabled) {
        let pga = (site.seismic_pga_ss_g as f64 * 0.40).clamp(0.10, 1.20);
        let (strata, _, _, _, _) = crate::core::geotech::GeotechEngine::build_borehole_strata(
            cfg.borehole_preset,
            cfg.effective_mean_groundwater_depth_m(),
            pga,
            cfg.liquefaction_trigger_active,
        );
        let shallow = &strata[0];
        let liq_fac = if shallow.liquefiable && cfg.liquefaction_trigger_active {
            0.45
        } else {
            1.0
        };
        let qa = (shallow.n_spt * 10.0).clamp(75.0, 650.0) * liq_fac;
        (qa, cfg.borehole_preset.short_label().to_string())
    } else {
        let qa = match site_spectrum.site_class_code.as_str() {
            "SA" => 600.0,
            "SB" => 420.0,
            "SC" => 280.0,
            "SD" => 180.0,
            "SE" => 110.0,
            _ => 180.0,
        };
        (qa, site_spectrum.site_class_code.clone())
    };

    let mut max_bearing_dcr = 0.0_f64;
    let mut max_punch_dcr = 0.0_f64;
    let mut max_q_act_kpa = 0.0_f64;
    let mut min_q_edge_kpa = f64::INFINITY;
    let mut gov_ftg_desc = "1.4×1.4×0.45m".to_string();
    let mut gov_qa_kpa = qa_kpa;
    let mut gov_bh_label: Option<String> = None;
    let mut foundation_uplift_detected = false;
    let mut failing_footing_ids: Vec<usize> = Vec::new();

    if !project.footings.is_empty() {
        for ftg in &project.footings {
            let b_m = (ftg.width_mm * 0.001).max(0.5);
            let l_m = (ftg.length_mm * 0.001).max(0.5);
            let h_m = (ftg.thickness_mm * 0.001).max(0.25);
            let area_m2 = b_m * l_m;
            let d_m = (h_m - 0.075).max(0.20);
            let fx_m = ftg.pos.0 * 0.001;
            let fz_m = ftg.pos.1 * 0.001;

            let matched = reactions
                .iter()
                .min_by(|a, b| {
                    let da = (a.pos_m[0] - fx_m).hypot(a.pos_m[2] - fz_m);
                    let db = (b.pos_m[0] - fx_m).hypot(b.pos_m[2] - fz_m);
                    da.total_cmp(&db)
                })
                .filter(|r| (r.pos_m[0] - fx_m).hypot(r.pos_m[2] - fz_m) <= 2.5);

            let (p_vert_kn, mx_knm, mz_knm, net_tension) = if let Some(r) = matched {
                let py = r.force_n[1] * 0.001;
                let mx = r.moment_nm[0].abs() * 0.001 + r.force_n[2].abs() * 0.001 * h_m;
                let mz = r.moment_nm[2].abs() * 0.001 + r.force_n[0].abs() * 0.001 * h_m;
                (py.max(0.0), mx, mz, py < -1.0)
            } else {
                let p_fb = (total_gravity_kn / project.footings.len().max(1) as f64) * 1.15;
                (p_fb, 0.0, 0.0, false)
            };

            let q_avg = p_vert_kn / area_m2;
            let q_ecc = (6.0 * mx_knm) / (b_m * l_m * l_m) + (6.0 * mz_knm) / (b_m * b_m * l_m);
            let q_max = q_avg + q_ecc;
            let q_min = q_avg - q_ecc;
            let ftg_uplift = net_tension || (q_avg > 1.0 && q_min < -0.5 * q_avg);
            if ftg_uplift {
                foundation_uplift_detected = true;
            }
            let (local_qa_kpa, local_bh_lbl) = ssi
                .filter(|c| c.ssi_coupling_enabled)
                .and_then(|cfg| cfg.interpolate_bearing_kpa_at(fx_m, fz_m))
                .map(|(q, lbl)| (q, Some(lbl)))
                .unwrap_or((qa_kpa, None));
            let b_dcr = q_max / local_qa_kpa.max(1.0);

            let (cx_m, cz_m) = project
                .columns
                .iter()
                .min_by(|a, b| {
                    let da = (a.pos.0 * 0.001 - fx_m).hypot(a.pos.1 * 0.001 - fz_m);
                    let db = (b.pos.0 * 0.001 - fx_m).hypot(b.pos.1 * 0.001 - fz_m);
                    da.total_cmp(&db)
                })
                .map(|c| (c.width_mm * 0.001, c.depth_mm * 0.001))
                .unwrap_or((0.40, 0.40));
            let b0_m = 2.0 * (cx_m + d_m) + 2.0 * (cz_m + d_m);
            let phi_vc_kn = code.shear_phi() * 0.33 * ov.fc_mpa.sqrt() * 1000.0 * b0_m * d_m;
            let p_dcr = (1.35 * p_vert_kn) / phi_vc_kn.max(1.0);
            if b_dcr > 1.0 || p_dcr > 1.0 || ftg_uplift {
                failing_footing_ids.push(ftg.id);
            }

            if b_dcr.max(p_dcr) >= max_bearing_dcr.max(max_punch_dcr) {
                gov_ftg_desc = format!("{b_m:.1}×{l_m:.1}×{h_m:.2}m");
                gov_qa_kpa = local_qa_kpa;
                gov_bh_label = local_bh_lbl;
            }
            max_bearing_dcr = max_bearing_dcr.max(b_dcr);
            max_punch_dcr = max_punch_dcr.max(p_dcr);
            max_q_act_kpa = max_q_act_kpa.max(q_max);
            min_q_edge_kpa = min_q_edge_kpa.min(q_min);
        }
        if let Some(cfg) = ssi.filter(|c| c.ssi_coupling_enabled && !c.site_boreholes.is_empty()) {
            qa_kpa = gov_qa_kpa;
            qa_source = format!(
                "BH-IDW ({} pts, gov {})",
                cfg.site_boreholes.len(),
                gov_bh_label.unwrap_or_else(|| "BH-1".to_string())
            );
        }
    } else {
        let n_supports = reactions.len().max(1);
        let p_fb = (total_gravity_kn / n_supports as f64) * 1.15;
        let q_max = p_fb / (1.4 * 1.4);
        max_q_act_kpa = q_max;
        min_q_edge_kpa = q_max;
        max_bearing_dcr = q_max / qa_kpa.max(1.0);
        let b0_m = 4.0 * (0.40 + 0.375);
        let phi_vc_kn = code.shear_phi() * 0.33 * ov.fc_mpa.sqrt() * 1000.0 * b0_m * 0.375;
        max_punch_dcr = (1.35 * p_fb) / phi_vc_kn.max(1.0);
    }
    if !min_q_edge_kpa.is_finite() {
        min_q_edge_kpa = 0.0;
    }

    let foundation_max_bearing_dcr = max_bearing_dcr.max(max_punch_dcr);
    let foundation_passed = foundation_max_bearing_dcr <= 1.0 && !foundation_uplift_detected;
    calc_trace.push(CalcTraceStep {
        step_index: 7,
        title: "Foundation Bearing & Punching".to_string(),
        code_clause: code.clause(7).to_string(),
        formula: "q_max = P/A + 6M_x/BL^2 + 6M_z/B^2L <= q_a".to_string(),
        substitution: format!(
            "{qa_source} ({gov_ftg_desc}) | {} rxns | qa={qa_kpa:.0} kPa | qmin={min_q_edge_kpa:.0}",
            reactions.len(),
        ),
        result_value: format!(
            "q={:.0} ({:.0}%) | Pn={:.0}%{}",
            max_q_act_kpa,
            max_bearing_dcr * 100.0,
            max_punch_dcr * 100.0,
            if foundation_uplift_detected { " UPLIFT" } else { "" }
        ),
        limit_value: "<= 100% (No Uplift)".to_string(),
        status: if foundation_uplift_detected || foundation_max_bearing_dcr > 1.0 {
            CalcTraceStatus::Fail
        } else if foundation_max_bearing_dcr > 0.90 {
            CalcTraceStatus::Warn
        } else {
            CalcTraceStatus::Pass
        },
    });

    // Step 8: Modal Eigenvalue Fundamental Period T1 & Mass Participation (SNI 1726 §7.8.2 & §7.9.1.1)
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
    let fast_modal = crate::core::ModalEngine::solve_fast_modes_from_fem(&model, &base_res, 6);
    let (fundamental_period_t1_s, modal_mass_participation_pct, modal_modes_cnt) =
        if let Some(ref ms) = fast_modal {
            if ms.fundamental_period_s.is_finite() && ms.fundamental_period_s > 0.02 {
                (
                    ms.fundamental_period_s,
                    ms.governing_mass_pct,
                    ms.modes_extracted,
                )
            } else {
                (ta_s, 0.0, 0)
            }
        } else if env.max_envelope_displacement_mm > 0.1 {
            let cs = (site_spectrum.cs_approx as f64).max(0.04);
            let t_est = 2.0
                * std::f64::consts::PI
                * ((env.max_envelope_displacement_mm * 0.001) / (9.81 * cs)).sqrt();
            (t_est.clamp(ta_s * 0.65, t_max_s * 1.15), 0.0, 0)
        } else {
            (ta_s, 0.0, 0)
        };
    calc_trace.push(CalcTraceStep {
        step_index: 8,
        title: "Modal Period T1 & Mass Part.".to_string(),
        code_clause: code.clause(8).to_string(),
        formula: "K*phi = omega^2*M*phi ; T_1 <= C_u*T_a ; sum(MPF) >= 90%".to_string(),
        substitution: format!(
            "{sys_label} | hn={hn_m:.1}m, Ta={ta_s:.2}s, Cu={cu:.1} | {modal_modes_cnt} modes"
        ),
        result_value: format!(
            "T1={:.2}s | MPF={:.0}%",
            fundamental_period_t1_s, modal_mass_participation_pct
        ),
        limit_value: format!("T1<={:.2}s, MPF>=90%", t_max_s),
        status: if fundamental_period_t1_s <= t_max_s && modal_mass_participation_pct >= 90.0 {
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

    // Step 10: Second-Order P-Delta Stability & Strong-Column Weak-Beam (SCWB)
    let (max_pdelta_theta, theta_max_limit) = if let Some(ref dr) = drift_report_opt {
        let lim = dr
            .stories
            .iter()
            .map(|s| s.pdelta_theta_max)
            .fold(0.25_f64, f64::min)
            .clamp(0.10, 0.25);
        (dr.max_pdelta_theta, lim)
    } else {
        (0.0, 0.25)
    };
    let pdelta_passed = max_pdelta_theta <= theta_max_limit;

    let mut min_scwb_ratio = f64::INFINITY;
    let mut scwb_joints_checked = 0usize;
    let min_level_elev_mm = project
        .levels
        .iter()
        .map(|l| l.elevation_mm)
        .fold(f64::INFINITY, f64::min);
    let max_level_elev_mm = project
        .levels
        .iter()
        .map(|l| l.elevation_mm)
        .fold(f64::NEG_INFINITY, f64::max);
    for lvl in &project.levels {
        // SNI 2847 / ACI 318 §18.7.3.2 exempts foundation and top-story (roof) joints from SCWB.
        if lvl.elevation_mm <= min_level_elev_mm + 200.0
            || (max_level_elev_mm - min_level_elev_mm > 3000.0
                && lvl.elevation_mm >= max_level_elev_mm - 200.0)
        {
            continue;
        }
        let lvl_beams: Vec<_> = project
            .runs
            .iter()
            .filter(|r| r.level_id == lvl.id)
            .collect();
        if lvl_beams.is_empty() {
            continue;
        }
        let mut seen_xy: Vec<(f64, f64)> = Vec::new();
        for col in &project.columns {
            if col.top_level_id != lvl.id && col.base_level_id != lvl.id {
                continue;
            }
            if seen_xy
                .iter()
                .any(|&(sx, sy)| (sx - col.pos.0).hypot(sy - col.pos.1) < 250.0)
            {
                continue;
            }
            seen_xy.push((col.pos.0, col.pos.1));

            let mut sum_m_nc = 0.0_f64;
            for c in &project.columns {
                if (c.top_level_id == lvl.id || c.base_level_id == lvl.id)
                    && (c.pos.0 - col.pos.0).hypot(c.pos.1 - col.pos.1) <= 250.0
                {
                    let b_m = c.width_mm * 0.001;
                    let h_m = c.depth_mm * 0.001;
                    sum_m_nc += if c.is_wf_profile {
                        0.22 * b_m * h_m * h_m * ov.steel_fy_mpa * 1.0e3
                    } else {
                        0.18 * ov.fc_mpa * 1.0e3 * b_m * h_m * h_m
                    };
                }
            }
            let mut sum_m_nb = 0.0_f64;
            for r in &lvl_beams {
                let d_s = (r.start.0 - col.pos.0).hypot(r.start.1 - col.pos.1);
                let d_e = (r.end.0 - col.pos.0).hypot(r.end.1 - col.pos.1);
                if d_s <= 250.0 || d_e <= 250.0 {
                    let b_m = r.width_mm * 0.001;
                    let h_m = r.depth_mm * 0.001;
                    sum_m_nb += if r.is_wf_profile {
                        0.20 * b_m * h_m * h_m * ov.steel_fy_mpa * 1.0e3
                    } else {
                        0.14 * ov.fc_mpa * 1.0e3 * b_m * (0.9 * h_m).powi(2)
                    };
                }
            }
            if sum_m_nb > 1e-3 && sum_m_nc > 1e-3 {
                min_scwb_ratio = min_scwb_ratio.min(sum_m_nc / sum_m_nb);
                scwb_joints_checked += 1;
            }
        }
    }
    if !min_scwb_ratio.is_finite() {
        min_scwb_ratio = 1.25;
    }
    let scwb_req = code.scwb_min_ratio();
    let scwb_passed = min_scwb_ratio >= scwb_req;
    calc_trace.push(CalcTraceStep {
        step_index: 10,
        title: "P-Delta & SCWB Joint Ratio".to_string(),
        code_clause: code.clause(10).to_string(),
        formula: format!(
            "theta = P_x*Delta/(V_x*h_sx) ; sum(M_nc) >= {:.1}*sum(M_nb)",
            scwb_req
        ),
        substitution: format!(
            "theta_max={theta_max_limit:.2} | {scwb_joints_checked} beam-col joint(s) evaluated"
        ),
        result_value: format!(
            "θ={:.3} | SCWB={:.2}",
            max_pdelta_theta, min_scwb_ratio
        ),
        limit_value: format!("θ<={theta_max_limit:.2}, SCWB>={scwb_req:.2}"),
        status: if !pdelta_passed || min_scwb_ratio < 1.00 {
            CalcTraceStatus::Fail
        } else if max_pdelta_theta <= 0.10 && scwb_passed {
            CalcTraceStatus::Pass
        } else {
            CalcTraceStatus::Warn
        },
    });

    // Step 11: System-Specific Code Audit (Basement / Steel WF / Dual Shear Wall / RC SRPMK)
    let min_level_elev_m = if min_level_elev_mm.is_finite() {
        min_level_elev_mm * 0.001
    } else {
        0.0
    };
    let has_steel_sys = project.columns.iter().any(|c| c.is_wf_profile)
        || project.runs.iter().any(|r| r.is_wf_profile);

    let (system_check_label, sys_clause, sys_formula, sys_sub, sys_res, sys_lim, system_check_dcr) =
        if min_level_elev_m < -0.05 {
            let h_b = min_level_elev_m.abs();
            let gamma = 18.0_f64;
            let k0 = 0.50_f64; // 1 - sin(30 deg)
            let zw = ssi.map(|s| s.groundwater_depth_m).unwrap_or(2.5).max(0.0);
            let h_w = (h_b - zw).max(0.0);
            let ph_kn_m = 0.5 * k0 * gamma * h_b * h_b + 0.5 * 9.81 * h_w * h_w;
            let mu_knm_m = 1.6 * ph_kn_m * (h_b / 3.0);
            let tw_m = project
                .walls
                .iter()
                .map(|w| w.thickness_mm * 0.001)
                .fold(0.30_f64, f64::max)
                .clamp(0.20, 0.80);
            let phi_mn_knm_m = code.flexure_phi() * 0.12 * ov.fc_mpa * 1.0e3 * (0.85 * tw_m).powi(2);
            let wall_dcr = mu_knm_m / phi_mn_knm_m.max(1.0);
            let (xs_min, xs_max, ys_min, ys_max) = project.columns.iter().fold(
                (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY),
                |acc, c| {
                    (
                        acc.0.min(c.pos.0 * 0.001),
                        acc.1.max(c.pos.0 * 0.001),
                        acc.2.min(c.pos.1 * 0.001),
                        acc.3.max(c.pos.1 * 0.001),
                    )
                },
            );
            let a_base_m2 = if xs_min.is_finite() {
                ((xs_max - xs_min).max(4.0)) * ((ys_max - ys_min).max(4.0))
            } else {
                100.0
            };
            let fs_uplift = if h_w > 0.05 {
                total_gravity_kn / (9.81 * h_w * a_base_m2).max(1.0)
            } else {
                9.9
            };
            let uplift_dcr = if h_w > 0.05 { 1.15 / fs_uplift.max(0.05) } else { 0.0 };
            let dcr = wall_dcr.max(uplift_dcr);
            (
                "Basement Retaining & Uplift".to_string(),
                code.step11_clause("basement").to_string(),
                "P_h = 0.5*K_0*gamma*H_b^2 + 0.5*gamma_w*h_w^2".to_string(),
                format!("Hb={h_b:.1}m, zw={zw:.1}m, tw={tw_m:.2}m | Ph={ph_kn_m:.0} kN/m"),
                format!("M_DCR={:.0}% | FS_up={fs_uplift:.2}", wall_dcr * 100.0),
                "DCR<=100%, FS>=1.15".to_string(),
                dcr,
            )
        } else if has_steel_sys {
            let e_mpa = 205_000.0_f64;
            let fy_mpa = ov.steel_fy_mpa;
            let mut max_kl_r = 0.0_f64;
            let mut min_fcr_mpa = fy_mpa;
            for c in &project.columns {
                let len_m = (project.level_elevation(c.top_level_id)
                    - project.level_elevation(c.base_level_id))
                .abs()
                    * 0.001;
                let r_m = (0.25 * c.width_mm.min(c.depth_mm) * 0.001).max(0.02);
                let kl_r = len_m / r_m;
                max_kl_r = max_kl_r.max(kl_r);
                let fe_mpa = std::f64::consts::PI * std::f64::consts::PI * e_mpa / (kl_r * kl_r).max(1.0);
                let fcr = if kl_r <= 4.71 * (e_mpa / fy_mpa).sqrt() {
                    0.658_f64.powf(fy_mpa / fe_mpa) * fy_mpa
                } else {
                    0.877 * fe_mpa
                };
                min_fcr_mpa = min_fcr_mpa.min(fcr);
            }
            let slender_dcr = max_kl_r / 200.0;
            let dcr = slender_dcr.max(max_dcr);
            (
                "Steel LRFD Slenderness & H1-1".to_string(),
                code.step11_clause("steel").to_string(),
                "KL/r <= 200 ; P_u/(phi*P_n) + M_u/(phi*M_n) <= 1.0".to_string(),
                format!("Fy={fy_mpa:.0} MPa, E=205 GPa | Fcr_min={min_fcr_mpa:.0} MPa"),
                format!("KL/r={max_kl_r:.0} | H1-1={:.0}%", max_dcr * 100.0),
                "KL/r<=200, DCR<=100%".to_string(),
                dcr,
            )
        } else if !project.walls.is_empty() {
            let acv_m2: f64 = project
                .walls
                .iter()
                .filter(|w| w.is_structural && project.level_elevation(w.base_level_id) <= min_level_elev_mm + 200.0)
                .map(|w| (w.length_mm() * 0.001) * (w.thickness_mm * 0.001))
                .sum();
            let acv_eff = acv_m2.max(
                project
                    .walls
                    .iter()
                    .map(|w| (w.length_mm() * 0.001) * (w.thickness_mm * 0.001))
                    .sum::<f64>()
                    .max(0.2),
            );
            let phi_vn_raw =
                code.shear_phi() * acv_eff * (0.17 * ov.fc_mpa.sqrt() + 0.0025 * ov.fy_mpa) * 1.0e3;
            let phi_vn_cap = code.shear_phi() * 0.66 * ov.fc_mpa.sqrt() * acv_eff * 1.0e3;
            let phi_vn_kn = phi_vn_raw.min(phi_vn_cap).max(1.0);
            let dcr = seismic_base_shear_kn / phi_vn_kn;
            (
                "Dual Core Shear Wall Capacity".to_string(),
                code.step11_clause("wall").to_string(),
                "phi*V_n = phi*A_cv*(0.17*sqrt(f'_c) + rho_t*f_y)".to_string(),
                format!("Acv={acv_eff:.2} m2 | V_seis={seismic_base_shear_kn:.0} kN"),
                format!("phiVn={phi_vn_kn:.0} kN ({:.0}%)", dcr * 100.0),
                "<= 100.0%".to_string(),
                dcr,
            )
        } else {
            let b_min_mm = project
                .columns
                .iter()
                .map(|c| c.width_mm.min(c.depth_mm))
                .fold(f64::INFINITY, f64::min);
            let b_min_mm = if b_min_mm.is_finite() { b_min_mm } else { 300.0 };
            let min_aspect = project
                .columns
                .iter()
                .map(|c| c.width_mm.min(c.depth_mm) / c.width_mm.max(c.depth_mm).max(1.0))
                .fold(1.0_f64, f64::min);
            let min_ag_m2 = project
                .columns
                .iter()
                .map(|c| (c.width_mm * 0.001) * (c.depth_mm * 0.001))
                .fold(f64::INFINITY, f64::min);
            let min_ag_m2 = if min_ag_m2.is_finite() { min_ag_m2.max(0.04) } else { 0.16 };
            let max_col_pu_kn = rows.iter().map(|r| r.pu_kn).fold(0.0_f64, f64::max);
            let axial_ratio = max_col_pu_kn / (ov.fc_mpa * 1.0e3 * min_ag_m2).max(1.0);
            let dim_dcr = 300.0 / b_min_mm.max(1.0);
            let aspect_dcr = 0.40 / min_aspect.max(0.05);
            let ax_dcr = axial_ratio / 0.40;
            let dcr = dim_dcr.max(aspect_dcr).max(ax_dcr);
            (
                "RC SRPMK Detailing & Axial Ratio".to_string(),
                code.step11_clause("rc").to_string(),
                "b_min >= 300mm ; b/h >= 0.40 ; P_u/(f'_c*A_g) <= 0.40".to_string(),
                format!("b_min={b_min_mm:.0}mm, b/h={min_aspect:.2}, Pu_max={max_col_pu_kn:.0} kN"),
                format!("Nu={axial_ratio:.2} ({:.0}%)", dcr * 100.0),
                "<= 100.0%".to_string(),
                dcr,
            )
        };
    let system_check_passed = system_check_dcr <= 1.0;
    calc_trace.push(CalcTraceStep {
        step_index: 11,
        title: system_check_label.clone(),
        code_clause: sys_clause,
        formula: sys_formula,
        substitution: sys_sub,
        result_value: sys_res,
        limit_value: sys_lim,
        status: if system_check_dcr <= 0.90 {
            CalcTraceStatus::Pass
        } else if system_check_dcr <= 1.0 {
            CalcTraceStatus::Warn
        } else {
            CalcTraceStatus::Fail
        },
    });

    let overall_passed = failing_member_count == 0
        && drift_passed
        && slab_passed
        && foundation_passed
        && pdelta_passed
        && min_scwb_ratio >= 1.00
        && system_check_passed;
    let summary_verdict = if overall_passed {
        format!(
            "PASS • Max DCR {:.1}% ({governing_member_name}) • T1 {fundamental_period_t1_s:.2}s ({modal_mass_participation_pct:.0}%) • ARI {min_eigengate_ari:.2} • θ {max_pdelta_theta:.3}",
            max_dcr * 100.0
        )
    } else {
        format!(
            "FAIL • DCR {:.1}% ({failing_member_count} fail) • Drift {} • Slab {} • Ftg {} • Sys {}",
            max_dcr * 100.0,
            if drift_passed { "OK" } else { "NG" },
            if slab_passed { "OK" } else { "NG" },
            if foundation_passed { "OK" } else { "NG" },
            if system_check_passed { "OK" } else { "NG" }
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
        foundation_uplift_detected,
        fundamental_period_t1_s,
        modal_mass_participation_pct,
        min_eigengate_ari,
        max_pdelta_theta,
        pdelta_passed,
        min_scwb_ratio,
        scwb_passed,
        system_check_label,
        system_check_dcr,
        system_check_passed,
        total_cost_idr,
        total_carbon_kgco2e,
        failing_column_ids,
        failing_beam_ids,
        failing_footing_ids,
        failing_slab_ids,
        critical_drift_level_ids,
        top_critical_members: rows,
        calc_trace,
    }
}

/// Closed-loop 1-click Auto-Size to PASS optimizer iteratively upsizing ONLY failing or
/// critical-story columns, beams, slabs, footings, and basement retaining walls.
pub fn auto_size_bim_to_pass(
    project: &mut BimProject,
    site: &SiteEnvironmentalCoupling,
    site_anchored: bool,
    ssi: Option<&SubsurfaceSsiConfig>,
    overrides: &StructuralDesignOverrides,
    max_iters: usize,
) -> AutoSizeToPassReport {
    auto_size_bim_to_pass_targeted(project, site, site_anchored, ssi, overrides, max_iters, 0.999)
}

/// Targeted member-group auto-sizing optimizer parameterized by a target utilization ceiling
/// `target_dcr` (e.g., `0.999` for minimum compliant sections or `0.78` for safety reserve).
pub fn auto_size_bim_to_pass_targeted(
    project: &mut BimProject,
    site: &SiteEnvironmentalCoupling,
    site_anchored: bool,
    ssi: Option<&SubsurfaceSsiConfig>,
    overrides: &StructuralDesignOverrides,
    max_iters: usize,
    target_dcr: f64,
) -> AutoSizeToPassReport {
    use std::collections::HashSet;

    let base = run_end_to_end_structural_audit(project, site, site_anchored, ssi, overrides);
    let before_max_dcr = base.max_dcr;
    let before_cost_idr = base.total_cost_idr;
    let before_carbon_kgco2e = base.total_carbon_kgco2e;
    let dcr_cap = target_dcr.clamp(0.50, 1.00);

    let mut cur = base;
    let mut iterations = 0usize;
    let mut columns_upsized = 0usize;
    let mut beams_upsized = 0usize;
    let mut footings_upsized = 0usize;
    let mut slabs_thickened = 0usize;

    for _ in 0..max_iters.clamp(1, 6) {
        if cur.overall_passed && cur.max_dcr <= dcr_cap {
            break;
        }
        if !cur.solver_converged {
            break;
        }
        let mut changed = false;

        let min_level_elev_mm = project
            .levels
            .iter()
            .map(|l| l.elevation_mm)
            .fold(f64::INFINITY, f64::min);
        let drift_lvl_set: HashSet<usize> = cur.critical_drift_level_ids.iter().copied().collect();

        // 1. Targeted columns (failing DCR, critical drift levels, SCWB deficits, SRPMK min dim)
        let mut target_cols: HashSet<usize> = cur.failing_column_ids.iter().copied().collect();
        for col in &project.columns {
            if drift_lvl_set.contains(&col.base_level_id) {
                target_cols.insert(col.id);
            }
            if !cur.system_check_passed
                && !col.is_wf_profile
                && col.width_mm.min(col.depth_mm) < 300.0
            {
                target_cols.insert(col.id);
            }
        }
        if cur.max_dcr > dcr_cap {
            for row in &cur.top_critical_members {
                if row.dcr > dcr_cap {
                    for col in &project.columns {
                        if col.name == row.member_name {
                            target_cols.insert(col.id);
                        }
                    }
                }
            }
        }
        if cur.min_scwb_ratio < 1.00 {
            // Only upsize columns at non-roof levels when SCWB fails (< 1.00).
            let max_level_elev_mm = project
                .levels
                .iter()
                .map(|l| l.elevation_mm)
                .fold(f64::NEG_INFINITY, f64::max);
            let max_beam_d = project
                .runs
                .iter()
                .map(|r| r.depth_mm)
                .fold(0.0_f64, f64::max);
            for col in &project.columns {
                let top_elev = project.level_elevation(col.top_level_id);
                if top_elev < max_level_elev_mm - 200.0
                    && (col.depth_mm < max_beam_d || col.width_mm < 400.0)
                {
                    target_cols.insert(col.id);
                }
            }
        }
        if target_cols.is_empty()
            && (cur.failing_member_count > 0
                || !cur.drift_passed
                || !cur.pdelta_passed
                || cur.max_dcr > dcr_cap)
        {
            for col in &project.columns {
                let elev = project.level_elevation(col.base_level_id);
                if project.levels.len() <= 2 || elev <= min_level_elev_mm + 200.0 {
                    target_cols.insert(col.id);
                }
            }
        }
        for col in &mut project.columns {
            if !target_cols.contains(&col.id) {
                continue;
            }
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

        // 2. Targeted beams (failing DCR or beams on critical drift levels)
        let mut target_beams: HashSet<usize> = cur.failing_beam_ids.iter().copied().collect();
        for run in &project.runs {
            if drift_lvl_set.contains(&run.level_id) {
                target_beams.insert(run.id);
            }
        }
        if cur.max_dcr > dcr_cap {
            for row in &cur.top_critical_members {
                if row.dcr > dcr_cap {
                    for run in &project.runs {
                        if run.name == row.member_name {
                            target_beams.insert(run.id);
                        }
                    }
                }
            }
        }
        if target_beams.is_empty() && cur.max_dcr > dcr_cap && cur.governing_member_name != "-" {
            for run in &project.runs {
                if run.name == cur.governing_member_name {
                    target_beams.insert(run.id);
                }
            }
        }
        for run in &mut project.runs {
            if !target_beams.contains(&run.id) {
                continue;
            }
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

        // 3. Targeted slabs
        if !cur.slab_passed {
            let target_slabs: HashSet<usize> = cur.failing_slab_ids.iter().copied().collect();
            let all_fallback = target_slabs.is_empty();
            for slab in &mut project.slabs {
                if !all_fallback && !target_slabs.contains(&slab.id) {
                    continue;
                }
                let nt = (slab.thickness_mm + 20.0).min(280.0);
                if nt > slab.thickness_mm + 1.0 {
                    slab.thickness_mm = nt;
                    slabs_thickened += 1;
                    changed = true;
                }
            }
        }

        // 4. Targeted footings
        if !cur.foundation_passed {
            let target_ftgs: HashSet<usize> = cur.failing_footing_ids.iter().copied().collect();
            let all_fallback = target_ftgs.is_empty();
            for ftg in &mut project.footings {
                if !all_fallback && !target_ftgs.contains(&ftg.id) {
                    continue;
                }
                let nw = (ftg.width_mm + 200.0).min(3800.0);
                let nl = (ftg.length_mm + 200.0).min(3800.0);
                let nt = (ftg.thickness_mm + 50.0).min(950.0);
                if nw > ftg.width_mm + 1.0 || nl > ftg.length_mm + 1.0 || nt > ftg.thickness_mm + 1.0
                {
                    ftg.width_mm = nw;
                    ftg.length_mm = nl;
                    ftg.thickness_mm = nt;
                    footings_upsized += 1;
                    changed = true;
                }
            }
        }

        // 5. Targeted basement retaining walls if Step 11 fails below grade
        if !cur.system_check_passed && min_level_elev_mm.is_finite() && min_level_elev_mm < -50.0 {
            let bsmt_wall_ids: HashSet<usize> = project
                .walls
                .iter()
                .filter(|w| w.is_structural && project.level_elevation(w.base_level_id) < -50.0)
                .map(|w| w.id)
                .collect();
            for wall in &mut project.walls {
                if bsmt_wall_ids.contains(&wall.id) {
                    let nt = (wall.thickness_mm + 50.0).min(600.0);
                    if nt > wall.thickness_mm + 1.0 {
                        wall.thickness_mm = nt;
                        changed = true;
                    }
                }
            }
        }

        if !changed {
            break;
        }
        iterations += 1;
        cur = run_end_to_end_structural_audit(project, site, site_anchored, ssi, overrides);
    }

    let targeted_elements_touched =
        columns_upsized + beams_upsized + footings_upsized + slabs_thickened;
    let converged_pass = cur.overall_passed;
    let status_lbl = if converged_pass { "PASS" } else { "WARN" };
    let summary = format!(
        "Auto-Size ({iterations} iters, {targeted_elements_touched} elems, {status_lbl}): DCR {:.1}% -> {:.1}% • Cost IDR {:.1}M -> {:.1}M • Carbon {:.1} -> {:.1} tCO2e",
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
        targeted_elements_touched,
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

/// Evaluates 3 distinct Pareto value-engineering design variants (`MinCost`, `MinCarbon`,
/// `MaxSafetyMargin`) using targeted auto-sizing with fast `max_iters = 2` sweeps.
pub fn evaluate_pareto_value_engineering(
    project: &BimProject,
    site: &SiteEnvironmentalCoupling,
    site_anchored: bool,
    ssi: Option<&SubsurfaceSsiConfig>,
    overrides: &StructuralDesignOverrides,
) -> ParetoValueEngineeringReport {
    use std::collections::HashSet;

    let baseline = run_end_to_end_structural_audit(project, site, site_anchored, ssi, overrides);
    let base_cost = baseline.total_cost_idr.max(1.0);
    let base_carbon = baseline.total_carbon_kgco2e.max(1.0);

    let delta_pct = |val: f64, base: f64| -> f64 { ((val - base) / base) * 100.0 };

    // 1. Min Cost variant (economical grade, targeted minimum compliant sizing)
    let mut cost_proj = project.clone();
    let cost_ov = StructuralDesignOverrides {
        fc_mpa: overrides.fc_mpa.min(30.0),
        ..overrides.clone()
    };
    let cost_rep =
        auto_size_bim_to_pass_targeted(&mut cost_proj, site, site_anchored, ssi, &cost_ov, 2, 0.99);

    // 2. Min Carbon variant (trim healthy upper-story columns before targeted repair)
    let mut carb_proj = project.clone();
    let carb_ov = StructuralDesignOverrides {
        fc_mpa: overrides.fc_mpa.min(30.0),
        ..overrides.clone()
    };
    let fail_cols: HashSet<usize> = baseline.failing_column_ids.iter().copied().collect();
    let drift_lvls: HashSet<usize> = baseline.critical_drift_level_ids.iter().copied().collect();
    let min_elev = carb_proj
        .levels
        .iter()
        .map(|l| l.elevation_mm)
        .fold(f64::INFINITY, f64::min);
    let trim_col_ids: HashSet<usize> = carb_proj
        .columns
        .iter()
        .filter(|col| {
            let elev = carb_proj.level_elevation(col.base_level_id);
            elev > min_elev + 200.0
                && !fail_cols.contains(&col.id)
                && !drift_lvls.contains(&col.base_level_id)
                && col.width_mm > 350.0
                && col.depth_mm > 350.0
        })
        .map(|col| col.id)
        .collect();
    let mut trimmed_any = false;
    for col in &mut carb_proj.columns {
        if trim_col_ids.contains(&col.id) {
            col.width_mm = (col.width_mm - 50.0).max(300.0);
            col.depth_mm = (col.depth_mm - 50.0).max(300.0);
            col.profile_name = if col.is_wf_profile {
                format!("H {:.0}x{:.0}", col.width_mm, col.depth_mm)
            } else {
                format!("C{:.0}x{:.0}", col.width_mm, col.depth_mm)
            };
            trimmed_any = true;
        }
    }
    let carb_rep = if trimmed_any {
        let candidate = auto_size_bim_to_pass_targeted(
            &mut carb_proj,
            site,
            site_anchored,
            ssi,
            &carb_ov,
            2,
            0.99,
        );
        if !candidate.converged_pass && cost_rep.converged_pass {
            carb_proj = cost_proj.clone();
            cost_rep.clone()
        } else if candidate.final_audit.total_carbon_kgco2e > cost_rep.final_audit.total_carbon_kgco2e
            && cost_rep.converged_pass
        {
            carb_proj = cost_proj.clone();
            cost_rep.clone()
        } else {
            candidate
        }
    } else {
        carb_proj = cost_proj.clone();
        cost_rep.clone()
    };

    // 3. Max Safety Margin variant (higher RC grade, tighter DCR ceiling 0.78)
    let mut safe_proj = project.clone();
    let safe_ov = StructuralDesignOverrides {
        fc_mpa: overrides.fc_mpa.max(35.0),
        ..overrides.clone()
    };
    let safe_rep =
        auto_size_bim_to_pass_targeted(&mut safe_proj, site, site_anchored, ssi, &safe_ov, 2, 0.78);

    let variants = vec![
        ParetoDesignVariant {
            objective: ParetoObjective::MinCost,
            label: ParetoObjective::MinCost.label().to_string(),
            project: cost_proj,
            overrides: cost_ov,
            cost_delta_pct: delta_pct(cost_rep.final_audit.total_cost_idr, base_cost),
            carbon_delta_pct: delta_pct(cost_rep.final_audit.total_carbon_kgco2e, base_carbon),
            targeted_elements_touched: cost_rep.targeted_elements_touched,
            audit: cost_rep.final_audit,
        },
        ParetoDesignVariant {
            objective: ParetoObjective::MinCarbon,
            label: ParetoObjective::MinCarbon.label().to_string(),
            project: carb_proj,
            overrides: carb_ov,
            cost_delta_pct: delta_pct(carb_rep.final_audit.total_cost_idr, base_cost),
            carbon_delta_pct: delta_pct(carb_rep.final_audit.total_carbon_kgco2e, base_carbon),
            targeted_elements_touched: carb_rep.targeted_elements_touched,
            audit: carb_rep.final_audit,
        },
        ParetoDesignVariant {
            objective: ParetoObjective::MaxSafetyMargin,
            label: ParetoObjective::MaxSafetyMargin.label().to_string(),
            project: safe_proj,
            overrides: safe_ov,
            cost_delta_pct: delta_pct(safe_rep.final_audit.total_cost_idr, base_cost),
            carbon_delta_pct: delta_pct(safe_rep.final_audit.total_carbon_kgco2e, base_carbon),
            targeted_elements_touched: safe_rep.targeted_elements_touched,
            audit: safe_rep.final_audit,
        },
    ];

    let recommended_objective = variants
        .iter()
        .filter(|v| v.audit.overall_passed)
        .min_by(|a, b| {
            let sa = (a.cost_delta_pct + a.carbon_delta_pct) * 0.5 + a.audit.max_dcr * 25.0;
            let sb = (b.cost_delta_pct + b.carbon_delta_pct) * 0.5 + b.audit.max_dcr * 25.0;
            sa.total_cmp(&sb)
        })
        .map(|v| v.objective)
        .unwrap_or(ParetoObjective::MinCost);

    let summary = format!(
        "Pareto 3x ({} rec.): Cost IDR {:.1}M ({:+.1}%) • Carbon {:.1} tCO2e ({:+.1}%) • Margin DCR {:.1}%",
        recommended_objective.short_label(),
        variants[0].audit.total_cost_idr * 1e-6,
        variants[0].cost_delta_pct,
        variants[1].audit.total_carbon_kgco2e * 1e-3,
        variants[1].carbon_delta_pct,
        variants[2].audit.max_dcr * 100.0,
    );

    ParetoValueEngineeringReport {
        baseline_cost_idr: baseline.total_cost_idr,
        baseline_carbon_kgco2e: baseline.total_carbon_kgco2e,
        baseline_max_dcr: baseline.max_dcr,
        variants,
        recommended_objective,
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

/// Exports the 11-step site-to-code structural audit trace & critical members as RFC-4180 CSV.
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::geotech::{BoreholePreset, SubsurfaceSsiConfig};
    use crate::core::gis::{
        build_rectangular_site_parcel, build_site_fitted_bim_project_with_config,
        PlanetaryWorldState, SiteFrameConfig, SiteFrameSystem,
    };
    use crate::core::{
        assemble_sparse_system, compute_site_environmental_coupling_with_elevation,
        solve_sparse_pcg, BoundaryFixity, CrossSection, Element3D, ElementType,
        LoadCombinationPreset, Material, NodalLoad, Node3D, SparsePcgConfig,
    };

    #[test]
    fn test_v107_u01_basement_supports_and_gravity_at_lowest_level() {
        let parcel =
            build_rectangular_site_parcel("Lot Bsmt", (-6.2088, 106.8456), 24.0, 18.0, 0.0, 3.0)
                .expect("parcel");
        let world = PlanetaryWorldState::default();
        let site = compute_site_environmental_coupling_with_elevation(
            parcel.anchor_lat_lon.0,
            parcel.anchor_lat_lon.1,
            Some(20.0),
            Some(&parcel.name),
            &world,
        );

        for basements in [1usize, 2usize] {
            let cfg = SiteFrameConfig {
                stories: 3,
                bay_span_m: 6.0,
                story_height_m: 3.5,
                system: SiteFrameSystem::RcMomentFrame,
                basement_levels: basements,
                align_to_parcel_edge: false,
                auto_size_sections: true,
            };
            let (bim, _) = build_site_fitted_bim_project_with_config(&parcel, &cfg);
            let min_elev_m = -(basements as f64) * 3.5;

            // Fixed-base model
            let (model, _, _) = bim.to_structural_model_with_site_loads_and_ssi(&site, None);
            let base_nodes: Vec<_> = model
                .nodes
                .iter()
                .filter(|n| (n.y - min_elev_m).abs() <= 0.05)
                .collect();
            let ground_nodes: Vec<_> = model.nodes.iter().filter(|n| n.y.abs() <= 0.05).collect();
            assert!(!base_nodes.is_empty(), "basement base nodes must exist");
            assert!(!ground_nodes.is_empty(), "ground floor nodes must exist");
            assert!(
                base_nodes.iter().all(|n| n.fixity.is_fixed()),
                "lowest basement nodes must be fixed"
            );
            assert!(
                ground_nodes.iter().all(|n| !n.fixity.uy),
                "ground floor nodes must not be vertically fixed when basements exist"
            );
            let ground_has_gravity = ground_nodes.iter().any(|gn| {
                model
                    .loads
                    .iter()
                    .any(|ld| ld.node_id == gn.id && ld.fy < -1.0)
            });
            assert!(
                ground_has_gravity,
                "ground floor nodes must carry slab/self-weight gravity loads"
            );

            // SSI Winkler-spring model
            let ssi = SubsurfaceSsiConfig {
                ssi_coupling_enabled: true,
                borehole_preset: BoreholePreset::StiffVolcanicAlluvium,
                groundwater_depth_m: 3.0,
                liquefaction_trigger_active: false,
                ..SubsurfaceSsiConfig::default()
            };
            let (ssi_model, _, _) =
                bim.to_structural_model_with_site_loads_and_ssi(&site, Some(&ssi));
            let ssi_base_nodes: Vec<_> = ssi_model
                .nodes
                .iter()
                .filter(|n| (n.y - min_elev_m).abs() <= 0.05)
                .collect();
            assert!(
                !ssi_base_nodes.is_empty() && ssi_base_nodes.iter().all(|n| n.has_springs()),
                "SSI Winkler springs must be placed at lowest basement elevation"
            );

            // End-to-end audit converges cleanly
            let rep = run_end_to_end_structural_audit(
                &bim,
                &site,
                true,
                None,
                &StructuralDesignOverrides::default(),
            );
            assert!(
                rep.solver_converged,
                "audit must converge for {basements}B building: {:?}",
                rep.solver_error
            );
        }
    }

    #[test]
    fn test_v107_u01_static_condensed_frame_end_releases() {
        let mat = Material::steel_q355();
        let col_sec = CrossSection::wf_300x150();
        let beam_sec = CrossSection::wf_300x150();

        let make_portal = |release: FrameEndRelease| {
            let mut m = StructuralModel::new("portal_release_test");
            m.add_node(Node3D::new(0, 0.0, 0.0, 0.0).with_fixity(BoundaryFixity::fixed()));
            m.add_node(Node3D::new(1, 6.0, 0.0, 0.0).with_fixity(BoundaryFixity::fixed()));
            m.add_node(Node3D::new(2, 0.0, 4.0, 0.0));
            m.add_node(Node3D::new(3, 6.0, 4.0, 0.0));
            m.add_element(
                Element3D::new(1, "C1", 0, 2)
                    .with_type(ElementType::Frame3D)
                    .with_material(mat.clone())
                    .with_section(col_sec.clone()),
            );
            m.add_element(
                Element3D::new(2, "C2", 1, 3)
                    .with_type(ElementType::Frame3D)
                    .with_material(mat.clone())
                    .with_section(col_sec.clone()),
            );
            m.add_element(
                Element3D::new(3, "B1", 2, 3)
                    .with_type(ElementType::Frame3D)
                    .with_material(mat.clone())
                    .with_section(beam_sec.clone())
                    .with_end_releases(release),
            );
            m.add_load(NodalLoad::new(2, 20_000.0, -10_000.0, 0.0, 0.0, 0.0, 0.0));
            m
        };

        let fixed_res = FemSolver::solve(&make_portal(FrameEndRelease::FixedFixed)).expect("fixed");
        let ps_model = make_portal(FrameEndRelease::PinnedStart);
        let ps_res = FemSolver::solve(&ps_model).expect("pinned start");
        let pe_model = make_portal(FrameEndRelease::PinnedEnd);
        let pe_res = FemSolver::solve(&pe_model).expect("pinned end");
        let pb_model = make_portal(FrameEndRelease::PinnedBoth);
        let pb_res = FemSolver::solve(&pb_model).expect("pinned both");

        // Monotonic lateral softening as flexural end restraints are released.
        assert!(
            ps_res.max_displacement_mm > fixed_res.max_displacement_mm,
            "PinnedStart must soften portal frame"
        );
        assert!(
            pe_res.max_displacement_mm > fixed_res.max_displacement_mm,
            "PinnedEnd must soften portal frame"
        );
        assert!(
            pb_res.max_displacement_mm > ps_res.max_displacement_mm,
            "PinnedBoth must be softer than PinnedStart"
        );

        // Released end moments must vanish in recovered force diagrams.
        let ps_fd = FemSolver::solve_force_diagrams_for_combination(
            &ps_model,
            LoadCombinationPreset::Lc1_14D,
        )
        .expect("ps fd");
        assert!(ps_fd.members[2].moment_start_nm.abs() < 1e-6);
        let pe_fd = FemSolver::solve_force_diagrams_for_combination(
            &pe_model,
            LoadCombinationPreset::Lc1_14D,
        )
        .expect("pe fd");
        assert!(pe_fd.members[2].moment_end_nm.abs() < 1e-6);
        let pb_fd = FemSolver::solve_force_diagrams_for_combination(
            &pb_model,
            LoadCombinationPreset::Lc1_14D,
        )
        .expect("pb fd");
        assert!(pb_fd.members[2].moment_start_nm.abs() < 1e-6);
        assert!(pb_fd.members[2].moment_end_nm.abs() < 1e-6);
        assert!(pb_res.member_bending_moments[2].1.abs() < 1e-6);

        // Dense vs Sparse CSR PCG parity across every release condition.
        for model in [ps_model, pe_model, pb_model] {
            let dense = FemSolver::solve(&model).expect("dense");
            let sparse = assemble_sparse_system(&model).expect("sparse sys");
            let pcg = solve_sparse_pcg(
                &sparse,
                &SparsePcgConfig {
                    tol: 1e-11,
                    max_iter: 1000,
                    use_block_jacobi: true,
                },
            )
            .expect("pcg");
            assert!(pcg.converged);
            let u_full = sparse.scatter_displacements(&pcg.solution);
            let mut max_err = 0.0_f64;
            let mut max_ref = 1e-12_f64;
            for n_idx in 0..model.nodes.len() {
                for d in 0..6 {
                    let r = dense.nodal_displacements[n_idx][d];
                    max_err = max_err.max((u_full[n_idx * 6 + d] - r).abs());
                    max_ref = max_ref.max(r.abs());
                }
            }
            assert!(
                max_err / max_ref < 1e-5,
                "sparse vs dense parity mismatch: rel={:.3e}",
                max_err / max_ref
            );
        }
    }

    #[test]
    fn test_v107_u01_steel_wf_unmodified_by_rc_cracking_and_roof_ll_active() {
        let parcel =
            build_rectangular_site_parcel("Lot Steel", (-6.2088, 106.8456), 24.0, 18.0, 0.0, 3.0)
                .expect("parcel");
        let world = PlanetaryWorldState::default();
        let site = compute_site_environmental_coupling_with_elevation(
            parcel.anchor_lat_lon.0,
            parcel.anchor_lat_lon.1,
            Some(20.0),
            Some(&parcel.name),
            &world,
        );
        let cfg = SiteFrameConfig {
            stories: 3,
            bay_span_m: 6.0,
            story_height_m: 3.5,
            system: SiteFrameSystem::SteelWfFrame,
            basement_levels: 0,
            align_to_parcel_edge: false,
            auto_size_sections: true,
        };
        let (bim, _) = build_site_fitted_bim_project_with_config(&parcel, &cfg);

        let (mut m_base, _, lsum) = bim.to_structural_model_with_site_loads(&site);
        let base_e = m_base.elements[0].material.elastic_modulus;
        let base_iy = m_base.elements[0].section.iy;
        let base_iz = m_base.elements[0].section.iz;
        let steel_ov = StructuralDesignOverrides {
            col_ig_modifier: 0.40,
            beam_ig_modifier: 0.25,
            fc_mpa: 45.0,
            steel_fy_mpa: 250.0,
            ..StructuralDesignOverrides::default()
        };
        apply_design_overrides_to_model(
            &mut m_base,
            &steel_ov,
            lsum.total_gravity_kn,
            lsum.seismic_base_shear_kn,
        );
        for el in &m_base.elements {
            if el.material.density >= 3000.0 {
                assert!(
                    (el.material.elastic_modulus - base_e).abs() < 1.0,
                    "Steel elastic modulus must not be overwritten by RC Ec"
                );
                assert!(
                    (el.material.yield_strength - 250.0e6).abs() < 1.0,
                    "Steel yield strength must follow steel_fy_mpa override"
                );
            }
        }
        assert!(
            (m_base.elements[0].section.iy - base_iy).abs() < 1e-12
                && (m_base.elements[0].section.iz - base_iz).abs() < 1e-12,
            "Steel WF inertia must not be scaled by RC cracking modifiers"
        );

        // Verify roof_ll_kpa actively increases gravity and seismic base shear.
        let r_low = run_end_to_end_structural_audit(
            &bim,
            &site,
            true,
            None,
            &StructuralDesignOverrides {
                roof_ll_kpa: 1.0,
                ..StructuralDesignOverrides::default()
            },
        );
        let r_high = run_end_to_end_structural_audit(
            &bim,
            &site,
            true,
            None,
            &StructuralDesignOverrides {
                roof_ll_kpa: 4.0,
                ..StructuralDesignOverrides::default()
            },
        );
        assert!(
            r_high.total_gravity_kn > r_low.total_gravity_kn,
            "Increasing roof_ll_kpa must increase total_gravity_kn"
        );
        assert!(
            r_high.seismic_base_shear_kn > r_low.seismic_base_shear_kn,
            "Increasing roof_ll_kpa must increase seismic_base_shear_kn"
        );
    }

    #[test]
    fn test_v107_u02_eleven_step_audit_modal_t1_pdelta_scwb_and_s123() {
        let parcel =
            build_rectangular_site_parcel("Lot 11S", (-6.2088, 106.8456), 24.0, 18.0, 0.0, 3.0)
                .expect("parcel");
        let world = PlanetaryWorldState::default();
        let site = compute_site_environmental_coupling_with_elevation(
            parcel.anchor_lat_lon.0,
            parcel.anchor_lat_lon.1,
            Some(15.0),
            Some(&parcel.name),
            &world,
        );
        let cfg = SiteFrameConfig {
            stories: 4,
            bay_span_m: 6.0,
            story_height_m: 3.6,
            system: SiteFrameSystem::RcMomentFrame,
            basement_levels: 0,
            align_to_parcel_edge: false,
            auto_size_sections: true,
        };
        let (bim, _) = build_site_fitted_bim_project_with_config(&parcel, &cfg);
        let rep = run_end_to_end_structural_audit(
            &bim,
            &site,
            true,
            None,
            &StructuralDesignOverrides::default(),
        );
        assert!(rep.solver_converged);
        assert_eq!(rep.calc_trace.len(), 11);
        assert!(rep.fundamental_period_t1_s > 0.0);
        assert!(rep.modal_mass_participation_pct > 50.0);
        assert!(rep.max_pdelta_theta >= 0.0);
        assert!(rep.min_scwb_ratio > 0.0);
        assert!(!rep.system_check_label.is_empty());

        let s1 = crate::core::vector_dossier::build_site_to_code_audit_dossier_svg(
            &bim,
            &rep,
            Some(&parcel),
            Some("u02"),
        );
        let s2 = crate::core::vector_dossier::build_site_to_code_audit_dossier_svg(
            &bim,
            &rep,
            Some(&parcel),
            Some("u02"),
        );
        assert_eq!(s1.sha256_seal, s2.sha256_seal);
        assert!(!s1.svg_content.contains("<image"));
        assert!(s1.svg_content.contains("11-STEP"));
        for step in &rep.calc_trace {
            assert!(
                s1.svg_content.contains(&step.title.replace('&', "&amp;")),
                "S-123 missing step title: {}",
                step.title
            );
        }
    }

    #[test]
    fn test_v107_u02_foundation_reactions_and_ssi_qa_coupling() {
        let parcel =
            build_rectangular_site_parcel("Lot SSI", (-6.2088, 106.8456), 18.0, 12.0, 0.0, 3.0)
                .expect("parcel");
        let world = PlanetaryWorldState::default();
        let site = compute_site_environmental_coupling_with_elevation(
            parcel.anchor_lat_lon.0,
            parcel.anchor_lat_lon.1,
            Some(10.0),
            Some(&parcel.name),
            &world,
        );
        let cfg = SiteFrameConfig {
            stories: 3,
            bay_span_m: 6.0,
            story_height_m: 3.5,
            system: SiteFrameSystem::RcMomentFrame,
            basement_levels: 0,
            align_to_parcel_edge: false,
            auto_size_sections: true,
        };
        let (bim, _) = build_site_fitted_bim_project_with_config(&parcel, &cfg);

        // Verify exact vertical reaction equilibrium
        let (model, _, lsum) = bim.to_structural_model_with_site_loads(&site);
        let res = FemSolver::solve(&model).expect("solve");
        let rxns = FemSolver::compute_support_reactions(&model, &res);
        assert!(!rxns.is_empty());
        let sum_ry_kn: f64 = rxns.iter().map(|r| r.force_n[1] * 0.001).sum();
        let sum_load_kn: f64 = model.loads.iter().map(|l| -l.fy * 0.001).sum();
        assert!(
            ((sum_ry_kn - sum_load_kn).abs() / sum_load_kn.max(1.0)) < 0.02,
            "vertical reaction equilibrium mismatch: rxn={sum_ry_kn:.1} vs load={sum_load_kn:.1}, g={:.1}",
            lsum.total_gravity_kn
        );

        let soft_ssi = SubsurfaceSsiConfig {
            ssi_coupling_enabled: true,
            borehole_preset: BoreholePreset::AlluvialSoftClay,
            groundwater_depth_m: 1.5,
            liquefaction_trigger_active: false,
            ..SubsurfaceSsiConfig::default()
        };
        let rock_ssi = SubsurfaceSsiConfig {
            ssi_coupling_enabled: true,
            borehole_preset: BoreholePreset::DenseGravelBedrock,
            groundwater_depth_m: 10.0,
            liquefaction_trigger_active: false,
            ..SubsurfaceSsiConfig::default()
        };
        let r_soft = run_end_to_end_structural_audit(
            &bim,
            &site,
            true,
            Some(&soft_ssi),
            &StructuralDesignOverrides::default(),
        );
        let r_rock = run_end_to_end_structural_audit(
            &bim,
            &site,
            true,
            Some(&rock_ssi),
            &StructuralDesignOverrides::default(),
        );
        assert!(
            r_soft.foundation_max_bearing_dcr > r_rock.foundation_max_bearing_dcr,
            "Soft clay SSI bearing DCR ({:.3}) must exceed dense rock ({:.3})",
            r_soft.foundation_max_bearing_dcr,
            r_rock.foundation_max_bearing_dcr
        );
    }

    #[test]
    fn test_v107_u02_step11_branches_basement_steel_dual_and_rc() {
        let parcel =
            build_rectangular_site_parcel("Lot Sys", (-6.2088, 106.8456), 24.0, 18.0, 0.0, 3.0)
                .expect("parcel");
        let world = PlanetaryWorldState::default();
        let site = compute_site_environmental_coupling_with_elevation(
            parcel.anchor_lat_lon.0,
            parcel.anchor_lat_lon.1,
            Some(12.0),
            Some(&parcel.name),
            &world,
        );
        let cases = [
            (
                SiteFrameSystem::RcMomentFrame,
                1usize,
                "Basement Retaining & Uplift",
            ),
            (
                SiteFrameSystem::SteelWfFrame,
                0usize,
                "Steel LRFD Slenderness & H1-1",
            ),
            (
                SiteFrameSystem::DualShearWallCore,
                0usize,
                "Dual Core Shear Wall Capacity",
            ),
            (
                SiteFrameSystem::RcMomentFrame,
                0usize,
                "RC SRPMK Detailing & Axial Ratio",
            ),
        ];
        for (system, basement_levels, expected_label) in cases {
            let cfg = SiteFrameConfig {
                stories: 3,
                bay_span_m: 6.0,
                story_height_m: 3.5,
                system,
                basement_levels,
                align_to_parcel_edge: false,
                auto_size_sections: true,
            };
            let (bim, _) = build_site_fitted_bim_project_with_config(&parcel, &cfg);
            let rep = run_end_to_end_structural_audit(
                &bim,
                &site,
                true,
                None,
                &StructuralDesignOverrides::default(),
            );
            assert!(rep.solver_converged);
            assert_eq!(rep.calc_trace.len(), 11);
            assert_eq!(rep.system_check_label, expected_label);
            assert_eq!(rep.calc_trace[10].title, expected_label);
        }
    }

    #[test]
    fn test_v107_u03_targeted_auto_size_spares_passing_upper_columns() {
        let parcel =
            build_rectangular_site_parcel("Lot Targ", (-6.2088, 106.8456), 18.0, 12.0, 0.0, 3.0)
                .expect("parcel");
        let world = PlanetaryWorldState::default();
        let site = compute_site_environmental_coupling_with_elevation(
            parcel.anchor_lat_lon.0,
            parcel.anchor_lat_lon.1,
            Some(12.0),
            Some(&parcel.name),
            &world,
        );
        let cfg = SiteFrameConfig {
            stories: 3,
            bay_span_m: 6.0,
            story_height_m: 3.5,
            system: SiteFrameSystem::RcMomentFrame,
            basement_levels: 0,
            align_to_parcel_edge: false,
            auto_size_sections: false,
        };
        let (mut bim, _) = build_site_fitted_bim_project_with_config(&parcel, &cfg);
        let min_elev = bim
            .levels
            .iter()
            .map(|l| l.elevation_mm)
            .fold(f64::INFINITY, f64::min);
        let max_elev = bim
            .levels
            .iter()
            .map(|l| l.elevation_mm)
            .fold(f64::NEG_INFINITY, f64::max);

        // Make all columns healthy (450x450) except one intentionally undersized ground column (200x200).
        for c in &mut bim.columns {
            c.width_mm = 450.0;
            c.depth_mm = 450.0;
            c.profile_name = "C450x450".to_string();
        }
        let target_col_id = bim
            .columns
            .iter()
            .find(|c| bim.level_elevation(c.base_level_id) <= min_elev + 100.0)
            .map(|c| c.id);
        if let Some(tid) = target_col_id {
            if let Some(c) = bim.columns.iter_mut().find(|c| c.id == tid) {
                c.width_mm = 200.0;
                c.depth_mm = 200.0;
                c.profile_name = "C200x200".to_string();
            }
        }
        let target_id = target_col_id.expect("ground column");
        let ov = StructuralDesignOverrides {
            floor_ll_kpa: 3.0,
            ..StructuralDesignOverrides::default()
        };
        let as_rep = auto_size_bim_to_pass(&mut bim, &site, true, None, &ov, 4);
        assert!(as_rep.targeted_elements_touched >= 1);
        let target_col = bim.columns.iter().find(|c| c.id == target_id).unwrap();
        assert!(
            target_col.width_mm > 200.0,
            "undersized ground column must be upsized"
        );
        let touched_top: Vec<(usize, String, f64)> = bim
            .columns
            .iter()
            .filter(|c| bim.level_elevation(c.top_level_id) >= max_elev - 100.0 && c.id != target_id)
            .filter(|c| (c.width_mm - 450.0).abs() >= 1e-3)
            .map(|c| (c.id, c.name.clone(), c.width_mm))
            .collect();
        assert!(
            touched_top.is_empty(),
            "healthy upper-story columns must be spared by targeted auto-size; touched={touched_top:?}, fail_cols={:?}, drift_lvls={:?}, scwb={:.2}",
            as_rep.final_audit.failing_column_ids,
            as_rep.final_audit.critical_drift_level_ids,
            as_rep.final_audit.min_scwb_ratio,
        );
        assert!(as_rep.after_max_dcr <= as_rep.before_max_dcr);
    }

    #[test]
    fn test_v107_u03_pareto_value_engineering_three_variants_and_apply() {
        let parcel =
            build_rectangular_site_parcel("Lot Par", (-6.2088, 106.8456), 18.0, 12.0, 0.0, 3.0)
                .expect("parcel");
        let world = PlanetaryWorldState::default();
        let site = compute_site_environmental_coupling_with_elevation(
            parcel.anchor_lat_lon.0,
            parcel.anchor_lat_lon.1,
            Some(12.0),
            Some(&parcel.name),
            &world,
        );
        let cfg = SiteFrameConfig {
            stories: 2,
            bay_span_m: 6.0,
            story_height_m: 3.5,
            system: SiteFrameSystem::RcMomentFrame,
            basement_levels: 0,
            align_to_parcel_edge: false,
            auto_size_sections: true,
        };
        let (bim, _) = build_site_fitted_bim_project_with_config(&parcel, &cfg);
        let rep = evaluate_pareto_value_engineering(
            &bim,
            &site,
            true,
            None,
            &StructuralDesignOverrides::default(),
        );
        assert_eq!(rep.variants.len(), 3);
        assert_eq!(rep.variants[0].objective, ParetoObjective::MinCost);
        assert_eq!(rep.variants[1].objective, ParetoObjective::MinCarbon);
        assert_eq!(rep.variants[2].objective, ParetoObjective::MaxSafetyMargin);
        for v in &rep.variants {
            assert!(v.audit.total_cost_idr.is_finite() && v.audit.total_cost_idr > 0.0);
            assert!(v.audit.total_carbon_kgco2e.is_finite() && v.audit.total_carbon_kgco2e > 0.0);
            assert_eq!(v.audit.calc_trace.len(), 11);
        }
        assert!(
            rep.variants[2].audit.max_dcr <= rep.variants[0].audit.max_dcr + 0.05,
            "MaxSafetyMargin DCR ({:.3}) should be <= MinCost ({:.3}) + 0.05",
            rep.variants[2].audit.max_dcr,
            rep.variants[0].audit.max_dcr
        );
        assert!(
            rep.variants[1].audit.total_carbon_kgco2e
                <= rep.variants[2].audit.total_carbon_kgco2e + 1.0,
            "MinCarbon ({:.1}) should be <= MaxSafetyMargin ({:.1})",
            rep.variants[1].audit.total_carbon_kgco2e,
            rep.variants[2].audit.total_carbon_kgco2e
        );
    }

    #[test]
    fn test_v107_u04_multicode_sni_asce_eurocode_clauses_limits_and_s123() {
        let parcel =
            build_rectangular_site_parcel("Lot MC", (-6.2088, 106.8456), 18.0, 12.0, 0.0, 3.0)
                .expect("parcel");
        let world = PlanetaryWorldState::default();
        let site = compute_site_environmental_coupling_with_elevation(
            parcel.anchor_lat_lon.0,
            parcel.anchor_lat_lon.1,
            Some(12.0),
            Some(&parcel.name),
            &world,
        );
        let cfg = SiteFrameConfig {
            stories: 2,
            bay_span_m: 6.0,
            story_height_m: 3.5,
            system: SiteFrameSystem::RcMomentFrame,
            basement_levels: 0,
            align_to_parcel_edge: false,
            auto_size_sections: true,
        };
        let (bim, _) = build_site_fitted_bim_project_with_config(&parcel, &cfg);

        let r_sni = run_end_to_end_structural_audit(
            &bim,
            &site,
            true,
            None,
            &StructuralDesignOverrides {
                design_code: DesignCodeStandard::Sni2019,
                ..Default::default()
            },
        );
        let r_asce = run_end_to_end_structural_audit(
            &bim,
            &site,
            true,
            None,
            &StructuralDesignOverrides {
                design_code: DesignCodeStandard::AsceAci2022,
                ..Default::default()
            },
        );
        let r_ec = run_end_to_end_structural_audit(
            &bim,
            &site,
            true,
            None,
            &StructuralDesignOverrides {
                design_code: DesignCodeStandard::Eurocode2023,
                ..Default::default()
            },
        );

        assert!(r_sni.calc_trace[4].limit_value.contains("0.0200"));
        assert!(r_asce.calc_trace[0].code_clause.contains("ASCE 7-22"));
        assert!(r_asce.calc_trace[1].code_clause.contains("ACI 318-19"));
        assert!(r_asce.governing_combo.starts_with("ASCE-"));

        assert!(r_ec.calc_trace[1].code_clause.contains("EN 1992"));
        assert!(r_ec.calc_trace[3].code_clause.contains("EN 1990"));
        assert!(r_ec.calc_trace[4].limit_value.contains("0.0100"));
        assert!(r_ec.calc_trace[9].limit_value.contains("1.30"));
        assert_ne!(
            r_ec.calc_trace[1].result_value,
            r_sni.calc_trace[1].result_value,
            "Eurocode 2 E_cm must differ from ACI/SNI 4700*sqrt(f'c)"
        );

        let svg_a = crate::core::vector_dossier::build_site_to_code_audit_dossier_svg(
            &bim,
            &r_ec,
            Some(&parcel),
            Some("u04"),
        );
        let svg_b = crate::core::vector_dossier::build_site_to_code_audit_dossier_svg(
            &bim,
            &r_ec,
            Some(&parcel),
            Some("u04"),
        );
        assert_eq!(svg_a.sha256_seal, svg_b.sha256_seal);
        assert!(!svg_a.svg_content.contains("<image"));
        assert!(svg_a.svg_content.contains("EN 1990/EC2/EC3/EC8"));
        assert!(svg_a.svg_content.contains("CODE=EC2/EC8"));
    }

    #[test]
    fn test_v107_u07_site_borehole_idw_bearing_feeds_step7_audit() {
        use crate::core::geotech::SiteBoreholePoint;
        let parcel =
            build_rectangular_site_parcel("Lot BH", (-6.2088, 106.8456), 18.0, 12.0, 0.0, 2.0)
                .expect("parcel");
        let world = PlanetaryWorldState::default();
        let site = compute_site_environmental_coupling_with_elevation(
            parcel.anchor_lat_lon.0,
            parcel.anchor_lat_lon.1,
            Some(12.0),
            Some(&parcel.name),
            &world,
        );
        let cfg = SiteFrameConfig {
            stories: 2,
            bay_span_m: 6.0,
            story_height_m: 3.5,
            system: SiteFrameSystem::RcMomentFrame,
            basement_levels: 0,
            align_to_parcel_edge: false,
            auto_size_sections: true,
        };
        let (bim, _) = build_site_fitted_bim_project_with_config(&parcel, &cfg);
        let f0 = &bim.footings[0];
        let f_pos = [f0.pos.0 * 0.001, f0.pos.1 * 0.001];

        let mut bh_stiff = SiteBoreholePoint::from_preset(
            1,
            [f_pos[0] + 15.0, f_pos[1] + 10.0],
            BoreholePreset::DenseGravelBedrock,
            8.0,
        );
        bh_stiff.allowable_bearing_kpa = 320.0;
        let mut bh_weak =
            SiteBoreholePoint::from_preset(2, f_pos, BoreholePreset::AlluvialSoftClay, 1.5);
        bh_weak.allowable_bearing_kpa = 55.0;

        let ssi_uniform = SubsurfaceSsiConfig {
            ssi_coupling_enabled: true,
            borehole_preset: BoreholePreset::DenseGravelBedrock,
            groundwater_depth_m: 8.0,
            site_boreholes: vec![bh_stiff.clone()],
            ..Default::default()
        };
        let ssi_idw = SubsurfaceSsiConfig {
            ssi_coupling_enabled: true,
            borehole_preset: BoreholePreset::DenseGravelBedrock,
            groundwater_depth_m: 8.0,
            site_boreholes: vec![bh_stiff.clone(), bh_weak],
            ..Default::default()
        };

        let (q_at_weak, lbl_weak) = ssi_idw
            .interpolate_bearing_kpa_at(f_pos[0], f_pos[1])
            .expect("idw weak");
        let (q_at_stiff, lbl_stiff) = ssi_idw
            .interpolate_bearing_kpa_at(bh_stiff.pos_enu_m[0], bh_stiff.pos_enu_m[1])
            .expect("idw stiff");
        assert!((q_at_weak - 55.0).abs() < 1.0 && lbl_weak == "BH-2");
        assert!((q_at_stiff - 320.0).abs() < 1.0 && lbl_stiff == "BH-1");

        let r_unif = run_end_to_end_structural_audit(
            &bim,
            &site,
            true,
            Some(&ssi_uniform),
            &StructuralDesignOverrides::default(),
        );
        let r_idw = run_end_to_end_structural_audit(
            &bim,
            &site,
            true,
            Some(&ssi_idw),
            &StructuralDesignOverrides::default(),
        );
        assert!(r_idw.calc_trace[6].substitution.contains("BH-IDW"));
        assert!(r_idw.calc_trace[6].substitution.contains("BH-2"));
        assert!(
            r_idw.foundation_max_bearing_dcr > r_unif.foundation_max_bearing_dcr,
            "local weak borehole BH-2 must raise Step 7 bearing DCR: idw={:.3} vs unif={:.3}",
            r_idw.foundation_max_bearing_dcr,
            r_unif.foundation_max_bearing_dcr
        );
    }
}
