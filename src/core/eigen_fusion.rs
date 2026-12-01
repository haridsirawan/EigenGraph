//! core/eigen_fusion.rs — Closed-Loop 4-Pillar GeoBIM Orchestrator (`Update 7/10` -> `v0.9.1`).
//!
//! Unifies all four dissertation pillars inside a single deterministic, `wasm32`-safe pipeline:
//! 1. **EigenGraph**: OpenBIM / IFCX 5 Entity-Component baseline with SHA-256 provenance digest
//!    and planetary Earth environmental coupling (`lat/lon`, site elevation, seismic/wind).
//! 2. **EigenGate (Branch 1 — Linear Pre-Analysis Gatekeeper)**: $O(N)$ SVD Kinematic Guard +
//!    Sherman-Morrison $N-1$ & Woodbury $N-2$ redundancy screening, classifying the structure as
//!    `PassLinear`, `EscalateNonlinear`, or `KinematicReject` while quantifying `compute_savings_pct`.
//! 3. **EigenFlow (Branch 2 — Selective Non-Linear Engine)**: Triggered strictly on escalated
//!    bottleneck members (top-$k$ critical paths) to evaluate Woodbury $P_1 \to P_2$ redistribution,
//!    multi-wave $N-1 \to N-k$ UFC 4-023-03 Dynamic Increase Factor cascade, and Pushover ADRS.
//! 4. **EigenThink / Automated Closed-Loop Intervention**: Optionally selects and applies the
//!    highest-efficiency ($\Delta\text{ARI}/\text{ton}$) retrofit candidate atomically on
//!    `BimCommandBus`, re-audits via EigenGate + EigenFlow until convergence, and emits a
//!    non-destructive `eigengraph::fusion` IFCX overlay, LaTeX proof table, and CSV trace.

use serde::{Deserialize, Serialize};

use crate::core::bim::{BimCommandBus, BimProject};
use crate::core::eigenflow::{
    evaluate_eigenflow_studio, EigenFlowCascadeVerdict, EigenFlowConfig, EigenFlowStudioReport,
};
use crate::core::eigengate::{
    apply_eigengate_retrofit_to_bim, EigenGateEngine, EigenGateSensitivityReport,
};
use crate::core::ifcx::IfcxDocument;
use crate::core::interop::Sha256Hasher;
use crate::core::lifecycle_ops::SiteEnvironmentalCoupling;

/// Canonical buildingSMART / EigenGraph IFCX attribute namespace for unified 4-pillar fusion overlays.
pub const NS_EG_FUSION: &str = "eigengraph::fusion";

/// Gatekeeper classification emitted by Stage 2 (EigenGate Linear Pre-Analysis).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FusionGateDecision {
    /// Structure is kinematically stable, `min_ARI >= tau_threshold`, `max_DCR <= dcr_threshold`,
    /// and zero Woodbury `N-2` coupled mechanisms exist; costly non-linear simulation is safely skipped.
    PassLinear,
    /// One or more redundancy, utilization, or `N-2` thresholds failed; selective top-k bottlenecks
    /// are escalated into Branch 2 (`EigenFlow`) for non-linear cascade & pushover evaluation.
    EscalateNonlinear,
    /// Structural stiffness matrix is rank-deficient (`SVD Kinematic Guard` unstable mechanism).
    KinematicReject,
}

impl FusionGateDecision {
    pub fn label(self) -> &'static str {
        match self {
            Self::PassLinear => "PASS_LINEAR (Gatekeeper Cleared)",
            Self::EscalateNonlinear => "ESCALATE_NONLINEAR (EigenFlow Engaged)",
            Self::KinematicReject => "KINEMATIC_REJECT (Unstable Mechanism)",
        }
    }

    pub fn short_code(self) -> &'static str {
        match self {
            Self::PassLinear => "PASS",
            Self::EscalateNonlinear => "ESCALATE",
            Self::KinematicReject => "REJECT",
        }
    }
}

