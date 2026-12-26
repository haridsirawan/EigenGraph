//! core/vv_suite — Open Verification & Validation (V&V) Trust Lab (v0.9.9 Pillar 3).
//!
//! Runs deterministic, reproducible verification checks against textbook closed-form equations,
//! SNI 1726 / SNI 2847 / ACI 318 code clauses, CSR sparse-vs-dense parity, modal ordering,
//! EigenGate determinism, and embedded OpenSeesPy golden reference fixtures (`verification/opensees_ref/`).

pub mod sheet_s099_cert;

use serde::{Deserialize, Serialize};

use crate::core::bim::BimProject;
use crate::core::eigengate::EigenGateEngine;
use crate::core::interop::Sha256Hasher;
use crate::core::modal::{ModalEngine, SiteClass, Sni1726Spectrum};
use crate::core::model::{
    BoundaryFixity, CrossSection, Element3D, ElementType, Material, NodalLoad, Node3D,
    StructuralModel,
};
use crate::core::slab_audit::{evaluate_slab_audit, SlabAuditConfig};
use crate::core::solver::FemSolver;
use crate::core::sparse_fem::{assemble_sparse_system, solve_sparse_pcg, SparsePcgConfig};
use crate::core::story_drift::{
    evaluate_story_drift_and_irregularity, DriftRiskCategory, StoryDriftConfig,
};

pub use sheet_s099_cert::build_vv_certificate_sheet_s099;

/// Embedded OpenSeesPy golden verification fixture (`verification/opensees_ref/golden_cases.json`).
pub const OPENSEES_GOLDEN_JSON: &str =
    include_str!("../../../verification/opensees_ref/golden_cases.json");

/// Engineering discipline grouping for V&V benchmark cases.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VvCategory {
    Analytical,
    SparseFem,
    ModalDynamics,
    CodeCompliance,
    EigenGateRedundancy,
    OpenSeesReference,
}

impl VvCategory {
    pub fn label(self) -> &'static str {
        match self {
            Self::Analytical => "Analytical",
            Self::SparseFem => "Sparse FEM",
            Self::ModalDynamics => "Modal / Seismic",
            Self::CodeCompliance => "SNI / ACI Code",
            Self::EigenGateRedundancy => "EigenGate",
            Self::OpenSeesReference => "OpenSeesPy Ref",
        }
    }
}

/// Individual verification test case outcome with explicit tolerance bound.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VvCaseResult {
    pub id: String,
    pub category: VvCategory,
    pub title: String,
    pub reference_source: String,
    pub expected_summary: String,
    pub measured_summary: String,
    pub rel_error: f64,
    pub tolerance: f64,
    pub passed: bool,
}

/// Cryptographically sealed manifest summarizing a full Open V&V Trust Lab run.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VvSuiteManifest {
    pub platform_version: String,
    pub total_cases: usize,
    pub passed_cases: usize,
    pub failed_cases: usize,
    pub max_rel_error: f64,
    pub sha256_seal: String,
    pub cases: Vec<VvCaseResult>,
}

