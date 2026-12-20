# EigenGraph Roadmap to Production (`v0.9.8` → `v0.9.9` → `v1.0.0`)

> **Status**: Active Flagship Roadmap (superseding completed `v0.6.4`–`v0.9.7` phases in [`IFCX Earth.md`](IFCX%20Earth.md))  
> **Release Cadence**: Strict sequential semantic versioning — **10 completed updates per patch release**, zero skipped versions (`v0.9.7` → `v0.9.8` → `v0.9.9` → `v1.0.0`).  
> **Architectural DNA**: 100% Pure-Rust • 100% Pure WebGPU (`wgpu` + WGSL + `@compute`) • 100% IFCX (IFC 5 JSON ECS) • 0% WebGL • 0% Raster • 100% Client-Side User Data.

---

## Executive Summary

Following the `v0.9.7` consolidation milestone (dead-code retirement, modular `vector_dossier/` and `agent_tools/` splits, initial SNI 1726/2847 verification benchmarks, hardened IFCX collaboration, and CI size/parity gates), EigenGraph enters its three-pillar flagship push to production `v1.0.0`:

1. **Pillar 1 (`v0.9.8`) — High-Scale CSR Sparse FEM & WebGPU `@compute` Engine**  
   Eliminate dense `O(N²)` stiffness matrix allocation in `FemSolver` by assembling directly into Compressed Sparse Row (`CSR`) + `6×6` block-diagonal structures, backed by deterministic CPU Block-Jacobi PCG and mixed-precision WebGPU `@compute` WGSL shaders (`spmv.wgsl`, `dot_axpy.wgsl`, `eigengate_sm.wgsl`).
2. **Pillar 2 (`v0.9.9`) — Auto DED 2D Parametric Vector Engine (`S-200`–`S-205`)**  
   Extend pure-vector A3/A1 archival sheets beyond calculation dossiers (`S-100`–`S-122`) into **bidirectionally linked construction drawings (DED / PBG / SLF ready)**: true-scale orthogonal plans (`1:100`), framing layouts (`1:50`), parametric RC rebar detailing (`1:20`), section cuts, automated dimension chains, collision-free tags, and IFCX diff-driven revision clouds.
3. **Pillar 3 (`v1.0.0`) — Open V&V Trust Lab & Production Freeze**  
   Expand `verification_benchmarks.rs` into a reproducible Verification & Validation suite cross-checked against closed-form textbook mechanics, official SNI/ASCE/ACI worked examples, and OpenSeesPy reference models, surfaced through **Sheet `S-099` (V&V Certificate)** and an in-app **Settings → V&V Trust Lab** panel alongside public schema/API stabilization for `v1.0.0`.

---

## Pillar 1 — `v0.9.8`: High-Scale CSR Sparse FEM & WebGPU `@compute`

### Architectural Problem
In `src/core/solver.rs`, `FemSolver::solve` previously assembled `k_global` and `k_ff` as dense `Matrix` buffers (`O(N²)` memory, `O(N³)` Cholesky). At 1,000 nodes (6,000 DOFs), a single dense `f64` matrix consumes **~288 MB**, whereas a 3D frame CSR matrix requires only **~1–2 MB** (>100× reduction).

### Target Architecture
Reuses `crate::core::linalg::CsrMatrix` and mirrors the dual-backend parity pattern established in `src/core/gpu_fragility_mc.rs` (`ComputeBackendKind::WebGpuCompute` / `ComputeBackendKind::CpuVectorReference`):

```text
StructuralModel
  └─> src/core/sparse_fem/
        ├─> csr.rs          (direct O(nnz) triplet-free sorted assembly, Winkler springs,
        │                    free-DOF partition, 6×6 block extraction, f32 GPU buffers)
        ├─> pcg_cpu.rs      (Block-Jacobi PCG + sparse LDLᵀ / Cholesky fallback)
        ├─> pcg_wgsl.rs     (WebGPU @compute mixed-precision f32 PCG + f64 refinement)
        └─> shaders/
              ├─> spmv.wgsl          (y = A · x workgroup kernel)
              ├─> dot_axpy.wgsl      (reduction tree for α, β, residual norms)
              └─> eigengate_sm.wgsl  (batched parallel N-1 Sherman-Morrison sweep)
  └─> AnalysisResult (100% backward-compatible public API)
```