/// Configuration thresholds for the unified 4-pillar Eigen-Fusion orchestrator.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EigenFusionConfig {
    /// Minimum acceptable Edge-Disjoint Alternate Path Redundancy Index ($\tau$, default `0.60`).
    pub ari_threshold_tau: f64,
    /// Maximum allowable linear Demand-to-Capacity Ratio before escalating to EigenFlow (default `0.85`).
    pub dcr_threshold: f64,
    /// Minimum Sherman-Morrison stability margin $m_s$ threshold (default `0.15`).
    pub min_stability_margin_ms: f64,
    /// Maximum number of top bottleneck members flagged for selective non-linear escalation (`1..=5`).
    pub top_k_escalations: usize,
    /// Post-yield stiffness retention factor $\lambda \in [0.0, 0.90]$ used inside EigenFlow.
    pub stiffness_retention_lambda: f64,
    /// If true, automatically execute top $\Delta\text{ARI}/\text{ton}$ retrofits & re-verify until convergence.
    pub auto_retrofit: bool,
    /// Maximum closed-loop auto-retrofit iterations (`1..=4`, default `2`).
    pub max_iterations: usize,
    /// Force Stage 3 (`EigenFlow`) execution even when EigenGate passes linearly (e.g. benchmark comparisons).
    pub force_nonlinear: bool,
    /// Capture non-destructive `UserDelta` `.ifcx` layer metadata when BIM mutations occur.
    pub capture_ifcx_delta: bool,
}

impl Default for EigenFusionConfig {
    fn default() -> Self {
        Self {
            ari_threshold_tau: 0.60,
            dcr_threshold: 0.85,
            min_stability_margin_ms: 0.15,
            top_k_escalations: 2,
            stiffness_retention_lambda: 0.0,
            auto_retrofit: false,
            max_iterations: 2,
            force_nonlinear: false,
            capture_ifcx_delta: true,
        }
    }
}

impl EigenFusionConfig {
    pub fn normalized(&self) -> Self {
        Self {
            ari_threshold_tau: self.ari_threshold_tau.clamp(0.10, 0.95),
            dcr_threshold: self.dcr_threshold.clamp(0.30, 1.50),
            min_stability_margin_ms: self.min_stability_margin_ms.clamp(0.01, 0.80),
            top_k_escalations: self.top_k_escalations.clamp(1, 5),
            stiffness_retention_lambda: self.stiffness_retention_lambda.clamp(0.0, 0.90),
            auto_retrofit: self.auto_retrofit,
            max_iterations: self.max_iterations.clamp(1, 4),
            force_nonlinear: self.force_nonlinear,
            capture_ifcx_delta: self.capture_ifcx_delta,
        }
    }
}

/// Telemetry snapshot captured for each iteration of the Eigen-Fusion loop (`0 = Baseline`, `>=1 = Post-Retrofit`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EigenFusionIterationRecord {
    pub iteration: usize,
    pub action_taken: String,
    pub kinematic_stable: bool,
    pub gate_decision: FusionGateDecision,
    pub total_elements: usize,
    pub escalated_elements: usize,
    pub compute_savings_pct: f64,
    pub min_eigengate_ari: f64,
    pub avg_eigengate_ari: f64,
    pub max_dcr_pct: f64,
    pub critical_members_count: usize,
    pub n2_mechanism_pairs: usize,
    pub eigenflow_invoked: bool,
    pub cascade_verdict: String,
    pub cascade_waves: usize,
    pub cascade_damage_pct: f64,
    pub residual_reserve_rrr: f64,
    pub ufc_dif_omega: f64,
    pub added_mass_kg: f64,
    pub estimated_cost_usd: f64,
}

/// Compact serializable payload emitted under `eigengraph::fusion` in `.ifcx` layers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EigenFusionIfcxOverlay {
    pub schema_version: String,
    pub baseline_sha256_prefix: String,
    pub final_sha256_prefix: String,
    pub initial_gate_decision: String,
    pub final_gate_decision: String,
    pub converged: bool,
    pub iterations_count: usize,
    pub compute_savings_pct: f64,
    pub baseline_min_ari: f64,
    pub final_min_ari: f64,
    pub baseline_max_dcr_pct: f64,
    pub final_max_dcr_pct: f64,
    pub final_cascade_verdict: String,
    pub final_rrr: f64,
    pub total_added_mass_kg: f64,
    pub total_added_cost_usd: f64,
}

/// Complete 4-pillar closed-loop dissertation fusion evaluation report.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EigenFusionReport {
    pub project_name: String,
    pub site_label: String,
    pub site_lat_lon: (f64, f64),
    pub baseline_ifcx_sha256_prefix: String,
    pub final_ifcx_sha256_prefix: String,
    pub config: EigenFusionConfig,
    pub initial_gate_decision: FusionGateDecision,
    pub final_gate_decision: FusionGateDecision,
    pub converged: bool,
    pub total_retrofit_steps: usize,
    pub total_added_mass_kg: f64,
    pub total_added_cost_usd: f64,
    pub compute_savings_pct: f64,
    pub bottleneck_member_ids: Vec<usize>,
    pub iterations: Vec<EigenFusionIterationRecord>,
    pub eigenflow_studio: Option<EigenFlowStudioReport>,
    pub sensitivity_report: Option<EigenGateSensitivityReport>,
    pub summary_verdict: String,
}

