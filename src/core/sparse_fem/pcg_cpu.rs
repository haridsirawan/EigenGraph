//! Nodal Block-Jacobi Preconditioned Conjugate Gradient (`f64`) for CSR Sparse 3D Frame/Truss Systems.
//!
//! Groups unconstrained free DOFs belonging to the same physical node (`global_dof / 6`) into
//! contiguous `k x k` (`1 <= k <= 6`) diagonal stiffness blocks. Inverting these tiny nodal blocks
//! directly captures translational-rotational (`EI/L`, `EI/L^2`) coupling, drastically reducing PCG
//! iteration counts compared to scalar diagonal Jacobi while remaining 100% deterministic and zero-dependency.

use crate::core::linalg::CsrMatrix;
use crate::core::sparse_fem::csr::SparseLinearSystem;

/// Configuration parameters for the CPU sparse PCG solver.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SparsePcgConfig {
    /// Target relative residual `||K_ff * u - f_ff||_2 / max(||f_ff||_2, 1.0)`.
    pub tol: f64,
    /// Maximum conjugate gradient iterations before aborting.
    pub max_iter: usize,
    /// When `true`, uses nodal `<= 6x6` Block-Jacobi preconditioning; otherwise scalar Jacobi.
    pub use_block_jacobi: bool,
}

impl Default for SparsePcgConfig {
    fn default() -> Self {
        Self {
            tol: 1e-10,
            max_iter: 5_000,
            use_block_jacobi: true,
        }
    }
}

/// Convergence result and diagnostics from a sparse PCG solve.
#[derive(Debug, Clone, PartialEq)]
pub struct SparsePcgResult {
    pub solution: Vec<f64>,
    pub iterations: usize,
    /// True recomputed relative residual `||f_ff - K_ff * u||_2 / max(||f_ff||_2, 1.0)`.
    pub relative_residual: f64,
    pub converged: bool,
    pub used_block_jacobi: bool,
    pub block_count: usize,
    /// Number of nodal blocks that fell back to scalar diagonal inversion due to ill-conditioning.
    pub fallback_blocks: usize,
}

#[derive(Debug, Clone)]
struct NodalInvBlock {
    start: usize,
    size: usize,
    /// Row-major `size x size` inverse matrix stored inside a fixed `6 x 6` buffer (zero indirection).
    inv: [f64; 36],
}

/// Precomputed nodal Block-Jacobi preconditioner `M^-1` for a partitioned free-DOF CSR matrix.
#[derive(Debug, Clone)]
pub struct BlockJacobiPreconditioner {
    blocks: Vec<NodalInvBlock>,
    fallback_blocks: usize,
}

impl BlockJacobiPreconditioner {
    /// Builds a nodal Block-Jacobi preconditioner directly from `SparseLinearSystem`.
    pub fn from_system(system: &SparseLinearSystem) -> Result<Self, String> {
        Self::from_csr_and_free_dofs(&system.k_free, &system.free_dofs)
    }

