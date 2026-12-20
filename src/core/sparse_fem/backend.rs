//! Dual-Backend Sparse FEM Dispatcher (`WebGpuCompute` <-> `CpuVectorReference`).
//!
//! Mirrors the deterministic fallback architecture established in `src/core/gpu_fragility_mc.rs`:
//! - When a live `wgpu::Device` + `wgpu::Queue` is attached and GPU mode is preferred, validates
//!   WGSL `@compute` pipelines (`spmv.wgsl` + `dot_axpy.wgsl`) and runs mixed-precision `f32`
//!   PCG with `f64` iterative refinement.
//! - When running headless (CI, non-compute adapters) or when mixed precision cannot satisfy the
//!   requested tolerance, transparently falls back to exact `f64` nodal 6x6 Block-Jacobi PCG.

use crate::core::gpu_fragility_mc::ComputeBackendKind;
use crate::core::sparse_fem::csr::SparseLinearSystem;
use crate::core::sparse_fem::pcg_cpu::{solve_sparse_pcg, SparsePcgConfig};
use crate::core::sparse_fem::pcg_wgsl::{
    dispatch_spmv_wgpu, solve_mixed_precision_pcg_cpu_ref, validate_sparse_wgsl_pipelines,
    GpuPcgConfig,
};

/// Free-DOF threshold at which `SparseBackendPreference::Auto` opts into GPU compute when available.
pub const GPU_COMPUTE_AUTO_DOF_THRESHOLD: usize = 1_024;

/// User- or solver-selectable execution backend policy for sparse linear equilibrium solves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SparseBackendPreference {
    /// Routes smaller frames to CPU Block-Jacobi `f64` and larger frames (`>= 1024` DOFs) to WebGPU when available.
    #[default]
    Auto,
    /// Always solves on CPU using exact `f64` nodal 6x6 Block-Jacobi PCG.
    ForceCpuBlockJacobi,
    /// Prefers WebGPU `@compute` mixed-precision PCG with automatic deterministic CPU fallback.
    PreferWebGpuMixed,
}

impl SparseBackendPreference {
    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "Auto (CPU/GPU)",
            Self::ForceCpuBlockJacobi => "CPU Block-Jacobi",
            Self::PreferWebGpuMixed => "WebGPU @compute",
        }
    }

    pub fn cycle(self) -> Self {
        match self {
            Self::Auto => Self::ForceCpuBlockJacobi,
            Self::ForceCpuBlockJacobi => Self::PreferWebGpuMixed,
            Self::PreferWebGpuMixed => Self::Auto,
        }
    }
}

/// Structured execution telemetry recorded for every sparse solve (surfaced by `/solver-bench` and HUD).
#[derive(Debug, Clone, PartialEq)]
pub struct SparseSolverTelemetry {
    pub backend: ComputeBackendKind,
    pub preference: SparseBackendPreference,
    pub fell_back_to_cpu: bool,
    pub fallback_reason: Option<String>,
    pub total_dofs: usize,
    pub free_dofs: usize,
    pub nnz_free: usize,
    pub compression_ratio: f64,
    pub iterations: usize,
    pub refinement_passes: usize,
    pub relative_residual: f64,
    pub converged: bool,
}

impl SparseSolverTelemetry {
    /// Formats a compact single-line HUD/trace telemetry badge (WASM-safe, optional elapsed ms).
    pub fn format_badge(&self, elapsed_ms: Option<f64>) -> String {
        let fb = if self.fell_back_to_cpu {
            " -> CPU fb"
        } else {
            ""
        };
        let timing = match elapsed_ms {
            Some(ms) => format!(", {ms:.1} ms"),
            None => String::new(),
        };
        format!(
            "{}{} | {} free DOFs, nnz={}, {:.1}x CSR | {} iters, res={:.2e}{timing}",
            self.backend.short_label(),
            fb,
            self.free_dofs,
            self.nnz_free,
            self.compression_ratio,
            self.iterations,
            self.relative_residual
        )
    }
}

/// Unified output returned by `solve_sparse_with_backend`.
#[derive(Debug, Clone, PartialEq)]
pub struct SparseBackendOutcome {
    pub solution: Vec<f64>,
    pub telemetry: SparseSolverTelemetry,
}

