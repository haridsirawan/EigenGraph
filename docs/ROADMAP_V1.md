# EigenGraph Master Roadmap (`v0.9.8` → `v1.1.0`)

> **Status**: Active Flagship Roadmap (updated post-`v0.9.9` to prioritize **Fluid BIM** prior to public contract freeze — see [`FLUID_BIM_ROADMAP.md`](FLUID_BIM_ROADMAP.md)).  
> **Architectural DNA**: 100% Pure-Rust • 100% Pure WebGPU (`wgpu` + WGSL + `@compute`) • 100% IFCX (IFC 5 JSON ECS) • 0% WebGL • 0% Raster • 100% Client-Side User Data.  
> **Versioning Note**: Strict 10-update sequential patch progression (`v0.9.8` → `v0.9.9` → `v1.0.0` → `v1.0.1` → `v1.0.2`).

---

## Executive Overview

| Release | Updates | Core Pillars Shipped | Status |
|---|---|---|---|
| **`v0.9.8`** | `1–10` | **Pillar 1**: High-Scale CSR Sparse FEM & WebGPU `@compute` (`spmv.wgsl`, `dot_axpy.wgsl`, `eigengate_sm.wgsl`) | **Complete (`v0.9.8`)** |
| **`v0.9.9`** | `1–10` | **Pillar 2**: Auto DED 2D (`S-200`–`S-205`) **+** **Pillar 3**: Open V&V Trust Lab & Sheet `S-099` | **Complete (`v0.9.9`)** |
| **`v1.0.0`** | `1–10` | **Fluid BIM Stage 1**: Unified `AlignmentCurve`, Topological Node-Edge Graph, Auto-Mitre/Split & `BimDelta` Undo | **Complete (`v1.0.0`)** |
| **`v1.0.1`** | `1–10` | **Fluid BIM Stage 2**: Direct-Manipulation Toolset, Ghost Preview, Cursor HUD Pill, Upgrade Brush & Smart Bulldoze | **Complete (`v1.0.1`)** |
| **`v1.0.2`** | `1–10` | **Fluid BIM Stage 3**: Dirty-Region Rebuilds, Live Reactive Info Views, Auto-Frame Generator & Walkthrough Camera | **Complete (`v1.0.2`)** |
| **`v1.0.3+`** | `10/patch` | **Pillar 4**: Fiber-Section 3D Nonlinear + Auto-Redesign **+** **Pillar 5**: CRDT + WebRTC P2P **+** Public Contract Freeze | **Next** |
| **`v1.1.0`** | `1–10` | **Pillar 6**: `EigenGraph Flow` Visual Scripting + WASM Plugin SDK **+** **Pillar 7**: CLT/Masonry/Bridges & WebXR AR | Planned |

---

## 1. `v0.9.8` — High-Scale CSR Sparse FEM & WebGPU `@compute`
| Update | Scope | Status |
|---|---|---|
| `1/10` | `docs/ROADMAP_V1.md` + `src/core/sparse_fem/{mod.rs, csr.rs}` direct O(nnz) CSR assembly & `CsrBuffersF32` | Done (`0a39d4c`) |
| `2/10` | `src/core/sparse_fem/pcg_cpu.rs`: nodal 6×6 Block-Jacobi PCG (`f64`) with SPD Cholesky inversion & singular checks | Done (`7270f10`) |
| `3/10` | Canonical closed-form axial/cantilever, 6-story compression (`>10×`) & static equilibrium benchmarks | Done (`9a012f5`) |
| `4/10` | Transparent integration into `FemSolver::solve` (`SPARSE_AUTO_DOF_THRESHOLD`) + zero-dense `FemSolver::solve_sparse` | Done (`07004fa`) |
| `5/10` | Pure WGSL `@compute` kernels (`spmv.wgsl`, `dot_axpy.wgsl`) + mixed-precision host driver `pcg_wgsl.rs` | Done (`965a018`) |
| `6/10` | Dual-backend `WebGpuCompute` ↔ `CpuVectorReference` dispatcher with exact deterministic fallback & parity tests | Done (`bd38990`) |
| `7/10` | Parallel GPU `EigenGate` `N-1` Sherman–Morrison disruption sweep (`eigengate_sm.wgsl`) | Done (`6579880`) |
| `8/10` | Dynamic Island backend telemetry badge (`CPU Sparse` / `GPU @compute`, DOFs, ms, residual) + `/solver-bench` | Done (`fd7d720`) |
| `9/10` | High-rise stress test (15–30 stories, 2k–6k+ DOFs) + WASM bundle audit (25 MiB CI gate) | Done (`97732b2`) |
| `10/10` | Bump **`v0.9.8`**, full native + `wasm32` verification, Cloudflare Workers production deploy & cleanup | Done (this release) |