    /// Builds a nodal Block-Jacobi preconditioner from `(k_free, free_dofs)`.
    pub fn from_csr_and_free_dofs(k_free: &CsrMatrix, free_dofs: &[usize]) -> Result<Self, String> {
        let n = k_free.rows;
        if n != k_free.cols || n != free_dofs.len() {
            return Err("Dimension mismatch building Block-Jacobi preconditioner".to_string());
        }

        let mut blocks = Vec::new();
        let mut fallback_blocks = 0usize;
        let mut start = 0usize;

        while start < n {
            let node_id = free_dofs[start] / 6;
            let mut end = start + 1;
            while end < n && (free_dofs[end] / 6) == node_id && (end - start) < 6 {
                end += 1;
            }
            let size = end - start;

            let mut mat = [0.0_f64; 36];
            for local_r in 0..size {
                let row = start + local_r;
                let ptr_s = k_free.row_ptr[row];
                let ptr_e = k_free.row_ptr[row + 1];
                for ptr in ptr_s..ptr_e {
                    let col = k_free.col_idx[ptr];
                    if col >= start && col < end {
                        mat[local_r * size + (col - start)] = k_free.values[ptr];
                    }
                }
            }

            // Symmetrize slightly against floating-point assembly rounding noise.
            for r in 0..size {
                for c in (r + 1)..size {
                    let avg = 0.5 * (mat[r * size + c] + mat[c * size + r]);
                    mat[r * size + c] = avg;
                    mat[c * size + r] = avg;
                }
            }

            let inv = if let Some(inv_blk) = invert_spd_small(&mat, size) {
                inv_blk
            } else {
                fallback_blocks += 1;
                let mut diag_inv = [0.0_f64; 36];
                for r in 0..size {
                    let d = mat[r * size + r];
                    if !d.is_finite() || d <= 1e-14 {
                        return Err(format!(
                            "Singular stiffness block at free DOF {} (diag={d:.3e})",
                            start + r
                        ));
                    }
                    diag_inv[r * size + r] = 1.0 / d;
                }
                diag_inv
            };

            blocks.push(NodalInvBlock { start, size, inv });
            start = end;
        }

        Ok(Self {
            blocks,
            fallback_blocks,
        })
    }

    /// Number of nodal blocks stored in the preconditioner.
    #[inline]
    pub fn block_count(&self) -> usize {
        self.blocks.len()
    }

    /// Number of blocks that fell back to scalar diagonal inversion.
    #[inline]
    pub fn fallback_blocks(&self) -> usize {
        self.fallback_blocks
    }

    /// Applies `z = M^-1 * r` in place without heap allocation.
    #[inline]
    pub fn apply(&self, r: &[f64], z: &mut [f64]) {
        debug_assert_eq!(r.len(), z.len());
        for blk in &self.blocks {
            let s = blk.start;
            let k = blk.size;
            for i in 0..k {
                let row_off = i * k;
                let mut acc = 0.0_f64;
                for j in 0..k {
                    acc += blk.inv[row_off + j] * r[s + j];
                }
                z[s + i] = acc;
            }
        }
    }
}

/// Computes `y = A * x` in place for a CSR matrix with zero heap allocation.
#[inline]
fn spmv_into(a: &CsrMatrix, x: &[f64], y: &mut [f64]) {
    debug_assert_eq!(a.cols, x.len());
    debug_assert_eq!(a.rows, y.len());
    for i in 0..a.rows {
        let ptr_s = a.row_ptr[i];
        let ptr_e = a.row_ptr[i + 1];
        let mut sum = 0.0_f64;
        for ptr in ptr_s..ptr_e {
            sum += a.values[ptr] * x[a.col_idx[ptr]];
        }
        y[i] = sum;
    }
}

#[inline]
fn dot(a: &[f64], b: &[f64]) -> f64 {
    debug_assert_eq!(a.len(), b.len());
    let mut acc = 0.0_f64;
    for (&ai, &bi) in a.iter().zip(b.iter()) {
        acc += ai * bi;
    }
    acc
}

