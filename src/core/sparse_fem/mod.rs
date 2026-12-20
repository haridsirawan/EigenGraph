//! core/sparse_fem — High-Scale CSR Sparse Finite Element Engine (v0.9.8 Roadmap Pillar 1).
//!
//! Provides direct O(nnz) sparse global stiffness assembly, Winkler/SSI foundation spring
//! coupling, zero-dense-allocation free-DOF partitioning, 6x6 block-diagonal metadata, and
//! WebGPU `@compute`-ready `f32` CSR export buffers built on top of `crate::core::linalg::CsrMatrix`.

pub mod backend;
pub mod csr;
pub mod eigengate_gpu;
pub mod pcg_cpu;
pub mod pcg_wgsl;

pub use backend::{
    solve_sparse_with_backend, SparseBackendOutcome, SparseBackendPreference,
    SparseSolverTelemetry, GPU_COMPUTE_AUTO_DOF_THRESHOLD,
};
pub use csr::{
    assemble_sparse_system, CsrBuffersF32, SparseAssemblyStats, SparseLinearSystem,
};
pub use eigengate_gpu::{
    dispatch_eigengate_sm_wgpu, evaluate_eigengate_sm_cpu_ref, EigenGateSmBatchReport,
    ShermanMorrisonMemberInput, ShermanMorrisonMemberOutput, EIGENGATE_SM_MARGIN_TOL,
    EIGENGATE_SM_WGSL,
};
pub use pcg_cpu::{
    solve_sparse_pcg, BlockJacobiPreconditioner, SparsePcgConfig, SparsePcgResult,
};
pub use pcg_wgsl::{
    dispatch_spmv_wgpu, solve_mixed_precision_pcg_cpu_ref, validate_sparse_wgsl_pipelines,
    GpuPcgConfig, GpuPcgResult, DOT_AXPY_WGSL, SPMV_WGSL,
};
