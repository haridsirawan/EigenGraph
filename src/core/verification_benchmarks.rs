//! Canonical hand-calculation & code-compliance verification benchmark suite.
//!
//! Compiled strictly under `#[cfg(test)]` (zero production WebAssembly overhead).
//! Benchmarks verify analytical equations and physical invariants against:
//! - SNI 1726:2019 / ASCE 7-22 (story drift amplification, `Ie`, `theta_max`, torsional `Ax`)
//! - SNI 2847:2019 / ACI 318-19 (two-way punching `b0`, `phi * Vc`, `L/240` vs `L/360`, crack width)
//! - EigenGate Linear Pre-Analysis (`ARI` bounds, determinism, finite outputs)
//! - Pure-Vector Sheet `S-122` SVG determinism & zero-raster guarantee

use crate::core::bim::BimProject;
use crate::core::eigengate::EigenGateEngine;
use crate::core::slab_audit::{evaluate_slab_audit, SlabAuditConfig};
use crate::core::story_drift::{
    evaluate_story_drift_and_irregularity, DriftRiskCategory, StoryDriftConfig,
};
use crate::core::vector_dossier::build_drift_and_slab_audit_dossier_svg;

#[test]
fn benchmark_sni1726_story_drift_scaling_and_code_limits() {
    let project = BimProject::sample_bimcraft_building();
    let model = project.to_structural_model();

    // Exact Table 4 (Ie) and Table 20 (allowable drift ratio) code constants
    assert!((DriftRiskCategory::CatI_II.importance_factor_ie() - 1.00).abs() < 1e-12);
    assert!((DriftRiskCategory::CatIII.importance_factor_ie() - 1.25).abs() < 1e-12);
    assert!((DriftRiskCategory::CatIV.importance_factor_ie() - 1.50).abs() < 1e-12);
    assert!((DriftRiskCategory::CatI_II.allowable_drift_ratio() - 0.020).abs() < 1e-12);
    assert!((DriftRiskCategory::CatIII.allowable_drift_ratio() - 0.015).abs() < 1e-12);
    assert!((DriftRiskCategory::CatIV.allowable_drift_ratio() - 0.010).abs() < 1e-12);

    let cfg_base = StoryDriftConfig {
        risk_category: DriftRiskCategory::CatI_II,
        cd_factor: 5.5,
        ..Default::default()
    };
    let rep_base = evaluate_story_drift_and_irregularity(&model, Some(&project), cfg_base)
        .expect("Base SNI 1726 drift audit must succeed");
    assert!(!rep_base.stories.is_empty());

    // Exact theta_max = min(0.5 / Cd, 0.25) = 0.5 / 5.5
    let expected_theta_max = (0.5_f64 / 5.5).min(0.25);
    for s in &rep_base.stories {
        assert!(
            (s.pdelta_theta_max - expected_theta_max).abs() < 1e-9,
            "theta_max mismatch: got {}, expected {}",
            s.pdelta_theta_max,
            expected_theta_max
        );
        // Torsional amplification factor Ax is always bounded to [1.0, 3.0]
        assert!(
            (1.0..=3.0).contains(&s.torsional_ax),
            "Ax out of SNI 1726 §7.8.4.3 bounds: {}",
            s.torsional_ax
        );
        // Exact inelastic drift formula: Δ_max = (Cd / Ie) * δ_e_max
        let expected_d_max = s.elastic_drift_max_mm * (5.5 / 1.0);
        assert!(
            (s.design_drift_max_mm - expected_d_max).abs() < 1e-6,
            "Design drift mismatch on {}: got {}, expected {}",
            s.level_name,
            s.design_drift_max_mm,
            expected_d_max
        );
    }

    // Scaling Cd from 5.5 -> 2.75 must cut design drift by exactly 0.5x
    let cfg_half_cd = StoryDriftConfig {
        cd_factor: 2.75,
        ..cfg_base
    };
    let rep_half_cd = evaluate_story_drift_and_irregularity(&model, Some(&project), cfg_half_cd)
        .expect("Half-Cd drift audit must succeed");
    assert_eq!(rep_base.stories.len(), rep_half_cd.stories.len());
    for (a, b) in rep_base.stories.iter().zip(rep_half_cd.stories.iter()) {
        assert!(
            (a.design_drift_max_mm - 2.0 * b.design_drift_max_mm).abs() < 1e-6,
            "Cd linearity broken on {}",
            a.level_name
        );
        assert!(
            (a.elastic_drift_max_mm - b.elastic_drift_max_mm).abs() < 1e-9,
            "Elastic drift must not depend on Cd"
        );
    }

    // Switching Risk Category Cat I/II -> Cat IV changes amp (Cd/Ie) by 1/1.5 and allowable 0.020 -> 0.010
    let cfg_cat4 = StoryDriftConfig {
        risk_category: DriftRiskCategory::CatIV,
        ..cfg_base
    };
    let rep_cat4 = evaluate_story_drift_and_irregularity(&model, Some(&project), cfg_cat4)
        .expect("Cat IV drift audit must succeed");
    for (a, c4) in rep_base.stories.iter().zip(rep_cat4.stories.iter()) {
        let ratio = c4.design_drift_max_mm / a.design_drift_max_mm.max(1e-12);
        if a.design_drift_max_mm > 1e-6 {
            assert!(
                (ratio - (1.0 / 1.5)).abs() < 1e-6,
                "Ie scaling mismatch on {}: ratio={ratio}",
                a.level_name
            );
        }
        assert!((c4.allowable_drift_ratio - 0.010).abs() < 1e-12);
    }
}

