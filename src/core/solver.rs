//! solver.rs — Linear Elastic Finite Element Analysis (FEA) & Stiffness Assembly Engine.

use crate::core::linalg::{CsrMatrix, Matrix};
use crate::core::model::{
    ElementType, FrameEndRelease, LoadCombination, LoadCombinationPreset, StructuralModel,
};
use crate::core::sparse_fem::{
    assemble_sparse_system, solve_sparse_pcg, SparseAssemblyStats, SparsePcgConfig,
};
use serde::{Deserialize, Serialize};

/// Free-DOF threshold at which `FemSolver::solve` automatically routes linear equilibrium
/// through the CSR Block-Jacobi PCG solver (falling back to dense Cholesky if needed).
pub const SPARSE_AUTO_DOF_THRESHOLD: usize = 360;

/// Zero-dense-allocation Finite Element Analysis result produced by `FemSolver::solve_sparse`.
#[derive(Debug, Clone)]
pub struct SparseAnalysisResult {
    pub nodal_displacements: Vec<[f64; 6]>,
    pub member_axial_forces: Vec<f64>,
    pub member_shear_forces: Vec<f64>,
    pub member_bending_moments: Vec<(f64, f64)>,
    pub member_capacities: Vec<f64>,
    pub member_utilizations: Vec<f64>,
    pub member_dcr_interactions: Vec<f64>,
    pub k_global: CsrMatrix,
    pub k_free: CsrMatrix,
    pub stats: SparseAssemblyStats,
    pub iterations: usize,
    pub relative_residual: f64,
    pub max_displacement_mm: f64,
    pub free_dofs: Vec<usize>,
}

/// Governing LRFD Load Combination Envelope Result for a single structural member
#[derive(Debug, Clone)]
pub struct MemberEnvelopeResult {
    pub member_id: usize,
    pub member_name: String,
    pub max_tension_n: f64,
    pub max_compression_n: f64,
    pub max_shear_n: f64,
    pub max_moment_nm: f64,
    pub governing_dcr: f64,
    pub governing_combination: String,
}

/// Complete Multi-Load Combination Envelope Analysis Result (SNI 1727:2020 / ASCE 7-22)
#[derive(Debug, Clone)]
pub struct EnvelopeAnalysisResult {
    pub combinations_evaluated: usize,
    pub max_envelope_displacement_mm: f64,
    pub governing_system_combination: String,
    pub member_envelopes: Vec<MemberEnvelopeResult>,
}

/// Result of a completed Finite Element Analysis
#[derive(Debug, Clone)]
pub struct AnalysisResult {
    /// Nodal Displacements (6 DOFs per node: [ux, uy, uz, rx, ry, rz])
    pub nodal_displacements: Vec<[f64; 6]>,
    /// Member internal axial forces in Newtons (Positive = Tension, Negative = Compression)
    pub member_axial_forces: Vec<f64>,
    /// Member internal shear forces in Newtons: V_max = max(|Vy|, |Vz|)
    pub member_shear_forces: Vec<f64>,
    /// Member internal bending moments in N.m: (max |My|, max |Mz|)
    pub member_bending_moments: Vec<(f64, f64)>,
    /// Member capacity in Newtons
    pub member_capacities: Vec<f64>,
    /// Member axial utilization ratio U = |N| / (phi * Pn)
    pub member_utilizations: Vec<f64>,
    /// AISC 360-16 / SNI 1729:2020 Combined P-M-V Interaction Ratio
    pub member_dcr_interactions: Vec<f64>,
    /// Global stiffness matrix (assembled)
    pub global_k: Matrix,
    /// Partitioned Free-DOF Stiffness Matrix K_ff
    pub k_free: Matrix,
    /// Maximum nodal displacement magnitude in mm
    pub max_displacement_mm: f64,
    /// Indices of unconstrained degrees of freedom
    pub free_dofs: Vec<usize>,
}

pub struct FemSolver;

impl FemSolver {
    /// Solves the linear elastic equilibrium of a StructuralModel
    pub fn solve(model: &StructuralModel) -> Result<AnalysisResult, String> {
        let n_nodes = model.nodes.len();
        if n_nodes == 0 {
            return Err("Model has no nodes to analyze".to_string());
        }

        let dofs_per_node = 6;
        let total_dofs = n_nodes * dofs_per_node;

        // O(1) Node ID -> Index lookup table
        let mut node_idx_map = std::collections::HashMap::with_capacity(n_nodes);
        for (idx, node) in model.nodes.iter().enumerate() {
            node_idx_map.insert(node.id, idx);
        }

        // 1. Assemble Global Stiffness Matrix K
        let mut k_global = Matrix::zeros(total_dofs, total_dofs);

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
                ElementType::Truss3D => Self::element_stiffness_truss(elem.section.area, elem.material.elastic_modulus, l, cx, cy, cz),
                ElementType::Frame3D => Self::element_stiffness_frame_with_releases(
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
                node1_idx * 6, node1_idx * 6 + 1, node1_idx * 6 + 2, node1_idx * 6 + 3, node1_idx * 6 + 4, node1_idx * 6 + 5,
                node2_idx * 6, node2_idx * 6 + 1, node2_idx * 6 + 2, node2_idx * 6 + 3, node2_idx * 6 + 4, node2_idx * 6 + 5,
            ];

            for i in 0..12 {
                for j in 0..12 {
                    k_global[(dof_map[i], dof_map[j])] += k_elem[(i, j)];
                }
            }
        }

        // 1b. Assemble 6-DOF Elastic Winkler / SSI Foundation Springs onto Global Stiffness Diagonal
        for (idx, node) in model.nodes.iter().enumerate() {
            let base_dof = idx * 6;
            for d in 0..6 {
                let k_s = node.spring_stiffness[d];
                if k_s.is_finite() && k_s > 0.0 {
                    k_global[(base_dof + d, base_dof + d)] += k_s;
                }
            }
        }

        // 2. Assemble Load Vector F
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