/// Exact Cholesky inversion for symmetric positive-definite `k x k` matrix (`1 <= k <= 6`).
fn invert_spd_small(a: &[f64; 36], k: usize) -> Option<[f64; 36]> {
    debug_assert!((1..=6).contains(&k));

    // Scale diagonal equilibration improves conditioning across translational (N/m) vs rotational (N*m/rad) DOFs.
    let mut scale = [1.0_f64; 6];
    for i in 0..k {
        let d = a[i * k + i];
        if !d.is_finite() || d <= 1e-14 {
            return None;
        }
        scale[i] = 1.0 / d.sqrt();
    }

    // Scaled matrix S = D^-1/2 * A * D^-1/2 has unit diagonal.
    let mut l = [0.0_f64; 36];
    for i in 0..k {
        for j in 0..=i {
            let mut sum = a[i * k + j] * scale[i] * scale[j];
            for p in 0..j {
                sum -= l[i * k + p] * l[j * k + p];
            }
            if i == j {
                if !sum.is_finite() || sum <= 1e-12 {
                    return None;
                }
                l[i * k + j] = sum.sqrt();
            } else {
                l[i * k + j] = sum / l[j * k + j];
            }
        }
    }

    // Invert unit-scaled matrix S column by column via forward/back substitution, then rescale.
    let mut inv = [0.0_f64; 36];
    let mut y = [0.0_f64; 6];
    let mut x = [0.0_f64; 6];

    for col in 0..k {
        // Forward substitution: L * y = e_col
        for i in 0..k {
            let mut sum = if i == col { 1.0 } else { 0.0 };
            for p in 0..i {
                sum -= l[i * k + p] * y[p];
            }
            y[i] = sum / l[i * k + i];
        }
        // Backward substitution: L^T * x = y
        for i in (0..k).rev() {
            let mut sum = y[i];
            for p in (i + 1)..k {
                sum -= l[p * k + i] * x[p];
            }
            x[i] = sum / l[i * k + i];
        }
        // Unscale: A^-1 = D^-1/2 * S^-1 * D^-1/2
        for i in 0..k {
            let val = x[i] * scale[i] * scale[col];
            if !val.is_finite() {
                return None;
            }
            inv[i * k + col] = val;
        }
    }

    Some(inv)
}

