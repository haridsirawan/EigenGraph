// spmv.wgsl — Workgroup-parallel CSR Sparse Matrix-Vector Multiplication (`y = A * x`).
//
// Part of EigenGraph's Pure WebGPU `@compute` Sparse FEM Engine (v0.9.8 Pillar 1).
// One invocation computes one row dot product over strictly sorted CSR column indices.

struct SparseParams {
    dim: u32,
    nnz: u32,
    _pad0: u32,
    _pad1: u32,
};

@group(0) @binding(0) var<uniform> params: SparseParams;
@group(0) @binding(1) var<storage, read> row_ptr: array<u32>;
@group(0) @binding(2) var<storage, read> col_idx: array<u32>;
@group(0) @binding(3) var<storage, read> values: array<f32>;
@group(0) @binding(4) var<storage, read> x_vec: array<f32>;
@group(0) @binding(5) var<storage, read_write> y_vec: array<f32>;

@compute @workgroup_size(64)
fn cs_spmv(@builtin(global_invocation_id) gid: vec3<u32>) {
    let row = gid.x;
    if (row >= params.dim) {
        return;
    }

    let start = row_ptr[row];
    let end = row_ptr[row + 1u];
    var acc: f32 = 0.0;
    for (var idx: u32 = start; idx < end; idx = idx + 1u) {
        acc = acc + values[idx] * x_vec[col_idx[idx]];
    }
    y_vec[row] = acc;
}
