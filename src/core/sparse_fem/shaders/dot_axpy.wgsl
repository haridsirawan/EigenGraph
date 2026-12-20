// dot_axpy.wgsl — Pure WebGPU `@compute` vector & reduction kernels for PCG iterations.
//
// Provides:
//   - cs_precond_apply: z[i] = inv_diag[i] * r[i]
//   - cs_axpy_pair:     x[i] += alpha * p[i]; r[i] -= alpha * ap[i]
//   - cs_xpby:          p[i] = z[i] + beta * p[i]
//   - cs_dot_reduce:    workgroup-tree partial dot products for dot(a, b)

struct VecParams {
    dim: u32,
    alpha: f32,
    beta: f32,
    _pad: u32,
};

@group(0) @binding(0) var<uniform> vparams: VecParams;
@group(0) @binding(1) var<storage, read> vec_a: array<f32>;
@group(0) @binding(2) var<storage, read> vec_b: array<f32>;
@group(0) @binding(3) var<storage, read_write> vec_out: array<f32>;

var<workgroup> wg_sum: array<f32, 64>;

@compute @workgroup_size(64)
fn cs_precond_apply(@builtin(global_invocation_id) gid: vec3<u32>) {
    let i = gid.x;
    if (i >= vparams.dim) {
        return;
    }
    vec_out[i] = vec_a[i] * vec_b[i];
}

@compute @workgroup_size(64)
fn cs_axpy_scale(@builtin(global_invocation_id) gid: vec3<u32>) {
    let i = gid.x;
    if (i >= vparams.dim) {
        return;
    }
    vec_out[i] = vec_out[i] + vparams.alpha * vec_a[i];
}

@compute @workgroup_size(64)
fn cs_xpby(@builtin(global_invocation_id) gid: vec3<u32>) {
    let i = gid.x;
    if (i >= vparams.dim) {
        return;
    }
    vec_out[i] = vec_a[i] + vparams.beta * vec_out[i];
}

@compute @workgroup_size(64)
fn cs_dot_reduce(
    @builtin(global_invocation_id) gid: vec3<u32>,
    @builtin(local_invocation_id) lid: vec3<u32>,
    @builtin(workgroup_id) wid: vec3<u32>,
) {
    let i = gid.x;
    let tid = lid.x;
    var val: f32 = 0.0;
    if (i < vparams.dim) {
        val = vec_a[i] * vec_b[i];
    }
    wg_sum[tid] = val;
    workgroupBarrier();

    var stride: u32 = 32u;
    loop {
        if (stride == 0u) {
            break;
        }
        if (tid < stride) {
            wg_sum[tid] = wg_sum[tid] + wg_sum[tid + stride];
        }
        workgroupBarrier();
        stride = stride >> 1u;
    }

    if (tid == 0u) {
        vec_out[wid.x] = wg_sum[0];
    }
}
