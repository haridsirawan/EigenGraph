//! WebGPU `@compute` Mixed-Precision Sparse PCG Driver (`spmv.wgsl` + `dot_axpy.wgsl`).
//!
//! Uses packed `f32`/`u32` CSR storage buffers from `CsrBuffersF32` on the GPU to perform
//! accelerated sparse matrix-vector products (`y = K_ff * x`), paired with outer `f64` iterative
//! refinement on the host to recover full double-precision structural equilibrium accuracy.

use std::borrow::Cow;

use crate::core::gpu_fragility_mc::ComputeBackendKind;
use crate::core::sparse_fem::csr::SparseLinearSystem;
use crate::core::sparse_fem::pcg_cpu::{solve_sparse_pcg, SparsePcgConfig};

/// Embedded pure WGSL CSR SpMV kernel (`y = A * x`).
pub const SPMV_WGSL: &str = include_str!("shaders/spmv.wgsl");

/// Embedded pure WGSL vector & workgroup-reduction kernels (`precond_apply`, `axpy`, `xpby`, `dot_reduce`).
pub const DOT_AXPY_WGSL: &str = include_str!("shaders/dot_axpy.wgsl");

/// Configuration for mixed-precision WebGPU `@compute` sparse PCG with `f64` iterative refinement.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GpuPcgConfig {
    /// Final target `f64` relative residual after outer iterative refinement.
    pub tol_f64: f64,
    /// Maximum conjugate gradient iterations per pass.
    pub max_iter: usize,
    /// Maximum outer `f64` residual-correction refinement passes (`0..=4`).
    pub refinement_passes: usize,
}

impl Default for GpuPcgConfig {
    fn default() -> Self {
        Self {
            tol_f64: 1e-10,
            max_iter: 4_000,
            refinement_passes: 2,
        }
    }
}

/// Result returned by a mixed-precision GPU or fallback CPU sparse PCG solve.
#[derive(Debug, Clone, PartialEq)]
pub struct GpuPcgResult {
    pub solution: Vec<f64>,
    pub backend: ComputeBackendKind,
    pub iterations: usize,
    pub refinement_passes: usize,
    pub relative_residual: f64,
    pub converged: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct SparseParamsUniform {
    dim: u32,
    nnz: u32,
    pad0: u32,
    pad1: u32,
}

impl SparseParamsUniform {
    fn to_bytes(&self) -> [u8; 16] {
        let mut out = [0u8; 16];
        out[0..4].copy_from_slice(&self.dim.to_le_bytes());
        out[4..8].copy_from_slice(&self.nnz.to_le_bytes());
        out[8..12].copy_from_slice(&self.pad0.to_le_bytes());
        out[12..16].copy_from_slice(&self.pad1.to_le_bytes());
        out
    }
}

fn u32_slice_to_bytes(data: &[u32]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len() * 4);
    for &v in data {
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

fn f32_slice_to_bytes(data: &[f32]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len() * 4);
    for &v in data {
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

/// Dispatches a single CSR SpMV (`y = K_ff * x`) through `spmv.wgsl` on a live `wgpu::Device`.
pub fn dispatch_spmv_wgpu(
    device: &eframe::wgpu::Device,
    queue: &eframe::wgpu::Queue,
    system: &SparseLinearSystem,
    x_f32: &[f32],
) -> Result<Vec<f32>, String> {
    use eframe::wgpu;

    let buffers = system.to_gpu_buffers_f32()?;
    let dim = buffers.dim;
    if x_f32.len() != dim as usize {
        return Err(format!(
            "SpMV vector length mismatch: expected {dim}, got {}",
            x_f32.len()
        ));
    }

    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("eigengraph_sparse_spmv_wgsl"),
        source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(SPMV_WGSL)),
    });