        // 3. Partition Free Degrees of Freedom (K_ff * u_ff = F_f)
        let mut free_dofs = Vec::new();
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
                if !is_fixed && k_global[(dof, dof)].abs() > 1e-12 {
                    free_dofs.push(dof);
                }
            }
        }

        let n_free = free_dofs.len();
        if n_free == 0 {
            return Err("Model has no free degrees of freedom".to_string());
        }

        let mut k_ff = Matrix::zeros(n_free, n_free);
        let mut f_ff = vec![0.0; n_free];

        for (i_f, &dof_i) in free_dofs.iter().enumerate() {
            f_ff[i_f] = f_global[dof_i];
            for (j_f, &dof_j) in free_dofs.iter().enumerate() {
                k_ff[(i_f, j_f)] = k_global[(dof_i, dof_j)];
            }
        }

        // 4. Solve K_ff * u_ff = F_ff (auto-routes large systems through CSR Block-Jacobi PCG)
        let u_ff = if n_free >= SPARSE_AUTO_DOF_THRESHOLD {
            let sparse_attempt = assemble_sparse_system(model)
                .and_then(|sys| solve_sparse_pcg(&sys, &SparsePcgConfig::default()));
            match sparse_attempt {
                Ok(res) if res.converged && res.relative_residual <= 1e-7 => res.solution,
                _ => k_ff.solve_spd(&f_ff).ok_or_else(|| {
                    "Stiffness matrix is singular. The structure contains an unconstrained kinematic mechanism.".to_string()
                })?,
            }
        } else {
            k_ff.solve_spd(&f_ff).ok_or_else(|| {
                "Stiffness matrix is singular. The structure contains an unconstrained kinematic mechanism.".to_string()
            })?
        };

        let mut u_vec = vec![0.0; total_dofs];
        for (i_f, &dof_i) in free_dofs.iter().enumerate() {
            u_vec[dof_i] = u_ff[i_f];
        }

        // 5. Post-Process Displacements
        let mut nodal_displacements = Vec::new();
        let mut max_disp: f64 = 0.0;
        for i in 0..n_nodes {
            let base = i * 6;
            let disp = [
                u_vec[base],
                u_vec[base + 1],
                u_vec[base + 2],
                u_vec[base + 3],
                u_vec[base + 4],
                u_vec[base + 5],
            ];
            let mag = (disp[0] * disp[0] + disp[1] * disp[1] + disp[2] * disp[2]).sqrt();
            max_disp = max_disp.max(mag);
            nodal_displacements.push(disp);
        }

        // 6. Post-Process Member Internal Forces, Moments & AISC P-M-V Interactions
        let (
            member_axial_forces,
            member_capacities,
            member_utilizations,
            member_shear_forces,
            member_bending_moments,
            member_dcr_interactions,
        ) = Self::post_process_member_forces(model, &node_idx_map, &nodal_displacements);

        Ok(AnalysisResult {
            nodal_displacements,
            member_axial_forces,
            member_shear_forces,
            member_bending_moments,
            member_capacities,
            member_utilizations,
            member_dcr_interactions,
            global_k: k_global,
            k_free: k_ff,
            max_displacement_mm: max_disp * 1000.0,
            free_dofs,
        })
    }

    /// Zero-dense-allocation linear elastic FEA using direct CSR assembly and nodal 6x6 Block-Jacobi PCG.
    pub fn solve_sparse(
        model: &StructuralModel,
        config: &SparsePcgConfig,
    ) -> Result<SparseAnalysisResult, String> {
        let sparse = assemble_sparse_system(model)?;
        let pcg = solve_sparse_pcg(&sparse, config)?;
        if !pcg.converged {
            return Err(format!(
                "Sparse PCG failed to converge after {} iterations (relative residual {:.3e})",
                pcg.iterations, pcg.relative_residual
            ));
        }

        let u_vec = sparse.scatter_displacements(&pcg.solution);
        let n_nodes = model.nodes.len();
        let mut nodal_displacements = Vec::with_capacity(n_nodes);
        let mut max_disp: f64 = 0.0;
        for i in 0..n_nodes {
            let base = i * 6;
            let disp = [
                u_vec[base],
                u_vec[base + 1],
                u_vec[base + 2],
                u_vec[base + 3],
                u_vec[base + 4],
                u_vec[base + 5],
            ];
            let mag = (disp[0] * disp[0] + disp[1] * disp[1] + disp[2] * disp[2]).sqrt();
            max_disp = max_disp.max(mag);
            nodal_displacements.push(disp);
        }

        let (
            member_axial_forces,
            member_capacities,
            member_utilizations,
            member_shear_forces,
            member_bending_moments,
            member_dcr_interactions,
        ) = Self::post_process_member_forces(model, &sparse.node_idx_map, &nodal_displacements);

        Ok(SparseAnalysisResult {
            nodal_displacements,
            member_axial_forces,
            member_shear_forces,
            member_bending_moments,
            member_capacities,
            member_utilizations,
            member_dcr_interactions,
            k_global: sparse.k_global,
            k_free: sparse.k_free,
            stats: sparse.stats,
            iterations: pcg.iterations,
            relative_residual: pcg.relative_residual,
            max_displacement_mm: max_disp * 1000.0,
            free_dofs: sparse.free_dofs,
        })
    }

    /// Convenience wrapper invoking `FemSolver::solve_sparse` with default Block-Jacobi PCG settings.
    pub fn solve_sparse_default(model: &StructuralModel) -> Result<SparseAnalysisResult, String> {
        Self::solve_sparse(model, &SparsePcgConfig::default())
    }

    fn post_process_member_forces(
        model: &StructuralModel,
        node_idx_map: &std::collections::HashMap<usize, usize>,
        nodal_displacements: &[[f64; 6]],
    ) -> (
        Vec<f64>,
        Vec<f64>,
        Vec<f64>,
        Vec<f64>,
        Vec<(f64, f64)>,
        Vec<f64>,
    ) {
        let mut member_axial_forces = Vec::with_capacity(model.elements.len());
        let mut member_capacities = Vec::with_capacity(model.elements.len());
        let mut member_utilizations = Vec::with_capacity(model.elements.len());
        let mut member_shear_forces = Vec::with_capacity(model.elements.len());
        let mut member_bending_moments = Vec::with_capacity(model.elements.len());
        let mut member_dcr_interactions = Vec::with_capacity(model.elements.len());

        for elem in &model.elements {
            let n1_idx = node_idx_map[&elem.start_node];
            let n2_idx = node_idx_map[&elem.end_node];
            let n1 = &model.nodes[n1_idx];
            let n2 = &model.nodes[n2_idx];

            let l = n1.distance_to(n2);
            let cx = (n2.x - n1.x) / l;
            let cy = (n2.y - n1.y) / l;
            let cz = (n2.z - n1.z) / l;

            let u1 = &nodal_displacements[n1_idx];
            let u2 = &nodal_displacements[n2_idx];

            let delta = (u2[0] - u1[0]) * cx + (u2[1] - u1[1]) * cy + (u2[2] - u1[2]) * cz;
            let axial_force = (elem.material.elastic_modulus * elem.section.area / l) * delta;
            let axial_capacity = 0.90 * elem.section.area * elem.material.yield_strength;
            let p_ratio = (axial_force.abs() / (axial_capacity + 1e-12)).min(2.0);

            let (max_my, max_mz, max_v, dcr) = match elem.element_type {
                ElementType::Truss3D => (0.0, 0.0, 0.0, p_ratio),
                ElementType::Frame3D => {
                    let e = elem.material.elastic_modulus;
                    let fy = elem.material.yield_strength;
                    let iy = elem.section.iy;
                    let iz = elem.section.iz;

                    let r = Self::frame_rotation_3x3(cx, cy, cz);
                    let du_g = [u2[0] - u1[0], u2[1] - u1[1], u2[2] - u1[2]];
                    let delta_vy = r[1][0] * du_g[0] + r[1][1] * du_g[1] + r[1][2] * du_g[2];
                    let delta_vz = r[2][0] * du_g[0] + r[2][1] * du_g[1] + r[2][2] * du_g[2];

                    let theta1y = r[1][0] * u1[3] + r[1][1] * u1[4] + r[1][2] * u1[5];
                    let theta2y = r[1][0] * u2[3] + r[1][1] * u2[4] + r[1][2] * u2[5];
                    let theta1z = r[2][0] * u1[3] + r[2][1] * u1[4] + r[2][2] * u1[5];
                    let theta2z = r[2][0] * u2[3] + r[2][1] * u2[4] + r[2][2] * u2[5];

                    let (mz1, mz2, my1, my2) = match elem.end_releases {
                        FrameEndRelease::FixedFixed => (
                            (2.0 * e * iz / l) * (2.0 * theta1z + theta2z - (3.0 * delta_vy / l)),
                            (2.0 * e * iz / l) * (theta1z + 2.0 * theta2z - (3.0 * delta_vy / l)),
                            (2.0 * e * iy / l) * (2.0 * theta1y + theta2y + (3.0 * delta_vz / l)),
                            (2.0 * e * iy / l) * (theta1y + 2.0 * theta2y + (3.0 * delta_vz / l)),
                        ),
                        FrameEndRelease::PinnedStart => (
                            0.0,
                            (3.0 * e * iz / l) * (theta2z - delta_vy / l),
                            0.0,
                            (3.0 * e * iy / l) * (theta2y + delta_vz / l),
                        ),
                        FrameEndRelease::PinnedEnd => (
                            (3.0 * e * iz / l) * (theta1z - delta_vy / l),
                            0.0,
                            (3.0 * e * iy / l) * (theta1y + delta_vz / l),
                            0.0,
                        ),
                        FrameEndRelease::PinnedBoth => (0.0, 0.0, 0.0, 0.0),
                    };

                    let max_mz = mz1.abs().max(mz2.abs());
                    let max_my = my1.abs().max(my2.abs());
                    let max_v = ((mz1 + mz2).abs() / l).max((my1 + my2).abs() / l);

                    let c_depth = (elem.section.depth / 2.0).max(0.01);
                    let c_width = (elem.section.width / 2.0).max(0.01);
                    let mpz = 0.90 * (1.15 * iz / c_depth) * fy;
                    let mpy = 0.90 * (1.15 * iy / c_width) * fy;

                    let mz_ratio = max_mz / (mpz + 1e-12);
                    let my_ratio = max_my / (mpy + 1e-12);

                    let dcr_comb = if p_ratio >= 0.20 {
                        p_ratio + (8.0 / 9.0) * (mz_ratio + my_ratio)
                    } else {
                        (p_ratio / 2.0) + (mz_ratio + my_ratio)
                    };

                    (max_my, max_mz, max_v, dcr_comb.min(2.0))
                }
            };

            member_axial_forces.push(axial_force);
            member_capacities.push(axial_capacity);
            member_utilizations.push(p_ratio);
            member_shear_forces.push(max_v);
            member_bending_moments.push((max_my, max_mz));
            member_dcr_interactions.push(dcr);
        }

        (
            member_axial_forces,
            member_capacities,
            member_utilizations,
            member_shear_forces,
            member_bending_moments,
            member_dcr_interactions,
        )
    }

    pub(crate) fn element_stiffness_truss(area: f64, e: f64, l: f64, cx: f64, cy: f64, cz: f64) -> Matrix {
        let k_axial = (e * area) / l;
        let mut k = Matrix::zeros(12, 12);

        let t = [cx, cy, cz];
        for i in 0..3 {
            for j in 0..3 {
                let val = k_axial * t[i] * t[j];
                k[(i, j)] += val;
                k[(i + 6, j + 6)] += val;
                k[(i, j + 6)] -= val;
                k[(i + 6, j)] -= val;
            }
        }
        k
    }

    /// Constructs the 3x3 orthogonal direction cosine matrix R mapping global (X, Y, Z) vectors
    /// into local member coordinates (x_axial, y_major, z_minor).
    pub fn frame_rotation_3x3(cx: f64, cy: f64, cz: f64) -> [[f64; 3]; 3] {
        let c_xy = (cx * cx + cy * cy).sqrt();
        if c_xy < 1e-5 {
            // Member is vertical along global Z-axis
            let sign = if cz >= 0.0 { 1.0 } else { -1.0 };
            [
                [0.0, 0.0, sign],
                [0.0, 1.0, 0.0],
                [-sign, 0.0, 0.0],
            ]
        } else {
            [
                [cx, cy, cz],
                [-cy / c_xy, cx / c_xy, 0.0],
                [-cx * cz / c_xy, -cy * cz / c_xy, c_xy],
            ]
        }
    }

    #[allow(dead_code, clippy::too_many_arguments)]
    pub(crate) fn element_stiffness_frame(
        area: f64, iy: f64, iz: f64, j_tor: f64,
        e: f64, g: f64, l: f64,
        cx: f64, cy: f64, cz: f64
    ) -> Matrix {
        Self::element_stiffness_frame_with_releases(
            area,
            iy,
            iz,
            j_tor,
            e,
            g,
            l,
            cx,
            cy,
            cz,
            FrameEndRelease::FixedFixed,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn element_stiffness_frame_with_releases(
        area: f64,
        iy: f64,
        iz: f64,
        j_tor: f64,
        e: f64,
        g: f64,
        l: f64,
        cx: f64,
        cy: f64,
        cz: f64,
        releases: FrameEndRelease,
    ) -> Matrix {
        let mut k_local = Matrix::zeros(12, 12);

        let k_ea = (e * area) / l;
        let k_gj = (g * j_tor) / l;

        let l2 = l * l;
        let l3 = l2 * l;

        let k_12eiz = (12.0 * e * iz) / l3;
        let k_6eiz = (6.0 * e * iz) / l2;
        let k_4eiz = (4.0 * e * iz) / l;
        let k_2eiz = (2.0 * e * iz) / l;
        let k_3eiz_l3 = (3.0 * e * iz) / l3;
        let k_3eiz_l2 = (3.0 * e * iz) / l2;
        let k_3eiz_l = (3.0 * e * iz) / l;

        let k_12eiy = (12.0 * e * iy) / l3;
        let k_6eiy = (6.0 * e * iy) / l2;
        let k_4eiy = (4.0 * e * iy) / l;
        let k_2eiy = (2.0 * e * iy) / l;
        let k_3eiy_l3 = (3.0 * e * iy) / l3;
        let k_3eiy_l2 = (3.0 * e * iy) / l2;
        let k_3eiy_l = (3.0 * e * iy) / l;

        // 1. Axial stiffness (u_x1, u_x2 -> indices 0, 6)
        k_local[(0, 0)] = k_ea;
        k_local[(0, 6)] = -k_ea;
        k_local[(6, 0)] = -k_ea;
        k_local[(6, 6)] = k_ea;

        // 2. Saint-Venant Torsional stiffness (theta_x1, theta_x2 -> indices 3, 9)
        let reg_tor = k_gj * 1e-3 + 1.0;
        k_local[(3, 3)] = k_gj + reg_tor;
        k_local[(3, 9)] = -k_gj;
        k_local[(9, 3)] = -k_gj;
        k_local[(9, 9)] = k_gj + reg_tor;

        // 3. Major-axis bending in local x-y plane (u_y1, theta_z1, u_y2, theta_z2 -> indices 1, 5, 7, 11)
        let reg_rz = k_4eiz * 1e-3;
        match releases {
            FrameEndRelease::FixedFixed => {
                k_local[(1, 1)] = k_12eiz;
                k_local[(1, 5)] = k_6eiz;
                k_local[(1, 7)] = -k_12eiz;
                k_local[(1, 11)] = k_6eiz;

                k_local[(5, 1)] = k_6eiz;
                k_local[(5, 5)] = k_4eiz + reg_rz;
                k_local[(5, 7)] = -k_6eiz;
                k_local[(5, 11)] = k_2eiz;

                k_local[(7, 1)] = -k_12eiz;
                k_local[(7, 5)] = -k_6eiz;
                k_local[(7, 7)] = k_12eiz;
                k_local[(7, 11)] = -k_6eiz;

                k_local[(11, 1)] = k_6eiz;
                k_local[(11, 5)] = k_2eiz;
                k_local[(11, 7)] = -k_6eiz;
                k_local[(11, 11)] = k_4eiz + reg_rz;
            }
            FrameEndRelease::PinnedStart => {
                // Static condensation with M_z1 = 0
                k_local[(1, 1)] = k_3eiz_l3;
                k_local[(1, 7)] = -k_3eiz_l3;
                k_local[(1, 11)] = k_3eiz_l2;

                k_local[(5, 5)] = k_4eiz * 1e-6;

                k_local[(7, 1)] = -k_3eiz_l3;
                k_local[(7, 7)] = k_3eiz_l3;
                k_local[(7, 11)] = -k_3eiz_l2;

                k_local[(11, 1)] = k_3eiz_l2;
                k_local[(11, 7)] = -k_3eiz_l2;
                k_local[(11, 11)] = k_3eiz_l + reg_rz;
            }
            FrameEndRelease::PinnedEnd => {
                // Static condensation with M_z2 = 0
                k_local[(1, 1)] = k_3eiz_l3;
                k_local[(1, 5)] = k_3eiz_l2;
                k_local[(1, 7)] = -k_3eiz_l3;

                k_local[(5, 1)] = k_3eiz_l2;
                k_local[(5, 5)] = k_3eiz_l + reg_rz;
                k_local[(5, 7)] = -k_3eiz_l2;

                k_local[(7, 1)] = -k_3eiz_l3;
                k_local[(7, 5)] = -k_3eiz_l2;
                k_local[(7, 7)] = k_3eiz_l3;

                k_local[(11, 11)] = k_4eiz * 1e-6;
            }
            FrameEndRelease::PinnedBoth => {
                // Static condensation with M_z1 = M_z2 = 0 (tiny SPD stabilization only)
                k_local[(1, 1)] = k_12eiz * 1e-5;
                k_local[(1, 7)] = -k_12eiz * 1e-5;
                k_local[(7, 1)] = -k_12eiz * 1e-5;
                k_local[(7, 7)] = k_12eiz * 1e-5;
                k_local[(5, 5)] = k_4eiz * 1e-5;
                k_local[(11, 11)] = k_4eiz * 1e-5;
            }
        }

        // 4. Minor-axis bending in local x-z plane (u_z1, theta_y1, u_z2, theta_y2 -> indices 2, 4, 8, 10)
        let reg_ry = k_4eiy * 1e-3;
        match releases {
            FrameEndRelease::FixedFixed => {
                k_local[(2, 2)] = k_12eiy;
                k_local[(2, 4)] = -k_6eiy;
                k_local[(2, 8)] = -k_12eiy;
                k_local[(2, 10)] = -k_6eiy;

                k_local[(4, 2)] = -k_6eiy;
                k_local[(4, 4)] = k_4eiy + reg_ry;
                k_local[(4, 8)] = k_6eiy;
                k_local[(4, 10)] = k_2eiy;

                k_local[(8, 2)] = -k_12eiy;
                k_local[(8, 4)] = k_6eiy;
                k_local[(8, 8)] = k_12eiy;
                k_local[(8, 10)] = k_6eiy;

                k_local[(10, 2)] = -k_6eiy;
                k_local[(10, 4)] = k_2eiy;
                k_local[(10, 8)] = k_6eiy;
                k_local[(10, 10)] = k_4eiy + reg_ry;
            }
            FrameEndRelease::PinnedStart => {
                // Static condensation with M_y1 = 0
                k_local[(2, 2)] = k_3eiy_l3;
                k_local[(2, 8)] = -k_3eiy_l3;
                k_local[(2, 10)] = -k_3eiy_l2;

                k_local[(4, 4)] = k_4eiy * 1e-6;

                k_local[(8, 2)] = -k_3eiy_l3;
                k_local[(8, 8)] = k_3eiy_l3;
                k_local[(8, 10)] = k_3eiy_l2;

                k_local[(10, 2)] = -k_3eiy_l2;
                k_local[(10, 8)] = k_3eiy_l2;
                k_local[(10, 10)] = k_3eiy_l + reg_ry;
            }
            FrameEndRelease::PinnedEnd => {
                // Static condensation with M_y2 = 0
                k_local[(2, 2)] = k_3eiy_l3;
                k_local[(2, 4)] = -k_3eiy_l2;
                k_local[(2, 8)] = -k_3eiy_l3;

                k_local[(4, 2)] = -k_3eiy_l2;
                k_local[(4, 4)] = k_3eiy_l + reg_ry;
                k_local[(4, 8)] = k_3eiy_l2;

                k_local[(8, 2)] = -k_3eiy_l3;
                k_local[(8, 4)] = k_3eiy_l2;
                k_local[(8, 8)] = k_3eiy_l3;

                k_local[(10, 10)] = k_4eiy * 1e-6;
            }
            FrameEndRelease::PinnedBoth => {
                // Static condensation with M_y1 = M_y2 = 0 (tiny SPD stabilization only)
                k_local[(2, 2)] = k_12eiy * 1e-5;
                k_local[(2, 8)] = -k_12eiy * 1e-5;
                k_local[(8, 2)] = -k_12eiy * 1e-5;
                k_local[(8, 8)] = k_12eiy * 1e-5;
                k_local[(4, 4)] = k_4eiy * 1e-5;
                k_local[(10, 10)] = k_4eiy * 1e-5;
            }
        }

        // 5. Orthogonal 3D transformation K_global = T^T * K_local * T
        let r = Self::frame_rotation_3x3(cx, cy, cz);
        let mut t_mat = Matrix::zeros(12, 12);
        for block in 0..4 {
            let base = block * 3;
            for i in 0..3 {
                for j in 0..3 {
                    t_mat[(base + i, base + j)] = r[i][j];
                }
            }
        }

        let kt = k_local.mul(&t_mat);
        t_mat.transpose().mul(&kt)
    }

    /// Computes exact nodal support reactions (`R = K*u - F` for fixed DOFs, `k_s * u` for
    /// elastic Winkler springs) from a completed linear [`AnalysisResult`].
    pub fn compute_support_reactions(
        model: &StructuralModel,
        res: &AnalysisResult,
    ) -> Vec<SupportReactionVector> {
        let n_nodes = model.nodes.len();
        let mut node_idx_map = std::collections::HashMap::with_capacity(n_nodes);
        for (idx, n) in model.nodes.iter().enumerate() {
            node_idx_map.insert(n.id, idx);
        }

        let mut f_global = vec![0.0_f64; n_nodes * 6];
        for ld in &model.loads {
            if let Some(&idx) = node_idx_map.get(&ld.node_id) {
                f_global[idx * 6] += ld.fx;
                f_global[idx * 6 + 1] += ld.fy;
                f_global[idx * 6 + 2] += ld.fz;
                f_global[idx * 6 + 3] += ld.mx;
                f_global[idx * 6 + 4] += ld.my;
                f_global[idx * 6 + 5] += ld.mz;
            }
        }

        let mut u_flat = vec![0.0_f64; n_nodes * 6];
        for (idx, disp) in res.nodal_displacements.iter().enumerate() {
            let base = idx * 6;
            for d in 0..6 {
                u_flat[base + d] = disp[d];
            }
        }

        let mut reactions = Vec::new();
        for (idx, node) in model.nodes.iter().enumerate() {
            if node.fixity.is_free() && !node.has_springs() {
                continue;
            }
            let base = idx * 6;
            let mut r_dof = [0.0_f64; 6];
            for d in 0..6 {
                let is_restrained = match d {
                    0 => node.fixity.ux,
                    1 => node.fixity.uy,
                    2 => node.fixity.uz,
                    3 => node.fixity.rx,
                    4 => node.fixity.ry,
                    5 => node.fixity.rz,
                    _ => false,
                };
                if is_restrained {
                    let mut ku = 0.0_f64;
                    for j in 0..(n_nodes * 6) {
                        ku += res.global_k[(base + d, j)] * u_flat[j];
                    }
                    r_dof[d] = ku - f_global[base + d];
                } else if node.spring_stiffness[d].is_finite() && node.spring_stiffness[d] > 0.0 {
                    r_dof[d] = node.spring_stiffness[d] * u_flat[base + d];
                }
            }
            let resultant_n =
                (r_dof[0] * r_dof[0] + r_dof[1] * r_dof[1] + r_dof[2] * r_dof[2]).sqrt();
            reactions.push(SupportReactionVector {
                node_id: node.id,
                pos_m: [node.x, node.y, node.z],
                force_n: [r_dof[0], r_dof[1], r_dof[2]],
                moment_nm: [r_dof[3], r_dof[4], r_dof[5]],
                resultant_n,
            });
        }
        reactions
    }

    /// Evaluates the Governing LRFD Load Combination Envelope (SNI 1727:2020 / ASCE 7-22)
    /// across all specified load combinations without re-assembling or re-factoring K_ff.
    pub fn solve_lrfd_envelope(
        model: &StructuralModel,
        combinations: &[LoadCombination],
    ) -> Result<EnvelopeAnalysisResult, String> {
        Ok(Self::solve_lrfd_envelope_with_base(model, combinations)?.0)
    }

    /// Same as [`Self::solve_lrfd_envelope`], additionally returning the underlying linear
    /// [`AnalysisResult`] so downstream audits reuse `K_ff`, `u`, and support reactions at zero
    /// extra solve cost.
    pub fn solve_lrfd_envelope_with_base(
        model: &StructuralModel,
        combinations: &[LoadCombination],
    ) -> Result<(EnvelopeAnalysisResult, AnalysisResult), String> {
        let base_res = Self::solve(model)?;
        let combos = if combinations.is_empty() {
            LoadCombination::standard_sni_1727_lrfd()
        } else {
            combinations.to_vec()
        };

        let m = model.elements.len();
        let mut member_envelopes: Vec<MemberEnvelopeResult> = model
            .elements
            .iter()
            .map(|e| MemberEnvelopeResult {
                member_id: e.id,
                member_name: e.name.clone(),
                max_tension_n: 0.0,
                max_compression_n: 0.0,
                max_shear_n: 0.0,
                max_moment_nm: 0.0,
                governing_dcr: 0.0,
                governing_combination: String::new(),
            })
            .collect();

        let mut max_envelope_displacement_mm = 0.0;
        let mut governing_system_combination = String::new();

        for combo in &combos {
            let mult = combo.effective_load_multiplier();
            let combo_disp = base_res.max_displacement_mm * mult;
            if combo_disp > max_envelope_displacement_mm {
                max_envelope_displacement_mm = combo_disp;
                governing_system_combination = combo.name.clone();
            }

            for i in 0..m {
                let f_axial = base_res.member_axial_forces[i] * mult;
                let v_shear = base_res.member_shear_forces[i] * mult;
                let (my, mz) = base_res.member_bending_moments[i];
                let m_tot = (my.max(mz)) * mult;
                let dcr = (base_res.member_dcr_interactions[i] * mult).min(2.0);

                let env = &mut member_envelopes[i];
                if f_axial > env.max_tension_n {
                    env.max_tension_n = f_axial;
                }
                if f_axial < -env.max_compression_n {
                    env.max_compression_n = -f_axial;
                }
                if v_shear > env.max_shear_n {
                    env.max_shear_n = v_shear;
                }
                if m_tot > env.max_moment_nm {
                    env.max_moment_nm = m_tot;
                }
                if dcr >= env.governing_dcr {
                    env.governing_dcr = dcr;
                    env.governing_combination = combo.name.clone();
                }
            }
        }

        Ok((
            EnvelopeAnalysisResult {
                combinations_evaluated: combos.len(),
                max_envelope_displacement_mm,
                governing_system_combination,
                member_envelopes,
            },
            base_res,
        ))
    }

    /// Clones `model` and scales its nodal gravity (`fy`) and lateral (`fx, fz, moments`) loads
    /// according to the selected SNI 1727:2020 / ASCE 7-22 LRFD load combination preset.
    pub fn scale_model_for_combination(
        model: &StructuralModel,
        combo: LoadCombinationPreset,
    ) -> StructuralModel {
        let (grav_f, lat_f) = combo.gravity_and_lateral_factors();
        let mut scaled = model.clone();
        for ld in &mut scaled.loads {
            ld.fy *= grav_f;
            ld.fx *= lat_f;
            ld.fz *= lat_f;
            ld.mx *= lat_f;
            ld.my *= lat_f;
            ld.mz *= lat_f;
        }
        scaled
    }

    fn solve_single_combo_force_diagrams(
        model: &StructuralModel,
        combo: LoadCombinationPreset,
    ) -> Result<StructuralForceDiagramSnapshot, String> {
        let scaled = Self::scale_model_for_combination(model, combo);
        let res = Self::solve(&scaled)?;

        let n_nodes = scaled.nodes.len();
        let mut node_idx_map = std::collections::HashMap::with_capacity(n_nodes);
        for (idx, n) in scaled.nodes.iter().enumerate() {
            node_idx_map.insert(n.id, idx);
        }

        // Reconstruct applied load vector F_global for exact reaction equilibrium R = K*u - F.
        let mut f_global = vec![0.0_f64; n_nodes * 6];
        for ld in &scaled.loads {
            if let Some(&idx) = node_idx_map.get(&ld.node_id) {
                f_global[idx * 6] += ld.fx;
                f_global[idx * 6 + 1] += ld.fy;
                f_global[idx * 6 + 2] += ld.fz;
                f_global[idx * 6 + 3] += ld.mx;
                f_global[idx * 6 + 4] += ld.my;
                f_global[idx * 6 + 5] += ld.mz;
            }
        }

        let mut u_flat = vec![0.0_f64; n_nodes * 6];
        for (idx, disp) in res.nodal_displacements.iter().enumerate() {
            let base = idx * 6;
            for d in 0..6 {
                u_flat[base + d] = disp[d];
            }
        }

        let reactions = Self::compute_support_reactions(&scaled, &res);
        let total_vertical_reaction_kn: f64 = reactions.iter().map(|r| r.force_n[1] * 0.001).sum();
        let sum_rx: f64 = reactions.iter().map(|r| r.force_n[0] * 0.001).sum();
        let sum_rz: f64 = reactions.iter().map(|r| r.force_n[2] * 0.001).sum();
        let total_base_shear_kn = sum_rx.hypot(sum_rz);

        // Count horizontal beams for distributed tributary midspan sag estimate in multi-member frames.
        let horiz_beams: Vec<&crate::core::model::Element3D> = scaled
            .elements
            .iter()
            .filter(|el| {
                if el.element_type != ElementType::Frame3D {
                    return false;
                }
                if let (Some(&i1), Some(&i2)) =
                    (node_idx_map.get(&el.start_node), node_idx_map.get(&el.end_node))
                {
                    let n1 = &scaled.nodes[i1];
                    let n2 = &scaled.nodes[i2];
                    let l = n1.distance_to(n2).max(1e-6);
                    (n2.y - n1.y).abs() < 0.25 * l
                } else {
                    false
                }
            })
            .collect();
        let n_horiz_beams = horiz_beams.len();
        let total_grav_down_n: f64 = scaled
            .loads
            .iter()
            .filter(|ld| ld.fy < 0.0)
            .map(|ld| -ld.fy)
            .sum();

        let mut members = Vec::with_capacity(scaled.elements.len());
        let mut peak_moment_nm = 0.0_f64;
        let mut peak_shear_n = 0.0_f64;
        let mut peak_axial_n = 0.0_f64;

        for (elem_idx, elem) in scaled.elements.iter().enumerate() {
            let n1_idx = node_idx_map[&elem.start_node];
            let n2_idx = node_idx_map[&elem.end_node];
            let n1 = &scaled.nodes[n1_idx];
            let n2 = &scaled.nodes[n2_idx];
            let l = n1.distance_to(n2).max(1e-6);
            let cx = (n2.x - n1.x) / l;
            let cy = (n2.y - n1.y) / l;
            let cz = (n2.z - n1.z) / l;

            let axial_n = res.member_axial_forces.get(elem_idx).copied().unwrap_or(0.0);
            let is_horizontal = (n2.y - n1.y).abs() < 0.25 * l;

            let (shear_start_n, shear_end_n, moment_start_nm, moment_mid_nm, moment_end_nm, axis) =
                match elem.element_type {
                    ElementType::Truss3D => {
                        let r = Self::frame_rotation_3x3(cx, cy, cz);
                        let ax = if is_horizontal {
                            [0.0, 1.0, 0.0]
                        } else {
                            [r[1][0], r[1][1], r[1][2]]
                        };
                        (0.0, 0.0, 0.0, 0.0, 0.0, ax)
                    }
                    ElementType::Frame3D => {
                        let u1 = &res.nodal_displacements[n1_idx];
                        let u2 = &res.nodal_displacements[n2_idx];
                        let e = elem.material.elastic_modulus;
                        let iy = elem.section.iy;
                        let iz = elem.section.iz;
                        let r = Self::frame_rotation_3x3(cx, cy, cz);
                        let du_g = [u2[0] - u1[0], u2[1] - u1[1], u2[2] - u1[2]];
                        let delta_vy = r[1][0] * du_g[0] + r[1][1] * du_g[1] + r[1][2] * du_g[2];
                        let delta_vz = r[2][0] * du_g[0] + r[2][1] * du_g[1] + r[2][2] * du_g[2];

                        let theta1y = r[1][0] * u1[3] + r[1][1] * u1[4] + r[1][2] * u1[5];
                        let theta2y = r[1][0] * u2[3] + r[1][1] * u2[4] + r[1][2] * u2[5];
                        let theta1z = r[2][0] * u1[3] + r[2][1] * u1[4] + r[2][2] * u1[5];
                        let theta2z = r[2][0] * u2[3] + r[2][1] * u2[4] + r[2][2] * u2[5];

                        let (mz1, mz2, my1, my2) = match elem.end_releases {
                            FrameEndRelease::FixedFixed => (
                                (2.0 * e * iz / l) * (2.0 * theta1z + theta2z - (3.0 * delta_vy / l)),
                                (2.0 * e * iz / l) * (theta1z + 2.0 * theta2z - (3.0 * delta_vy / l)),
                                (2.0 * e * iy / l) * (2.0 * theta1y + theta2y + (3.0 * delta_vz / l)),
                                (2.0 * e * iy / l) * (theta1y + 2.0 * theta2y + (3.0 * delta_vz / l)),
                            ),
                            FrameEndRelease::PinnedStart => (
                                0.0,
                                (3.0 * e * iz / l) * (theta2z - delta_vy / l),
                                0.0,
                                (3.0 * e * iy / l) * (theta2y + delta_vz / l),
                            ),
                            FrameEndRelease::PinnedEnd => (
                                (3.0 * e * iz / l) * (theta1z - delta_vy / l),
                                0.0,
                                (3.0 * e * iy / l) * (theta1y + delta_vz / l),
                                0.0,
                            ),
                            FrameEndRelease::PinnedBoth => (0.0, 0.0, 0.0, 0.0),
                        };

                        let max_mz = mz1.abs().max(mz2.abs());
                        let max_my = my1.abs().max(my2.abs());
                        let z_dom = max_mz >= max_my;

                        let (m_start, m_end, vy) = if z_dom {
                            (-mz1, mz2, (mz1 + mz2) / l)
                        } else {
                            (-my1, my2, (my1 + my2) / l)
                        };
                        let m_sag = if is_horizontal && n_horiz_beams >= 2 && total_grav_down_n > 1.0 {
                            let w_trib = (total_grav_down_n / n_horiz_beams as f64) / l;
                            let sag_fac = if elem.end_releases == FrameEndRelease::PinnedBoth {
                                1.0
                            } else {
                                0.55
                            };
                            sag_fac * (w_trib * l * l / 8.0)
                        } else {
                            0.0
                        };
                        let m_mid = 0.5 * (m_start + m_end) + m_sag;
                        let ax = if is_horizontal {
                            [0.0, 1.0, 0.0]
                        } else if z_dom {
                            [r[1][0], r[1][1], r[1][2]]
                        } else {
                            [r[2][0], r[2][1], r[2][2]]
                        };
                        (vy, vy, m_start, m_mid, m_end, ax)
                    }
                };

            let max_abs_axial_n = axial_n.abs();
            let max_abs_shear_n = shear_start_n.abs().max(shear_end_n.abs());
            let max_abs_moment_nm = moment_start_nm
                .abs()
                .max(moment_mid_nm.abs())
                .max(moment_end_nm.abs());

            peak_axial_n = peak_axial_n.max(max_abs_axial_n);
            peak_shear_n = peak_shear_n.max(max_abs_shear_n);
            peak_moment_nm = peak_moment_nm.max(max_abs_moment_nm);

            members.push(MemberForceDiagram {
                element_id: elem.id,
                element_name: elem.name.clone(),
                start_pos_m: [n1.x, n1.y, n1.z],
                end_pos_m: [n2.x, n2.y, n2.z],
                axial_n,
                shear_start_n,
                shear_end_n,
                moment_start_nm,
                moment_mid_nm,
                moment_end_nm,
                diagram_axis_model: axis,
                max_abs_axial_n,
                max_abs_shear_n,
                max_abs_moment_nm,
            });
        }

        let mut applied_loads = Vec::new();
        for (idx, node) in scaled.nodes.iter().enumerate() {
            let fx = f_global[idx * 6];
            let fy = f_global[idx * 6 + 1];
            let fz = f_global[idx * 6 + 2];
            if fy.abs() > 100.0 {
                applied_loads.push(AppliedLoadArrow {
                    id: node.id,
                    label: format!("DL/LL {:.1} kN", fy * 0.001),
                    kind: AppliedLoadKind::GravityPoint,
                    pos_model_m: [node.x, node.y, node.z],
                    end_pos_model_m: None,
                    force_kn: [0.0, fy * 0.001, 0.0],
                    magnitude_kn: (fy * 0.001).abs(),
                    is_custom: false,
                });
            }
            let lat = fx.hypot(fz);
            if lat > 100.0 {
                applied_loads.push(AppliedLoadArrow {
                    id: node.id,
                    label: format!("Lat {:.1} kN", lat * 0.001),
                    kind: AppliedLoadKind::LateralPoint,
                    pos_model_m: [node.x, node.y, node.z],
                    end_pos_model_m: None,
                    force_kn: [fx * 0.001, 0.0, fz * 0.001],
                    magnitude_kn: lat * 0.001,
                    is_custom: false,
                });
            }
        }

        Ok(StructuralForceDiagramSnapshot {
            combination: combo,
            combination_label: combo.label().to_string(),
            members,
            reactions,
            peak_moment_knm: peak_moment_nm * 0.001,
            peak_shear_kn: peak_shear_n * 0.001,
            peak_axial_kn: peak_axial_n * 0.001,
            total_vertical_reaction_kn,
            total_base_shear_kn,
            applied_loads,
        })
    }

    /// Computes member internal force diagrams (BMD / SFD / AFD) and nodal support reaction vectors
    /// for a selected SNI 1727 / ASCE 7 load combination preset (or governing `EnvelopeMax`).
    pub fn solve_force_diagrams_for_combination(
        model: &StructuralModel,
        combo: LoadCombinationPreset,
    ) -> Result<StructuralForceDiagramSnapshot, String> {
        if combo != LoadCombinationPreset::EnvelopeMax {
            return Self::solve_single_combo_force_diagrams(model, combo);
        }

        let mut env_snap: Option<StructuralForceDiagramSnapshot> = None;
        let mut best_load_sum = -1.0_f64;
        for &c in LoadCombinationPreset::INDIVIDUAL {
            let cur = Self::solve_single_combo_force_diagrams(model, c)?;
            let cur_load_sum: f64 = cur.applied_loads.iter().map(|l| l.magnitude_kn).sum();
            if let Some(ref mut best) = env_snap {
                best.peak_moment_knm = best.peak_moment_knm.max(cur.peak_moment_knm);
                best.peak_shear_kn = best.peak_shear_kn.max(cur.peak_shear_kn);
                best.peak_axial_kn = best.peak_axial_kn.max(cur.peak_axial_kn);
                best.total_vertical_reaction_kn = best
                    .total_vertical_reaction_kn
                    .abs()
                    .max(cur.total_vertical_reaction_kn.abs());
                best.total_base_shear_kn = best.total_base_shear_kn.max(cur.total_base_shear_kn);
                if cur_load_sum > best_load_sum {
                    best.applied_loads = cur.applied_loads.clone();
                    best_load_sum = cur_load_sum;
                }

                for (bm, cm) in best.members.iter_mut().zip(cur.members.iter()) {
                    if cm.max_abs_axial_n > bm.max_abs_axial_n {
                        bm.axial_n = cm.axial_n;
                        bm.max_abs_axial_n = cm.max_abs_axial_n;
                    }
                    if cm.max_abs_shear_n > bm.max_abs_shear_n {
                        bm.shear_start_n = cm.shear_start_n;
                        bm.shear_end_n = cm.shear_end_n;
                        bm.max_abs_shear_n = cm.max_abs_shear_n;
                    }
                    if cm.max_abs_moment_nm > bm.max_abs_moment_nm {
                        bm.moment_start_nm = cm.moment_start_nm;
                        bm.moment_mid_nm = cm.moment_mid_nm;
                        bm.moment_end_nm = cm.moment_end_nm;
                        bm.diagram_axis_model = cm.diagram_axis_model;
                        bm.max_abs_moment_nm = cm.max_abs_moment_nm;
                    }
                }
                for (br, cr) in best.reactions.iter_mut().zip(cur.reactions.iter()) {
                    if cr.resultant_n > br.resultant_n {
                        *br = cr.clone();
                    }
                }
            } else {
                best_load_sum = cur_load_sum;
                env_snap = Some(cur);
            }
        }

        let mut out = env_snap.ok_or_else(|| "No combinations evaluated".to_string())?;
        out.combination = LoadCombinationPreset::EnvelopeMax;
        out.combination_label = LoadCombinationPreset::EnvelopeMax.label().to_string();
        Ok(out)
    }
}

/// Interactive 3D WebGPU structural force diagram display kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum ForceDiagramKind {
    #[default]
    Off,
    BendingMoment,
    ShearForce,
    AxialForce,
    SupportReactions,
}