/// Executes all 12 canonical live V&V checks against the supplied `BimProject` (using deterministic
/// built-in analytical fixtures for closed-form & OpenSeesPy checks) and returns a SHA-256 signed manifest.
pub fn run_open_vv_suite(project: &BimProject) -> VvSuiteManifest {
    let mut cases = Vec::with_capacity(12);

    // VV-01: Closed-form uniaxial bar elongation delta = PL / (EA)
    let mat = Material::steel_a36();
    let sec = CrossSection::wf_300x150();
    let mut bar = StructuralModel::new("vv_axial_bar");
    bar.nodes.push(Node3D {
        id: 1,
        x: 0.0,
        y: 0.0,
        z: 0.0,
        fixity: BoundaryFixity::fixed(),
        spring_stiffness: [0.0; 6],
    });
    bar.nodes.push(Node3D {
        id: 2,
        x: 5.0,
        y: 0.0,
        z: 0.0,
        fixity: BoundaryFixity {
            ux: false,
            uy: true,
            uz: true,
            rx: true,
            ry: true,
            rz: true,
        },
        spring_stiffness: [0.0; 6],
    });
    bar.elements.push(Element3D {
        id: 1,
        name: "B1".to_string(),
        start_node: 1,
        end_node: 2,
        element_type: ElementType::Truss3D,
        material: mat.clone(),
        section: sec.clone(),
        end_releases: crate::core::model::FrameEndRelease::FixedFixed,
    });
    bar.loads.push(NodalLoad {
        node_id: 2,
        fx: 120_000.0,
        fy: 0.0,
        fz: 0.0,
        mx: 0.0,
        my: 0.0,
        mz: 0.0,
    });
    let expected_ux = (120_000.0 * 5.0) / (mat.elastic_modulus * sec.area);
    let measured_ux = FemSolver::solve(&bar)
        .map(|r| r.nodal_displacements[1][0])
        .unwrap_or(0.0);
    let err01 = (measured_ux - expected_ux).abs() / expected_ux.max(1e-12);
    cases.push(VvCaseResult {
        id: "VV-01".to_string(),
        category: VvCategory::Analytical,
        title: "Uniaxial Bar Elongation (PL/EA)".to_string(),
        reference_source: "Closed-form Mechanics".to_string(),
        expected_summary: format!("{:.6} mm", expected_ux * 1000.0),
        measured_summary: format!("{:.6} mm", measured_ux * 1000.0),
        rel_error: err01,
        tolerance: 1e-8,
        passed: err01 < 1e-8,
    });

    // VV-02: 3D Euler-Bernoulli cantilever tip deflection
    let mut cant = StructuralModel::new("vv_cantilever");
    cant.nodes.push(Node3D {
        id: 1,
        x: 0.0,
        y: 0.0,
        z: 0.0,
        fixity: BoundaryFixity::fixed(),
        spring_stiffness: [0.0; 6],
    });
    cant.nodes.push(Node3D {
        id: 2,
        x: 4.0,
        y: 0.0,
        z: 0.0,
        fixity: BoundaryFixity::free(),
        spring_stiffness: [0.0; 6],
    });
    cant.elements.push(Element3D {
        id: 1,
        name: "C1".to_string(),
        start_node: 1,
        end_node: 2,
        element_type: ElementType::Frame3D,
        material: mat.clone(),
        section: sec.clone(),
        end_releases: crate::core::model::FrameEndRelease::FixedFixed,
    });
    cant.loads.push(NodalLoad {
        node_id: 2,
        fx: 0.0,
        fy: 0.0,
        fz: -25_000.0,
        mx: 0.0,
        my: 0.0,
        mz: 0.0,
    });
    let expected_uz = -25_000.0 * 4.0_f64.powi(3) / (3.0 * mat.elastic_modulus * sec.iy);
    let cant_dense = FemSolver::solve(&cant).ok();
    let measured_uz = cant_dense.as_ref().map(|r| r.nodal_displacements[1][2]).unwrap_or(0.0);
    let err02 = (measured_uz - expected_uz).abs() / expected_uz.abs().max(1e-12);
    cases.push(VvCaseResult {
        id: "VV-02".to_string(),
        category: VvCategory::Analytical,
        title: "3D Cantilever Tip Deflection (PL^3/3EI)".to_string(),
        reference_source: "Euler-Bernoulli Beam Theory".to_string(),
        expected_summary: format!("{:.4} m", expected_uz),
        measured_summary: format!("{:.4} m", measured_uz),
        rel_error: err02,
        tolerance: 0.005,
        passed: err02 < 0.005,
    });

    // VV-03: Sparse CSR Block-Jacobi PCG vs Dense Cholesky parity
    let mut err03 = 1.0_f64;
    if let (Some(dense), Ok(sp)) = (cant_dense.as_ref(), assemble_sparse_system(&cant)) {
        if let Ok(pcg) = solve_sparse_pcg(
            &sp,
            &SparsePcgConfig {
                tol: 1e-12,
                max_iter: 500,
                use_block_jacobi: true,
            },
        ) {
            let uf = sp.scatter_displacements(&pcg.solution);
            let mut max_d = 0.0_f64;
            let mut max_r = 1e-12_f64;
            for d in 0..6 {
                let rv = dense.nodal_displacements[1][d];
                max_d = max_d.max((uf[6 + d] - rv).abs());
                max_r = max_r.max(rv.abs());
            }
            err03 = max_d / max_r;
        }
    }
    cases.push(VvCaseResult {
        id: "VV-03".to_string(),
        category: VvCategory::SparseFem,
        title: "CSR Block-Jacobi PCG vs Dense Cholesky".to_string(),
        reference_source: "EigenGraph Dense Reference".to_string(),
        expected_summary: "rel_err < 1.0e-9".to_string(),
        measured_summary: format!("rel_err = {err03:.2e}"),
        rel_error: err03,
        tolerance: 1e-9,
        passed: err03 < 1e-9,
    });

    // VV-04: Active BIM building sparse memory compression & residual
    let bim_model = project.to_structural_model();
    let (comp, res04, pass04) = match assemble_sparse_system(&bim_model)
        .and_then(|s| Ok((s.stats.compression_ratio, solve_sparse_pcg(&s, &SparsePcgConfig::default())?)))
    {
        Ok((c, p)) => (c, p.relative_residual, p.converged && c > 1.0 && p.relative_residual < 1e-8),
        Err(_) => (0.0, 1.0, false),
    };
    cases.push(VvCaseResult {
        id: "VV-04".to_string(),
        category: VvCategory::SparseFem,
        title: "BIM Frame CSR Compression & PCG Residual".to_string(),
        reference_source: "Sparse Linear Equilibrium".to_string(),
        expected_summary: ">1.0x CSR, res < 1e-8".to_string(),
        measured_summary: format!("{comp:.1}x CSR, res={res04:.2e}"),
        rel_error: res04,
        tolerance: 1e-8,
        passed: pass04,
    });

    // VV-05: SNI 1726 response spectrum plateau & 1/T decay exactness
    let spec = Sni1726Spectrum::new(SiteClass::SD, 0.8, 0.4, 8.0, 1.0);
    let sa_plateau = spec.spectral_acceleration(0.5 * (spec.t0 + spec.ts));
    let sa_decay = spec.spectral_acceleration(spec.ts * 2.0);
    let err05 = (sa_plateau - spec.sds)
        .abs()
        .max((sa_decay - (spec.sd1 / (spec.ts * 2.0))).abs());
    cases.push(VvCaseResult {
        id: "VV-05".to_string(),
        category: VvCategory::ModalDynamics,
        title: "SNI 1726 Design Spectrum Sa(T) Branches".to_string(),
        reference_source: "SNI 1726:2019 §6.4".to_string(),
        expected_summary: format!("Sds={:.3}g plateau", spec.sds),
        measured_summary: format!("Sa={sa_plateau:.3}g, err={err05:.1e}"),
        rel_error: err05,
        tolerance: 1e-10,
        passed: err05 < 1e-10,
    });

    // VV-06: Modal natural period ordering & finite frequencies
    let (m_ok, m_summary) = match ModalEngine::analyze(&bim_model, 3, spec) {
        Ok(rep) => {
            let ordered = rep.modes.len() >= 2
                && rep
                    .modes
                    .windows(2)
                    .all(|w| w[0].period_s.is_finite() && w[0].period_s >= w[1].period_s - 1e-6);
            let t1 = rep.modes.first().map(|m| m.period_s).unwrap_or(0.0);
            (ordered && t1 > 0.0, format!("T1={t1:.3}s ({} modes)", rep.modes.len()))
        }
        Err(e) => (false, e),
    };
    cases.push(VvCaseResult {
        id: "VV-06".to_string(),
        category: VvCategory::ModalDynamics,
        title: "Modal Eigenmode Ordering (T1 >= T2 >= T3)".to_string(),
        reference_source: "Structural Dynamics".to_string(),
        expected_summary: "Monotonic T1 >= T2 >= T3 > 0".to_string(),
        measured_summary: m_summary,
        rel_error: if m_ok { 0.0 } else { 1.0 },
        tolerance: 1e-6,
        passed: m_ok,
    });

    // VV-07: SNI 1726 Table 4 Ie & Table 20 drift limits
    let drift_ok = (DriftRiskCategory::CatI_II.importance_factor_ie() - 1.0).abs() < 1e-12
        && (DriftRiskCategory::CatIV.importance_factor_ie() - 1.5).abs() < 1e-12
        && (DriftRiskCategory::CatI_II.allowable_drift_ratio() - 0.020).abs() < 1e-12
        && (DriftRiskCategory::CatIV.allowable_drift_ratio() - 0.010).abs() < 1e-12
        && evaluate_story_drift_and_irregularity(&bim_model, Some(project), StoryDriftConfig::default()).is_ok();
    cases.push(VvCaseResult {
        id: "VV-07".to_string(),
        category: VvCategory::CodeCompliance,
        title: "SNI 1726 Table 4 (Ie) & Table 20 Limits".to_string(),
        reference_source: "SNI 1726:2019".to_string(),
        expected_summary: "Ie=1.0/1.5, Δa=0.020/0.010".to_string(),
        measured_summary: if drift_ok { "Exact match".to_string() } else { "Mismatch".to_string() },
        rel_error: if drift_ok { 0.0 } else { 1.0 },
        tolerance: 1e-12,
        passed: drift_ok,
    });

    // VV-08: SNI 2847 factored 1.2*DL + 1.6*LL slab & footing punching proportionality
    let base_cfg = SlabAuditConfig::default();
    let mut hi_cfg = base_cfg.clone();
    hi_cfg.service_ll_kpa = 5.0;
    let r1 = evaluate_slab_audit(project, base_cfg.clone());
    let r2 = evaluate_slab_audit(project, hi_cfg);
    let qu_ratio = (1.2 * base_cfg.service_dl_kpa + 1.6 * 5.0)
        / (1.2 * base_cfg.service_dl_kpa + 1.6 * base_cfg.service_ll_kpa);
    let mut err08 = 0.0_f64;
    for (a, b) in r1.punching_zones.iter().zip(r2.punching_zones.iter()) {
        err08 = err08.max((b.vu_kn / a.vu_kn.max(1e-9) - qu_ratio).abs());
    }
    cases.push(VvCaseResult {
        id: "VV-08".to_string(),
        category: VvCategory::CodeCompliance,
        title: "SNI 2847 Punching Vu Factored Load Coupling".to_string(),
        reference_source: "SNI 2847:2019 §22.6.5.2".to_string(),
        expected_summary: format!("ratio = {qu_ratio:.4}"),
        measured_summary: format!("max_err = {err08:.2e}"),
        rel_error: err08,
        tolerance: 1e-6,
        passed: !r1.punching_zones.is_empty() && err08 < 1e-6,
    });

    // VV-09: EigenGate determinism & [0, 1] ARI bounds
    let eg_err = match (
        EigenGateEngine::evaluate_redundancy_fast(&bim_model),
        EigenGateEngine::evaluate_redundancy_fast(&bim_model),
    ) {
        (Ok(a), Ok(b)) => {
            let valid = !a.member_results.is_empty()
                && a.member_results
                    .iter()
                    .all(|m| m.eigengate.is_finite() && (0.0..=1.0).contains(&m.eigengate));
            if valid {
                (a.min_system_eigengate - b.min_system_eigengate).abs()
            } else {
                1.0
            }
        }
        _ => 1.0,
    };
    cases.push(VvCaseResult {
        id: "VV-09".to_string(),
        category: VvCategory::EigenGateRedundancy,
        title: "EigenGate ARI Determinism & [0,1] Bounds".to_string(),
        reference_source: "Irawan (2026) ARI Axioms".to_string(),
        expected_summary: "delta = 0.0, ARI in [0,1]".to_string(),
        measured_summary: format!("delta = {eg_err:.2e}"),
        rel_error: eg_err,
        tolerance: 1e-12,
        passed: eg_err < 1e-12,
    });

    // VV-10: OpenSeesPy golden reference JSON cross-check
    let (os_err, os_ok, os_msg) = match serde_json::from_str::<serde_json::Value>(OPENSEES_GOLDEN_JSON) {
        Ok(val) => {
            let exp_ax = val["cases"][0]["expected_disp_m"].as_f64().unwrap_or(0.0);
            let exp_cant = val["cases"][1]["expected_disp_m"].as_f64().unwrap_or(0.0);
            let e_ax = (measured_ux - exp_ax).abs() / exp_ax.abs().max(1e-9);
            let e_ca = (measured_uz - exp_cant).abs() / exp_cant.abs().max(1e-9);
            let mx = e_ax.max(e_ca);
            (mx, mx < 0.02, format!("max_diff = {:.3}%", mx * 100.0))
        }
        Err(e) => (1.0, false, format!("JSON error: {e}")),
    };
    cases.push(VvCaseResult {
        id: "VV-10".to_string(),
        category: VvCategory::OpenSeesReference,
        title: "OpenSeesPy Golden Fixture Parity".to_string(),
        reference_source: "verification/opensees_ref/golden_cases.json".to_string(),
        expected_summary: "diff < 2.0%".to_string(),
        measured_summary: os_msg,
        rel_error: os_err,
        tolerance: 0.02,
        passed: os_ok,
    });

    // VV-11: Static-condensed pinned-end beam vs fixed-fixed beam (4.0x midspan deflection)
    let build_midspan_beam = |pinned: bool| -> StructuralModel {
        let mut m = StructuralModel::new("vv_beam_release");
        m.nodes.push(Node3D { id: 1, x: 0.0, y: 0.0, z: 0.0, fixity: BoundaryFixity::fixed(), spring_stiffness: [0.0; 6] });
        m.nodes.push(Node3D { id: 2, x: 3.0, y: 0.0, z: 0.0, fixity: BoundaryFixity::free(), spring_stiffness: [0.0; 6] });
        m.nodes.push(Node3D { id: 3, x: 6.0, y: 0.0, z: 0.0, fixity: BoundaryFixity::fixed(), spring_stiffness: [0.0; 6] });
        let (r1, r2) = if pinned {
            (
                crate::core::model::FrameEndRelease::PinnedStart,
                crate::core::model::FrameEndRelease::PinnedEnd,
            )
        } else {
            (
                crate::core::model::FrameEndRelease::FixedFixed,
                crate::core::model::FrameEndRelease::FixedFixed,
            )
        };
        m.elements.push(Element3D {
            id: 1, name: "BL".to_string(), start_node: 1, end_node: 2,
            element_type: ElementType::Frame3D, material: mat.clone(), section: sec.clone(),
            end_releases: r1,
        });
        m.elements.push(Element3D {
            id: 2, name: "BR".to_string(), start_node: 2, end_node: 3,
            element_type: ElementType::Frame3D, material: mat.clone(), section: sec.clone(),
            end_releases: r2,
        });
        m.loads.push(NodalLoad { node_id: 2, fx: 0.0, fy: 0.0, fz: -40_000.0, mx: 0.0, my: 0.0, mz: 0.0 });
        m
    };
    let uz_pin = FemSolver::solve(&build_midspan_beam(true))
        .map(|r| r.nodal_displacements[1][2])
        .unwrap_or(0.0);
    let uz_fix = FemSolver::solve(&build_midspan_beam(false))
        .map(|r| r.nodal_displacements[1][2])
        .unwrap_or(0.0);
    let pin_ratio = if uz_fix.abs() > 1e-12 { uz_pin / uz_fix } else { 0.0 };
    let (exp_pin, exp_ratio) = serde_json::from_str::<serde_json::Value>(OPENSEES_GOLDEN_JSON)
        .ok()
        .map(|v| {
            let c = &v["cases"][3];
            (
                c["expected_disp_m"].as_f64().unwrap_or(-0.1771654),
                c["expected_pin_to_fix_ratio"].as_f64().unwrap_or(4.0),
            )
        })
        .unwrap_or((-0.1771654, 4.0));
    let e_pin = (uz_pin - exp_pin).abs() / exp_pin.abs().max(1e-9);
    let e_rat = (pin_ratio - exp_ratio).abs() / exp_ratio.max(1e-9);
    let err11 = e_pin.max(e_rat);
    cases.push(VvCaseResult {
        id: "VV-11".to_string(),
        category: VvCategory::OpenSeesReference,
        title: "Pinned-End Release 6m Beam (4.0x Fixity Ratio)".to_string(),
        reference_source: "OPENSEES-PINNED-BEAM-6M".to_string(),
        expected_summary: format!("{exp_pin:.4} m, 4.00x"),
        measured_summary: format!("{uz_pin:.4} m, {pin_ratio:.3}x"),
        rel_error: err11,
        tolerance: 0.005,
        passed: err11 < 0.005,
    });

    // VV-12: Vertical Y-up 4m cantilever column Wilson-Ritz modal T1 vs analytical / OpenSeesPy
    let mut col_model = StructuralModel::new("vv_modal_col_4m");
    col_model.nodes.push(Node3D { id: 1, x: 0.0, y: 0.0, z: 0.0, fixity: BoundaryFixity::fixed(), spring_stiffness: [0.0; 6] });
    col_model.nodes.push(Node3D { id: 2, x: 0.0, y: 4.0, z: 0.0, fixity: BoundaryFixity::free(), spring_stiffness: [0.0; 6] });
    col_model.elements.push(Element3D {
        id: 1, name: "MC1".to_string(), start_node: 1, end_node: 2,
        element_type: ElementType::Frame3D, material: mat.clone(), section: sec.clone(),
        end_releases: crate::core::model::FrameEndRelease::FixedFixed,
    });
    col_model.loads.push(NodalLoad { node_id: 2, fx: 0.0, fy: -98_100.0, fz: 0.0, mx: 0.0, my: 0.0, mz: 0.0 });
    let exp_t1 = serde_json::from_str::<serde_json::Value>(OPENSEES_GOLDEN_JSON)
        .ok()
        .and_then(|v| v["cases"][4]["expected_t1_s"].as_f64())
        .unwrap_or(2.8897);
    let (err12, ok12, msg12) = match FemSolver::solve(&col_model)
        .ok()
        .and_then(|fea| ModalEngine::solve_fast_modes_from_fem(&col_model, &fea, 3))
    {
        Some(fm) => {
            let e_t1 = (fm.fundamental_period_s - exp_t1).abs() / exp_t1.max(1e-9);
            let mpf_ok = fm.governing_mass_pct > 90.0;
            (
                e_t1,
                e_t1 < 0.02 && mpf_ok,
                format!("T1={:.4}s, MPF={:.1}%", fm.fundamental_period_s, fm.governing_mass_pct),
            )
        }
        None => (1.0, false, "Modal solve unavailable".to_string()),
    };
    cases.push(VvCaseResult {
        id: "VV-12".to_string(),
        category: VvCategory::OpenSeesReference,
        title: "Wilson-Ritz Modal T1 (4m Cantilever Column)".to_string(),
        reference_source: "OPENSEES-MODAL-COL-4M".to_string(),
        expected_summary: format!("T1={exp_t1:.4}s, MPF>90%"),
        measured_summary: msg12,
        rel_error: err12,
        tolerance: 0.02,
        passed: ok12,
    });

    let total_cases = cases.len();
    let passed_cases = cases.iter().filter(|c| c.passed).count();
    let failed_cases = total_cases - passed_cases;
    let max_rel_error = cases
        .iter()
        .map(|c| c.rel_error)
        .fold(0.0_f64, f64::max);

    let mut hash_buf = String::new();
    for c in &cases {
        hash_buf.push_str(&format!("{}:{}:{:.12e}|", c.id, c.passed, c.rel_error));
    }
    let sha256_seal = Sha256Hasher::digest_hex(hash_buf.as_bytes());

    VvSuiteManifest {
        platform_version: env!("CARGO_PKG_VERSION").to_string(),
        total_cases,
        passed_cases,
        failed_cases,
        max_rel_error,
        sha256_seal,
        cases,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_vv_suite_passes_all_canonical_and_opensees_checks() {
        let project = BimProject::sample_bimcraft_building();
        let m = run_open_vv_suite(&project);
        assert_eq!(m.total_cases, 12);
        for c in &m.cases {
            assert!(
                c.passed,
                "V&V case {} ({}) FAILED: expected={}, measured={}, err={:.3e}, tol={:.3e}",
                c.id, c.title, c.expected_summary, c.measured_summary, c.rel_error, c.tolerance
            );
        }
        assert_eq!(m.passed_cases, 12);
        assert_eq!(m.failed_cases, 0);
        assert_eq!(m.sha256_seal.len(), 64);

        let s099 = build_vv_certificate_sheet_s099("EigenGraph Sample", &m, "Rev A");
        assert_eq!(s099.sheet_code, "S-099");
        assert!(!s099.svg_content.contains("<image"));
        assert!(s099.svg_content.contains("12/12 PASS"));
        assert!(s099.svg_content.contains("OpenSeesPy"));
        assert!(s099.svg_content.contains("VV-11") && s099.svg_content.contains("VV-12"));
    }
}
