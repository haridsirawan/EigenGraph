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

#[test]
fn benchmark_sparse_fem_closed_form_cantilever_and_axial_bar() {
    use crate::core::model::{
        BoundaryFixity, CrossSection, Element3D, ElementType, Material, NodalLoad, Node3D,
        StructuralModel,
    };
    use crate::core::solver::FemSolver;
    use crate::core::sparse_fem::{assemble_sparse_system, solve_sparse_pcg, SparsePcgConfig};

    let mat = Material::steel_a36();
    let sec = CrossSection::wf_300x150();

    // 1. Exact closed-form uniaxial bar: delta = P * L / (E * A)
    let l_bar = 5.0_f64;
    let p_axial = 120_000.0_f64;
    let mut bar = StructuralModel::new("benchmark_axial_bar");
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
        x: l_bar,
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
        name: "Bar-1".to_string(),
        start_node: 1,
        end_node: 2,
        element_type: ElementType::Truss3D,
        material: mat.clone(),
        section: sec.clone(),
        end_releases: crate::core::model::FrameEndRelease::FixedFixed,
    });
    bar.loads.push(NodalLoad {
        node_id: 2,
        fx: p_axial,
        fy: 0.0,
        fz: 0.0,
        mx: 0.0,
        my: 0.0,
        mz: 0.0,
    });

    let expected_ux = (p_axial * l_bar) / (mat.elastic_modulus * sec.area);
    let bar_sparse = assemble_sparse_system(&bar).expect("Axial bar sparse assembly must succeed");
    let bar_sol = solve_sparse_pcg(
        &bar_sparse,
        &SparsePcgConfig {
            tol: 1e-13,
            max_iter: 100,
            use_block_jacobi: true,
        },
    )
    .expect("Axial bar sparse PCG must succeed");
    assert!(bar_sol.converged);
    let ux_rel_err = (bar_sol.solution[0] - expected_ux).abs() / expected_ux.max(1e-12);
    assert!(
        ux_rel_err < 1e-10,
        "Axial closed-form mismatch: got={}, expected={}, rel={ux_rel_err:.3e}",
        bar_sol.solution[0],
        expected_ux
    );

    // 2. Euler-Bernoulli 3D cantilever beam under transverse tip load Pz:
    //    delta_z = P * L^3 / (3 * E * I_y), theta_y = -P * L^2 / (2 * E * I_y)
    let l_cant = 4.0_f64;
    let p_tip = -25_000.0_f64;
    let mut cant = StructuralModel::new("benchmark_cantilever_3d");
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
        x: l_cant,
        y: 0.0,
        z: 0.0,
        fixity: BoundaryFixity::free(),
        spring_stiffness: [0.0; 6],
    });
    cant.elements.push(Element3D {
        id: 1,
        name: "Cantilever-1".to_string(),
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
        fz: p_tip,
        mx: 0.0,
        my: 0.0,
        mz: 0.0,
    });

    let cant_dense = FemSolver::solve(&cant).expect("Cantilever dense solve must succeed");
    let cant_sparse = assemble_sparse_system(&cant).expect("Cantilever sparse assembly must succeed");
    let cant_pcg = solve_sparse_pcg(
        &cant_sparse,
        &SparsePcgConfig {
            tol: 1e-12,
            max_iter: 500,
            use_block_jacobi: true,
        },
    )
    .expect("Cantilever sparse PCG must succeed");
    assert!(cant_pcg.converged);
    let u_full = cant_sparse.scatter_displacements(&cant_pcg.solution);

    // Exact parity between sparse PCG and reference dense FemSolver (< 1e-9 relative error)
    let mut max_diff = 0.0_f64;
    let mut max_ref = 1e-12_f64;
    for d in 0..6 {
        let ref_val = cant_dense.nodal_displacements[1][d];
        max_diff = max_diff.max((u_full[6 + d] - ref_val).abs());
        max_ref = max_ref.max(ref_val.abs());
    }
    assert!(
        max_diff / max_ref < 1e-9,
        "Cantilever sparse vs dense mismatch: rel={:.3e}",
        max_diff / max_ref
    );

    // Closed-form Euler-Bernoulli comparison (0.5% tolerance covers solver's 1e-3 rotational stabilization)
    let expected_uz = p_tip * l_cant.powi(3) / (3.0 * mat.elastic_modulus * sec.iy);
    let expected_ry = -p_tip * l_cant.powi(2) / (2.0 * mat.elastic_modulus * sec.iy);
    let uz_err = (u_full[8] - expected_uz).abs() / expected_uz.abs();
    let ry_err = (u_full[10] - expected_ry).abs() / expected_ry.abs();
    assert!(uz_err < 0.005, "Tip deflection Euler-Bernoulli error: {uz_err:.4}");
    assert!(ry_err < 0.005, "Tip rotation Euler-Bernoulli error: {ry_err:.4}");
}

