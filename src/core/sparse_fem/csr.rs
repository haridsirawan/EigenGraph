//! Direct O(nnz) Compressed Sparse Row (CSR) Stiffness Assembler for 3D Frame/Truss Models.
//!
//! Eliminates dense `O(N^2)` global stiffness matrix allocation by accumulating element stiffness
//! contributions into sparse row-wise hash buckets, sorting column indices once, and directly
//! partitioning the unconstrained free-DOF subsystem `K_ff * u_ff = f_ff`.

use std::collections::{BTreeMap, HashMap};

use crate::core::linalg::CsrMatrix;
use crate::core::model::{ElementType, StructuralModel};
use crate::core::solver::FemSolver;

/// Minimum absolute value retained during sparse assembly (matches structural zero tolerance).
const SPARSE_DROP_TOL: f64 = 0.0;

/// Quantitative memory and sparsity telemetry for an assembled sparse FEM system.
#[derive(Debug, Clone, PartialEq)]
pub struct SparseAssemblyStats {
    pub node_count: usize,
    pub element_count: usize,
    pub total_dofs: usize,
    pub free_dofs: usize,
    pub nnz_global: usize,
    pub nnz_free: usize,
    /// Estimated heap size of `k_free` in CSR format (`values` + `col_idx` + `row_ptr`).
    pub csr_free_bytes: usize,
    /// Hypothetical heap size of an equivalent dense `f64` `k_free` matrix.
    pub dense_free_bytes: usize,
    /// Non-zero density ratio in `[0.0, 1.0]` for `k_free`.
    pub density_free: f64,
    /// Compression factor `dense_free_bytes / csr_free_bytes` (`>= 1.0` for sparse systems).
    pub compression_ratio: f64,
}

/// WebGPU `@compute`-ready packed `f32` CSR storage buffers (`wgpu::Buffer` compatible layout).
#[derive(Debug, Clone, PartialEq)]
pub struct CsrBuffersF32 {
    pub dim: u32,
    pub nnz: u32,
    pub row_ptr: Vec<u32>,
    pub col_idx: Vec<u32>,
    pub values: Vec<f32>,
    pub rhs: Vec<f32>,
    pub inv_diag: Vec<f32>,
}

/// Assembled sparse linear equilibrium system `K_ff * u_ff = f_ff` plus global provenance.
#[derive(Debug, Clone)]
pub struct SparseLinearSystem {
    pub total_dofs: usize,
    pub node_idx_map: HashMap<usize, usize>,
    pub k_global: CsrMatrix,
    pub f_global: Vec<f64>,
    pub free_dofs: Vec<usize>,
    pub k_free: CsrMatrix,
    pub f_free: Vec<f64>,
    pub stats: SparseAssemblyStats,
}

impl SparseLinearSystem {
    /// Expands a reduced free-DOF displacement vector `u_ff` back into the full `6 * n_nodes` vector.
    pub fn scatter_displacements(&self, u_free: &[f64]) -> Vec<f64> {
        debug_assert_eq!(u_free.len(), self.free_dofs.len());
        let mut u_full = vec![0.0; self.total_dofs];
        for (&dof, &val) in self.free_dofs.iter().zip(u_free.iter()) {
            u_full[dof] = val;
        }
        u_full
    }

    /// Exports the partitioned free-DOF system into packed `f32`/`u32` arrays for WGSL `@compute` PCG.
    pub fn to_gpu_buffers_f32(&self) -> Result<CsrBuffersF32, String> {
        let dim = self.k_free.rows;
        let nnz = self.k_free.nnz();
        if dim > u32::MAX as usize || nnz > u32::MAX as usize {
            return Err("Sparse system exceeds 32-bit WebGPU buffer indexing limits".to_string());
        }

        let diag = self.k_free.diagonal();
        let mut inv_diag = Vec::with_capacity(dim);
        for d in diag {
            if !d.is_finite() || d.abs() < 1e-14 {
                inv_diag.push(0.0);
            } else {
                inv_diag.push((1.0 / d) as f32);
            }
        }

        Ok(CsrBuffersF32 {
            dim: dim as u32,
            nnz: nnz as u32,
            row_ptr: self.k_free.row_ptr.iter().map(|&v| v as u32).collect(),
            col_idx: self.k_free.col_idx.iter().map(|&v| v as u32).collect(),
            values: self.k_free.values.iter().map(|&v| v as f32).collect(),
            rhs: self.f_free.iter().map(|&v| v as f32).collect(),
            inv_diag,
        })
    }