### 10-Update Breakdown (`v0.9.7` → `v0.9.8`)
| Update | Scope | Status |
|---|---|---|
| `1/10` | `docs/ROADMAP_V1.md` + `src/core/sparse_fem/{mod.rs, csr.rs}` direct CSR assembly, free-DOF partition, `f32` GPU export buffers, memory telemetry & equivalence tests | Done (this update) |
| `2/10` | `pcg_cpu.rs`: 6×6 Block-Jacobi Preconditioned Conjugate Gradient (`f64`) with deterministic convergence & singular detection | Planned |
| `3/10` | Dense-vs-sparse accuracy & memory benchmark expansion in `verification_benchmarks.rs` (`< 1e-9` relative error) | Planned |
| `4/10` | Transparent integration into `FemSolver::solve` (auto-switch to sparse solver above DOF threshold without changing `AnalysisResult` callers) | Planned |
| `5/10` | Pure WGSL `@compute` kernels (`spmv.wgsl`, `dot_axpy.wgsl`) and `pcg_wgsl.rs` host dispatch with mixed-precision `f32` + `f64` iterative refinement | Planned |
| `6/10` | Dual-backend `WebGpuCompute` integration with exact deterministic CPU fallback for headless CI & non-compute environments | Planned |
| `7/10` | Parallel GPU `EigenGate` `N-1` Sherman–Morrison disruption sweep (`eigengate_sm.wgsl`) | Planned |
| `8/10` | Dynamic Island backend telemetry badge (`CPU Sparse` / `GPU @compute`, DOFs, residual, solve ms) + `/solver-bench` slash command | Planned |
| `9/10` | High-rise stress testing (15–30 stories, multi-thousand DOFs) + WASM bundle budget audit (25 MiB CI gate) | Planned |
| `10/10` | Release bump to **`v0.9.8`**, full native + `wasm32` verification, Cloudflare Workers production deploy & cleanup | Planned |

---

## Pillar 2 — `v0.9.9`: Auto DED 2D Parametric Vector Engine (`S-200`–`S-205`)

### Target Architecture
100% pure-vector SVG (`0` raster pixels, `0` `<image>` tags), ISO 128 line-weight hierarchy (`0.50 mm` cut / `0.25 mm` projection / `0.13 mm` dimension), bidirectionally coupled to `BimProject`, `IfcxStage`, and `AnalysisResult`:

```text
src/core/ded_engine/
  ├─> mod.rs           (shared DED drawing types, title blocks, scale bars, SHA-256 seals)
  ├─> projection.rs    (orthogonal cut-plane Z / X / Y slicer + ISO 128 stroke mapping)
  ├─> layout_2d.rs     (grid bubbles, chained dimension lines, anti-collision label placement)
  ├─> rebar_detail.rs  (parametric 1:20 beam/column/joint/footing cross-sections + hooks/ties)
  ├─> sheets_ded.rs    (S-200 Floor Plans, S-201 Framing & Slabs, S-202 Column Details,
  │                     S-203 Foundation Plan & Details, S-204 Sections A-A/B-B, S-205 Schedule/BBS)
  └─> diff_cloud.rs    (automated revision clouds derived from IfcxVisualDiffReport)
```