#[test]
fn benchmark_sparse_fem_multistory_compression_and_equilibrium() {
    use crate::core::model::{
        BoundaryFixity, CrossSection, Element3D, ElementType, Material, NodalLoad, Node3D,
        StructuralModel,
    };
    use crate::core::sparse_fem::{assemble_sparse_system, solve_sparse_pcg, SparsePcgConfig};

    // Build a 3x3-bay (4x4 grid), 6-story (7 levels) 3D RC moment frame:
    // 112 nodes -> 672 total DOFs, 96 free nodes -> 576 free DOFs.
    let nx = 4usize;
    let ny = 4usize;
    let nz = 7usize;
    let bay_x = 6.0_f64;
    let bay_y = 6.0_f64;
    let story_h = 3.6_f64;

    let mut frame = StructuralModel::new("benchmark_6story_rc_frame");
    let conc = Material::reinforced_concrete_fc30();
    let col_sec = CrossSection::rectangular_rc("C500x500", 0.50, 0.50, 0.70);
    let beam_sec = CrossSection::rectangular_rc("B300x550", 0.30, 0.55, 0.35);

    let nid = |ix: usize, iy: usize, iz: usize| -> usize { iz * (nx * ny) + iy * nx + ix + 1 };

    for iz in 0..nz {
        for iy in 0..ny {
            for ix in 0..nx {
                frame.nodes.push(Node3D {
                    id: nid(ix, iy, iz),
                    x: ix as f64 * bay_x,
                    y: iy as f64 * bay_y,
                    z: iz as f64 * story_h,
                    fixity: if iz == 0 {
                        BoundaryFixity::fixed()
                    } else {
                        BoundaryFixity::free()
                    },
                    spring_stiffness: [0.0; 6],
                });
            }
        }
    }

    let mut eid = 1usize;
    for iz in 0..nz {
        for iy in 0..ny {
            for ix in 0..nx {
                if iz + 1 < nz {
                    frame.elements.push(Element3D {
                        id: eid,
                        name: format!("C_{ix}_{iy}_{iz}"),
                        start_node: nid(ix, iy, iz),
                        end_node: nid(ix, iy, iz + 1),
                        element_type: ElementType::Frame3D,
                        material: conc.clone(),
                        section: col_sec.clone(),
                        end_releases: crate::core::model::FrameEndRelease::FixedFixed,
                    });
                    eid += 1;
                }
                if iz > 0 && ix + 1 < nx {
                    frame.elements.push(Element3D {
                        id: eid,
                        name: format!("BX_{ix}_{iy}_{iz}"),
                        start_node: nid(ix, iy, iz),
                        end_node: nid(ix + 1, iy, iz),
                        element_type: ElementType::Frame3D,
                        material: conc.clone(),
                        section: beam_sec.clone(),
                        end_releases: crate::core::model::FrameEndRelease::FixedFixed,
                    });
                    eid += 1;
                }
                if iz > 0 && iy + 1 < ny {
                    frame.elements.push(Element3D {
                        id: eid,
                        name: format!("BY_{ix}_{iy}_{iz}"),
                        start_node: nid(ix, iy, iz),
                        end_node: nid(ix, iy + 1, iz),
                        element_type: ElementType::Frame3D,
                        material: conc.clone(),
                        section: beam_sec.clone(),
                        end_releases: crate::core::model::FrameEndRelease::FixedFixed,
                    });
                    eid += 1;
                }
            }
        }
    }

    // Apply gravity + lateral seismic-equivalent story loads across elevated floors.
    let mut sum_fx = 0.0_f64;
    let mut sum_fz = 0.0_f64;
    for iz in 1..nz {
        let lateral = 18_000.0 * iz as f64;
        let gravity = -65_000.0;
        for iy in 0..ny {
            for ix in 0..nx {
                frame.loads.push(NodalLoad {
                    node_id: nid(ix, iy, iz),
                    fx: lateral,
                    fy: 0.0,
                    fz: gravity,
                    mx: 0.0,
                    my: 0.0,
                    mz: 0.0,
                });
                sum_fx += lateral;
                sum_fz += gravity;
            }
        }
    }

    let sparse = assemble_sparse_system(&frame).expect("6-story sparse assembly must succeed");
    assert_eq!(sparse.stats.node_count, 112);
    assert_eq!(sparse.stats.total_dofs, 672);
    assert_eq!(sparse.stats.free_dofs, 576);
    assert!(
        sparse.stats.compression_ratio > 10.0,
        "Expected >10x CSR memory compression at 576 free DOFs, got {:.2}x (csr={}B, dense={}B)",
        sparse.stats.compression_ratio,
        sparse.stats.csr_free_bytes,
        sparse.stats.dense_free_bytes
    );

    let res = solve_sparse_pcg(
        &sparse,
        &SparsePcgConfig {
            tol: 1e-11,
            max_iter: 5_000,
            use_block_jacobi: true,
        },
    )
    .expect("6-story Block-Jacobi PCG must succeed");
    assert!(res.converged, "PCG did not converge: rel_res={:.3e}", res.relative_residual);
    assert!(res.relative_residual < 1e-10);
    assert_eq!(res.fallback_blocks, 0);

    // Global static equilibrium: K_global * u_full - F_global gives exact base reactions;
    // sum of reactions + applied loads must vanish to high accuracy.
    let u_full = sparse.scatter_displacements(&res.solution);
    let ku = sparse.k_global.spmv(&u_full);
    let mut net_fx = 0.0_f64;
    let mut net_fy = 0.0_f64;
    let mut net_fz = 0.0_f64;
    for (i, node) in frame.nodes.iter().enumerate() {
        if node.fixity.ux {
            net_fx += ku[i * 6] - sparse.f_global[i * 6];
        }
        if node.fixity.uy {
            net_fy += ku[i * 6 + 1] - sparse.f_global[i * 6 + 1];
        }
        if node.fixity.uz {
            net_fz += ku[i * 6 + 2] - sparse.f_global[i * 6 + 2];
        }
    }
    let eq_err_x = (net_fx + sum_fx).abs() / sum_fx.abs();
    let eq_err_z = (net_fz + sum_fz).abs() / sum_fz.abs();
    assert!(eq_err_x < 1e-7, "Global Fx equilibrium error: {eq_err_x:.3e}");
    assert!(eq_err_z < 1e-7, "Global Fz equilibrium error: {eq_err_z:.3e}");
    assert!(net_fy.abs() < 1e-2, "Unexpected Fy base reaction on symmetric frame: {net_fy:.3e}");

    // Also verify FemSolver::solve_sparse_default matches auto-routed FemSolver::solve
    let sp_full = crate::core::solver::FemSolver::solve_sparse_default(&frame)
        .expect("FemSolver::solve_sparse_default must succeed");
    let dense_auto = crate::core::solver::FemSolver::solve(&frame)
        .expect("Auto-routed FemSolver::solve must succeed");
    assert_eq!(sp_full.member_axial_forces.len(), dense_auto.member_axial_forces.len());
    let disp_diff = (sp_full.max_displacement_mm - dense_auto.max_displacement_mm).abs()
        / dense_auto.max_displacement_mm.max(1e-9);
    assert!(
        disp_diff < 1e-7,
        "solve_sparse_default vs auto-routed solve mismatch: rel={disp_diff:.3e}"
    );
}