impl ForceDiagramKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::BendingMoment => "Bending Moment (BMD)",
            Self::ShearForce => "Shear Force (SFD)",
            Self::AxialForce => "Axial Force (AFD)",
            Self::SupportReactions => "Support Reactions",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::BendingMoment => "BMD",
            Self::ShearForce => "SFD",
            Self::AxialForce => "AFD",
            Self::SupportReactions => "React",
        }
    }

    pub fn unit_label(self) -> &'static str {
        match self {
            Self::Off => "",
            Self::BendingMoment => "kN·m",
            Self::ShearForce | Self::AxialForce | Self::SupportReactions => "kN",
        }
    }

    pub fn is_active(self) -> bool {
        self != Self::Off
    }

    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::BendingMoment,
            Self::BendingMoment => Self::ShearForce,
            Self::ShearForce => Self::AxialForce,
            Self::AxialForce => Self::SupportReactions,
            Self::SupportReactions => Self::Off,
        }
    }
}

/// Evaluated internal force sample at normalized station `ratio in [0.0, 1.0]` along a member.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemberForceStation {
    pub ratio: f64,
    pub distance_m: f64,
    pub length_m: f64,
    pub pos_model_m: [f64; 3],
    pub axial_kn: f64,
    pub shear_kn: f64,
    pub moment_knm: f64,
}