### 10-Update Breakdown (`v0.9.8` → `v0.9.9`)
| Update | Scope |
|---|---|
| `1/10` | `ded_engine/projection.rs`: orthogonal 2D cut-plane projection & ISO 128 line-weight kernel |
| `2/10` | `ded_engine/layout_2d.rs`: grid bubbles, chained auto-dimensions & collision-avoiding tags |
| `3/10` | Sheet `S-200`: True-scale architectural & structural floor plans (`1:100`) per level |
| `4/10` | Sheet `S-201`: Beam & slab framing layout (`1:50`) with member marks & span tags |
| `5/10` | `ded_engine/rebar_detail.rs`: Parametric `1:20` RC section detailing (stirrups, hooks, lap zones) |
| `6/10` | Sheets `S-202` (Column Details & Splices) & `S-203` (Foundation Plan & Footing/Pile-Cap Details) |
| `7/10` | Sheets `S-204` (Cross-Sections `A-A` / `B-B`) & `S-205` (Section Schedule & Rebar BBS Summary) |
| `8/10` | `ded_engine/diff_cloud.rs`: Automated IFCX revision clouds & delta callouts |
| `9/10` | Integration into `/binder`, `/ded` slash command, Deliverables Ribbon Deck & `EigenThink` tool (`export_ded_sheets`) |
| `10/10` | Release bump to **`v0.9.9`**, full native + `wasm32` verification, Cloudflare Workers production deploy & cleanup |

---

## Pillar 3 — `v1.0.0`: Open V&V Trust Lab & Production Release

### Target Architecture
Expands `#[cfg(test)]` verification benchmarks into an auditable, zero-WASM-bloat certification framework comparing EigenGraph directly against closed-form analytical equations, official code examples, and independent OpenSeesPy scripts:

```text
src/core/vv_suite/
  ├─> analytical.rs    (cantilever, 2D/3D portal frames, 3D truss, Euler buckling, torsion)
  ├─> modal_dyn.rs     (natural frequencies ω₁..ω₃, mass participation ≥ 90%, SNI 1726 spectrum)
  ├─> code_cases.rs    (SNI 2847, ACI 318, AISC 360, ASCE 7-22, EigenFlow P1→P2 worked cases)
  ├─> reference.rs     (golden JSON comparison harness with explicit tolerance bounds)
  └─> report.rs        (SHA-256 signed V&V summary manifest + pure-vector Sheet S-099 Certificate)
verification/
  └─> opensees_ref/    (reproducible OpenSeesPy scripts & golden output fixtures)
```

### 10-Update Breakdown (`v0.9.9` → `v1.0.0`)
| Update | Scope |
|---|---|
| `1/10` | Split `verification_benchmarks.rs` into `src/core/vv_suite/` + analytical 6-DOF/Euler/portal/truss benchmarks |
| `2/10` | Modal & dynamic response benchmarks (`ω₁..ω₃`, mass participation, SNI 1726 spectrum) |
| `3/10` | Canonical code-compliance worked examples (`SNI 2847`, `ACI 318`, `AISC 360`, `EigenFlow P1→P2`) |
| `4/10` | Independent `verification/opensees_ref/` OpenSeesPy scripts & automated CI tolerance gate |
| `5/10` | Pure-vector **Sheet `S-099` V&V Certificate** with cryptographic SHA-256 provenance seal |
| `6/10` | In-app **Settings → V&V Trust Lab** panel + per-solver verification status badges |
| `7/10` | `EigenThink` **Adversarial Peer-Reviewer** mode (solver-backed audit for hidden load-path/irregularity errors) |
| `8/10` | Public contract freeze (`IFCX` namespaces, `EIGEN-IFCX-COLLAB-1.0`, tool registry, sheets `S-000`–`S-205`) & WASM/VRAM audit |
| `9/10` | Finalize `docs/USER_GUIDE.md`, `docs/VV_REPORT.md`, and `v1.0.0` migration/release documentation |
| `10/10` | Production milestone release **`v1.0.0`**, full verification, deploy to `eigengraph.net` & cleanup |

---

## Success Criteria
- **Scale & Speed**: 6,000+ DOF stiffness storage drops from **~288 MB** dense to **< 5 MB** CSR; linear solves and `EigenGate` sweeps accelerate **5×–50×** on WebGPU compute-capable browsers.
- **Construction Readiness**: Single `/ded` command exports **6 pure-vector sheets (`S-200`–`S-205`)** synchronized directly with 3D BIM/IFCX geometry (`0%` raster).
- **Verified Trust**: **100% pass rate** across the V&V suite (**`< 0.5%`** error vs analytical closed-form; **`< 2.0%`** error vs OpenSeesPy), sealed on **Sheet `S-099`**.