#[test]
fn benchmark_sni2847_slab_punching_b0_phi_vc_and_monotonicity() {
    let project = BimProject::sample_bimcraft_building();

    let cfg_30_l240 = SlabAuditConfig {
        fc_mpa: 30.0,
        fy_mpa: 420.0,
        service_dl_kpa: 4.8,
        service_ll_kpa: 2.5,
        deflection_limit_ratio: 240.0,
        cover_mm: 25.0,
        rebar_dia_mm: 12.0,
        ..Default::default()
    };
    let rep_30_l240 = evaluate_slab_audit(&project, cfg_30_l240);
    assert!(!rep_30_l240.panels.is_empty());
    assert!(!rep_30_l240.punching_zones.is_empty());

    // Verify exact SNI 2847 §22.6.5.2 hand calculation for every reported punching zone
    let sqrt_fc = 30.0_f64.sqrt();
    for z in &rep_30_l240.punching_zones {
        let d = z.eff_depth_d_mm;
        let expected_b0 = match z.alpha_s.round() as i32 {
            20 => (z.c1_mm + 0.5 * d) + (z.c2_mm + 0.5 * d), // corner (2 sides)
            30 => (z.c1_mm + d) + 2.0 * (z.c2_mm + 0.5 * d), // edge (3 sides)
            _ => 2.0 * (z.c1_mm + d) + 2.0 * (z.c2_mm + d),  // interior (4 sides)
        };
        assert!(
            (z.b0_mm - expected_b0).abs() < 1e-6,
            "b0 mismatch for {}: got {}, expected {}",
            z.support_name,
            z.b0_mm,
            expected_b0
        );

        let beta = (z.c1_mm.max(z.c2_mm) / z.c1_mm.min(z.c2_mm).max(50.0)).max(1.0);
        let vc_a = 0.33 * sqrt_fc;
        let vc_b = 0.17 * (1.0 + 2.0 / beta) * sqrt_fc;
        let vc_c = 0.083 * (z.alpha_s * d / z.b0_mm + 2.0) * sqrt_fc;
        let expected_phi_vc = 0.75 * vc_a.min(vc_b).min(vc_c) * z.b0_mm * d * 1e-3;
        assert!(
            (z.phi_vc_kn - expected_phi_vc).abs() < 1e-6,
            "phi*Vc mismatch for {}: got {}, expected {}",
            z.support_name,
            z.phi_vc_kn,
            expected_phi_vc
        );
        assert!((z.dcr - (z.vu_kn / z.phi_vc_kn.max(1.0))).abs() < 1e-6);
    }

    // Tightening deflection limit from L/240 -> L/360 scales allowable deflection by 240/360 (ratio by 1.5x)
    let rep_30_l360 = evaluate_slab_audit(
        &project,
        SlabAuditConfig {
            deflection_limit_ratio: 360.0,
            ..cfg_30_l240
        },
    );
    for (a, b) in rep_30_l240.panels.iter().zip(rep_30_l360.panels.iter()) {
        assert!(
            (a.allowable_deflection_mm / b.allowable_deflection_mm - 1.5).abs() < 1e-6,
            "L/240 vs L/360 allowable deflection ratio mismatch on {}",
            a.slab_name
        );
        assert!(
            (a.max_deflection_mm - b.max_deflection_mm).abs() < 1e-9,
            "Actual deflection must not depend on allowable limit"
        );
    }

    // Concrete strength monotonicity: f'c 30 -> 45 MPa strictly increases phi*Vc and reduces punching DCR
    let rep_45 = evaluate_slab_audit(
        &project,
        SlabAuditConfig {
            fc_mpa: 45.0,
            ..cfg_30_l240
        },
    );
    for (z30, z45) in rep_30_l240
        .punching_zones
        .iter()
        .zip(rep_45.punching_zones.iter())
    {
        assert!(z45.phi_vc_kn > z30.phi_vc_kn);
        assert!(z45.dcr < z30.dcr);
    }

    // Live-load monotonicity: LL 2.5 -> 5.0 kPa strictly increases factored punching demand Vu and deflection
    let rep_ll5 = evaluate_slab_audit(
        &project,
        SlabAuditConfig {
            service_ll_kpa: 5.0,
            ..cfg_30_l240
        },
    );
    for (p1, p2) in rep_30_l240.panels.iter().zip(rep_ll5.panels.iter()) {
        assert!(p2.max_deflection_mm >= p1.max_deflection_mm);
        assert!(p2.max_crack_width_mm >= p1.max_crack_width_mm);
    }
    let qu_base = 1.2 * cfg_30_l240.service_dl_kpa + 1.6 * cfg_30_l240.service_ll_kpa;
    let qu_ll5 = 1.2 * cfg_30_l240.service_dl_kpa + 1.6 * 5.0;
    let expected_qu_ratio = qu_ll5 / qu_base;
    for (z1, z2) in rep_30_l240
        .punching_zones
        .iter()
        .zip(rep_ll5.punching_zones.iter())
    {
        assert!(
            z2.vu_kn > z1.vu_kn,
            "{} punching demand must rise strictly with slab live load ({})",
            z1.support_kind,
            z1.support_name
        );
        assert!(
            (z2.vu_kn / z1.vu_kn - expected_qu_ratio).abs() < 1e-6,
            "{} punching demand must scale proportionally with 1.2*DL + 1.6*LL ({})",
            z1.support_kind,
            z1.support_name
        );
    }
}

