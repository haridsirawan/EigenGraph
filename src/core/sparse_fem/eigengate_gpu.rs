//! Parallel GPU-Ready EigenGate `N-1` Sherman-Morrison Disruption Sweep (`eigengate_sm.wgsl`).
//!
//! Batches per-member spectral leverage `h_e = k_e * a_e^T * K_0^-1 * a_e`, stability margin
//! `m_e = 1 - h_e`, SVD mechanism gating, and exact post-damage force redistribution scale
//! `f_init / (1 - h_e)` into packed 16-byte GPU records matching `EigenGateEngine::evaluate_redundancy_fast`.

use std::borrow::Cow;

use crate::core::gpu_fragility_mc::ComputeBackendKind;

/// Embedded pure WGSL `@compute` batched Sherman-Morrison sweep kernel.
pub const EIGENGATE_SM_WGSL: &str = include_str!("shaders/eigengate_sm.wgsl");

/// Default kinematic mechanism margin tolerance matching `EigenGateEngine`.
pub const EIGENGATE_SM_MARGIN_TOL: f32 = 1e-6;

/// Packed 16-byte per-member input record uploaded directly to `eigengate_sm.wgsl`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShermanMorrisonMemberInput {
    pub k_elem: f32,
    pub a_dot_v: f32,
    pub f_init: f32,
    pub capacity: f32,
}

impl ShermanMorrisonMemberInput {
    fn to_bytes(&self) -> [u8; 16] {
        let mut out = [0u8; 16];
        out[0..4].copy_from_slice(&self.k_elem.to_le_bytes());
        out[4..8].copy_from_slice(&self.a_dot_v.to_le_bytes());
        out[8..12].copy_from_slice(&self.f_init.to_le_bytes());
        out[12..16].copy_from_slice(&self.capacity.to_le_bytes());
        out
    }
}

/// Packed 16-byte per-member output record returned by GPU or CPU Sherman-Morrison sweep.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShermanMorrisonMemberOutput {
    pub h_e: f32,
    pub stability_margin: f32,
    pub sm_factor: f32,
    pub is_mechanism: bool,
}

/// Complete batch report from an `EigenGate` `N-1` Sherman-Morrison disruption sweep.
#[derive(Debug, Clone, PartialEq)]
pub struct EigenGateSmBatchReport {
    pub backend: ComputeBackendKind,
    pub outputs: Vec<ShermanMorrisonMemberOutput>,
    pub mechanism_count: usize,
    pub min_stability_margin: f32,
}

/// Deterministic CPU reference mirror of `eigengate_sm.wgsl` (exact math parity for CI/fallback).
pub fn evaluate_eigengate_sm_cpu_ref(
    inputs: &[ShermanMorrisonMemberInput],
    margin_tol: f32,
) -> EigenGateSmBatchReport {
    let mut outputs = Vec::with_capacity(inputs.len());
    let mut mechanism_count = 0usize;
    let mut min_margin = 1.0_f32;

    for inp in inputs {
        let h_e = (inp.k_elem * inp.a_dot_v).clamp(0.0, 1.0);
        let margin = 1.0 - h_e;
        let is_mech = margin <= margin_tol;
        let sm_factor = if is_mech {
            mechanism_count += 1;
            0.0
        } else {
            inp.f_init / margin.max(margin_tol)
        };
        min_margin = min_margin.min(margin);
        outputs.push(ShermanMorrisonMemberOutput {
            h_e,
            stability_margin: margin,
            sm_factor,
            is_mechanism: is_mech,
        });
    }

    if inputs.is_empty() {
        min_margin = 0.0;
    }

    EigenGateSmBatchReport {
        backend: ComputeBackendKind::CpuVectorReference,
        outputs,
        mechanism_count,
        min_stability_margin: min_margin,
    }
}