impl EigenFusionReport {
    /// Emits a compact `eigengraph::fusion` IFCX overlay summary.
    pub fn to_ifcx_overlay(&self) -> EigenFusionIfcxOverlay {
        let base = self.iterations.first();
        let last = self.iterations.last();
        EigenFusionIfcxOverlay {
            schema_version: "eigenfusion-ifcx-v1".to_string(),
            baseline_sha256_prefix: self.baseline_ifcx_sha256_prefix.clone(),
            final_sha256_prefix: self.final_ifcx_sha256_prefix.clone(),
            initial_gate_decision: self.initial_gate_decision.short_code().to_string(),
            final_gate_decision: self.final_gate_decision.short_code().to_string(),
            converged: self.converged,
            iterations_count: self.iterations.len(),
            compute_savings_pct: self.compute_savings_pct,
            baseline_min_ari: base.map_or(0.0, |r| r.min_eigengate_ari),
            final_min_ari: last.map_or(0.0, |r| r.min_eigengate_ari),
            baseline_max_dcr_pct: base.map_or(0.0, |r| r.max_dcr_pct),
            final_max_dcr_pct: last.map_or(0.0, |r| r.max_dcr_pct),
            final_cascade_verdict: last
                .map_or_else(|| "N/A".to_string(), |r| r.cascade_verdict.clone()),
            final_rrr: last.map_or(1.0, |r| r.residual_reserve_rrr),
            total_added_mass_kg: self.total_added_mass_kg,
            total_added_cost_usd: self.total_added_cost_usd,
        }
    }

    /// Formats iteration telemetry into a publication-ready LaTeX comparison table for dissertation chapters.
    pub fn to_latex_table(&self) -> String {
        let mut lines = vec![
            r"\begin{table}[htbp]".to_string(),
            r"\centering".to_string(),
            format!(
                r"\caption{{Eigen-Fusion Closed-Loop Verification: {} (Baseline SHA-256: \texttt{{{}}})}}",
                self.project_name.replace('_', r"\_"),
                self.baseline_ifcx_sha256_prefix
            ),
            r"\begin{tabular}{rlcccccc}".to_string(),
            r"\hline".to_string(),
            r"Iter & Action & Gate & Min ARI & Max DCR (\%) & $N{-}2$ Pairs & RRR & Savings (\%) \\"
                .to_string(),
            r"\hline".to_string(),
        ];
        for r in &self.iterations {
            lines.push(format!(
                "{} & {} & {} & {:.3} & {:.1} & {} & {:.3} & {:.1} \\\\",
                r.iteration,
                r.action_taken.replace('_', r"\_").replace('&', r"\&"),
                r.gate_decision.short_code(),
                r.min_eigengate_ari,
                r.max_dcr_pct,
                r.n2_mechanism_pairs,
                r.residual_reserve_rrr,
                r.compute_savings_pct,
            ));
        }
        lines.push(r"\hline".to_string());
        lines.push(r"\end{tabular}".to_string());
        lines.push(r"\end{table}".to_string());
        lines.join("\n")
    }

    /// Formats all fusion iterations as an Excel-compatible CSV trace.
    pub fn to_csv(&self) -> String {
        let mut rows = vec![
            "iteration,action,kinematic_stable,gate_decision,total_elements,escalated_elements,compute_savings_pct,min_ari,avg_ari,max_dcr_pct,critical_members,n2_mechanism_pairs,eigenflow_invoked,cascade_verdict,cascade_waves,cascade_damage_pct,rrr,ufc_dif,added_mass_kg,estimated_cost_usd".to_string(),
        ];
        for r in &self.iterations {
            rows.push(format!(
                "{},\"{}\",{},{},{},{},{:.2},{:.4},{:.4},{:.2},{},{},{},\"{}\",{},{:.2},{:.4},{:.3},{:.2},{:.2}",
                r.iteration,
                r.action_taken.replace('"', "'"),
                r.kinematic_stable,
                r.gate_decision.short_code(),
                r.total_elements,
                r.escalated_elements,
                r.compute_savings_pct,
                r.min_eigengate_ari,
                r.avg_eigengate_ari,
                r.max_dcr_pct,
                r.critical_members_count,
                r.n2_mechanism_pairs,
                r.eigenflow_invoked,
                r.cascade_verdict.replace('"', "'"),
                r.cascade_waves,
                r.cascade_damage_pct,
                r.residual_reserve_rrr,
                r.ufc_dif_omega,
                r.added_mass_kg,
                r.estimated_cost_usd,
            ));
        }
        rows.join("\n")
    }
}