/// Signed internal force diagram profile for a single 3D frame or truss member.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemberForceDiagram {
    pub element_id: usize,
    pub element_name: String,
    pub start_pos_m: [f64; 3],
    pub end_pos_m: [f64; 3],
    pub axial_n: f64,
    pub shear_start_n: f64,
    pub shear_end_n: f64,
    pub moment_start_nm: f64,
    pub moment_mid_nm: f64,
    pub moment_end_nm: f64,
    pub diagram_axis_model: [f64; 3],
    pub max_abs_axial_n: f64,
    pub max_abs_shear_n: f64,
    pub max_abs_moment_nm: f64,
}

impl MemberForceDiagram {
    /// Returns member geometric span in meters.
    pub fn length_m(&self) -> f64 {
        let dx = self.end_pos_m[0] - self.start_pos_m[0];
        let dy = self.end_pos_m[1] - self.start_pos_m[1];
        let dz = self.end_pos_m[2] - self.start_pos_m[2];
        (dx * dx + dy * dy + dz * dz).sqrt()
    }

    /// Evaluates axial force, shear force, and quadratic bending moment at normalized station `ratio`.
    pub fn evaluate_station(&self, ratio: f64) -> MemberForceStation {
        let t = ratio.clamp(0.0, 1.0);
        let length_m = self.length_m();
        let pos_model_m = [
            self.start_pos_m[0] + (self.end_pos_m[0] - self.start_pos_m[0]) * t,
            self.start_pos_m[1] + (self.end_pos_m[1] - self.start_pos_m[1]) * t,
            self.start_pos_m[2] + (self.end_pos_m[2] - self.start_pos_m[2]) * t,
        ];
        let axial_kn = self.axial_n * 0.001;
        let shear_kn = (self.shear_start_n * (1.0 - t) + self.shear_end_n * t) * 0.001;
        let l0 = (1.0 - t) * (1.0 - 2.0 * t);
        let l1 = 4.0 * t * (1.0 - t);
        let l2 = t * (2.0 * t - 1.0);
        let moment_knm =
            (l0 * self.moment_start_nm + l1 * self.moment_mid_nm + l2 * self.moment_end_nm) * 0.001;

        MemberForceStation {
            ratio: t,
            distance_m: length_m * t,
            length_m,
            pos_model_m,
            axial_kn,
            shear_kn,
            moment_knm,
        }
    }