/// Solves `K_ff * u_ff = f_ff` on `SparseLinearSystem` using deterministic CPU PCG (`f64`).
///
/// Uses nodal `<= 6x6` Block-Jacobi preconditioning by default for rapid convergence on coupled
/// 3D beam-column frames, with optional scalar Jacobi mode for benchmarking parity.
pub fn solve_sparse_pcg(
    system: &SparseLinearSystem,
    config: &SparsePcgConfig,
) -> Result<SparsePcgResult, String> {
    let n = system.k_free.rows;
    if n == 0 || system.k_free.cols != n || system.f_free.len() != n {
        return Err("Invalid dimensions in SparseLinearSystem".to_string());
    }
    if config.max_iter == 0 {
        return Err("SparsePcgConfig::max_iter must be > 0".to_string());
    }
    let tol = config.tol.max(1e-15);

    let b = &system.f_free;
    let b_norm = dot(b, b).sqrt();
    if b_norm == 0.0 {
        return Ok(SparsePcgResult {
            solution: vec![0.0; n],
            iterations: 0,
            relative_residual: 0.0,
            converged: true,
            used_block_jacobi: config.use_block_jacobi,
            block_count: if config.use_block_jacobi {
                BlockJacobiPreconditioner::from_system(system)?.block_count()
            } else {
                n
            },
            fallback_blocks: 0,
        });
    }

    let (block_precond, scalar_inv_diag, block_count, fallback_blocks) = if config.use_block_jacobi {
        let pre = BlockJacobiPreconditioner::from_system(system)?;
        let bc = pre.block_count();
        let fb = pre.fallback_blocks();
        (Some(pre), Vec::new(), bc, fb)
    } else {
        let diag = system.k_free.diagonal();
        let mut inv_d = Vec::with_capacity(n);
        for (i, &d) in diag.iter().enumerate() {
            if !d.is_finite() || d <= 1e-14 {
                return Err(format!("Singular diagonal entry at free DOF {i} (diag={d:.3e})"));
            }
            inv_d.push(1.0 / d);
        }
        (None, inv_d, n, 0)
    };

    let apply_precond = |r: &[f64], z: &mut [f64]| {
        if let Some(ref pre) = block_precond {
            pre.apply(r, z);
        } else {
            for ((zi, &ri), &id) in z.iter_mut().zip(r.iter()).zip(scalar_inv_diag.iter()) {
                *zi = ri * id;
            }
        }
    };

    let mut x = vec![0.0_f64; n];
    let mut r = b.clone();
    let mut z = vec![0.0_f64; n];
    apply_precond(&r, &mut z);
    let mut p = z.clone();
    let mut ap = vec![0.0_f64; n];

    let mut rz_old = dot(&r, &z);
    if !rz_old.is_finite() || rz_old <= 0.0 {
        return Err("Preconditioned residual inner product is non-positive (matrix may be indefinite)".to_string());
    }

    let target_r_norm = tol * b_norm;
    let mut iterations = 0usize;
    let mut converged = false;

    for iter in 1..=config.max_iter {
        iterations = iter;
        spmv_into(&system.k_free, &p, &mut ap);
        let p_ap = dot(&p, &ap);
        if !p_ap.is_finite() || p_ap <= 0.0 {
            return Err(format!(
                "PCG breakdown at iteration {iter}: p^T*A*p = {p_ap:.3e} (kinematic mechanism or indefinite stiffness)"
            ));
        }

        let alpha = rz_old / p_ap;
        for i in 0..n {
            x[i] += alpha * p[i];
            r[i] -= alpha * ap[i];
        }

        let r_norm = dot(&r, &r).sqrt();
        if r_norm <= target_r_norm {
            // Periodic/exit true residual check protects against floating-point drift in recursive `r`.
            let true_res = system.relative_residual(&x);
            if true_res <= tol * 10.0 {
                converged = true;
                break;
            }
            // Recompute exact residual and continue if drift occurred.
            spmv_into(&system.k_free, &x, &mut ap);
            for i in 0..n {
                r[i] = b[i] - ap[i];
            }
        }

        apply_precond(&r, &mut z);
        let rz_new = dot(&r, &z);
        if !rz_new.is_finite() || rz_new <= 0.0 {
            break;
        }
        let beta = rz_new / rz_old;
        for i in 0..n {
            p[i] = z[i] + beta * p[i];
        }
        rz_old = rz_new;
    }

    let relative_residual = system.relative_residual(&x);
    if relative_residual <= tol * 10.0 {
        converged = true;
    }

    Ok(SparsePcgResult {
        solution: x,
        iterations,
        relative_residual,
        converged,
        used_block_jacobi: config.use_block_jacobi,
        block_count,
        fallback_blocks,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::bim::BimProject;
    use crate::core::model::{BoundaryFixity, CrossSection, Element3D, ElementType, Material, NodalLoad, Node3D, StructuralModel};
    use crate::core::solver::FemSolver;
    use crate::core::sparse_fem::assemble_sparse_system;

    #[test]
    fn block_jacobi_pcg_matches_dense_fem_and_beats_scalar_jacobi() {
        let model = BimProject::sample_bimcraft_building().to_structural_model();
        let dense = FemSolver::solve(&model).expect("Dense FemSolver must succeed");
        let sparse = assemble_sparse_system(&model).expect("Sparse assembly must succeed");

        let bj_res = solve_sparse_pcg(
            &sparse,
            &SparsePcgConfig {
                tol: 1e-11,
                max_iter: 5_000,
                use_block_jacobi: true,
            },
        )
        .expect("Block-Jacobi PCG must succeed");
        let scalar_res = solve_sparse_pcg(
            &sparse,
            &SparsePcgConfig {
                tol: 1e-11,
                max_iter: 5_000,
                use_block_jacobi: false,
            },
        )
        .expect("Scalar Jacobi PCG must succeed");

        assert!(bj_res.converged, "Block-Jacobi did not converge: res={}", bj_res.relative_residual);
        assert!(scalar_res.converged, "Scalar Jacobi did not converge: res={}", scalar_res.relative_residual);
        assert!(bj_res.used_block_jacobi);
        assert!(bj_res.block_count < sparse.free_dofs.len());
        assert_eq!(bj_res.fallback_blocks, 0);
        assert!(
            bj_res.relative_residual < 1e-10,
            "Residual too large: {}",
            bj_res.relative_residual
        );

        // Block-Jacobi captures nodal translational-rotational coupling and should require fewer iterations.
        assert!(
            bj_res.iterations <= scalar_res.iterations,
            "Expected Block-Jacobi ({} iters) <= scalar Jacobi ({} iters)",
            bj_res.iterations,
            scalar_res.iterations
        );

        // Exact displacement comparison against dense Cholesky reference.
        let u_full = sparse.scatter_displacements(&bj_res.solution);
        let mut max_diff = 0.0_f64;
        let mut max_ref = 1e-12_f64;
        for (i, d_ref) in dense.nodal_displacements.iter().enumerate() {
            let b = i * 6;
            for d in 0..6 {
                max_diff = max_diff.max((u_full[b + d] - d_ref[d]).abs());
                max_ref = max_ref.max(d_ref[d].abs());
            }
        }
        let rel_err = max_diff / max_ref;
        assert!(
            rel_err < 1e-6,
            "Nodal displacement mismatch vs dense: max_diff={max_diff:.3e}, rel_err={rel_err:.3e}"
        );
    }

    #[test]
    fn block_jacobi_handles_winkler_springs_and_zero_rhs() {
        let mut model = BimProject::sample_bimcraft_building().to_structural_model();
        if let Some(n) = model.nodes.first_mut() {
            n.spring_stiffness = [1.2e7, 1.2e7, 3.5e7, 1.5e6, 1.5e6, 1.0e6];
        }
        let sparse = assemble_sparse_system(&model).expect("Sparse assembly with springs must succeed");
        let res = solve_sparse_pcg(&sparse, &SparsePcgConfig::default()).expect("Solve with springs must succeed");
        assert!(res.converged);
        assert!(res.relative_residual < 1e-9);

        // Zero RHS model returns zero solution immediately.
        let mut zero_model = model;
        zero_model.loads.clear();
        let zero_sparse = assemble_sparse_system(&zero_model).expect("Zero-RHS assembly must succeed");
        let zero_res = solve_sparse_pcg(&zero_sparse, &SparsePcgConfig::default()).expect("Zero-RHS solve must succeed");
        assert!(zero_res.converged);
        assert_eq!(zero_res.iterations, 0);
        assert_eq!(zero_res.relative_residual, 0.0);
        assert!(zero_res.solution.iter().all(|&v| v == 0.0));
    }

    #[test]
    fn block_jacobi_detects_non_positive_definite_matrix() {
        // Construct a minimal 1-DOF model and negate stiffness to simulate non-SPD instability.
        let mut m = StructuralModel::new("spd_guard");
        m.nodes.push(Node3D {
            id: 1,
            x: 0.0,
            y: 0.0,
            z: 0.0,
            fixity: BoundaryFixity::fixed(),
            spring_stiffness: [0.0; 6],
        });
        m.nodes.push(Node3D {
            id: 2,
            x: 3.0,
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
        m.elements.push(Element3D {
            id: 1,
            name: "Axial-1".to_string(),
            start_node: 1,
            end_node: 2,
            element_type: ElementType::Truss3D,
            material: Material::steel_a36(),
            section: CrossSection::h_200x200(),
            end_releases: crate::core::model::FrameEndRelease::FixedFixed,
        });
        m.loads.push(NodalLoad {
            node_id: 2,
            fx: 50_000.0,
            fy: 0.0,
            fz: 0.0,
            mx: 0.0,
            my: 0.0,
            mz: 0.0,
        });

        let mut sys = assemble_sparse_system(&m).expect("Assembly must succeed");
        sys.k_free.values[0] = -1.0;
        assert!(solve_sparse_pcg(&sys, &SparsePcgConfig::default()).is_err());
    }
}