fn compute_ifcx_sha256_prefix(
    project: &BimProject,
    site_lat_lon: (f64, f64),
    site_elev_m: f64,
) -> String {
    let doc = IfcxDocument::from_bim_project(
        project,
        Some((site_lat_lon.0, site_lat_lon.1, site_elev_m)),
        0.0,
        None,
        None,
        None,
    );
    let json = doc.to_json_compact();
    let full = Sha256Hasher::digest_hex(json.as_bytes());
    full.chars().take(16).collect()
}

struct StageEvalOutput {
    record: EigenFusionIterationRecord,
    bottleneck_ids: Vec<usize>,
    eigenflow_studio: Option<EigenFlowStudioReport>,
    stage_converged: bool,
}

fn evaluate_fusion_stage(
    project: &BimProject,
    site: &SiteEnvironmentalCoupling,
    cfg: &EigenFusionConfig,
    iteration: usize,
    action_taken: &str,
    added_mass_kg: f64,
    estimated_cost_usd: f64,
) -> Result<StageEvalOutput, String> {
    let model = project.to_structural_model();
    if model.elements.is_empty() {
        return Err("Active BIM project has zero analytical 3D frame elements.".to_string());
    }
    let total_elements = model.elements.len();

    let eval = EigenGateEngine::evaluate_redundancy(&model)?;
    let n2_pairs = EigenGateEngine::evaluate_n2_woodbury_fast(&model)
        .map(|n2| n2.coupled_mechanism_pairs)
        .unwrap_or(0);

    let max_dcr = eval
        .member_results
        .iter()
        .map(|m| m.utilization_initial)
        .fold(0.0_f64, f64::max);

    let mut ranked: Vec<(usize, f64, f64)> = eval
        .member_results
        .iter()
        .map(|m| (m.member_id, m.eigengate, m.utilization_initial))
        .collect();
    ranked.sort_by(|a, b| a.1.total_cmp(&b.1).then_with(|| b.2.total_cmp(&a.2)));

    let mut bottleneck_ids: Vec<usize> = ranked
        .iter()
        .filter(|(_, ari, dcr)| *ari < cfg.ari_threshold_tau || *dcr > cfg.dcr_threshold)
        .take(cfg.top_k_escalations)
        .map(|(id, _, _)| *id)
        .collect();

    if bottleneck_ids.is_empty() && (cfg.force_nonlinear || !eval.kinematic_guard.is_stable) {
        if let Some((worst_id, _, _)) = ranked.first() {
            bottleneck_ids.push(*worst_id);
        }
    }

    let gate_decision = if !eval.kinematic_guard.is_stable {
        FusionGateDecision::KinematicReject
    } else if eval.min_system_eigengate < cfg.ari_threshold_tau
        || max_dcr > cfg.dcr_threshold
        || n2_pairs > 0
        || eval.critical_members_count > 0
    {
        FusionGateDecision::EscalateNonlinear
    } else {
        FusionGateDecision::PassLinear
    };

    let should_run_eigenflow = gate_decision != FusionGateDecision::PassLinear || cfg.force_nonlinear;
    let (eigenflow_studio, escalated_elements, cascade_verdict, cascade_waves, cascade_damage_pct, rrr, ufc_dif) =
        if should_run_eigenflow {
            let ef_cfg = EigenFlowConfig {
                disrupted_element_id: bottleneck_ids.first().copied(),
                stiffness_retention_lambda: cfg.stiffness_retention_lambda,
                ..EigenFlowConfig::default()
            };
            let studio = evaluate_eigenflow_studio(project, Some(site), &ef_cfg);
            let cas = &studio.cascade;
            let verdict_str = cas.verdict.label().to_string();
            let waves = cas.waves.len();
            let dmg_pct = cas.damage_ratio_pct;
            let rrr_val = cas.final_residual_reserve_rrr;
            let dif_val = cas.ufc_dynamic_increase_factor;
            let esc = bottleneck_ids.len().max(1).min(total_elements);
            (Some(studio), esc, verdict_str, waves, dmg_pct, rrr_val, dif_val)
        } else {
            (
                None,
                0,
                "Skipped (Linear Gate Passed)".to_string(),
                0,
                0.0,
                1.0,
                1.0,
            )
        };

    let compute_savings_pct = if !should_run_eigenflow {
        100.0
    } else {
        ((1.0 - (escalated_elements as f64 / total_elements.max(1) as f64)) * 100.0)
            .clamp(0.0, 99.5)
    };

    let cascade_safe = eigenflow_studio
        .as_ref()
        .is_none_or(|st| st.cascade.verdict == EigenFlowCascadeVerdict::Arrested);
    let rrr_safe = rrr >= cfg.min_stability_margin_ms;
    let stage_converged = eval.kinematic_guard.is_stable
        && eval.min_system_eigengate >= cfg.ari_threshold_tau
        && max_dcr <= cfg.dcr_threshold
        && n2_pairs == 0
        && cascade_safe
        && rrr_safe;

    let record = EigenFusionIterationRecord {
        iteration,
        action_taken: action_taken.to_string(),
        kinematic_stable: eval.kinematic_guard.is_stable,
        gate_decision,
        total_elements,
        escalated_elements,
        compute_savings_pct,
        min_eigengate_ari: eval.min_system_eigengate,
        avg_eigengate_ari: eval.average_eigengate,
        max_dcr_pct: max_dcr * 100.0,
        critical_members_count: eval.critical_members_count,
        n2_mechanism_pairs: n2_pairs,
        eigenflow_invoked: should_run_eigenflow,
        cascade_verdict,
        cascade_waves,
        cascade_damage_pct,
        residual_reserve_rrr: rrr,
        ufc_dif_omega: ufc_dif,
        added_mass_kg,
        estimated_cost_usd,
    };

    Ok(StageEvalOutput {
        record,
        bottleneck_ids,
        eigenflow_studio,
        stage_converged,
    })
}