    let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("eigengraph_spmv_bgl"),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 2,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 3,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 4,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 5,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: false },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
        ],
    });

    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("eigengraph_spmv_pl"),
        bind_group_layouts: &[Some(&bgl)],
        immediate_size: 0,
    });

    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("eigengraph_spmv_pipeline"),
        layout: Some(&layout),
        module: &module,
        entry_point: Some("cs_spmv"),
        compilation_options: wgpu::PipelineCompilationOptions::default(),
        cache: None,
    });

    let u_bytes = SparseParamsUniform {
        dim,
        nnz: buffers.nnz,
        pad0: 0,
        pad1: 0,
    }
    .to_bytes();
    let row_bytes = u32_slice_to_bytes(&buffers.row_ptr);
    let col_bytes = u32_slice_to_bytes(&buffers.col_idx);
    let val_bytes = f32_slice_to_bytes(&buffers.values);
    let x_bytes = f32_slice_to_bytes(x_f32);
    let out_size = ((dim as u64) * 4).max(16);

    let make_ro_buf = |label: &str, bytes: &[u8]| {
        let buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size: (bytes.len() as u64).max(16),
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        queue.write_buffer(&buf, 0, bytes);
        buf
    };

    let u_buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("spmv_params"),
        size: u_bytes.len() as u64,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    queue.write_buffer(&u_buf, 0, &u_bytes);

    let row_buf = make_ro_buf("spmv_row_ptr", &row_bytes);
    let col_buf = make_ro_buf("spmv_col_idx", &col_bytes);
    let val_buf = make_ro_buf("spmv_values", &val_bytes);
    let x_buf = make_ro_buf("spmv_x", &x_bytes);
    let y_buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("spmv_y"),
        size: out_size,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let read_buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("spmv_readback"),
        size: out_size,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });

    let bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("eigengraph_spmv_bg"),
        layout: &bgl,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: u_buf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: row_buf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: col_buf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: val_buf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 4,
                resource: x_buf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 5,
                resource: y_buf.as_entire_binding(),
            },
        ],
    });

    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("eigengraph_spmv_encoder"),
    });
    {
        let mut cpass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("eigengraph_spmv_pass"),
            timestamp_writes: None,
        });
        cpass.set_pipeline(&pipeline);
        cpass.set_bind_group(0, &bg, &[]);
        cpass.dispatch_workgroups(dim.div_ceil(64), 1, 1);
    }
    encoder.copy_buffer_to_buffer(&y_buf, 0, &read_buf, 0, out_size);
    queue.submit([encoder.finish()]);

    let map_res: std::sync::Arc<std::sync::Mutex<Option<Result<(), wgpu::BufferAsyncError>>>> =
        std::sync::Arc::new(std::sync::Mutex::new(None));
    let map_cb = std::sync::Arc::clone(&map_res);
    read_buf.slice(..).map_async(wgpu::MapMode::Read, move |r| {
        if let Ok(mut g) = map_cb.lock() {
            *g = Some(r);
        }
    });
    let _ = device.poll(wgpu::PollType::wait_indefinitely());
    let status = map_res
        .lock()
        .map_err(|e| format!("SpMV lock poisoned: {e}"))?
        .take()
        .ok_or_else(|| "SpMV GPU buffer map callback missing".to_string())?;
    status.map_err(|e| format!("SpMV GPU buffer map failed: {e:?}"))?;

    let raw_bytes = read_buf
        .slice(..)
        .get_mapped_range()
        .map_err(|e| format!("SpMV mapped range failed: {e:?}"))?;
    let mut y = Vec::with_capacity(dim as usize);
    for chunk in raw_bytes.chunks_exact(4).take(dim as usize) {
        y.push(f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]));
    }
    drop(raw_bytes);
    read_buf.unmap();
    Ok(y)
}

/// Validates WGSL compute shader modules (`spmv.wgsl` and `dot_axpy.wgsl`) compile cleanly on a device.
pub fn validate_sparse_wgsl_pipelines(
    device: &eframe::wgpu::Device,
) -> Result<(), String> {
    use eframe::wgpu;

    let _spmv = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("validate_spmv_wgsl"),
        source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(SPMV_WGSL)),
    });
    let _dot_axpy = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("validate_dot_axpy_wgsl"),
        source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(DOT_AXPY_WGSL)),
    });
    Ok(())
}