/// Dispatches the batched `EigenGate` `N-1` Sherman-Morrison sweep on a live WebGPU device.
pub fn dispatch_eigengate_sm_wgpu(
    device: &eframe::wgpu::Device,
    queue: &eframe::wgpu::Queue,
    inputs: &[ShermanMorrisonMemberInput],
    margin_tol: f32,
) -> Result<EigenGateSmBatchReport, String> {
    use eframe::wgpu;

    if inputs.is_empty() {
        return Ok(EigenGateSmBatchReport {
            backend: ComputeBackendKind::WebGpuCompute,
            outputs: Vec::new(),
            mechanism_count: 0,
            min_stability_margin: 0.0,
        });
    }

    let member_count = inputs.len() as u32;
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("eigengraph_eigengate_sm_wgsl"),
        source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(EIGENGATE_SM_WGSL)),
    });

    let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("eigengraph_eigengate_sm_bgl"),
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
                    ty: wgpu::BufferBindingType::Storage { read_only: false },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
        ],
    });

    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("eigengraph_eigengate_sm_pl"),
        bind_group_layouts: &[Some(&bgl)],
        immediate_size: 0,
    });

    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("eigengraph_eigengate_sm_pipeline"),
        layout: Some(&layout),
        module: &module,
        entry_point: Some("cs_eigengate_sm"),
        compilation_options: wgpu::PipelineCompilationOptions::default(),
        cache: None,
    });

    let mut u_bytes = [0u8; 16];
    u_bytes[0..4].copy_from_slice(&member_count.to_le_bytes());
    u_bytes[4..8].copy_from_slice(&margin_tol.to_le_bytes());

    let mut in_bytes = Vec::with_capacity(inputs.len() * 16);
    for inp in inputs {
        in_bytes.extend_from_slice(&inp.to_bytes());
    }
    let out_size = ((inputs.len() as u64) * 16).max(16);

    let u_buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("sm_params"),
        size: 16,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let in_buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("sm_inputs"),
        size: out_size,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let out_buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("sm_outputs"),
        size: out_size,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let read_buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("sm_readback"),
        size: out_size,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });

    queue.write_buffer(&u_buf, 0, &u_bytes);
    queue.write_buffer(&in_buf, 0, &in_bytes);

    let bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("eigengraph_eigengate_sm_bg"),
        layout: &bgl,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: u_buf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: in_buf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: out_buf.as_entire_binding(),
            },
        ],
    });

    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("eigengraph_eigengate_sm_encoder"),
    });
    {
        let mut cpass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("eigengraph_eigengate_sm_pass"),
            timestamp_writes: None,
        });
        cpass.set_pipeline(&pipeline);
        cpass.set_bind_group(0, &bg, &[]);
        cpass.dispatch_workgroups(member_count.div_ceil(64), 1, 1);
    }
    encoder.copy_buffer_to_buffer(&out_buf, 0, &read_buf, 0, out_size);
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
        .map_err(|e| format!("SM lock poisoned: {e}"))?
        .take()
        .ok_or_else(|| "SM GPU buffer map callback missing".to_string())?;
    status.map_err(|e| format!("SM GPU buffer map failed: {e:?}"))?;

    let raw_bytes = read_buf
        .slice(..)
        .get_mapped_range()
        .map_err(|e| format!("SM mapped range failed: {e:?}"))?;

    let mut outputs = Vec::with_capacity(inputs.len());
    let mut mechanism_count = 0usize;
    let mut min_margin = 1.0_f32;
    for chunk in raw_bytes.chunks_exact(16).take(inputs.len()) {
        let h_e = f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        let stability_margin = f32::from_le_bytes([chunk[4], chunk[5], chunk[6], chunk[7]]);
        let sm_factor = f32::from_le_bytes([chunk[8], chunk[9], chunk[10], chunk[11]]);
        let is_mechanism = u32::from_le_bytes([chunk[12], chunk[13], chunk[14], chunk[15]]) != 0;
        if is_mechanism {
            mechanism_count += 1;
        }
        min_margin = min_margin.min(stability_margin);
        outputs.push(ShermanMorrisonMemberOutput {
            h_e,
            stability_margin,
            sm_factor,
            is_mechanism,
        });
    }
    drop(raw_bytes);
    read_buf.unmap();

    Ok(EigenGateSmBatchReport {
        backend: ComputeBackendKind::WebGpuCompute,
        outputs,
        mechanism_count,
        min_stability_margin: min_margin,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eigengate_sm_wgsl_contract_is_complete() {
        assert!(EIGENGATE_SM_WGSL.contains("fn cs_eigengate_sm("));
        assert!(EIGENGATE_SM_WGSL.contains("@workgroup_size(64)"));
        assert!(EIGENGATE_SM_WGSL.contains("clamp(inp.k_elem * inp.a_dot_v, 0.0, 1.0)"));
    }

    #[test]
    fn eigengate_sm_cpu_ref_matches_exact_leverage_and_mechanism_gate() {
        let inputs = vec![
            // Healthy redundant member: h_e = 0.25 -> margin = 0.75 -> factor = 150 / 0.75 = 200
            ShermanMorrisonMemberInput {
                k_elem: 100.0,
                a_dot_v: 0.0025,
                f_init: 150.0,
                capacity: 300.0,
            },
            // Near-critical redundant member: h_e = 0.90 -> margin = 0.10 -> factor = -40 / 0.10 = -400
            ShermanMorrisonMemberInput {
                k_elem: 100.0,
                a_dot_v: 0.009,
                f_init: -40.0,
                capacity: 250.0,
            },
            // Determinate mechanism member: h_e = 1.0 -> margin = 0.0 -> flagged mechanism
            ShermanMorrisonMemberInput {
                k_elem: 100.0,
                a_dot_v: 0.01,
                f_init: 80.0,
                capacity: 200.0,
            },
        ];

        let rep = evaluate_eigengate_sm_cpu_ref(&inputs, EIGENGATE_SM_MARGIN_TOL);
        assert_eq!(rep.outputs.len(), 3);
        assert_eq!(rep.mechanism_count, 1);
        assert!((rep.min_stability_margin - 0.0).abs() < 1e-6);

        assert!(!rep.outputs[0].is_mechanism);
        assert!((rep.outputs[0].h_e - 0.25).abs() < 1e-6);
        assert!((rep.outputs[0].stability_margin - 0.75).abs() < 1e-6);
        assert!((rep.outputs[0].sm_factor - 200.0).abs() < 1e-4);

        assert!(!rep.outputs[1].is_mechanism);
        assert!((rep.outputs[1].sm_factor - (-400.0)).abs() < 1e-4);

        assert!(rep.outputs[2].is_mechanism);
        assert_eq!(rep.outputs[2].sm_factor, 0.0);
    }
}