    /// Samples uniformly spaced force stations along the member (`steps.max(2)` points).
    pub fn sample_stations(&self, steps: usize) -> Vec<MemberForceStation> {
        let n = steps.max(2);
        (0..=n)
            .map(|i| self.evaluate_station(i as f64 / n as f64))
            .collect()
    }

    /// Returns the station along the member where `|M(x)|` attains its governing peak.
    pub fn governing_moment_station(&self) -> MemberForceStation {
        let mut best = self.evaluate_station(0.0);
        let end_st = self.evaluate_station(1.0);
        if end_st.moment_knm.abs() > best.moment_knm.abs() {
            best = end_st;
        }
        let denom = self.moment_start_nm - 2.0 * self.moment_mid_nm + self.moment_end_nm;
        if denom.abs() > 1e-6 {
            let t_star =
                (3.0 * self.moment_start_nm - 4.0 * self.moment_mid_nm + self.moment_end_nm)
                    / (4.0 * denom);
            if t_star > 0.0 && t_star < 1.0 {
                let mid_st = self.evaluate_station(t_star);
                if mid_st.moment_knm.abs() > best.moment_knm.abs() {
                    best = mid_st;
                }
            }
        }
        best
    }
}

/// Classification for 3D structural load arrows rendered over the model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AppliedLoadKind {
    GravityPoint,
    LateralPoint,
    CustomPoint,
    CustomLine,
    CustomArea,
}