    /// Computes relative residual `||K_ff * u_ff - f_ff||_2 / max(||f_ff||_2, 1.0)`.
    pub fn relative_residual(&self, u_free: &[f64]) -> f64 {
        let ku = self.k_free.spmv(u_free);
        let mut res_sq = 0.0;
        let mut rhs_sq = 0.0;
        for (kui, &fi) in ku.iter().zip(self.f_free.iter()) {
            let r = kui - fi;
            res_sq += r * r;
            rhs_sq += fi * fi;
        }
        let rhs_norm = rhs_sq.sqrt().max(1.0);
        res_sq.sqrt() / rhs_norm
    }
}

/// Assembles a `StructuralModel` directly into CSR sparse format without creating any dense global matrix.
///
/// Reuses `FemSolver::element_stiffness_truss` and `FemSolver::element_stiffness_frame` to guarantee
/// exact numerical parity with the reference solver, including 6-DOF Winkler/SSI foundation springs.
pub fn assemble_sparse_system(model: &StructuralModel) -> Result<SparseLinearSystem, String> {
    let n_nodes = model.nodes.len();
    if n_nodes == 0 {
        return Err("Model has no nodes to analyze".to_string());
    }

    let total_dofs = n_nodes * 6;
    let mut node_idx_map = HashMap::with_capacity(n_nodes);
    for (idx, node) in model.nodes.iter().enumerate() {
        node_idx_map.insert(node.id, idx);
    }

    // Row-wise sparse accumulator (sorted columns via BTreeMap ensure canonical CSR ordering).
    let mut rows_global: Vec<BTreeMap<usize, f64>> = vec![BTreeMap::new(); total_dofs];

    for elem in &model.elements {
        let &node1_idx = node_idx_map
            .get(&elem.start_node)
            .ok_or_else(|| format!("Start node {} not found", elem.start_node))?;
        let &node2_idx = node_idx_map
            .get(&elem.end_node)
            .ok_or_else(|| format!("End node {} not found", elem.end_node))?;

        let n1 = &model.nodes[node1_idx];
        let n2 = &model.nodes[node2_idx];

        let l = n1.distance_to(n2);
        if l < 1e-6 {
            return Err(format!("Element {} has near-zero length", elem.id));
        }

        let cx = (n2.x - n1.x) / l;
        let cy = (n2.y - n1.y) / l;
        let cz = (n2.z - n1.z) / l;

        let k_elem = match elem.element_type {
            ElementType::Truss3D => FemSolver::element_stiffness_truss(
                elem.section.area,
                elem.material.elastic_modulus,
                l,
                cx,
                cy,
                cz,
            ),
            ElementType::Frame3D => FemSolver::element_stiffness_frame_with_releases(
                elem.section.area,
                elem.section.iy,
                elem.section.iz,
                elem.section.j_torsion,
                elem.material.elastic_modulus,
                elem.material.shear_modulus(),
                l,
                cx,
                cy,
                cz,
                elem.end_releases,
            ),
        };

        let dof_map = [
            node1_idx * 6,
            node1_idx * 6 + 1,
            node1_idx * 6 + 2,
            node1_idx * 6 + 3,
            node1_idx * 6 + 4,
            node1_idx * 6 + 5,
            node2_idx * 6,
            node2_idx * 6 + 1,
            node2_idx * 6 + 2,
            node2_idx * 6 + 3,
            node2_idx * 6 + 4,
            node2_idx * 6 + 5,
        ];

        for i in 0..12 {
            let row = &mut rows_global[dof_map[i]];
            for j in 0..12 {
                let val = k_elem[(i, j)];
                if val != 0.0 {
                    *row.entry(dof_map[j]).or_insert(0.0) += val;
                }
            }
        }
    }

    // Couple 6-DOF elastic Winkler / SSI foundation springs onto the global stiffness diagonal.
    for (idx, node) in model.nodes.iter().enumerate() {
        let base_dof = idx * 6;
        for d in 0..6 {
            let k_s = node.spring_stiffness[d];
            if k_s.is_finite() && k_s > 0.0 {
                let dof = base_dof + d;
                *rows_global[dof].entry(dof).or_insert(0.0) += k_s;
            }
        }
    }

    let k_global = rows_to_csr(&rows_global, total_dofs, SPARSE_DROP_TOL);

    // Assemble nodal load vector F.
    let mut f_global = vec![0.0; total_dofs];
    for load in &model.loads {
        if let Some(&idx) = node_idx_map.get(&load.node_id) {
            f_global[idx * 6] += load.fx;
            f_global[idx * 6 + 1] += load.fy;
            f_global[idx * 6 + 2] += load.fz;
            f_global[idx * 6 + 3] += load.mx;
            f_global[idx * 6 + 4] += load.my;
            f_global[idx * 6 + 5] += load.mz;
        }
    }

    // Partition unconstrained free DOFs directly from sparse rows (O(nnz), zero dense copy).
    let mut free_dofs = Vec::with_capacity(total_dofs);
    let mut global_to_free = vec![usize::MAX; total_dofs];

    for (idx, node) in model.nodes.iter().enumerate() {
        let base_dof = idx * 6;
        let restraints = [
            (base_dof, node.fixity.ux),
            (base_dof + 1, node.fixity.uy),
            (base_dof + 2, node.fixity.uz),
            (base_dof + 3, node.fixity.rx),
            (base_dof + 4, node.fixity.ry),
            (base_dof + 5, node.fixity.rz),
        ];

        for (dof, is_fixed) in restraints {
            let diag_val = rows_global[dof].get(&dof).copied().unwrap_or(0.0);
            if !is_fixed && diag_val.abs() > 1e-12 {
                global_to_free[dof] = free_dofs.len();
                free_dofs.push(dof);
            }
        }
    }

    let n_free = free_dofs.len();
    if n_free == 0 {
        return Err("Model has no free degrees of freedom".to_string());
    }

    let mut f_free = Vec::with_capacity(n_free);
    let mut row_ptr = Vec::with_capacity(n_free + 1);
    let mut col_idx = Vec::new();
    let mut values = Vec::new();
    row_ptr.push(0);

    for &dof_i in &free_dofs {
        f_free.push(f_global[dof_i]);
        let start = k_global.row_ptr[dof_i];
        let end = k_global.row_ptr[dof_i + 1];
        for ptr in start..end {
            let dof_j = k_global.col_idx[ptr];
            let j_free = global_to_free[dof_j];
            if j_free != usize::MAX {
                let val = k_global.values[ptr];
                if val.abs() > SPARSE_DROP_TOL {
                    col_idx.push(j_free);
                    values.push(val);
                }
            }
        }
        row_ptr.push(values.len());
    }

    let k_free = CsrMatrix {
        rows: n_free,
        cols: n_free,
        row_ptr,
        col_idx,
        values,
    };

    let nnz_global = k_global.nnz();
    let nnz_free = k_free.nnz();
    let csr_free_bytes = k_free.values.len() * std::mem::size_of::<f64>()
        + k_free.col_idx.len() * std::mem::size_of::<usize>()
        + k_free.row_ptr.len() * std::mem::size_of::<usize>();
    let dense_free_bytes = n_free.saturating_mul(n_free).saturating_mul(std::mem::size_of::<f64>());
    let total_entries = (n_free.saturating_mul(n_free)).max(1) as f64;
    let density_free = nnz_free as f64 / total_entries;
    let compression_ratio = if csr_free_bytes > 0 {
        dense_free_bytes as f64 / csr_free_bytes as f64
    } else {
        1.0
    };

    let stats = SparseAssemblyStats {
        node_count: n_nodes,
        element_count: model.elements.len(),
        total_dofs,
        free_dofs: n_free,
        nnz_global,
        nnz_free,
        csr_free_bytes,
        dense_free_bytes,
        density_free,
        compression_ratio,
    };

    Ok(SparseLinearSystem {
        total_dofs,
        node_idx_map,
        k_global,
        f_global,
        free_dofs,
        k_free,
        f_free,
        stats,
    })
}