/// Runs the complete closed-loop 4-pillar pipeline:
/// **EigenGraph (IFCX + Site) -> EigenGate Pre-Analysis -> Selective EigenFlow Non-Linear -> Closed-Loop Retrofit & Re-Verification**.
pub fn run_eigen_fusion_pipeline(
    bim_bus: &mut BimCommandBus,
    site: &SiteEnvironmentalCoupling,
    site_lat_lon: (f64, f64),
    config: &EigenFusionConfig,
) -> Result<EigenFusionReport, String> {
    if bim_bus.project.is_empty() {
        return Err(
            "Active BIM project is empty; create a building or promote a city parcel before running Eigen-Fusion."
                .to_string(),
        );
    }

    let cfg = config.normalized();
    let pre_fusion_snapshot = bim_bus.project.clone();
    let baseline_sha =
        compute_ifcx_sha256_prefix(&bim_bus.project, site_lat_lon, site.elevation_m as f64);

    // Stage 1 + 2 + 3: Baseline Audit
    let base_eval = evaluate_fusion_stage(
        &bim_bus.project,
        site,
        &cfg,
        0,
        "Baseline EigenGate Screening",
        0.0,
        0.0,
    )?;

    let initial_gate_decision = base_eval.record.gate_decision;
    let mut final_gate_decision = base_eval.record.gate_decision;
    let mut converged = base_eval.stage_converged;
    let mut bottleneck_member_ids = base_eval.bottleneck_ids.clone();
    let mut latest_eigenflow = base_eval.eigenflow_studio;
    let mut latest_savings_pct = base_eval.record.compute_savings_pct;
    let mut iterations = vec![base_eval.record];

    let mut total_retrofit_steps = 0usize;
    let mut total_added_mass_kg = 0.0_f64;
    let mut total_added_cost_usd = 0.0_f64;
    let mut last_sensitivity: Option<EigenGateSensitivityReport> = None;

    // Stage 4: Optional closed-loop auto-retrofit when Gatekeeper or Cascade did not converge
    if cfg.auto_retrofit && !converged {
        for iter_idx in 1..=cfg.max_iterations {
            let model = bim_bus.project.to_structural_model();
            let sens = match EigenGateEngine::evaluate_sensitivity_and_retrofit_advisor(&model) {
                Ok(rep) => rep,
                Err(_) => break,
            };
            let candidates = sens.candidates.clone();
            last_sensitivity = Some(sens);

            if candidates.is_empty() {
                break;
            }

            let mut applied_step = None;
            for cand in &candidates {
                let iter_snap = bim_bus.project.clone();
                let retrofit_msg = apply_eigengate_retrofit_to_bim(
                    &mut bim_bus.project,
                    cand.member_id,
                    cand.strategy,
                );
                match evaluate_fusion_stage(
                    &bim_bus.project,
                    site,
                    &cfg,
                    iter_idx,
                    &format!("{} [{}]", cand.strategy.label(), retrofit_msg),
                    cand.added_mass_kg.max(0.0),
                    cand.estimated_cost_usd.max(0.0),
                ) {
                    Ok(re_eval) => {
                        applied_step = Some((cand.clone(), re_eval));
                        break;
                    }
                    Err(_) => {
                        bim_bus.project = iter_snap;
                    }
                }
            }

            let Some((cand, re_eval)) = applied_step else {
                break;
            };
            total_retrofit_steps += 1;
            total_added_mass_kg += cand.added_mass_kg.max(0.0);
            total_added_cost_usd += cand.estimated_cost_usd.max(0.0);

            final_gate_decision = re_eval.record.gate_decision;
            converged = re_eval.stage_converged;
            latest_savings_pct = re_eval.record.compute_savings_pct;
            if !re_eval.bottleneck_ids.is_empty() {
                bottleneck_member_ids = re_eval.bottleneck_ids;
            }
            if re_eval.eigenflow_studio.is_some() {
                latest_eigenflow = re_eval.eigenflow_studio;
            }
            iterations.push(re_eval.record);

            if converged {
                break;
            }
        }
    }

    if last_sensitivity.is_none() {
        let model = bim_bus.project.to_structural_model();
        if model.elements.len() >= 2 && model.nodes.len() >= 3 {
            last_sensitivity =
                EigenGateEngine::evaluate_sensitivity_and_retrofit_advisor(&model).ok();
        }
    }

    let final_sha = if total_retrofit_steps > 0 {
        compute_ifcx_sha256_prefix(&bim_bus.project, site_lat_lon, site.elevation_m as f64)
    } else {
        baseline_sha.clone()
    };

    let base_rec = &iterations[0];
    let last_rec = iterations.last().unwrap();
    let summary_verdict = format!(
        "Eigen-Fusion ({} -> {}, {}): Min ARI {:.3} -> {:.3}, Max DCR {:.1}% -> {:.1}%, RRR={:.3}, Cascade={}, Savings={:.1}%{}",
        initial_gate_decision.short_code(),
        final_gate_decision.short_code(),
        if converged { "CONVERGED" } else { "REVIEW" },
        base_rec.min_eigengate_ari,
        last_rec.min_eigengate_ari,
        base_rec.max_dcr_pct,
        last_rec.max_dcr_pct,
        last_rec.residual_reserve_rrr,
        last_rec.cascade_verdict,
        latest_savings_pct,
        if total_retrofit_steps > 0 {
            format!(
                " (+{total_retrofit_steps} retrofit step(s), +{total_added_mass_kg:.0} kg, ${total_added_cost_usd:.0})"
            )
        } else {
            String::new()
        }
    );

    // Record one atomic Undo snapshot whenever auto-retrofit modified the live BIM
    if total_retrofit_steps > 0 {
        bim_bus.revision = bim_bus.revision.wrapping_add(1);
        bim_bus.undo_stack.push(pre_fusion_snapshot);
        bim_bus.redo_stack.clear();
        bim_bus.log.push(summary_verdict.clone());
        crate::core::InternalVault::sync_live_bim_state(&bim_bus.project, &summary_verdict);
    }

    Ok(EigenFusionReport {
        project_name: bim_bus.project.project_name.clone(),
        site_label: site.site_label.clone(),
        site_lat_lon,
        baseline_ifcx_sha256_prefix: baseline_sha,
        final_ifcx_sha256_prefix: final_sha,
        config: cfg,
        initial_gate_decision,
        final_gate_decision,
        converged,
        total_retrofit_steps,
        total_added_mass_kg,
        total_added_cost_usd,
        compute_savings_pct: latest_savings_pct,
        bottleneck_member_ids,
        iterations,
        eigenflow_studio: latest_eigenflow,
        sensitivity_report: last_sensitivity,
        summary_verdict,
    })
}