---

## 2. `v0.9.9` — Auto DED 2D (`S-200`–`S-205`) & Open V&V Trust Lab (`S-099`)
- **`1–2/10`**: `ded_engine/{projection.rs, layout_2d.rs}` — orthogonal cut-plane ISO 128 projection, grid bubbles, auto-dimensions, collision-free tags, Sheet `S-200` (`1:100` plans) & Sheet `S-201` (`1:50` framing/slabs).
- **`3–4/10`**: `ded_engine/{rebar_detail.rs, sheets_ded.rs}` — `1:20` RC detailing, Sheets `S-202` (columns), `S-203` (foundations/pile-caps), `S-204` (`A-A`/`B-B` sections) & `S-205` (schedules/BBS).
- **`5–6/10`**: `ded_engine/diff_cloud.rs` — IFCX diff revision clouds, `/ded` command, `/binder` integration, Deliverables Ribbon tiles & `EigenThink` `export_ded_sheets` tool.
- **`7–9/10`**: `src/core/vv_suite/` + `verification/opensees_ref/` — analytical/modal/SNI/ACI/AISC/EigenFlow benchmarks, OpenSeesPy golden CI tolerance gate (`< 0.5%` analytical, `< 2.0%` OpenSees), pure-vector **Sheet `S-099` V&V Certificate**, and **Settings → V&V Trust Lab**.
- **`10/10`**: Bump **`v0.9.9`**, full native + `wasm32` verification, deploy & cleanup.

---

## 3. `v1.0.0` — 3D Fiber Nonlinear, Local-First Multiplayer & Production Freeze
- **`1–3/10`**: 3D **Fiber-Section (`P–M–M`)** (Mander confined concrete, Menegotto–Pinto steel), Newmark-β nonlinear dynamic integrator + 11-pair suite scaling, and closed-loop auto-redesign (`DCR ≤ 1.0`, SCWB, drift, minimum cost/carbon).
- **`4–6/10`**: Component-level **CRDT over IFCX ECS** + E2E-encrypted **WebRTC P2P** multiplayer rooms (live cursors, element reservations, inline 3D BCF threads, `0%` cloud BIM storage).
- **`7–8/10`**: `EigenThink` **Adversarial Peer-Reviewer** mode (solver-backed hidden error audit) + public contract freeze (`IFCX` namespaces, `EIGEN-IFCX-COLLAB-1.0`, Tool Registry, sheets `S-000`–`S-205`).
- **`9/10`**: Finalize `docs/USER_GUIDE.md`, `docs/VV_REPORT.md`, VRAM/WASM budgets & migration notes.
- **`10/10`**: Production release **`v1.0.0`**, deploy to `eigengraph.net` & cleanup.

---

## 4. `v1.1.0` — Visual Scripting, Plugin SDK, Multi-Material & Field WebXR AR
- **`1–3/10`**: **`EigenGraph Flow`** deterministic DAG parametric node-graph + structural generator nodes (`diagrid`, `space truss`, `shell roof`) exposed as `EigenThink` tools.
- **`4–5/10`**: Sandboxed **WASM Plugin SDK** enabling user-authored local code checks, formulas & custom sheets without recompiling EigenGraph.
- **`6–7/10`**: New structural domains: **Mass Timber / CLT & Glulam**, **Confined Masonry (SNI)**, and parametric **PC-I / Box Girder Bridges** coupled to `IfcBridge`.
- **`8–9/10`**: Mobile **Field WebXR AR Overlay** aligning 3D rebar cages & MEP conduits onto formwork with direct link to `field_fabrication.rs` ITP/NCR capture.
- **`10/10`**: Milestone release **`v1.1.0`**, deploy & cleanup.

---

## Execution Strategy
- Execute related updates in **2–3 update batches** (`1×` targeted verification per batch, separate local commits per update, push/deploy strictly at `10/10`).
- Target success criteria: **>10×–100×** stiffness memory reduction via CSR, **5×–50×** WebGPU compute speedup, **6** zero-raster DED sheets (`S-200`–`S-205`), and **100%** pass rate on the SHA-256 signed V&V Certificate (`S-099`).