#[test]
fn benchmark_sparse_fem_high_rise_15_and_30_story_stress() {
    use crate::core::model::{
        BoundaryFixity, CrossSection, Element3D, ElementType, Material, NodalLoad, Node3D,
        StructuralModel,
    };
    use crate::core::sparse_fem::{
        assemble_sparse_system, solve_sparse_with_backend, SparseBackendPreference,
        GPU_COMPUTE_AUTO_DOF_THRESHOLD,
    };

    fn build_regular_rc_tower(
        name: &str,
        nx: usize,
        ny: usize,
        stories: usize,
        bay_m: f64,
        story_h_m: f64,
    ) -> (StructuralModel, f64, f64) {
        let nz = stories + 1;
        let mut frame = StructuralModel::new(name);
        let conc = Material::reinforced_concrete_fc30();
        let col_sec = CrossSection::rectangular_rc("C650x650", 0.65, 0.65, 0.70);
        let beam_sec = CrossSection::rectangular_rc("B350x650", 0.35, 0.65, 0.35);
        let nid = |ix: usize, iy: usize, iz: usize| -> usize { iz * (nx * ny) + iy * nx + ix + 1 };

        for iz in 0..nz {
            for iy in 0..ny {
                for ix in 0..nx {
                    frame.nodes.push(Node3D {
                        id: nid(ix, iy, iz),
                        x: ix as f64 * bay_m,
                        y: iy as f64 * bay_m,
                        z: iz as f64 * story_h_m,
                        fixity: if iz == 0 {
                            BoundaryFixity::fixed()
                        } else {
                            BoundaryFixity::free()
                        },
                        spring_stiffness: [0.0; 6],
                    });
                }
            }
        }

        let mut eid = 1usize;
        for iz in 0..nz {
            for iy in 0..ny {
                for ix in 0..nx {
                    if iz + 1 < nz {
                        frame.elements.push(Element3D {
                            id: eid,
                            name: format!("C_{ix}_{iy}_{iz}"),
                            start_node: nid(ix, iy, iz),
                            end_node: nid(ix, iy, iz + 1),
                            element_type: ElementType::Frame3D,
                            material: conc.clone(),
                            section: col_sec.clone(),
                            end_releases: crate::core::model::FrameEndRelease::FixedFixed,
                        });
                        eid += 1;
                    }
                    if iz > 0 && ix + 1 < nx {
                        frame.elements.push(Element3D {
                            id: eid,
                            name: format!("BX_{ix}_{iy}_{iz}"),
                            start_node: nid(ix, iy, iz),
                            end_node: nid(ix + 1, iy, iz),
                            element_type: ElementType::Frame3D,
                            material: conc.clone(),
                            section: beam_sec.clone(),
                            end_releases: crate::core::model::FrameEndRelease::FixedFixed,
                        });
                        eid += 1;
                    }
                    if iz > 0 && iy + 1 < ny {
                        frame.elements.push(Element3D {
                            id: eid,
                            name: format!("BY_{ix}_{iy}_{iz}"),
                            start_node: nid(ix, iy, iz),
                            end_node: nid(ix, iy + 1, iz),
                            element_type: ElementType::Frame3D,
                            material: conc.clone(),
                            section: beam_sec.clone(),
                            end_releases: crate::core::model::FrameEndRelease::FixedFixed,
                        });
                        eid += 1;
                    }
                }
            }
        }

        let mut sum_fx = 0.0_f64;
        let mut sum_fz = 0.0_f64;
        for iz in 1..nz {
            let lateral = 12_000.0 * (iz as f64 / stories as f64);
            let gravity = -75_000.0;
            for iy in 0..ny {
                for ix in 0..nx {
                    frame.loads.push(NodalLoad {
                        node_id: nid(ix, iy, iz),
                        fx: lateral,
                        fy: 0.0,
                        fz: gravity,
                        mx: 0.0,
                        my: 0.0,
                        mz: 0.0,
                    });
                    sum_fx += lateral;
                    sum_fz += gravity;
                }
            }
        }
        (frame, sum_fx, sum_fz)
    }

    // 1. 15-story, 3x2-bay RC tower -> 192 nodes, 1,152 total / 1,080 free DOFs (> GPU threshold)
    let (tower15, fx15, fz15) = build_regular_rc_tower("tower_15f", 4, 3, 15, 6.0, 3.6);
    let sp15 = assemble_sparse_system(&tower15).expect("15-story assembly must succeed");
    assert_eq!(sp15.stats.free_dofs, 1_080);
    assert!(sp15.stats.free_dofs >= GPU_COMPUTE_AUTO_DOF_THRESHOLD);
    assert!(
        sp15.stats.compression_ratio > 20.0,
        "Expected >20x CSR compression at 1,080 free DOFs, got {:.2}x",
        sp15.stats.compression_ratio
    );
    let out15 = solve_sparse_with_backend(
        &sp15,
        SparseBackendPreference::Auto,
        1e-9,
        8_000,
        None,
    )
    .expect("15-story sparse solve must succeed");
    assert!(out15.telemetry.converged);
    assert!(out15.telemetry.fell_back_to_cpu); // No GPU device attached in headless unit tests
    assert!(out15.telemetry.relative_residual < 1e-8);
    assert!(out15.telemetry.format_badge(Some(12.3)).contains("1080 free DOFs"));

    let u15 = sp15.scatter_displacements(&out15.solution);
    let ku15 = sp15.k_global.spmv(&u15);
    let (mut rx15, mut rz15) = (0.0_f64, 0.0_f64);
    for (i, n) in tower15.nodes.iter().enumerate() {
        if n.fixity.ux {
            rx15 += ku15[i * 6] - sp15.f_global[i * 6];
        }
        if n.fixity.uz {
            rz15 += ku15[i * 6 + 2] - sp15.f_global[i * 6 + 2];
        }
    }
    assert!((rx15 + fx15).abs() / fx15.abs() < 1e-6);
    assert!((rz15 + fz15).abs() / fz15.abs() < 1e-6);

    // 2. 30-story slender core tower -> 124 nodes, 744 total / 720 free DOFs
    let (tower30, fx30, fz30) = build_regular_rc_tower("tower_30f_core", 2, 2, 30, 7.5, 3.5);
    let sp30 = assemble_sparse_system(&tower30).expect("30-story assembly must succeed");
    assert_eq!(sp30.stats.free_dofs, 720);
    assert!(
        sp30.stats.compression_ratio > 15.0,
        "Expected >15x CSR compression on 30-story core, got {:.2}x",
        sp30.stats.compression_ratio
    );
    let out30 = solve_sparse_with_backend(
        &sp30,
        SparseBackendPreference::ForceCpuBlockJacobi,
        1e-8,
        10_000,
        None,
    )
    .expect("30-story slender core solve must succeed");
    assert!(out30.telemetry.converged);
    assert!(out30.telemetry.relative_residual < 1e-7);

    let u30 = sp30.scatter_displacements(&out30.solution);
    let ku30 = sp30.k_global.spmv(&u30);
    let (mut rx30, mut rz30) = (0.0_f64, 0.0_f64);
    for (i, n) in tower30.nodes.iter().enumerate() {
        if n.fixity.ux {
            rx30 += ku30[i * 6] - sp30.f_global[i * 6];
        }
        if n.fixity.uz {
            rz30 += ku30[i * 6 + 2] - sp30.f_global[i * 6 + 2];
        }
    }
    assert!((rx30 + fx30).abs() / fx30.abs() < 1e-5);
    assert!((rz30 + fz30).abs() / fz30.abs() < 1e-5);
}