/// Applied structural load vector in StructuralModel Y-up coordinates (kN).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppliedLoadArrow {
    pub id: usize,
    pub label: String,
    pub kind: AppliedLoadKind,
    pub pos_model_m: [f64; 3],
    pub end_pos_model_m: Option<[f64; 3]>,
    pub force_kn: [f64; 3],
    pub magnitude_kn: f64,
    pub is_custom: bool,
}

/// Nodal support reaction force & moment vector in StructuralModel Y-up coordinates.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SupportReactionVector {
    pub node_id: usize,
    pub pos_m: [f64; 3],
    pub force_n: [f64; 3],
    pub moment_nm: [f64; 3],
    pub resultant_n: f64,
}

/// Complete 3D force diagram & support reaction snapshot for a load combination.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StructuralForceDiagramSnapshot {
    pub combination: LoadCombinationPreset,
    pub combination_label: String,
    pub members: Vec<MemberForceDiagram>,
    pub reactions: Vec<SupportReactionVector>,
    pub peak_moment_knm: f64,
    pub peak_shear_kn: f64,
    pub peak_axial_kn: f64,
    pub total_vertical_reaction_kn: f64,
    pub total_base_shear_kn: f64,
    #[serde(default)]
    pub applied_loads: Vec<AppliedLoadArrow>,
}

