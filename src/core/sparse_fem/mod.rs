//! core/sparse_fem — High-Scale CSR Sparse Finite Element Engine (v0.9.8 Roadmap Pillar 1).
//!
//! Provides direct O(nnz) sparse global stiffness assembly, Winkler/SSI foundation spring
//! coupling, zero-dense-allocation free-DOF partitioning, 6x6 block-diagonal metadata, and
//! WebGPU `@compute`-ready `f32` CSR export buffers built on top of `crate::core::linalg::CsrMatrix`.

pub mod csr;
pub mod pcg_cpu;
pub mod pcg_wgsl;

pub use csr::{
    assemble_sparse_system, CsrBuffersF32, SparseAssemblyStats, SparseLinearSystem,
};
pub use pcg_cpu::{
    solve_sparse_pcg, BlockJacobiPreconditioner, SparsePcgConfig, SparsePcgResult,
};
pub use pcg_wgsl::{
    dispatch_spmv_wgpu, solve_mixed_precision_pcg_cpu_ref, validate_sparse_wgsl_pipelines,
    GpuPcgConfig, GpuPcgResult, DOT_AXPY_WGSL, SPMV_WGSL,
};