#[test]
fn benchmark_v106_dem_marching_squares_contours_and_sni8460_slope_hazard() {
    use crate::core::gis::terrain_analysis::{
        evaluate_live_slope_hazard_grid, extract_live_dem_contours, SlopeHazardClass,
    };
    use crate::core::gis::tin_surface::TinSurfaceMesh;
    use crate::core::gis::DemTerrainPreset;

    let origin = (-6.9175, 107.6191);
    let mut tin = TinSurfaceMesh::generate_from_dem_preset(
        DemTerrainPreset::CoastalAlluvialBasin,
        240.0,
        240.0,
        25,
        25,
        1.0,
    );
    // Construct an exact analytical planar slope z(x, y) = 0.32*x + 0.18*y (~20.16°, ModerateCaution)
    let a = 0.32_f64;
    let b = 0.18_f64;
    let expected_slope_deg = a.hypot(b).atan().to_degrees();
    for p in &mut tin.points {
        p.z = (a * p.x as f64 + b * p.y as f64) as f32;
    }
    let mask = vec![true; tin.points.len()];
    tin.recompute_metrics_for_mask(&mask);
    tin.min_elevation = -60.0;
    tin.max_elevation = 60.0;

    let report = evaluate_live_slope_hazard_grid(origin, 80.0, 10, None, Some(&tin));
    assert!(!report.cells.is_empty());
    let avg_slope: f64 =
        report.cells.iter().map(|c| c.slope_deg as f64).sum::<f64>() / report.cells.len() as f64;
    assert!(
        (avg_slope - expected_slope_deg).abs() < 2.0,
        "Analytical slope mismatch: avg={avg_slope:.2}°, expected={expected_slope_deg:.2}°"
    );
    assert!(
        report.cells.iter().any(|c| matches!(
            c.class,
            SlopeHazardClass::ModerateCaution | SlopeHazardClass::SteepHazard
        )),
        "Expected ModerateCaution/SteepHazard cell on {expected_slope_deg:.1}° planar slope"
    );

    let contours = extract_live_dem_contours(origin, 80.0, 17, 2.0, None, Some(&tin));
    assert!(!contours.segments.is_empty());
    let iv = contours.interval_m.max(0.5);
    for seg in &contours.segments {
        assert!(seg.elev_m.is_finite());
        assert!(((seg.elev_m / iv) - (seg.elev_m / iv).round()).abs() < 1e-3);
    }
}