/// Result of Second-Order P-Delta & Elastic Stability Analysis
#[derive(Debug, Clone)]
pub struct SecondOrderStabilityResult {
    /// Elastic critical buckling factor lambda_cr = P_cr / P_applied
    pub critical_buckling_factor: f64,
    /// B1 moment amplification factor per member (AISC 360-16 Eq. C2-2)
    pub member_b1_factors: Vec<f64>,
    /// Amplified second-order bending moments M_2nd = B1 * M_initial (N.m)
    pub amplified_bending_moments: Vec<(f64, f64)>,
    /// Global second-order P-Delta drift multiplier B2
    pub global_b2_drift_multiplier: f64,
    /// System stability index theta per ASCE 7-22 Section 12.8.7
    pub stability_index_theta: f64,
    /// Is the structure stable against elastic sway buckling?
    pub is_stable: bool,
}

pub struct SecondOrderStabilitySolver;

impl SecondOrderStabilitySolver {
    /// Evaluates second-order geometric stiffness K_g(P), B1/B2 amplification, and elastic buckling factor
    pub fn evaluate_stability(
        model: &StructuralModel,
        initial_result: &AnalysisResult,
    ) -> Result<SecondOrderStabilityResult, String> {
        let mut b1_factors = Vec::new();
        let mut amplified_moments = Vec::new();
        let mut min_lambda_cr = 1e9;

        for (elem_idx, elem) in model.elements.iter().enumerate() {
            let p_axial = initial_result.member_axial_forces.get(elem_idx).copied().unwrap_or(0.0);
            let length = model.member_length(elem).unwrap_or(4.0);
            let (my_init, mz_init) = initial_result.member_bending_moments.get(elem_idx).copied().unwrap_or((0.0, 0.0));

            if p_axial < -1.0 { // Member under compression
                let p_comp = p_axial.abs();
                let pe1 = (std::f64::consts::PI.powi(2) * elem.material.elastic_modulus * elem.section.iz.min(elem.section.iy)) / (length * length);
                let lambda_elem = pe1 / p_comp;
                if lambda_elem < min_lambda_cr {
                    min_lambda_cr = lambda_elem;
                }

                let b1 = if p_comp < pe1 * 0.95 {
                    (1.0 / (1.0 - p_comp / pe1)).max(1.0)
                } else {
                    20.0
                };
                b1_factors.push(b1);
                amplified_moments.push((my_init * b1, mz_init * b1));
            } else {
                b1_factors.push(1.0);
                amplified_moments.push((my_init, mz_init));
            }
        }

        let lambda_cr = if min_lambda_cr < 1e8 { min_lambda_cr } else { 100.0 };
        let theta = (1.0 / lambda_cr).min(0.30);
        let b2 = if theta < 0.30 { 1.0 / (1.0 - theta) } else { 1.43 };
        let is_stable = lambda_cr >= 1.0 && theta <= 0.25;

        Ok(SecondOrderStabilityResult {
            critical_buckling_factor: lambda_cr,
            member_b1_factors: b1_factors,
            amplified_bending_moments: amplified_moments,
            global_b2_drift_multiplier: b2,
            stability_index_theta: theta,
            is_stable,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::model::{BoundaryFixity, CrossSection, Element3D, Material, NodalLoad, Node3D};

    #[test]
    fn test_sni_1727_lrfd_load_combination_envelope() {
        let mut model = StructuralModel::new("Simple Cantilever Column");
        model.add_node(Node3D::new(0, 0.0, 0.0, 0.0).with_fixity(BoundaryFixity::fixed()));
        model.add_node(Node3D::new(1, 0.0, 3.0, 0.0));
        model.add_element(
            Element3D::new(1, "Col-1", 0, 1)
                .with_type(ElementType::Frame3D)
                .with_section(CrossSection::h_300x300()),
        );
        model.add_load(NodalLoad::force_y(1, -150_000.0));

        let combos = LoadCombination::standard_sni_1727_lrfd();
        assert_eq!(combos.len(), 6);

        let env = FemSolver::solve_lrfd_envelope(&model, &combos)
            .expect("LRFD envelope solver should succeed");

        assert_eq!(env.combinations_evaluated, 6);
        assert_eq!(env.member_envelopes.len(), 1);
        assert!(env.member_envelopes[0].max_compression_n > 150_000.0);
        assert!(env.member_envelopes[0].governing_dcr > 0.0);
        assert_eq!(env.member_envelopes[0].governing_combination, "LC2: 1.2D + 1.6L + 0.5Lr");
    }

    #[test]
    fn test_standard_steel_catalog_properties() {
        let catalog = CrossSection::catalog_jis_aisc();
        assert_eq!(catalog.len(), 11);
        for sec in &catalog {
            assert!(sec.area > 0.0);
            assert!(sec.iy > 0.0);
            assert!(sec.iz > 0.0);
            assert!(sec.radius_of_gyration_y() > 0.0);
            assert!(sec.radius_of_gyration_z() > 0.0);
        }
    }

    #[test]
    fn test_3d_frame_euler_bernoulli_cantilever_bending_and_equilibrium() {
        let mut model = StructuralModel::new("3D Cantilever Beam along X-Axis");
        model.add_node(Node3D::new(0, 0.0, 0.0, 0.0).with_fixity(BoundaryFixity::fixed()));
        model.add_node(Node3D::new(1, 4.0, 0.0, 0.0));

        let sec = CrossSection::wf_300x150();
        let elem = Element3D::new(1, "Cantilever-WF300", 0, 1)
            .with_type(ElementType::Frame3D)
            .with_section(sec.clone());
        let e_mod = elem.material.elastic_modulus;
        model.add_element(elem);

        let p_transverse = -20_000.0; // 20 kN downward along Y
        model.add_load(NodalLoad::force_y(1, p_transverse));

        let res = FemSolver::solve(&model).expect("3D Frame cantilever should solve");

        // Theoretical Euler-Bernoulli tip deflection: delta = P * L^3 / (3 * E * Iz)
        let l = 4.0_f64;
        let delta_theory_m = (p_transverse.abs() * l.powi(3)) / (3.0 * e_mod * sec.iz);
        let delta_fem_m = res.nodal_displacements[1][1].abs();
        let rel_err = (delta_fem_m - delta_theory_m).abs() / delta_theory_m;
        assert!(rel_err < 0.01, "Cantilever tip deflection error too large: {:.4}%", rel_err * 100.0);

        // Fixed-end bending moment Mz = |P| * L = 80,000 N.m
        let (_, mz_max) = res.member_bending_moments[0];
        let m_theory = p_transverse.abs() * l;
        assert!((mz_max - m_theory).abs() / m_theory < 0.01);
        assert!((res.member_shear_forces[0] - p_transverse.abs()).abs() / p_transverse.abs() < 0.01);
    }

    #[test]
    fn test_second_order_p_delta_and_stability() {
        let mut model = StructuralModel::new("Euler Buckling Column");
        model.add_node(Node3D::new(0, 0.0, 0.0, 0.0).with_fixity(BoundaryFixity::fixed()));
        model.add_node(Node3D::new(1, 0.0, 3.6, 0.0));
        let elem = Element3D::new(1, "Column-W10x49", 0, 1)
            .with_type(ElementType::Frame3D)
            .with_section(CrossSection::box_200x200x8());
        model.add_element(elem);

        // Apply 250 kN axial compression + 15 kN lateral shear
        model.add_load(NodalLoad::force_y(1, -250_000.0));
        model.add_load(NodalLoad::force_z(1, 15_000.0));

        let res = FemSolver::solve(&model).expect("Frame should solve");
        let stability = SecondOrderStabilitySolver::evaluate_stability(&model, &res)
            .expect("Stability solver should evaluate");

        assert!(stability.critical_buckling_factor > 1.0);
        assert!(stability.member_b1_factors[0] >= 1.0);
        assert!(stability.is_stable);
        assert!(stability.stability_index_theta <= 0.25);
    }

    #[test]
    fn test_phase71_6dof_winkler_elastic_spring_equilibrium() {
        let mut fixed_model = StructuralModel::new("Rigid Base Column");
        fixed_model.add_node(Node3D::new(0, 0.0, 0.0, 0.0).with_fixity(BoundaryFixity::fixed()));
        fixed_model.add_node(Node3D::new(1, 0.0, 3.5, 0.0));
        let sec = CrossSection::rectangular_rc("C400x400", 0.4, 0.4, 0.70);
        let mat = Material::reinforced_concrete_fc30();
        let k_col = (mat.elastic_modulus * sec.area) / 3.5;
        fixed_model.add_element(
            Element3D::new(1, "C1", 0, 1)
                .with_type(ElementType::Frame3D)
                .with_section(sec.clone())
                .with_material(mat.clone()),
        );
        let f_vert = -100_000.0; // 100 kN downward along Y
        fixed_model.add_load(NodalLoad::force_y(1, f_vert));
        let fixed_res = FemSolver::solve(&fixed_model).expect("Fixed model should solve");

        let kv = 80_000_000.0; // 80 MN/m vertical Winkler spring
        let mut ssi_model = StructuralModel::new("Winkler SSI Column");
        ssi_model.add_node(
            Node3D::new(0, 0.0, 0.0, 0.0)
                .with_fixity(BoundaryFixity::free())
                .with_springs([65_000_000.0, kv, 65_000_000.0, 40_000_000.0, 25_000_000.0, 40_000_000.0]),
        );
        ssi_model.add_node(Node3D::new(1, 0.0, 3.5, 0.0));
        ssi_model.add_element(
            Element3D::new(1, "C1", 0, 1)
                .with_type(ElementType::Frame3D)
                .with_section(sec)
                .with_material(mat),
        );
        ssi_model.add_load(NodalLoad::force_y(1, f_vert));
        let ssi_res = FemSolver::solve(&ssi_model).expect("Winkler SSI model should solve");

        let u_base_y = ssi_res.nodal_displacements[0][1];
        let u_top_y = ssi_res.nodal_displacements[1][1];
        let u_base_expected = f_vert / kv;
        let u_top_expected = f_vert * (1.0 / k_col + 1.0 / kv);
        assert!(
            (u_base_y - u_base_expected).abs() < 1e-6,
            "Base vertical settlement mismatch: got {u_base_y}, expected {u_base_expected}"
        );
        assert!(
            (u_top_y - u_top_expected).abs() < 1e-6,
            "Top vertical displacement mismatch: got {u_top_y}, expected {u_top_expected}"
        );
        assert!(u_top_y.abs() > fixed_res.nodal_displacements[1][1].abs());
    }

    #[test]
    fn test_v0931_force_diagrams_reactions_and_load_combo_equilibrium() {
        let mut model = StructuralModel::new("2-Story Portal Frame");
        model.add_node(Node3D::new(0, 0.0, 0.0, 0.0).with_fixity(BoundaryFixity::fixed()));
        model.add_node(Node3D::new(1, 6.0, 0.0, 0.0).with_fixity(BoundaryFixity::fixed()));
        model.add_node(Node3D::new(2, 0.0, 3.5, 0.0));
        model.add_node(Node3D::new(3, 6.0, 3.5, 0.0));
        model.add_node(Node3D::new(4, 0.0, 7.0, 0.0));
        model.add_node(Node3D::new(5, 6.0, 7.0, 0.0));

        let col_sec = CrossSection::rectangular_rc("C400x400", 0.40, 0.40, 0.70);
        let beam_sec = CrossSection::rectangular_rc("B300x500", 0.30, 0.50, 0.35);
        let rc = Material::reinforced_concrete_fc30();

        for (id, name, a, b, sec) in [
            (1, "C1-L1", 0, 2, col_sec.clone()),
            (2, "C2-L1", 1, 3, col_sec.clone()),
            (3, "C1-L2", 2, 4, col_sec.clone()),
            (4, "C2-L2", 3, 5, col_sec),
            (5, "B1-L1", 2, 3, beam_sec.clone()),
            (6, "B1-L2", 4, 5, beam_sec),
        ] {
            model.add_element(
                Element3D::new(id, name, a, b)
                    .with_type(ElementType::Frame3D)
                    .with_section(sec)
                    .with_material(rc.clone()),
            );
        }

        // Nominal 100 kN downward per elevated node (400 kN total) + 30 kN lateral seismic
        for nid in [2usize, 3, 4, 5] {
            model.add_load(NodalLoad::new(nid, 30_000.0, -100_000.0, 0.0, 0.0, 0.0, 0.0));
        }

        let lc1 = FemSolver::solve_force_diagrams_for_combination(
            &model,
            LoadCombinationPreset::Lc1_14D,
        )
        .expect("LC1 solve should succeed");
        let (grav_lc1, _) = LoadCombinationPreset::Lc1_14D.gravity_and_lateral_factors();
        let expected_grav_kn = 400.0 * grav_lc1;
        assert!(
            (lc1.total_vertical_reaction_kn - expected_grav_kn).abs() / expected_grav_kn < 0.01,
            "LC1 vertical equilibrium mismatch: got {:.2} kN, expected {:.2} kN",
            lc1.total_vertical_reaction_kn,
            expected_grav_kn
        );
        assert!(
            lc1.total_base_shear_kn < 0.1,
            "LC1 gravity-only combination should have near-zero base shear, got {:.3}",
            lc1.total_base_shear_kn
        );

        let lc4 = FemSolver::solve_force_diagrams_for_combination(
            &model,
            LoadCombinationPreset::Lc4_12D10E10L,
        )
        .expect("LC4 solve should succeed");
        let (grav_lc4, lat_lc4) = LoadCombinationPreset::Lc4_12D10E10L.gravity_and_lateral_factors();
        let expected_grav_lc4_kn = 400.0 * grav_lc4;
        let expected_shear_lc4_kn = 120.0 * lat_lc4;
        assert!(
            (lc4.total_vertical_reaction_kn - expected_grav_lc4_kn).abs() / expected_grav_lc4_kn
                < 0.01
        );
        assert!(
            (lc4.total_base_shear_kn - expected_shear_lc4_kn).abs() / expected_shear_lc4_kn < 0.01,
            "LC4 base shear equilibrium mismatch: got {:.2} kN, expected {:.2} kN",
            lc4.total_base_shear_kn,
            expected_shear_lc4_kn
        );
        assert_eq!(lc4.reactions.len(), 2);
        assert_eq!(lc4.members.len(), 6);
        assert!(lc4.members[4].moment_mid_nm > 0.0, "Beam should show positive midspan sag");

        let env = FemSolver::solve_force_diagrams_for_combination(
            &model,
            LoadCombinationPreset::EnvelopeMax,
        )
        .expect("EnvelopeMax solve should succeed");
        assert!(env.peak_moment_knm + 1e-6 >= lc1.peak_moment_knm);
        assert!(env.peak_moment_knm + 1e-6 >= lc4.peak_moment_knm);
        assert!(env.peak_shear_kn + 1e-6 >= lc4.peak_shear_kn);
        assert!(env.peak_axial_kn + 1e-6 >= lc1.peak_axial_kn);
    }

    #[test]
    fn test_v0941_member_force_station_and_applied_loads() {
        let diag = MemberForceDiagram {
            element_id: 1,
            element_name: "B1".to_string(),
            start_pos_m: [0.0, 3.5, 0.0],
            end_pos_m: [6.0, 3.5, 0.0],
            axial_n: -45_000.0,
            shear_start_n: 60_000.0,
            shear_end_n: -60_000.0,
            moment_start_nm: -40_000.0,
            moment_mid_nm: 80_000.0,
            moment_end_nm: -40_000.0,
            diagram_axis_model: [0.0, 1.0, 0.0],
            max_abs_axial_n: 45_000.0,
            max_abs_shear_n: 60_000.0,
            max_abs_moment_nm: 80_000.0,
        };
        assert!((diag.length_m() - 6.0).abs() < 1e-9);
        let s0 = diag.evaluate_station(0.0);
        let s25 = diag.evaluate_station(0.25);
        let s50 = diag.evaluate_station(0.5);
        let s100 = diag.evaluate_station(1.0);
        assert!((s0.moment_knm + 40.0).abs() < 1e-6);
        assert!((s50.moment_knm - 80.0).abs() < 1e-6);
        assert!((s100.moment_knm + 40.0).abs() < 1e-6);
        // Quadratic parabola: -40 + 480*0.25*(0.75) -> -40 + 90 = +50 kN.m
        assert!((s25.moment_knm - 50.0).abs() < 1e-6);
        assert!((s25.shear_kn - 30.0).abs() < 1e-6);
        assert!((s50.axial_kn + 45.0).abs() < 1e-6);

        let peak = diag.governing_moment_station();
        assert!((peak.ratio - 0.5).abs() < 1e-6);
        assert!((peak.moment_knm - 80.0).abs() < 1e-6);
        assert_eq!(diag.sample_stations(16).len(), 17);

        // Verify applied_loads population in snapshot
        let mut model = StructuralModel::new("Load Arrow Frame");
        let rc = Material::reinforced_concrete_fc30();
        let sec = CrossSection::rectangular_rc("300x500", 0.30, 0.50, 0.70);
        model.add_node(Node3D::new(0, 0.0, 0.0, 0.0).with_fixity(BoundaryFixity::fixed()));
        model.add_node(Node3D::new(1, 0.0, 3.5, 0.0));
        model.add_element(
            Element3D::new(1, "C1", 0, 1)
                .with_type(ElementType::Frame3D)
                .with_section(sec)
                .with_material(rc),
        );
        model.add_load(NodalLoad::new(1, 20_000.0, -80_000.0, 0.0, 0.0, 0.0, 0.0));

        let snap = FemSolver::solve_force_diagrams_for_combination(
            &model,
            LoadCombinationPreset::Lc4_12D10E10L,
        )
        .expect("LC4 solve should succeed");
        assert!(
            snap.applied_loads
                .iter()
                .any(|a| a.kind == AppliedLoadKind::GravityPoint && a.magnitude_kn > 50.0),
            "Expected GravityPoint load arrow"
        );
        assert!(
            snap.applied_loads
                .iter()
                .any(|a| a.kind == AppliedLoadKind::LateralPoint && a.magnitude_kn > 10.0),
            "Expected LateralPoint load arrow"
        );
    }
}