/// Solves `K_ff * u = f_ff` using mixed-precision `f32` PCG iterations + `f64` iterative refinement
/// (CPU reference mirror of the WebGPU `@compute` mixed-precision algorithm for CI/headless parity).
pub fn solve_mixed_precision_pcg_cpu_ref(
    system: &SparseLinearSystem,
    config: &GpuPcgConfig,
) -> Result<GpuPcgResult, String> {
    let n = system.k_free.rows;
    if n == 0 || system.k_free.cols != n || system.f_free.len() != n {
        return Err("Invalid SparseLinearSystem dimensions for mixed-precision PCG".to_string());
    }
    let buffers = system.to_gpu_buffers_f32()?;
    let mut x_f64 = vec![0.0_f64; n];
    let mut total_iters = 0usize;
    let max_passes = config.refinement_passes.clamp(1, 4);
    let mut passes_done = 0usize;

    let rhs_norm = system
        .f_free
        .iter()
        .map(|v| v * v)
        .sum::<f64>()
        .sqrt()
        .max(1.0);

    for _pass in 0..max_passes {
        passes_done += 1;
        // Exact f64 outer residual: r = b - A * x
        let ax = system.k_free.spmv(&x_f64);
        let r_f64: Vec<f64> = system
            .f_free
            .iter()
            .zip(ax.iter())
            .map(|(&bi, &axi)| bi - axi)
            .collect();
        let r_norm = r_f64.iter().map(|v| v * v).sum::<f64>().sqrt();
        if r_norm / rhs_norm <= config.tol_f64 {
            return Ok(GpuPcgResult {
                solution: x_f64,
                backend: ComputeBackendKind::CpuVectorReference,
                iterations: total_iters,
                refinement_passes: passes_done,
                relative_residual: r_norm / rhs_norm,
                converged: true,
            });
        }

        // Inner scaled f32-style SpMV + Jacobi PCG defect solve: A * delta = r
        let scale = r_norm.max(1e-30);
        let r_scaled: Vec<f32> = r_f64.iter().map(|&v| (v / scale) as f32).collect();
        let mut dx = vec![0.0_f32; n];
        let mut rr = r_scaled.clone();
        let mut zz: Vec<f32> = rr
            .iter()
            .zip(buffers.inv_diag.iter())
            .map(|(&ri, &id)| ri * id)
            .collect();
        let mut pp = zz.clone();
        let mut rz_old: f64 = rr
            .iter()
            .zip(zz.iter())
            .map(|(&a, &b)| (a as f64) * (b as f64))
            .sum();

        let inner_tol = 1e-4_f64;
        for iter in 1..=config.max_iter {
            total_iters += 1;
            let mut ap = vec![0.0_f32; n];
            for row in 0..n {
                let s = buffers.row_ptr[row] as usize;
                let e = buffers.row_ptr[row + 1] as usize;
                let mut acc = 0.0_f32;
                for idx in s..e {
                    acc += buffers.values[idx] * pp[buffers.col_idx[idx] as usize];
                }
                ap[row] = acc;
            }
            let p_ap: f64 = pp
                .iter()
                .zip(ap.iter())
                .map(|(&a, &b)| (a as f64) * (b as f64))
                .sum();
            if !p_ap.is_finite() || p_ap <= 0.0 {
                break;
            }
            let alpha = (rz_old / p_ap) as f32;
            let mut rr_norm_sq = 0.0_f64;
            for i in 0..n {
                dx[i] += alpha * pp[i];
                rr[i] -= alpha * ap[i];
                rr_norm_sq += (rr[i] as f64) * (rr[i] as f64);
            }
            if rr_norm_sq.sqrt() <= inner_tol {
                let _ = iter;
                break;
            }
            for i in 0..n {
                zz[i] = rr[i] * buffers.inv_diag[i];
            }
            let rz_new: f64 = rr
                .iter()
                .zip(zz.iter())
                .map(|(&a, &b)| (a as f64) * (b as f64))
                .sum();
            if !rz_new.is_finite() || rz_new <= 0.0 {
                break;
            }
            let beta = (rz_new / rz_old) as f32;
            for i in 0..n {
                pp[i] = zz[i] + beta * pp[i];
            }
            rz_old = rz_new;
        }

        // Accumulate f32 defect correction back into f64 solution.
        for i in 0..n {
            x_f64[i] += (dx[i] as f64) * scale;
        }
    }

    let final_res = system.relative_residual(&x_f64);
    if final_res <= config.tol_f64 * 10.0 {
        return Ok(GpuPcgResult {
            solution: x_f64,
            backend: ComputeBackendKind::CpuVectorReference,
            iterations: total_iters,
            refinement_passes: passes_done,
            relative_residual: final_res,
            converged: true,
        });
    }

    // Exact f64 Block-Jacobi safeguard when ill-conditioned frames exceed f32 mantissa precision.
    let fallback = solve_sparse_pcg(
        system,
        &SparsePcgConfig {
            tol: config.tol_f64,
            max_iter: config.max_iter,
            use_block_jacobi: true,
        },
    )?;
    Ok(GpuPcgResult {
        solution: fallback.solution,
        backend: ComputeBackendKind::CpuVectorReference,
        iterations: total_iters + fallback.iterations,
        refinement_passes: passes_done,
        relative_residual: fallback.relative_residual,
        converged: fallback.converged,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::bim::BimProject;
    use crate::core::solver::FemSolver;
    use crate::core::sparse_fem::assemble_sparse_system;

    #[test]
    fn wgsl_shaders_expose_expected_entry_points_and_bindings() {
        assert!(SPMV_WGSL.contains("fn cs_spmv("));
        assert!(SPMV_WGSL.contains("@workgroup_size(64)"));
        assert!(SPMV_WGSL.contains("var<storage, read> row_ptr: array<u32>"));
        assert!(SPMV_WGSL.contains("var<storage, read> values: array<f32>"));

        assert!(DOT_AXPY_WGSL.contains("fn cs_precond_apply("));
        assert!(DOT_AXPY_WGSL.contains("fn cs_axpy_scale("));
        assert!(DOT_AXPY_WGSL.contains("fn cs_xpby("));
        assert!(DOT_AXPY_WGSL.contains("fn cs_dot_reduce("));
        assert!(DOT_AXPY_WGSL.contains("workgroupBarrier()"));
    }

    #[test]
    fn mixed_precision_refinement_matches_dense_solver() {
        let model = BimProject::sample_bimcraft_building().to_structural_model();
        let dense = FemSolver::solve(&model).expect("Dense solve must succeed");
        let sparse = assemble_sparse_system(&model).expect("Sparse assembly must succeed");

        let res = solve_mixed_precision_pcg_cpu_ref(&sparse, &GpuPcgConfig::default())
            .expect("Mixed-precision PCG must succeed");
        assert!(res.converged);
        assert!(res.relative_residual < 1e-8, "Residual too high: {}", res.relative_residual);

        let u_full = sparse.scatter_displacements(&res.solution);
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
        assert!(rel_err < 1e-6, "Mixed-precision displacement mismatch: rel={rel_err:.3e}");
    }
}
