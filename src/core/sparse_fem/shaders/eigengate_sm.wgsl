// eigengate_sm.wgsl — Batched Parallel EigenGate N-1 Sherman-Morrison Disruption Sweep.
//
// Each invocation evaluates one structural member's spectral leverage:
//   h_e = clamp(k_elem * a_dot_v, 0.0, 1.0)
//   stability_margin = 1.0 - h_e
//   is_mechanism = select(0u, 1u, stability_margin <= margin_tol)
//   sm_factor = select(f_init / max(stability_margin, margin_tol), 0.0, is_mechanism == 1u)
// matching `EigenGateEngine::evaluate_redundancy_fast` (`src/core/eigengate.rs`).

struct SmBatchParams {
    member_count: u32,
    margin_tol: f32,
    _pad0: u32,
    _pad1: u32,
};

struct SmMemberInput {
    k_elem: f32,
    a_dot_v: f32,
    f_init: f32,
    capacity: f32,
};

struct SmMemberOutput {
    h_e: f32,
    stability_margin: f32,
    sm_factor: f32,
    is_mechanism: u32,
};

@group(0) @binding(0) var<uniform> params: SmBatchParams;
@group(0) @binding(1) var<storage, read> inputs: array<SmMemberInput>;
@group(0) @binding(2) var<storage, read_write> outputs: array<SmMemberOutput>;

@compute @workgroup_size(64)
fn cs_eigengate_sm(@builtin(global_invocation_id) gid: vec3<u32>) {
    let idx = gid.x;
    if (idx >= params.member_count) {
        return;
    }

    let inp = inputs[idx];
    let h_e = clamp(inp.k_elem * inp.a_dot_v, 0.0, 1.0);
    let margin = 1.0 - h_e;
    let is_mech = select(0u, 1u, margin <= params.margin_tol);
    let factor = select(inp.f_init / max(margin, params.margin_tol), 0.0, is_mech == 1u);

    var out: SmMemberOutput;
    out.h_e = h_e;
    out.stability_margin = margin;
    out.sm_factor = factor;
    out.is_mechanism = is_mech;
    outputs[idx] = out;
}