#[test]
fn benchmark_v106_obb_parcel_azimuth_and_irregular_lot_framing() {
    use crate::core::gis::{
        build_rectangular_site_parcel, build_site_fitted_bim_project_with_config,
        compute_parcel_principal_azimuth_deg, SiteFrameConfig, SiteFrameSystem,
    };

    let origin = (-6.2088, 106.8456);
    for angle_deg in [15.0_f64, 30.0_f64, -22.5_f64] {
        let parcel =
            build_rectangular_site_parcel("OBB Test", origin, 32.0, 20.0, angle_deg, 2.0)
                .expect("valid rotated parcel");
        let recovered = compute_parcel_principal_azimuth_deg(&parcel.local_enu_m);
        let diff = (recovered - angle_deg).abs();
        assert!(
            diff < 0.5,
            "OBB azimuth recovery error at {angle_deg}°: got {recovered:.3}° (diff={diff:.3}°)"
        );
    }

    let rect_parcel = build_rectangular_site_parcel("Dual Basement Lot", origin, 28.0, 22.0, 0.0, 2.5)
        .expect("valid dual parcel");
    let cfg_dual = SiteFrameConfig {
        stories: 5,
        basement_levels: 1,
        bay_span_m: 6.0,
        story_height_m: 3.6,
        system: SiteFrameSystem::DualShearWallCore,
        align_to_parcel_edge: true,
        auto_size_sections: true,
    };
    let (dual_bim, dual_rep) = build_site_fitted_bim_project_with_config(&rect_parcel, &cfg_dual);
    assert!(dual_rep.shear_wall_count >= 3, "Dual core must generate shear/retaining walls");
    assert!(dual_bim.levels.len() >= 6, "5F + 1B must generate >= 6 levels");

    let cfg_steel = SiteFrameConfig {
        system: SiteFrameSystem::SteelWfFrame,
        basement_levels: 0,
        ..cfg_dual
    };
    let (steel_bim, _) = build_site_fitted_bim_project_with_config(&rect_parcel, &cfg_steel);
    assert!(steel_bim.columns.iter().any(|c| c.is_wf_profile));
}