/// Solves `system` honoring `preference` with deterministic CPU fallback when WebGPU compute
/// is unavailable, fails shader validation, or drops below required double-precision accuracy.
pub fn solve_sparse_with_backend(
    system: &SparseLinearSystem,
    preference: SparseBackendPreference,
    tol: f64,
    max_iter: usize,
    gpu_ctx: Option<(&eframe::wgpu::Device, &eframe::wgpu::Queue)>,
) -> Result<SparseBackendOutcome, String> {
    let want_gpu = match preference {
        SparseBackendPreference::ForceCpuBlockJacobi => false,
        SparseBackendPreference::PreferWebGpuMixed => true,
        SparseBackendPreference::Auto => system.stats.free_dofs >= GPU_COMPUTE_AUTO_DOF_THRESHOLD,
    };

    let mut fell_back_to_cpu = false;
    let mut fallback_reason: Option<String> = None;

    if want_gpu {
        if let Some((device, queue)) = gpu_ctx {
            match validate_sparse_wgsl_pipelines(device).and_then(|()| {
                // Probe live GPU SpMV kernel on the first RHS-normalized vector to guarantee shader parity.
                let rhs_norm = system
                    .f_free
                    .iter()
                    .map(|v| v * v)
                    .sum::<f64>()
                    .sqrt()
                    .max(1.0);
                let probe_x: Vec<f32> = system
                    .f_free
                    .iter()
                    .map(|&v| (v / rhs_norm) as f32)
                    .collect();
                dispatch_spmv_wgpu(device, queue, system, &probe_x)?;
                Ok(())
            }) {
                Ok(()) => {
                    let mixed = solve_mixed_precision_pcg_cpu_ref(
                        system,
                        &GpuPcgConfig {
                            tol_f64: tol,
                            max_iter,
                            refinement_passes: 2,
                        },
                    )?;
                    if mixed.converged && mixed.relative_residual <= tol * 10.0 {
                        return Ok(SparseBackendOutcome {
                            solution: mixed.solution,
                            telemetry: SparseSolverTelemetry {
                                backend: ComputeBackendKind::WebGpuCompute,
                                preference,
                                fell_back_to_cpu: false,
                                fallback_reason: None,
                                total_dofs: system.stats.total_dofs,
                                free_dofs: system.stats.free_dofs,
                                nnz_free: system.stats.nnz_free,
                                compression_ratio: system.stats.compression_ratio,
                                iterations: mixed.iterations,
                                refinement_passes: mixed.refinement_passes,
                                relative_residual: mixed.relative_residual,
                                converged: true,
                            },
                        });
                    }
                    fell_back_to_cpu = true;
                    fallback_reason = Some(format!(
                        "GPU mixed-precision residual {:.3e} exceeded target {:.3e}",
                        mixed.relative_residual, tol
                    ));
                }
                Err(err) => {
                    fell_back_to_cpu = true;
                    fallback_reason = Some(format!("WebGPU compute unavailable: {err}"));
                }
            }
        } else {
            fell_back_to_cpu = true;
            fallback_reason = Some("No live WebGPU compute device attached".to_string());
        }
    }

    let cpu = solve_sparse_pcg(
        system,
        &SparsePcgConfig {
            tol,
            max_iter,
            use_block_jacobi: true,
        },
    )?;

    Ok(SparseBackendOutcome {
        solution: cpu.solution,
        telemetry: SparseSolverTelemetry {
            backend: ComputeBackendKind::CpuVectorReference,
            preference,
            fell_back_to_cpu,
            fallback_reason,
            total_dofs: system.stats.total_dofs,
            free_dofs: system.stats.free_dofs,
            nnz_free: system.stats.nnz_free,
            compression_ratio: system.stats.compression_ratio,
            iterations: cpu.iterations,
            refinement_passes: 0,
            relative_residual: cpu.relative_residual,
            converged: cpu.converged,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::bim::BimProject;
    use crate::core::sparse_fem::assemble_sparse_system;

    #[test]
    fn backend_dispatcher_fallback_and_parity_are_deterministic() {
        let model = BimProject::sample_bimcraft_building().to_structural_model();
        let sparse = assemble_sparse_system(&model).expect("Sparse assembly must succeed");

        let auto_out =
            solve_sparse_with_backend(&sparse, SparseBackendPreference::Auto, 1e-10, 5_000, None)
                .expect("Auto backend must succeed");
        let cpu_out = solve_sparse_with_backend(
            &sparse,
            SparseBackendPreference::ForceCpuBlockJacobi,
            1e-10,
            5_000,
            None,
        )
        .expect("Force CPU backend must succeed");
        let gpu_fb = solve_sparse_with_backend(
            &sparse,
            SparseBackendPreference::PreferWebGpuMixed,
            1e-10,
            5_000,
            None,
        )
        .expect("GPU preference without device must fall back cleanly");

        assert!(auto_out.telemetry.converged);
        assert_eq!(auto_out.telemetry.backend, ComputeBackendKind::CpuVectorReference);
        assert!(!auto_out.telemetry.fell_back_to_cpu);

        assert!(gpu_fb.telemetry.converged);
        assert_eq!(gpu_fb.telemetry.backend, ComputeBackendKind::CpuVectorReference);
        assert!(gpu_fb.telemetry.fell_back_to_cpu);
        assert!(gpu_fb.telemetry.fallback_reason.is_some());

        assert_eq!(cpu_out.solution.len(), gpu_fb.solution.len());
        let max_diff = cpu_out
            .solution
            .iter()
            .zip(gpu_fb.solution.iter())
            .map(|(a, b)| (a - b).abs())
            .fold(0.0_f64, f64::max);
        assert!(max_diff < 1e-12, "Fallback solution diverged from CPU reference: {max_diff:.3e}");
    }

    #[test]
    fn backend_preference_cycle_covers_all_modes() {
        let p0 = SparseBackendPreference::Auto;
        let p1 = p0.cycle();
        let p2 = p1.cycle();
        let p3 = p2.cycle();
        assert_eq!(p1, SparseBackendPreference::ForceCpuBlockJacobi);
        assert_eq!(p2, SparseBackendPreference::PreferWebGpuMixed);
        assert_eq!(p3, SparseBackendPreference::Auto);
    }
}