#[test]
fn benchmark_eigengate_determinism_and_s122_sha256_seal_integrity() {
    let project = BimProject::sample_bimcraft_building();
    let model = project.to_structural_model();

    let eg1 = EigenGateEngine::evaluate_redundancy_fast(&model)
        .expect("EigenGate fast evaluation must succeed");
    let eg2 = EigenGateEngine::evaluate_redundancy_fast(&model)
        .expect("EigenGate fast evaluation must succeed deterministically");
    assert_eq!(eg1.member_results.len(), eg2.member_results.len());
    assert!(!eg1.member_results.is_empty());
    assert!((eg1.min_system_eigengate - eg2.min_system_eigengate).abs() < 1e-12);
    for (a, b) in eg1.member_results.iter().zip(eg2.member_results.iter()) {
        assert_eq!(a.member_id, b.member_id);
        assert!(a.eigengate.is_finite() && (0.0..=1.0).contains(&a.eigengate));
        assert!(
            (a.eigengate - b.eigengate).abs() < 1e-12,
            "EigenGate ARI must be deterministic"
        );
    }

    // Verify Sheet S-122 pure-vector output determinism and zero-raster contract
    let drift =
        evaluate_story_drift_and_irregularity(&model, Some(&project), StoryDriftConfig::default())
            .expect("Drift report for S-122 must succeed");
    let slab = evaluate_slab_audit(&project, SlabAuditConfig::default());
    let s1 = build_drift_and_slab_audit_dossier_svg(&project, &drift, &slab, None);
    let s2 = build_drift_and_slab_audit_dossier_svg(&project, &drift, &slab, None);
    assert_eq!(
        s1.sha256_seal, s2.sha256_seal,
        "S-122 SHA-256 seal must be deterministic"
    );
    assert!(!s1.svg_content.contains("<image"), "S-122 must stay strictly 0% raster");
    assert!(s1.svg_content.contains("S-122"));
}