#[test]
fn benchmark_v106_nine_step_audit_overrides_period_t1_and_s123_determinism() {
    use crate::core::site_analysis_flow::{
        auto_size_bim_to_pass, run_end_to_end_structural_audit, StructuralDesignOverrides,
    };
    use crate::core::vector_dossier::build_site_to_code_audit_dossier_svg;
    use crate::core::SiteEnvironmentalCoupling;

    let mut bim = BimProject::sample_bimcraft_building();
    let site = SiteEnvironmentalCoupling::default();

    // SNI 1726 §7.8.2.1 fundamental period check (RC moment frame Ct = 0.0466, x = 0.90)
    let hn_m = bim
        .levels
        .iter()
        .map(|l| l.elevation_mm * 0.001)
        .fold(3.0_f64, f64::max);
    let ta_expected = 0.0466_f64 * hn_m.powf(0.90);
    let ov_cat4 = StructuralDesignOverrides {
        seismic_ie_factor: 1.5,
        ..Default::default()
    };
    let rep4 = run_end_to_end_structural_audit(&bim, &site, true, None, &ov_cat4);
    assert_eq!(rep4.calc_trace.len(), 11);
    assert!(rep4.calc_trace[4].limit_value.contains("0.0100"));
    assert!(rep4.fundamental_period_t1_s >= ta_expected * 0.60);

    // Sheet S-123 determinism + zero raster + SVG <tspan> equation formatting
    let s1 = build_site_to_code_audit_dossier_svg(&bim, &rep4, None, Some("vv106"));
    let s2 = build_site_to_code_audit_dossier_svg(&bim, &rep4, None, Some("vv106"));
    assert_eq!(s1.sha256_seal, s2.sha256_seal);
    assert!(!s1.svg_content.contains("<image"));
    assert!(s1.svg_content.contains(r#"baseline-shift="sub""#));

    // Auto-Size to PASS monotonicity on intentionally undersized model
    for c in &mut bim.columns {
        c.width_mm = 200.0;
        c.depth_mm = 200.0;
    }
    let as_rep = auto_size_bim_to_pass(&mut bim, &site, true, None, &StructuralDesignOverrides::default(), 4);
    assert!(as_rep.after_max_dcr <= as_rep.before_max_dcr);
}

#[test]
fn benchmark_v106_ortho_2d_projection_picking_and_math_equation_parser() {
    use crate::core::math_equation::{format_equation_svg_tspans, parse_equation_runs, EquationRunKind};
    use crate::views::universal_canvas::{
        pick_bim_element_in_ortho_2d, project_bim_elevation_or_section, render_ortho_2d_sheet_svg,
        Ortho2DViewMode, Ortho2DViewState,
    };

    let bim = BimProject::sample_bimcraft_building();
    let mut ortho = Ortho2DViewState::default();
    ortho.mode = Ortho2DViewMode::FloorPlan;
    let c0 = &bim.columns[0];
    let hit = pick_bim_element_in_ortho_2d(&bim, &ortho, [c0.pos.0, c0.pos.1], 180.0, None);
    assert_eq!(hit, Some((crate::core::BimElementKind::Column, c0.id)));

    let sec_proj = project_bim_elevation_or_section(&bim, Ortho2DViewMode::SectionX, 0.0, 6000.0, None);
    assert!(!sec_proj.level_datums.is_empty());
    assert!(!sec_proj.rects.is_empty());

    let svg = render_ortho_2d_sheet_svg(&bim, &ortho, &[], None, &[]);
    assert!(svg.contains(r#"viewBox="0 0 1600 1131""#));
    assert!(!svg.contains("<image"));

    let runs = parse_equation_runs("DCR = max(P_u/(phi*P_n), M_u/(phi*M_n))");
    assert!(runs.iter().any(|r| r.kind == EquationRunKind::Subscript && r.text == "u"));
    assert!(runs.iter().any(|r| r.kind == EquationRunKind::Symbol && r.text.contains('φ')));
    let tspan = format_equation_svg_tspans("T_a = C_t*h_n^x");
    assert!(tspan.contains(r#"baseline-shift="super""#));
}