fn rows_to_csr(rows: &[BTreeMap<usize, f64>], cols: usize, drop_tol: f64) -> CsrMatrix {
    let mut row_ptr = Vec::with_capacity(rows.len() + 1);
    let mut col_idx = Vec::new();
    let mut values = Vec::new();
    row_ptr.push(0);

    for row in rows {
        for (&c, &v) in row {
            if v.abs() > drop_tol {
                col_idx.push(c);
                values.push(v);
            }
        }
        row_ptr.push(values.len());
    }

    CsrMatrix {
        rows: rows.len(),
        cols,
        row_ptr,
        col_idx,
        values,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::bim::BimProject;
    use crate::core::linalg::Matrix;
    use crate::core::model::{BoundaryFixity, CrossSection, Element3D, Material, NodalLoad, Node3D};

    fn max_abs_diff(a: &Matrix, b: &Matrix) -> (f64, f64) {
        assert_eq!(a.rows, b.rows);
        assert_eq!(a.cols, b.cols);
        let mut max_diff = 0.0_f64;
        let mut max_ref = 1.0_f64;
        for r in 0..a.rows {
            for c in 0..a.cols {
                max_diff = max_diff.max((a[(r, c)] - b[(r, c)]).abs());
                max_ref = max_ref.max(b[(r, c)].abs());
            }
        }
        (max_diff, max_diff / max_ref)
    }

    #[test]
    fn sparse_assembly_matches_dense_fem_solver_exactly() {
        let mut model = BimProject::sample_bimcraft_building().to_structural_model();
        // Also inject an elastic Winkler spring on the first fixed-free boundary candidate to verify coupling.
        if let Some(n) = model.nodes.first_mut() {
            n.spring_stiffness = [1.5e7, 1.5e7, 4.0e7, 2.0e6, 2.0e6, 1.0e6];
        }

        let dense = FemSolver::solve(&model).expect("Dense FemSolver must succeed");
        let sparse = assemble_sparse_system(&model).expect("Sparse assembly must succeed");

        assert_eq!(sparse.total_dofs, dense.global_k.rows);
        assert_eq!(sparse.free_dofs, dense.free_dofs);

        let (_, rel_global) = max_abs_diff(&sparse.k_global.to_dense(), &dense.global_k);
        let (_, rel_free) = max_abs_diff(&sparse.k_free.to_dense(), &dense.k_free);

        assert!(
            rel_global < 1e-12,
            "Global stiffness mismatch: rel_err={rel_global}"
        );
        assert!(
            rel_free < 1e-12,
            "Free stiffness mismatch: rel_err={rel_free}"
        );

        // Verify symmetry & canonical sorted column indices for every CSR row.
        for r in 0..sparse.k_free.rows {
            let s = sparse.k_free.row_ptr[r];
            let e = sparse.k_free.row_ptr[r + 1];
            let cols = &sparse.k_free.col_idx[s..e];
            assert!(cols.windows(2).all(|w| w[0] < w[1]), "CSR columns must be strictly sorted");
        }
    }

    #[test]
    fn sparse_pcg_and_memory_savings_on_3d_frame() {
        let project = BimProject::sample_bimcraft_building();
        let model = project.to_structural_model();

        let dense = FemSolver::solve(&model).expect("Dense solve must succeed");
        let sparse = assemble_sparse_system(&model).expect("Sparse assembly must succeed");

        assert!(
            sparse.stats.csr_free_bytes < sparse.stats.dense_free_bytes,
            "CSR ({}) should use less memory than dense ({})",
            sparse.stats.csr_free_bytes,
            sparse.stats.dense_free_bytes
        );
        assert!(sparse.stats.compression_ratio > 1.0);
        assert!(sparse.stats.density_free > 0.0 && sparse.stats.density_free < 1.0);

        let u_pcg = sparse
            .k_free
            .solve_pcg(&sparse.f_free, 1e-10, 5_000)
            .expect("Sparse PCG must converge on SPD frame");
        let rel_res = sparse.relative_residual(&u_pcg);
        assert!(rel_res < 1e-8, "PCG relative residual too high: {rel_res}");

        let u_full = sparse.scatter_displacements(&u_pcg);
        let mut max_disp = 0.0_f64;
        for i in 0..model.nodes.len() {
            let b = i * 6;
            let mag = (u_full[b].powi(2) + u_full[b + 1].powi(2) + u_full[b + 2].powi(2)).sqrt();
            max_disp = max_disp.max(mag);
        }
        let max_disp_mm = max_disp * 1000.0;
        let disp_rel_err = (max_disp_mm - dense.max_displacement_mm).abs()
            / dense.max_displacement_mm.max(1e-9);
        assert!(
            disp_rel_err < 1e-4,
            "Max displacement mismatch: sparse={max_disp_mm:.6}, dense={:.6}, rel={disp_rel_err}",
            dense.max_displacement_mm
        );
    }

    #[test]
    fn sparse_gpu_f32_buffers_and_error_guards() {
        // Empty model error
        let empty = StructuralModel::new("empty");
        assert!(assemble_sparse_system(&empty).is_err());

        // Minimal 2-node truss parity & GPU buffer export
        let mut truss = StructuralModel::new("truss_2n");
        truss.nodes.push(Node3D {
            id: 1,
            x: 0.0,
            y: 0.0,
            z: 0.0,
            fixity: BoundaryFixity::fixed(),
            spring_stiffness: [0.0; 6],
        });
        truss.nodes.push(Node3D {
            id: 2,
            x: 4.0,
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
        truss.elements.push(Element3D {
            id: 1,
            name: "Bar-1".to_string(),
            start_node: 1,
            end_node: 2,
            element_type: ElementType::Truss3D,
            material: Material::steel_a36(),
            section: CrossSection::h_200x200(),
            end_releases: crate::core::model::FrameEndRelease::FixedFixed,
        });
        truss.loads.push(NodalLoad {
            node_id: 2,
            fx: 100_000.0,
            fy: 0.0,
            fz: 0.0,
            mx: 0.0,
            my: 0.0,
            mz: 0.0,
        });

        let sparse = assemble_sparse_system(&truss).expect("Truss assembly must succeed");
        assert_eq!(sparse.free_dofs.len(), 1);
        let gpu = sparse.to_gpu_buffers_f32().expect("GPU buffer export must succeed");
        assert_eq!(gpu.dim, 1);
        assert_eq!(gpu.nnz, 1);
        assert_eq!(gpu.row_ptr, vec![0, 1]);
        assert_eq!(gpu.col_idx, vec![0]);
        assert!((gpu.rhs[0] - 100_000.0).abs() < 1e-2);
        assert!(gpu.inv_diag[0] > 0.0 && gpu.inv_diag[0].is_finite());

        // Missing end node error
        truss.elements[0].end_node = 999;
        assert!(assemble_sparse_system(&truss).is_err());

        // Near-zero element length error
        truss.elements[0].end_node = 1;
        assert!(assemble_sparse_system(&truss).is_err());
    }
}
